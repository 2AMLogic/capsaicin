//! The eight numeric BSIM-CMG 107 model cards in an ASAP7 r1p7 corner.
//! See `docs/pdk-models.md` §2 for the source and its licence.

use crate::{text, Error, Location};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

const MODELS: [&str; 8] = [
    "nmos_lvt",
    "nmos_rvt",
    "nmos_slvt",
    "nmos_sram",
    "pmos_lvt",
    "pmos_rvt",
    "pmos_slvt",
    "pmos_sram",
];

type Parameters = BTreeMap<String, f64>;

/// Original HSPICE cards, indexed by the SPICE model name.
#[derive(Debug)]
pub struct Asap7Corner {
    corner: String,
    cards: BTreeMap<String, Parameters>,
}

impl Asap7Corner {
    /// Load TT, FF or SS from the root of an `asap7_pdk_r1p7` checkout.
    /// Require one card per polarity and threshold variant. Names ignore case.
    pub fn read(pdk: &Path, corner: &str) -> Result<Self, Error> {
        let corner = corner.to_ascii_uppercase();
        if !matches!(corner.as_str(), "TT" | "FF" | "SS") {
            return Err(Error::new(format!(
                "unknown ASAP7 corner {corner}, expected TT, FF or SS"
            )));
        }
        let path = Arc::from(pdk.join(format!("models/hspice/7nm_{corner}_160803.pm")));
        let mut cards = BTreeMap::new();
        for statement in text::read_statements(&path)? {
            let location = Location::new(&path, statement.line, 1);
            let (name, parameters) =
                parse_card(&statement.text).map_err(|e| e.at(location.clone()))?;
            if cards.insert(name.clone(), parameters).is_some() {
                return Err(
                    Error::new(format!("duplicate ASAP7 {corner} card {name}")).at(location)
                );
            }
        }
        for model in MODELS {
            if !cards.contains_key(model) {
                return Err(Error::new(format!(
                    "{}: missing ASAP7 {corner} card {model}",
                    path.display()
                )));
            }
        }
        Ok(Self { corner, cards })
    }

    /// Uppercase parameter names and numeric overrides for the generated
    /// BSIM-CMG binder. Instance length (metres) overrides card L. NFIN is
    /// the instance's fin count. TFIN, FPITCH and other values come from the card.
    pub fn instance_parameters(
        &self,
        model: &str,
        length: f64,
        fins: u32,
    ) -> Result<BTreeMap<String, f64>, Error> {
        let context = format!("ASAP7 {} {model}", self.corner);
        let mut parameters = self
            .cards
            .get(&model.to_ascii_lowercase())
            .ok_or_else(|| Error::new(format!("{context}: unknown model name")))?
            .clone();
        if !length.is_finite() || length <= 0.0 {
            return Err(Error::new(format!(
                "{context}: expected finite, positive instance L, got {length}"
            )));
        }
        if fins == 0 {
            return Err(Error::new(format!(
                "{context}: instance NFIN must be positive"
            )));
        }
        parameters.insert("L".into(), length);
        parameters.insert("NFIN".into(), fins.into());
        Ok(parameters)
    }
}

// These files contain only literal decimal/scientific numbers. Consume the
// complete statement so a stray token or a broken assignment cannot disappear.
fn parse_card(statement: &str) -> Result<(String, Parameters), Error> {
    let spaced = statement.replace('=', " = ");
    let mut words = spaced.split_ascii_whitespace();
    let keyword = words.next().unwrap_or_default();
    if !keyword.eq_ignore_ascii_case(".model") {
        return Err(Error::new(format!(
            "expected ASAP7 .model statement, got {keyword:?}"
        )));
    }
    let name = words.next().unwrap_or_default().to_ascii_lowercase();
    let error = |message: String| Error::new(format!("ASAP7 card {name}: {message}"));
    if !MODELS.contains(&name.as_str()) {
        return Err(error("unknown model name".into()));
    }
    let kind = words.next().unwrap_or_default();
    let polarity = name.split_once('_').unwrap().0;
    if !kind.eq_ignore_ascii_case(polarity) {
        return Err(error(format!(
            "expected model type {polarity}, got {kind:?}"
        )));
    }
    let mut params = BTreeMap::new();
    while let Some(key) = words.next() {
        let key = key.to_ascii_uppercase();
        if words.next() != Some("=") {
            return Err(error(format!("expected '=' after {key}")));
        }
        let token = words.next().unwrap_or_default();
        let value = token
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| error(format!("{key}: expected finite number, got {token:?}")))?;
        if matches!(key.as_str(), "DEVTYPE" | "NFIN") {
            return Err(error(format!("unexpected {key} on an HSPICE card")));
        }
        if params.insert(key.clone(), value).is_some() {
            return Err(error(format!("duplicate assignment to {key}")));
        }
    }
    for (key, expected) in [("LEVEL", 72.0), ("VERSION", 107.0)] {
        if params.remove(key) != Some(expected) {
            return Err(error(format!("expected {key}={expected}")));
        }
    }
    for key in ["L", "TFIN", "FPITCH"] {
        if !params.get(key).is_some_and(|&v| v > 0.0) {
            return Err(error(format!("expected positive card {key}")));
        }
    }
    params.insert("DEVTYPE".into(), f64::from(polarity == "nmos"));
    Ok((name, params))
}
