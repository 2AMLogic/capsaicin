//! Binding a PSP MOSFET wrapper, as IHP SG13G2 ships them, to the inputs of
//! a PSP device.
//!
//! The wrapper's `.if` blocks are evaluated for the instance and the one `N`
//! line they leave is resolved, with its card, in the wrapper's scope.
//! [`PspDevice::arguments`] then pairs every parameter of the card and the
//! line with a parameter the compiled model declares. This crate does not
//! depend on the model: the caller passes the names the model declares, such
//! as the `PARAMETERS` of a block generated from the PSP source.
//!
//! Only the quasi-static card, `psp103va`, is supported.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::Error;
use crate::expr::Expr;
use crate::library::Library;
use crate::resolve::{Instance, ResolvedInstance};

/// A PSP MOSFET resolved from a library.
#[derive(Clone, Debug, PartialEq)]
pub struct PspDevice {
    /// The card and the effective values it and the `N` line give.
    pub resolved: ResolvedInstance,
    /// 1 for an n-channel device and -1 for a p-channel one: the card's
    /// `type`.
    pub polarity: i8,
    /// The port of the wrapper each terminal of the device is wired to, in
    /// the model's order `d`, `g`, `s`, `b`.
    pub ports: [String; 4],
    /// The device multiplier, the model's `$mfactor`. A wrapper that
    /// declares `m` itself passes it on as the model's `mult` and leaves
    /// this 1.
    pub mfactor: f64,
    /// Parameters of the instance that nothing on the exercised branch
    /// reads: they do not change the device.
    pub unused_inputs: Vec<String>,
}

/// A [`PspDevice`]'s parameters against those a model declares.
#[derive(Clone, Debug, PartialEq)]
pub struct PspArguments<'a> {
    /// The declared name and the value: the card's, or the `N` line's where
    /// it has the parameter too.
    pub arguments: Vec<(&'a str, f64)>,
    /// What the card or the line states that the model does not declare.
    pub unhandled: Vec<(String, f64)>,
}

impl PspDevice {
    /// Pairs the parameters with the names in `declared`, without regard to
    /// case, as SPICE reads them.
    pub fn arguments<'a>(&self, declared: &[&'a str]) -> PspArguments<'a> {
        let mut values: BTreeMap<&str, f64> = BTreeMap::new();
        for (name, value) in &self.resolved.params {
            values.insert(name, *value);
        }
        for (name, value) in &self.resolved.instance_params {
            // `m` is `mfactor`, not a parameter of the model.
            if name != "m" {
                values.insert(name, *value);
            }
        }
        let mut out = PspArguments {
            arguments: Vec::new(),
            unhandled: Vec::new(),
        };
        for (name, value) in values {
            match declared.iter().find(|d| d.eq_ignore_ascii_case(name)) {
                Some(declared) => out.arguments.push((declared, value)),
                None => out.unhandled.push((name.to_owned(), value)),
            }
        }
        out
    }
}

impl Library {
    /// Resolves a subcircuit that holds one PSP MOSFET for this instance's
    /// parameters. The library's global parameters, a corner's among them,
    /// are read as in [`Library::resolve`].
    pub fn resolve_psp(&self, instance: &Instance) -> Result<PspDevice, Error> {
        let mut found = self.resolve_each(instance)?;
        let (Some(resolved), true) = (found.pop(), found.is_empty()) else {
            return Err(Error::new(format!(
                "subcircuit `{}` does not hold exactly one MOSFET for this instance",
                instance.name
            )));
        };
        let fail = |message: String| Err(Error::new(message).at(resolved.location.clone()));
        let given = || {
            let pairs: Vec<String> = instance
                .params
                .iter()
                .map(|(n, v)| format!("{n} = {v}"))
                .collect();
            pairs.join(", ")
        };
        match resolved.kind.as_str() {
            "psp103va" => {}
            "pspnqs103va" => {
                return fail(format!(
                    "`{}` with {} selects `{}`, a `pspnqs103va` card: the non-quasi-static PSP model is not supported",
                    instance.name,
                    given(),
                    resolved.bin
                ))
            }
            other => return fail(format!("`{}` is a `{other}` card, not PSP", resolved.bin)),
        }
        let polarity = match resolved.param("type") {
            Some(1.0) => 1,
            Some(-1.0) => -1,
            _ => return fail(format!("card `{}` has no `type` of 1 or -1", resolved.bin)),
        };
        let mut ports: [String; 4] = Default::default();
        for (port, path) in ports.iter_mut().zip(&resolved.series) {
            match path {
                Some(path) if path.resistors.is_empty() => port.clone_from(&path.port),
                _ => {
                    return fail(format!(
                        "a terminal of `{}` is not wired straight to a port",
                        resolved.mos
                    ))
                }
            }
        }
        let mfactor = resolved.instance_param("m").unwrap_or(1.0);
        let unused_inputs = self.unused_inputs(instance, &resolved)?;
        Ok(PspDevice {
            resolved,
            polarity,
            ports,
            mfactor,
            unused_inputs,
        })
    }

    /// The instance's parameters that neither the `N` line, its card, the
    /// conditions around any element nor a default they read names.
    fn unused_inputs(
        &self,
        instance: &Instance,
        resolved: &ResolvedInstance,
    ) -> Result<Vec<String>, Error> {
        let Some(id) = self.find_subckt(crate::library::ScopeId::ROOT, &instance.name) else {
            return Ok(Vec::new());
        };
        let scope = self.scope(id);
        let mut texts: Vec<&str> = Vec::new();
        let mut values = Vec::new();
        for element in &scope.elements {
            for arm in &element.guard {
                texts.extend(arm.earlier.iter().chain(&arm.when).map(|c| &*c.text));
            }
            if element.name.as_ref() == resolved.mos {
                values.extend(element.params.iter().map(|p| &p.value));
            }
        }
        if let Some((owner, _)) = self.find_family(id, &resolved.family) {
            let card = &self.scope(owner).models[resolved.bin.as_str()];
            values.extend(card.params.iter().map(|p| &p.value));
        }
        texts.extend(values.iter().filter_map(|value| match value {
            crate::ast::ParamValue::Expr(text) => Some(&**text),
            crate::ast::ParamValue::Num(_) => None,
        }));
        let mut read = BTreeSet::new();
        while let Some(text) = texts.pop() {
            for name in Expr::parse(text)?.parameters() {
                if !read.insert(name.to_ascii_lowercase()) {
                    continue;
                }
                // A default the instance does not replace reads on.
                if instance.get(name).is_none() {
                    for param in scope.params.iter().filter(|p| *p.name == *name) {
                        if let crate::ast::ParamValue::Expr(text) = &param.value {
                            texts.push(text);
                        }
                    }
                }
            }
        }
        Ok(instance
            .params
            .iter()
            .map(|(name, _)| name.to_ascii_lowercase())
            .filter(|name| !read.contains(name))
            .collect())
    }
}
