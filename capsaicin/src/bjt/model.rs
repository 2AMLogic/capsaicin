//! The `.model` card and the instance line of a bipolar transistor, by
//! parameter name.

use std::fmt;

/// Why a card, an instance or a circuit temperature was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum BjtError {
    /// A parameter this model does not implement. Nothing is ignored.
    UnsupportedParameter(String),
    /// A parameter given twice, possibly under two of its names.
    DuplicateParameter(&'static str),
    /// A `level` other than 1.
    UnsupportedLevel(f64),
    /// A value outside the range the model is defined or implemented on,
    /// as given or after temperature scaling.
    Invalid {
        /// The parameter.
        name: &'static str,
        /// Its value.
        value: f64,
    },
    /// Two lanes of one block differ in polarity or in `subs`.
    Mixed,
    /// The error of one instance of a block.
    Lane {
        /// The instance's index in the block.
        lane: usize,
        /// What is wrong with it.
        error: Box<BjtError>,
    },
}

impl fmt::Display for BjtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedParameter(name) => write!(f, "unsupported bjt parameter {name}"),
            Self::DuplicateParameter(name) => write!(f, "bjt parameter {name} is given twice"),
            Self::UnsupportedLevel(level) => write!(f, "unsupported bjt level {level}"),
            Self::Invalid { name, value } => {
                write!(f, "bjt parameter {name} = {value:e} is out of range")
            }
            Self::Mixed => write!(f, "the lanes of a bjt block differ in polarity or subs"),
            Self::Lane { lane, error } => write!(f, "bjt instance {lane}: {error}"),
        }
    }
}

impl std::error::Error for BjtError {}

/// The model parameters, each with its other names.
const MODEL: &[&str] = &[
    "level",
    "subs",
    "is",
    "iss",
    "ns",
    "bf",
    "nf",
    "vaf|va",
    "ikf|ik",
    "nkf|nk",
    "ise",
    "ne",
    "br",
    "nr",
    "var|vb",
    "ikr",
    "isc",
    "nc",
    "ibe",
    "ibc",
    "rb",
    "irb",
    "rbm",
    "re",
    "rc",
    "cje",
    "vje|pe",
    "mje|me",
    "tf",
    "xtf",
    "vtf",
    "itf",
    "ptf",
    "cjc",
    "vjc|pc",
    "mjc|mc",
    "xcjc",
    "tr",
    "cjs|csub|ccs",
    "vjs|ps",
    "mjs|ms",
    "fc",
    "xtb",
    "eg",
    "xti",
    "tnom|tref",
    "kf",
    "af",
    "dcap",
    "tlev",
    "tlevc",
    "gap1",
    "gap2",
    "ctc",
    "cte",
    "cts",
    "tvjc",
    "tvje",
    "tvjs",
    "tbf1",
    "tbf2",
    "tbr1",
    "tbr2",
    "tnf1",
    "tnf2",
    "tnr1",
    "tnr2",
    "tne1",
    "tne2",
    "tnc1",
    "tnc2",
    "tns1",
    "tns2",
    "tikf1",
    "tikf2",
    "tikr1",
    "tikr2",
    "tirb1",
    "tirb2",
    "trb1",
    "trb2",
    "trc1",
    "trc2",
    "tre1",
    "tre2",
    "trm1|trbm1",
    "trm2|trbm2",
    "tvaf1",
    "tvaf2",
    "tvar1",
    "tvar2",
    "ttf1",
    "ttf2",
    "ttr1",
    "ttr2",
    "titf1",
    "titf2",
    "tmje1",
    "tmje2",
    "tmjc1",
    "tmjc2",
    "tmjs1",
    "tmjs2",
    "tis1",
    "tis2",
    "tise1",
    "tise2",
    "tisc1",
    "tisc2",
    "tiss1",
    "tiss2",
];

/// The instance parameters.
const INSTANCE: &[&str] = &["area", "areab", "areac", "m", "temp", "dtemp"];

/// Parameters by their canonical name.
#[derive(Debug, Clone, PartialEq, Default)]
struct Values(Vec<(&'static str, f64)>);

impl Values {
    fn new<'a>(
        table: &'static [&'static str],
        params: impl IntoIterator<Item = (&'a str, f64)>,
    ) -> Result<Self, BjtError> {
        let mut values = Self::default();
        for (name, value) in params {
            let lower = name.to_ascii_lowercase();
            let canonical = table
                .iter()
                .find(|names| names.split('|').any(|n| n == lower))
                .and_then(|names| names.split('|').next())
                .ok_or_else(|| BjtError::UnsupportedParameter(lower.clone()))?;
            if values.get(canonical).is_some() {
                return Err(BjtError::DuplicateParameter(canonical));
            }
            if !value.is_finite() {
                return Err(BjtError::Invalid {
                    name: canonical,
                    value,
                });
            }
            values.0.push((canonical, value));
        }
        Ok(values)
    }

    fn get(&self, name: &str) -> Option<f64> {
        self.0.iter().find(|(n, _)| *n == name).map(|&(_, v)| v)
    }
}

/// The polarity of a transistor: the model type of its card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Polarity {
    /// An `npn` card.
    Npn,
    /// A `pnp` card.
    Pnp,
}

/// A bipolar `.model` card of `level = 1`, the Gummel-Poon model.
///
/// ```
/// use capsaicin::bjt::{BjtError, Model, Polarity};
///
/// let card = Model::new(Polarity::Pnp, [("is", 1e-17), ("va", 80.0), ("kf", 1e-12)])?;
/// assert_eq!(card.get("vaf"), Some(80.0));
/// assert_eq!(
///     Model::new(Polarity::Npn, [("ptf", -1.0)]),
///     Err(BjtError::Invalid { name: "ptf", value: -1.0 })
/// );
/// assert_eq!(
///     Model::new(Polarity::Npn, [("rco", 100.0)]),
///     Err(BjtError::UnsupportedParameter("rco".into()))
/// );
/// # Ok::<(), BjtError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    polarity: Polarity,
    values: Values,
}

impl Model {
    /// The `polarity` card with the parameters `params`, each by any of its
    /// names, in any letter case.
    ///
    /// `kf` and `af` are accepted: they set flicker noise and change no DC,
    /// AC or transient result.
    ///
    /// # Errors
    ///
    /// [`BjtError`] for a parameter the model does not implement, one given
    /// twice, a level other than 1, or a value out of range. In particular
    /// negative excess phase (`ptf`), the separate saturation currents `ibe` and
    /// `ibc`, `tlev` other than 0 and `dcap` other than 2 are refused.
    pub fn new<'a>(
        polarity: Polarity,
        params: impl IntoIterator<Item = (&'a str, f64)>,
    ) -> Result<Self, BjtError> {
        let values = Values::new(MODEL, params)?;
        for &(name, value) in &values.0 {
            let valid = match name {
                "level" => {
                    if value != 1.0 {
                        return Err(BjtError::UnsupportedLevel(value));
                    }
                    true
                }
                "subs" => value == 1.0 || value == -1.0,
                "is" | "nf" | "nr" | "ne" | "nc" | "ns" | "vje" | "vjc" | "vjs" => value > 0.0,
                "iss" | "bf" | "br" | "vaf" | "var" | "ikf" | "ikr" | "ise" | "isc" | "rb"
                | "irb" | "rbm" | "re" | "rc" | "cje" | "cjc" | "cjs" | "tf" | "xtf" | "vtf"
                | "itf" | "tr" | "kf" | "ptf" => value >= 0.0,
                "nkf" => value > 0.0 && value <= 1.0,
                "mje" | "mjc" | "mjs" => (0.0..1.0).contains(&value),
                "fc" => (0.0..=0.95).contains(&value),
                "xcjc" => (0.0..=1.0).contains(&value),
                "ibe" | "ibc" | "tlev" => value == 0.0,
                "tlevc" => value == 0.0 || value == 1.0,
                "dcap" => value == 2.0,
                "eg" => value >= 0.1,
                "tnom" => value > -273.15,
                _ => true,
            };
            if !valid {
                return Err(BjtError::Invalid { name, value });
            }
        }
        Ok(Self { polarity, values })
    }

    /// The card's polarity.
    pub fn polarity(&self) -> Polarity {
        self.polarity
    }

    /// The value given for the parameter with the canonical name `name`,
    /// `None` when the card leaves it at its default.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.values.get(name)
    }

    pub(super) fn value(&self, name: &str, default: f64) -> f64 {
        self.get(name).unwrap_or(default)
    }

    /// Whether the substrate junction goes to the collector (`subs = 1`) or
    /// to the base (`subs = -1`). The oracle's default follows the polarity:
    /// an `npn` is vertical and a `pnp` lateral.
    pub(super) fn vertical(&self) -> bool {
        let default = match self.polarity {
            Polarity::Npn => 1.0,
            Polarity::Pnp => -1.0,
        };
        self.value("subs", default) == 1.0
    }
}

/// The parameters of one transistor instance line.
///
/// ```
/// use capsaicin::bjt::Instance;
///
/// let instance = Instance::new([("area", 4.0), ("m", 2.0)])?;
/// assert_eq!(instance.get("area"), Some(4.0));
/// assert!(Instance::new([("ic", 0.5)]).is_err());
/// # Ok::<(), capsaicin::bjt::BjtError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Instance(Values);

impl Instance {
    /// The instance with the parameters `params`: `area`, `areab` and
    /// `areac` (both `area` by default), `m`, and `temp` and `dtemp` in
    /// degrees Celsius.
    ///
    /// # Errors
    ///
    /// [`BjtError`] for any other parameter, one given twice, or a value out
    /// of range.
    pub fn new<'a>(params: impl IntoIterator<Item = (&'a str, f64)>) -> Result<Self, BjtError> {
        let values = Values::new(INSTANCE, params)?;
        for &(name, value) in &values.0 {
            let valid = match name {
                "temp" => value > -273.15,
                "dtemp" => true,
                _ => value > 0.0,
            };
            if !valid {
                return Err(BjtError::Invalid { name, value });
            }
        }
        Ok(Self(values))
    }

    /// The value given for the parameter with the canonical name `name`.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.0.get(name)
    }
}
