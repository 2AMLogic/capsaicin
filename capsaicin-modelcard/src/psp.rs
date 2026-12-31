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

use std::collections::BTreeMap;

use capsaicin_netlist::expr::normalize_param_name;

use crate::error::Error;
use crate::library::Library;
use crate::resolve::{resolve_reads, Instance, ResolvedInstance};

/// What ngspice-47 takes on the `N` line of a `psp103va` device, besides the
/// multiplier `m` or `_mfactor`: PSP103's instance parameters, their aliases,
/// and the `temp` and `dt` of the simulator. Every other name is a model's
/// alone or nobody's, and ngspice refuses the line. `tools/oracle/sg13-mos`
/// holds this list to the model's `devhelp`.
pub const PSP103_INSTANCE_PARAMETERS: [&str; 37] = [
    "l",
    "w",
    "sa",
    "sb",
    "sd",
    "sca",
    "scb",
    "scc",
    "sc",
    "nf",
    "ngcon",
    "xgw",
    "nrs",
    "nrd",
    "jw",
    "delvto",
    "factuo",
    "delvtoedge",
    "factuoedge",
    "absource",
    "lssource",
    "lgsource",
    "abdrain",
    "lsdrain",
    "lgdrain",
    "as",
    "ps",
    "ad",
    "pd",
    "mult",
    "trise",
    "dtemp",
    "dta",
    "ifactor",
    "cfactor",
    "temp",
    "dt",
];

/// A PSP MOSFET resolved from a library.
#[derive(Clone, Debug, PartialEq)]
pub struct PspDevice {
    /// The card and the effective values it and the `N` line give.
    pub resolved: ResolvedInstance,
    /// 1 for an n-channel device and -1 for a p-channel one: the card's
    /// `type`, 1 where it gives none.
    pub polarity: i8,
    /// The port of the wrapper each terminal of the device is wired to, in
    /// the model's order `d`, `g`, `s`, `b`.
    pub ports: [String; 4],
    /// The device multiplier, the model's `$mfactor`: the `m` or `_mfactor`
    /// of the `N` line, 1 unless written. The `m` of a call around the line
    /// does not reach it, as in ngspice; SG13G2's wrappers declare `m` and
    /// pass it on as the model's `mult`.
    pub mfactor: f64,
    /// Parameters of the instance that no evaluated `.if` condition, nor
    /// the `N` line taken or its card, reads, directly or through
    /// arguments and defaults: they do not change the device.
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

    /// [`PspDevice::arguments`] for a binding that must use everything the
    /// card and the line state: a parameter the model does not declare is an
    /// error, which names it, the card and the wrapper's line.
    pub fn complete_arguments<'a>(
        &self,
        declared: &[&'a str],
    ) -> Result<Vec<(&'a str, f64)>, Error> {
        let bound = self.arguments(declared);
        if bound.unhandled.is_empty() {
            return Ok(bound.arguments);
        }
        let names: Vec<&str> = bound.unhandled.iter().map(|(n, _)| n.as_str()).collect();
        Err(Error::new(format!(
            "`{}` on card `{}` states parameters the model does not declare: `{}`",
            self.resolved.mos,
            self.resolved.bin,
            names.join("`, `")
        ))
        .at(self.resolved.location.clone()))
    }
}

impl Library {
    /// Resolves a subcircuit that holds one PSP MOSFET for this instance's
    /// parameters. The library's global parameters, a corner's among them,
    /// are read as in [`Library::resolve`].
    pub fn resolve_psp(&self, instance: &Instance) -> Result<PspDevice, Error> {
        let (mut found, read) = resolve_reads(self, instance)?;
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
        // `m` stands for the multiplier under either spelling.
        if let Some(name) = resolved
            .instance_params
            .keys()
            .find(|name| *name != "m" && !PSP103_INSTANCE_PARAMETERS.contains(&name.as_str()))
        {
            return fail(format!(
                "`{}`: unknown parameter `{name}`: not an instance parameter of `psp103va`",
                resolved.mos
            ));
        }
        // PSP's `type` is 1 where the card leaves it out.
        let polarity = match resolved.param("type") {
            None | Some(1.0) => 1,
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
        let unused_inputs = instance
            .params
            .iter()
            .map(|(name, _)| normalize_param_name(name))
            .filter(|name| !read.contains(name.as_str()))
            .collect();
        Ok(PspDevice {
            resolved,
            polarity,
            ports,
            mfactor,
            unused_inputs,
        })
    }
}
