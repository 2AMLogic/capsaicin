//! The `.model` card and the instance line of a diode, by parameter name.

use std::fmt;

/// Why a card, an instance or a circuit temperature was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum DiodeError {
    /// A parameter this model does not implement. Nothing is ignored.
    UnsupportedParameter(String),
    /// A parameter given twice, possibly under two of its names.
    DuplicateParameter(&'static str),
    /// A `level` other than 1 or 3.
    UnsupportedLevel(f64),
    /// A geometry parameter that only `level = 3` honours, on a `level = 1`
    /// card.
    NeedsLevel3(&'static str),
    /// A value outside the range the model is defined or implemented on,
    /// as given or after temperature scaling.
    Invalid {
        /// The parameter.
        name: &'static str,
        /// Its value.
        value: f64,
    },
    /// The error of one instance of a block.
    Lane {
        /// The instance's index in the block.
        lane: usize,
        /// What is wrong with it.
        error: Box<DiodeError>,
    },
}

impl fmt::Display for DiodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedParameter(name) => write!(f, "unsupported diode parameter {name}"),
            Self::DuplicateParameter(name) => write!(f, "diode parameter {name} is given twice"),
            Self::UnsupportedLevel(level) => write!(f, "unsupported diode level {level}"),
            Self::NeedsLevel3(name) => write!(f, "diode parameter {name} needs level = 3"),
            Self::Invalid { name, value } => {
                write!(f, "diode parameter {name} = {value:e} is out of range")
            }
            Self::Lane { lane, error } => write!(f, "diode instance {lane}: {error}"),
        }
    }
}

impl std::error::Error for DiodeError {}

macro_rules! parameters {
    ($(#[$meta:meta])* $table:ident: $($name:literal $(| $alias:literal)*),+ $(,)?) => {
        $(#[$meta])*
        const $table: &[(&str, &[&str])] = &[$(($name, &[$($alias),*])),+];
    };
}

parameters! {
    /// The model parameters and their other names.
    MODEL:
    "level", "is" | "js", "jsw" | "isw", "n", "ns", "rs", "bv" | "vb" | "vrb" | "var",
    "ibv" | "ib", "nbv" | "nz", "ikf" | "ik", "ikr", "ikp", "cjo" | "cj" | "cj0",
    "cjp" | "cjsw", "fc", "fcs", "m" | "mj", "mjsw", "vj" | "pb", "php" | "vjsw", "tt",
    "eg", "xti", "tnom" | "tref", "trs" | "trs1", "trs2", "tm1", "tm2", "ttt1", "ttt2",
    "tlev", "tlevc", "gap1", "gap2", "cta" | "ctc", "ctp", "tpb", "tphp", "tcv" | "tbv1",
    "isr", "nr", "jtun", "jtunsw", "ntun", "xtitun", "keg", "rsw", "kf", "af",
    "area", "pj", "w", "l", "lm", "lp", "wm", "wp", "xom", "xoi", "xm", "xp", "xw",
}

parameters! {
    /// The instance parameters.
    INSTANCE: "area", "pj" | "perim", "w", "l", "lm", "lp", "wm", "wp", "m", "temp", "dtemp",
}

/// Parameters by their canonical name.
#[derive(Debug, Clone, PartialEq, Default)]
struct Values(Vec<(&'static str, f64)>);

impl Values {
    fn new<'a>(
        table: &'static [(&'static str, &'static [&'static str])],
        params: impl IntoIterator<Item = (&'a str, f64)>,
    ) -> Result<Self, DiodeError> {
        let mut values = Self::default();
        for (name, value) in params {
            let lower = name.to_ascii_lowercase();
            let &(canonical, _) = table
                .iter()
                .find(|(canonical, aliases)| {
                    *canonical == lower || aliases.contains(&lower.as_str())
                })
                .ok_or_else(|| DiodeError::UnsupportedParameter(lower.clone()))?;
            if values.get(canonical).is_some() {
                return Err(DiodeError::DuplicateParameter(canonical));
            }
            if !value.is_finite() {
                return Err(DiodeError::Invalid {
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

/// The parameters only `level = 3` honours.
const LEVEL_3: [&str; 11] = [
    "w", "l", "lm", "lp", "wm", "wp", "xom", "xoi", "xm", "xp", "xw",
];

/// A diode `.model` card: `level` 1 (the default) or 3.
///
/// Every value must be finite. Recombination, tunnelling, sidewall
/// resistance and noise take:
///
/// | Parameter | Default | Accepted |
/// |---|---|---|
/// | `isr` | 0 | `>= 0` |
/// | `nr` | 2 | `> 0` |
/// | `jtun`, `jtunsw` | 0 | `>= 0` |
/// | `ntun` | 30 | `> 0` |
/// | `xtitun` | 3 | any |
/// | `keg` | 1 | any |
/// | `rsw` | none | `>= 0` |
/// | `kf`, `af` | 0, 1 | any; no effect on DC, AC or transient |
///
/// `rsw` acts only on a card with `ns`, and given as 0 there it removes the
/// sidewall, as in the oracle (`docs/diode.md`).
///
/// ```
/// use capsaicin::diode::{DiodeError, Model};
///
/// let model = Model::new([("is", 1e-15), ("cj", 2e-12), ("vb", 7.0)])?;
/// assert_eq!(model.get("cjo"), Some(2e-12));
/// assert_eq!(model.get("bv"), Some(7.0));
/// assert_eq!(
///     Model::new([("vp", 0.1)]),
///     Err(DiodeError::UnsupportedParameter("vp".into()))
/// );
/// # Ok::<(), DiodeError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Model(Values);

impl Model {
    /// The card with the parameters `params`, each by any of its names, in
    /// any letter case.
    ///
    /// # Errors
    ///
    /// [`DiodeError`] for a parameter the model does not implement, one
    /// given twice, a level other than 1 and 3, a `level = 3` geometry
    /// parameter on a `level = 1` card, or a value out of range.
    pub fn new<'a>(params: impl IntoIterator<Item = (&'a str, f64)>) -> Result<Self, DiodeError> {
        let model = Self(Values::new(MODEL, params)?);
        let level = model.get("level").unwrap_or(1.0);
        if level != 1.0 && level != 3.0 {
            return Err(DiodeError::UnsupportedLevel(level));
        }
        if level == 1.0 {
            if let Some(name) = LEVEL_3.iter().find(|name| model.get(name).is_some()) {
                return Err(DiodeError::NeedsLevel3(name));
            }
        }
        for &(name, value) in &model.0 .0 {
            let valid = match name {
                "is" | "n" | "ns" | "nbv" | "bv" | "vj" | "php" | "xom" | "xoi" | "area" | "nr"
                | "ntun" => value > 0.0,
                "jsw" | "rs" | "ibv" | "ikf" | "ikr" | "ikp" | "cjo" | "cjp" | "tt" | "pj"
                | "w" | "l" | "lm" | "lp" | "wm" | "wp" | "isr" | "jtun" | "jtunsw" | "rsw" => {
                    value >= 0.0
                }
                "fc" | "fcs" => (0.0..=0.95).contains(&value),
                "m" | "mjsw" => (0.0..1.0).contains(&value),
                "eg" => value >= 0.1,
                "tlev" => [0.0, 1.0, 2.0].contains(&value),
                "tlevc" => [0.0, 1.0].contains(&value),
                "tnom" => value > -273.15,
                _ => true,
            };
            if !valid {
                return Err(DiodeError::Invalid { name, value });
            }
        }
        Ok(model)
    }

    /// The value given for the parameter with the canonical name `name`,
    /// `None` when the card leaves it at its default.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.0.get(name)
    }

    pub(super) fn value(&self, name: &str, default: f64) -> f64 {
        self.get(name).unwrap_or(default)
    }

    pub(super) fn level(&self) -> f64 {
        self.value("level", 1.0)
    }
}

/// The parameters of one diode instance line.
///
/// ```
/// use capsaicin::diode::Instance;
///
/// let instance = Instance::new([("area", 4.0), ("m", 2.0)])?;
/// assert_eq!(instance.get("area"), Some(4.0));
/// assert!(Instance::new([("ic", 0.5)]).is_err());
/// # Ok::<(), capsaicin::diode::DiodeError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Instance(Values);

impl Instance {
    /// The instance with the parameters `params`: `area`, `pj` (or
    /// `perim`), `m`, `temp` and `dtemp` in degrees Celsius, and for
    /// `level = 3` `w`, `l`, `lm`, `lp`, `wm` and `wp` in metres.
    ///
    /// # Errors
    ///
    /// [`DiodeError`] for any other parameter, one given twice, or a value
    /// out of range.
    pub fn new<'a>(params: impl IntoIterator<Item = (&'a str, f64)>) -> Result<Self, DiodeError> {
        let values = Values::new(INSTANCE, params)?;
        for &(name, value) in &values.0 {
            let valid = match name {
                "area" | "m" => value > 0.0,
                "temp" => value > -273.15,
                "dtemp" => true,
                _ => value >= 0.0,
            };
            if !valid {
                return Err(DiodeError::Invalid { name, value });
            }
        }
        Ok(Self(values))
    }

    /// The value given for the parameter with the canonical name `name`.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.0.get(name)
    }
}
