//! SG13G2's deterministic VBIC wrappers. The pin, the level-9 to VBIC 1.3
//! mapping and the DC comparison are documented in docs/verilog-a.md.
use super::{Bindings, Instance, ResolveKind};
use crate::ast::{Element, ParamValue};
use crate::expr::Scope;
use crate::library::{Library, ScopeData, ScopeId};
use crate::{Error, Location};
use std::collections::BTreeMap;

/// One SG13G2 NPN wrapper, resolved for a circuit temperature.
/// Its ports in order are collector, base, emitter, bulk and (for `_5t`)
/// temperature rise. Connect the five-terminal VBIC block's first three
/// ports directly. Connect its substrate to bulk through the parallel R/C,
/// and the wrapper's thermal node to ground through its shunt. That node
/// is private unless `external_thermal` is set. Use [`Self::core_thermal_node`]
/// to connect the block's fifth port.
#[derive(Clone, Debug, PartialEq)]
pub struct Sg13Hbt {
    pub external_thermal: bool,
    pub substrate_ohms: f64,
    pub substrate_farads: f64,
    pub thermal_shunt_ohms: f64,
    /// Named arguments of vbic13_5t. Bind at the same circuit temperature,
    /// converted to kelvin. The Q line has unit multiplicity.
    pub parameters: BTreeMap<String, f64>,
}

impl Sg13Hbt {
    /// The native device disconnects from the wrapper's heat port when
    /// self-heating is off. Hold the VBIC 1.3 temperature rise at zero in
    /// that case, leaving the wrapper shunt at its original node.
    pub fn core_thermal_node<'a>(&self, wrapper_node: &'a str) -> &'a str {
        if self.parameters.get("sw_et") == Some(&0.0) {
            "0"
        } else {
            wrapper_node
        }
    }
}

/// The checked card vocabulary. The three SOA warning thresholds do not
/// enter the DC equations. Level 9 names just the *extrinsic* resistance
/// exponents xrb and xrc, unlike the namesakes in VBIC 1.3.
fn model_argument(name: &str) -> Result<Option<&str>, Error> {
    Ok(match name {
        "level" | "vbe_max" | "vbc_max" | "vce_max" => None,
        "xrb" => Some("xrbx"),
        "xrc" => Some("xrcx"),
        "afn" | "ajc" | "aje" | "ajs" | "avc1" | "avc2" | "bfn" | "cbco" | "cbeo" | "cjc"
        | "cjcp" | "cje" | "cjep" | "cth" | "ea" | "eaic" | "eaie" | "eais" | "eanc" | "eane"
        | "eans" | "fc" | "gamm" | "hrcf" | "ibci" | "ibcip" | "ibcn" | "ibcnp" | "ibei"
        | "ibeip" | "iben" | "ibenp" | "ikf" | "ikp" | "ikr" | "is" | "isp" | "itf" | "kfn"
        | "mc" | "me" | "ms" | "nci" | "ncip" | "ncn" | "ncnp" | "nei" | "nen" | "nf" | "nfp"
        | "nr" | "pc" | "pe" | "ps" | "qco" | "qtf" | "rbi" | "rbp" | "rbx" | "rci" | "rcx"
        | "re" | "rs" | "rth" | "tavc" | "td" | "tf" | "tnf" | "tnom" | "tr" | "vef" | "ver"
        | "vo" | "vtf" | "wbe" | "wsp" | "xii" | "xin" | "xis" | "xre" | "xrs" | "xtf" | "xvo" => {
            Some(name)
        }
        _ => {
            return Err(Error::new(format!(
                "unsupported level-9 card parameter `{name}`"
            )))
        }
    })
}

impl Library {
    /// Resolve one of the six npn13G2, npn13G2l and npn13G2v wrappers
    /// in a loaded cornerHBT.lib section, including their five-port forms.
    /// Scalar corner and wrapper parameter definitions that read `temper`
    /// are unsupported. The card can read `temper` directly, as in `tf`.
    pub fn resolve_sg13_hbt(&self, instance: &Instance, celsius: f64) -> Result<Sg13Hbt, Error> {
        let name = instance.name.to_ascii_lowercase();
        let base = name.strip_suffix("_5t").unwrap_or(&name);
        let external_thermal = base != name;
        if instance.kind == ResolveKind::Mos || !matches!(base, "npn13g2" | "npn13g2l" | "npn13g2v")
        {
            return Err(Error::new(format!(
                "unsupported SG13G2 HBT wrapper `{name}`"
            )));
        }
        let id = self
            .find_subckt(ScopeId::ROOT, &name)
            .ok_or_else(|| Error::new(format!("missing subcircuit `{name}`")))?;
        let body = self.scope(id);
        // The pinned wrappers have a fixed topology and unconditional definitions.
        // A guarded line in the parsed body may be absent from the expanded circuit.
        if let Some(at) = body.conditional_definition.as_ref().or_else(|| {
            body.elements
                .iter()
                .find(|element| !element.guard.is_empty())
                .map(|element| &element.location)
        }) {
            return Err(
                Error::new(format!("unsupported `.if` in HBT wrapper `{name}`")).at(at.clone()),
            );
        }
        let unsupported = |what: &str| {
            Error::new(format!("unsupported {what} in `{name}`")).at(body.location.clone())
        };
        let passed = instance.passed();
        for p in &passed {
            if !matches!(
                p.name.as_ref(),
                "nx" | "ny" | "le" | "we" | "el" | "dtemp" | "selft" | "sw_nqs"
            ) || !body.params.iter().any(|param| param.name == p.name)
                || !p.value.0.is_finite()
            {
                return Err(unsupported(&format!(
                    "wrapper argument `{}={}`",
                    p.name, p.value.0
                )));
            }
        }
        if !celsius.is_finite() || celsius <= -273.15 {
            return Err(unsupported("circuit temperature"));
        }
        let root = Bindings::for_sg13_hbt(self, celsius);
        let bindings = root
            .enter(self.root(), &[], None)?
            .enter(body, &passed, None)?;
        check_geometry(base, &bindings, &body.location)?;
        let eval = |value: &ParamValue, at: &Location| {
            let (number, shifted) = bindings.eval_pair(value, at)?;
            // Any draw met, not only one that moves the value: shifting every
            // draw together cancels independent ones, as in
            // `agauss(..) - agauss(..)`.
            if shifted.is_some() {
                return Err(Error::new("statistical HBT cards are unsupported").at(at.clone()));
            }
            Ok(number)
        };

        let mut devices = body.elements.iter().filter(|e| e.kind() == 'q');
        let q = devices
            .next()
            .ok_or_else(|| unsupported("missing transistor"))?;
        if devices.next().is_some() {
            return Err(unsupported("multiple transistors"));
        }
        let [collector, base_node, emitter, substrate, thermal] = q.nodes.as_slice() else {
            return Err(unsupported("Q terminal count"));
        };
        let [c, b, e, bulk, heat @ ..] = body.ports.as_slice() else {
            return Err(unsupported("wrapper port count"));
        };
        let private = |node: &str| {
            !self.is_global_node(node) && !body.ports.iter().any(|p| p.eq_ignore_ascii_case(node))
        };
        let heat_matches = match heat {
            [] => !external_thermal && private(thermal),
            [t] => external_thermal && t.eq_ignore_ascii_case(thermal),
            _ => false,
        };
        if !c.eq_ignore_ascii_case(collector)
            || !b.eq_ignore_ascii_case(base_node)
            || !e.eq_ignore_ascii_case(emitter)
            || !private(substrate)
            || substrate.eq_ignore_ascii_case(thermal)
            || !heat_matches
        {
            return Err(unsupported("terminal wiring"));
        }
        let parameters = model_parameters(q, body, &eval)?;
        let mut substrate_ohms = None;
        let mut substrate_farads = None;
        let mut thermal_shunt_ohms = None;
        for e in body.elements.iter().filter(|e| e.kind() != 'q') {
            let [a, b] = e.nodes.as_slice() else {
                return Err(unsupported(&e.name));
            };
            let connects = |left: &str, right: &str| {
                (a.eq_ignore_ascii_case(left) && b.eq_ignore_ascii_case(right))
                    || (a.eq_ignore_ascii_case(right) && b.eq_ignore_ascii_case(left))
            };
            let slot = match e.kind() {
                'r' if connects(substrate, bulk) => &mut substrate_ohms,
                'c' if connects(substrate, bulk) => &mut substrate_farads,
                'r' if connects(thermal, "0") => &mut thermal_shunt_ohms,
                _ => return Err(unsupported(&e.name)),
            };
            let value = passive_value(e).ok_or_else(|| unsupported(&e.name))?;
            if slot.replace(eval(&value, &e.location)?).is_some() {
                return Err(unsupported(&format!("duplicate passive `{}`", e.name)));
            }
        }
        Ok(Sg13Hbt {
            external_thermal,
            parameters,
            substrate_ohms: substrate_ohms
                .ok_or_else(|| unsupported("missing substrate resistor"))?,
            substrate_farads: substrate_farads
                .ok_or_else(|| unsupported("missing substrate capacitor"))?,
            thermal_shunt_ohms: thermal_shunt_ohms
                .ok_or_else(|| unsupported("missing thermal shunt"))?,
        })
    }
}

fn model_parameters(
    q: &Element,
    body: &ScopeData,
    eval: &impl Fn(&ParamValue, &Location) -> Result<f64, Error>,
) -> Result<BTreeMap<String, f64>, Error> {
    let unsupported = |what: &str| {
        Error::new(format!("unsupported {what} in `{}`", q.name)).at(q.location.clone())
    };
    let card = q
        .target
        .as_ref()
        .and_then(|n| body.models.get(n.to_ascii_lowercase().as_str()))
        .ok_or_else(|| unsupported("missing local Q model"))?;
    if card.kind.as_ref() != "npn"
        || card
            .param("level")
            .map(|v| eval(v, &card.location))
            .transpose()?
            != Some(9.0)
    {
        return Err(unsupported("Q model type or level"));
    }
    if !card.positionals.is_empty() {
        return Err(Error::new(format!(
            "unsupported level-9 card words without `=`: `{}`",
            card.positionals.join(" ")
        ))
        .at(card.location.clone()));
    }
    let mut parameters = BTreeMap::new();
    for p in &q.params {
        let value = eval(&p.value, &p.location)?;
        match p.name.as_ref() {
            "m" if value == 1.0 => (),
            "dtemp" => {
                parameters.insert("trise".into(), value);
            }
            _ => return Err(unsupported(&format!("Q parameter `{}={value}`", p.name))),
        }
    }
    for p in &card.params {
        let value = eval(&p.value, &p.location)?;
        if let Some(key) = model_argument(&p.name).map_err(|e| e.at(p.location.clone()))? {
            // ngspice-47 reports a minimum thermal capacitance of 1e-12 J/K.
            let effective = if key == "cth" {
                value.max(1e-12)
            } else {
                value
            };
            parameters.insert(key.into(), effective);
        }
    }

    let rth = parameters
        .get("rth")
        .ok_or_else(|| unsupported("missing rth"))?;
    parameters.insert("sw_et".into(), f64::from(*rth > 0.0));
    Ok(parameters)
}

fn check_geometry(base: &str, bindings: &Bindings<'_>, at: &Location) -> Result<(), Error> {
    let unsupported =
        |what: &str| Error::new(format!("unsupported {what} in `{base}`")).at(at.clone());
    let local = |key| {
        if bindings.lookup_shifted(key).is_some() {
            return Err(Error::new("statistical HBT cards are unsupported").at(at.clone()));
        }
        bindings
            .lookup(key)
            .ok_or_else(|| unsupported(&format!("missing `{key}`")))
    };
    let nx = local("nx")?;
    let max_nx = if base == "npn13g2" { 10.0 } else { 4.0 };
    if nx.fract() != 0.0 || !(1.0..=max_nx).contains(&nx) {
        return Err(unsupported(&format!("Nx={nx}")));
    }
    if base != "npn13g2" {
        let el = local("el")?;
        let upper = if base == "npn13g2l" { 2.5 } else { 5.0 };
        if !(1.0..=upper).contains(&el) {
            return Err(unsupported(&format!("El={el}")));
        }
    }
    let selft = local("selft")?;
    if !matches!(selft, 0.0 | 1.0) {
        return Err(unsupported(&format!("selft={selft}")));
    }
    let sw_nqs = local("sw_nqs")?;
    if sw_nqs != 0.0 {
        return Err(unsupported(&format!("sw_nqs={sw_nqs}")));
    }
    Ok(())
}

fn passive_value(e: &Element) -> Option<ParamValue> {
    match (e.target.as_deref(), e.params.as_slice()) {
        (Some(word), []) => Some(ParamValue::from_text(word)),
        (None, [p]) if p.name.parse::<char>() == Ok(e.kind()) => Some(p.value.clone()),
        _ => None,
    }
}
