//! The sweep job file: the axes of a sweep and the variants they define.
//!
//! The job file is the dot-card format `docs/sweeps.md` proposes for a job
//! description. The reference side reads it here to derive one deck per
//! variant; the engine's own reader is built by the sweep issues.
//!
//! ```text
//! * corners.sweep
//! .sweep lib=sky130.lib.spice:tt,ss,ff,sf,fs
//! .sweep temp=-40,27,125
//! .sweep param=vdd 1.62 1.8 1.98
//! .sweep param=cl from=2 to=4 step=1
//! .sweep monte_carlo count=1000 seed=1 variation=all
//! ```
//!
//! The variants are the Cartesian product of the axes in the order written,
//! with the Monte Carlo axis last: sample k at corner c is variant
//! `c * count + k`, and draws with seed `seed + k`.

/// One axis of a sweep: what it binds and the values it takes.
#[derive(Debug, Clone, PartialEq)]
pub enum Axis {
    /// The named sections of one `.lib` file; which section is in force.
    Lib { file: String, sections: Vec<String> },
    /// Circuit temperatures, written as the deck would write them.
    Temp(Vec<String>),
    /// The values of one named parameter.
    Param { name: String, values: Vec<String> },
    /// Monte Carlo samples: `count` samples from `seed`, with the library
    /// switches `variation` selects (`all`, `process` or `mismatch`).
    MonteCarlo {
        count: u32,
        seed: u64,
        variation: String,
    },
}

impl Axis {
    /// How many values the axis takes.
    pub fn value_count(&self) -> usize {
        match self {
            Axis::Lib { sections, .. } => sections.len(),
            Axis::Temp(values) | Axis::Param { values, .. } => values.len(),
            Axis::MonteCarlo { count, .. } => *count as usize,
        }
    }
}

/// A parsed job file.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub axes: Vec<Axis>,
}

/// One run of the deck: its id and what it binds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Variant {
    pub id: usize,
    pub corner: Option<String>,
    pub temp: Option<String>,
    pub params: Vec<(String, String)>,
    pub seed: Option<u64>,
}

const MAX_AXIS_VALUES: usize = 10_000_000;

impl Job {
    /// The number of variants the job defines.
    pub fn count(&self) -> usize {
        self.axes.iter().map(Axis::value_count).product()
    }

    /// Every variant, in id order.
    pub fn variants(&self) -> Vec<Variant> {
        let count = self.count();
        let mut variants = Vec::with_capacity(count);
        if count == 0 {
            return variants;
        }
        let fixed: Vec<&Axis> = self
            .axes
            .iter()
            .filter(|axis| !matches!(axis, Axis::MonteCarlo { .. }))
            .collect();
        let mut digits = vec![0usize; fixed.len()];
        let monte_carlo = self.monte_carlo();
        loop {
            let base = Variant {
                id: variants.len(),
                corner: None,
                temp: None,
                params: Vec::new(),
                seed: None,
            };
            let base = bind(base, &fixed, &digits);
            match monte_carlo {
                Some((count, seed, _)) => {
                    for k in 0..count as u64 {
                        let mut variant = base.clone();
                        variant.id = variants.len();
                        variant.seed = Some(seed + k);
                        variants.push(variant);
                    }
                }
                None => variants.push(base),
            }
            if !step_digits(&mut digits, &fixed) {
                break;
            }
        }
        variants
    }

    /// Whether the job has a Monte Carlo axis.
    pub fn is_monte_carlo(&self) -> bool {
        self.monte_carlo().is_some()
    }

    /// `count`, `seed` and `variation` of the Monte Carlo axis.
    pub fn monte_carlo(&self) -> Option<(u32, u64, &str)> {
        self.axes.iter().find_map(|axis| match axis {
            Axis::MonteCarlo {
                count,
                seed,
                variation,
            } => Some((*count, *seed, variation.as_str())),
            _ => None,
        })
    }

    /// The file of the `.lib` axis, if there is one.
    pub fn lib_file(&self) -> Option<&str> {
        self.axes.iter().find_map(|axis| match axis {
            Axis::Lib { file, .. } => Some(file.as_str()),
            _ => None,
        })
    }

    /// The names of the parameter axes, in order.
    pub fn param_names(&self) -> Vec<&str> {
        self.axes
            .iter()
            .filter_map(|axis| match axis {
                Axis::Param { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect()
    }
}

fn bind(base: Variant, axes: &[&Axis], digits: &[usize]) -> Variant {
    let mut variant = base;
    for (axis, digit) in axes.iter().zip(digits) {
        match axis {
            Axis::Lib { sections, .. } => variant.corner = Some(sections[*digit].clone()),
            Axis::Temp(values) => variant.temp = Some(values[*digit].clone()),
            Axis::Param { name, values } => {
                variant.params.push((name.clone(), values[*digit].clone()));
            }
            Axis::MonteCarlo { .. } => {}
        }
    }
    variant
}

/// Advance the mixed-radix digits; `false` when they have wrapped to zero.
fn step_digits(digits: &mut [usize], axes: &[&Axis]) -> bool {
    for (digit, axis) in digits.iter_mut().zip(axes).rev() {
        if *digit + 1 < axis.value_count() {
            *digit += 1;
            return true;
        }
        *digit = 0;
    }
    false
}

/// Parse a job file. An error names the line and what is wrong with it.
pub fn parse(text: &str) -> Result<Job, String> {
    let mut axes: Vec<Axis> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('*') {
            continue;
        }
        let bad = |what: &str| format!("line {}: {what}", index + 1);
        let (card, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        if !card.eq_ignore_ascii_case(".sweep") {
            return Err(bad("expected a comment or a .sweep line"));
        }
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        let first = tokens.first().copied().unwrap_or("");
        let value_of = |key: &str| {
            key_value(first)
                .filter(|(name, _)| *name == key)
                .map(|(_, value)| value)
        };
        let axis = if let Some(value) = value_of("lib") {
            let (file, sections) = value.split_once(':').ok_or_else(|| {
                bad("lib needs a file and its sections: lib=<file>:<section>,<section>")
            })?;
            if file.is_empty() {
                return Err(bad("lib names no file"));
            }
            Axis::Lib {
                file: file.to_owned(),
                sections: list(sections).ok_or_else(|| bad("lib names no sections"))?,
            }
        } else if let Some(value) = value_of("temp") {
            Axis::Temp(list(value).ok_or_else(|| bad("temp lists no temperatures"))?)
        } else if let Some(name) = value_of("param") {
            if name.is_empty() {
                return Err(bad("param names no parameter"));
            }
            let values = if tokens[1..].iter().any(|token| is_key(token, "from")) {
                range(&tokens[1..], &bad)?
            } else if tokens.len() > 1 {
                tokens[1..]
                    .iter()
                    .map(|token| (*token).to_owned())
                    .collect()
            } else {
                return Err(bad("param lists no values"));
            };
            Axis::Param {
                name: name.to_owned(),
                values,
            }
        } else if first == "monte_carlo" {
            monte_carlo(&tokens[1..], &bad)?
        } else {
            let kind = key_value(first).map_or(first, |(key, _)| key);
            return Err(bad(&format!("unknown axis '{kind}'")));
        };
        reject_duplicate(&axes, &axis, &bad)?;
        if axis.value_count() > MAX_AXIS_VALUES {
            return Err(bad("the axis takes too many values"));
        }
        axes.push(axis);
    }
    Ok(Job { axes })
}

/// Refuse a second axis of one kind, and any axis after `monte_carlo`.
fn reject_duplicate(
    axes: &[Axis],
    axis: &Axis,
    bad: &impl Fn(&str) -> String,
) -> Result<(), String> {
    let same_kind = |other: &Axis| match (axis, other) {
        (Axis::Lib { .. }, Axis::Lib { .. })
        | (Axis::Temp(_), Axis::Temp(_))
        | (Axis::MonteCarlo { .. }, Axis::MonteCarlo { .. }) => true,
        (Axis::Param { name, .. }, Axis::Param { name: other, .. }) => name == other,
        _ => false,
    };
    if axes.iter().any(same_kind) {
        return Err(bad("the job already has this axis"));
    }
    if !matches!(axis, Axis::MonteCarlo { .. })
        && axes
            .iter()
            .any(|other| matches!(other, Axis::MonteCarlo { .. }))
    {
        return Err(bad("monte_carlo must be the last axis"));
    }
    Ok(())
}

fn monte_carlo(tokens: &[&str], bad: &impl Fn(&str) -> String) -> Result<Axis, String> {
    let mut count: Option<u32> = None;
    let mut seed = 1u64;
    let mut variation = "all";
    for token in tokens {
        let (key, value) = key_value(token)
            .ok_or_else(|| bad("monte_carlo takes key=value pairs: count, seed, variation"))?;
        let number = || parse_number(value).ok_or_else(|| bad(&format!("{key} is not a number")));
        match key {
            "count" => count = Some(number()? as u32),
            "seed" => seed = number()? as u64,
            "variation" => {
                if !matches!(value, "all" | "process" | "mismatch") {
                    return Err(bad("variation is all, process or mismatch"));
                }
                variation = value;
            }
            _ => return Err(bad("unknown monte_carlo key")),
        }
    }
    let count = count
        .filter(|count| *count > 0)
        .ok_or_else(|| bad("monte_carlo needs count >= 1"))?;
    Ok(Axis::MonteCarlo {
        count,
        seed,
        variation: variation.to_owned(),
    })
}

/// `from=<v> to=<v> step=<v>`: every value from `from` to `to` in steps of
/// `step`, stopping before `to` when the step does not divide the span, each
/// written with the widest precision of the three numbers.
fn range(tokens: &[&str], bad: &impl Fn(&str) -> String) -> Result<Vec<String>, String> {
    let mut numbers: [Option<(f64, &str)>; 3] = [None; 3];
    for token in tokens {
        let (key, value) =
            key_value(token).ok_or_else(|| bad("a range is from=<v> to=<v> step=<v>"))?;
        let slot = match key {
            "from" => 0,
            "to" => 1,
            "step" => 2,
            _ => return Err(bad("a range is from=<v> to=<v> step=<v>")),
        };
        let number = parse_number(value).ok_or_else(|| bad(&format!("{key} is not a number")))?;
        numbers[slot] = Some((number, value));
    }
    let [Some((from, from_text)), Some((to, to_text)), Some((step, step_text))] = numbers else {
        return Err(bad("a range needs from, to and step"));
    };
    if step.is_nan() || step <= 0.0 {
        return Err(bad("step must be above 0"));
    }
    if to < from {
        return Err(bad("to is below from"));
    }
    let count = ((to - from) / step + 1e-9).floor() as usize + 1;
    if count > MAX_AXIS_VALUES {
        return Err(bad("the range takes too many values"));
    }
    let decimals = [from_text, to_text, step_text]
        .iter()
        .map(|text| {
            text.split_once('.')
                .map_or(0, |(_, fraction)| fraction.len())
        })
        .max()
        .unwrap_or(0);
    Ok((0..count)
        .map(|i| format!("{:.decimals$}", from + step * i as f64))
        .collect())
}

fn key_value(token: &str) -> Option<(&str, &str)> {
    token.split_once('=')
}

fn is_key(token: &str, key: &str) -> bool {
    key_value(token).is_some_and(|(k, _)| k == key)
}

fn list(value: &str) -> Option<Vec<String>> {
    let items: Vec<String> = value.split(',').map(str::to_owned).collect();
    (!items.is_empty() && !items.iter().all(String::is_empty)).then_some(items)
}

/// A plain decimal number: no SPICE scale suffix, so that a value written in a
/// list keeps the suffix its deck expects.
fn parse_number(text: &str) -> Option<f64> {
    let number = text.parse::<f64>().ok()?;
    number.is_finite().then_some(number)
}
