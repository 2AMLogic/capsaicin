//! The comparison metric: does a candidate table meet a reference table
//! within the documented tolerances? See `docs/models.md` for the definition.

use std::collections::HashMap;

use crate::request::TERMINALS;
use crate::table::{Point, ReferenceTable, N};

/// The tolerances a model implementation must meet. Values are documented in
/// `docs/models.md`; these are the defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerances {
    /// Relative error allowed on every quantity above its floor.
    pub rtol: f64,
    /// Terminal currents below this (amperes) are not judged.
    pub atol_current: f64,
    /// Conductances below this (siemens) are not judged.
    pub atol_conductance: f64,
    /// Capacitances below this (farads) are not judged.
    pub atol_capacitance: f64,
}

impl Default for Tolerances {
    fn default() -> Self {
        Tolerances {
            rtol: 1e-3,
            atol_current: 1e-12,
            atol_conductance: 1e-14,
            atol_capacitance: 1e-18,
        }
    }
}

/// Bias points are matched when every terminal voltage agrees to this.
pub const BIAS_MATCH_V: f64 = 1e-9;

/// The three quantity classes of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Current,
    Conductance,
    Capacitance,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Current => "current",
            Class::Conductance => "conductance",
            Class::Capacitance => "capacitance",
        }
    }
}

/// The outcome for one quantity class.
#[derive(Clone, Debug)]
pub struct ClassReport {
    pub class: Class,
    pub floor: f64,
    pub checked: usize,
    pub failed: usize,
    pub below_floor: usize,
    /// Reference values the oracle left non-finite; nothing to judge.
    pub undefined: usize,
    pub max_error: f64,
    pub worst: Option<Worst>,
}

/// The entry with the largest relative error in a class.
#[derive(Clone, Debug)]
pub struct Worst {
    pub bias: [f64; 3],
    pub quantity: String,
    pub reference: f64,
    pub candidate: f64,
    pub error: f64,
}

/// The outcome of comparing two tables.
#[derive(Clone, Debug)]
pub struct Comparison {
    pub classes: Vec<ClassReport>,
    /// Reference points with no candidate point at the same bias.
    pub missing_points: usize,
    /// Candidate points at a bias the reference does not have.
    pub extra_points: usize,
    pub structural_errors: Vec<String>,
}

impl Comparison {
    pub fn passed(&self) -> bool {
        self.structural_errors.is_empty()
            && self.missing_points == 0
            && self.extra_points == 0
            && self.classes.iter().all(|c| c.failed == 0)
    }

    pub fn report(&self) -> String {
        let mut out = String::new();
        for class in &self.classes {
            let worst = match &class.worst {
                Some(worst) => format!(
                    " (worst: {} = {} vs {} at vgs={} vds={} vbs={})",
                    worst.quantity,
                    worst.candidate,
                    worst.reference,
                    worst.bias[0],
                    worst.bias[1],
                    worst.bias[2]
                ),
                None => String::new(),
            };
            out.push_str(&format!(
                "{:>12}: {} checked, {} failed, {} below floor ({}), {} undefined, max relative error {:.3e}{}\n",
                class.class.name(),
                class.checked,
                class.failed,
                class.below_floor,
                class.floor,
                class.undefined,
                class.max_error,
                worst
            ));
        }
        for error in &self.structural_errors {
            out.push_str(&format!("error: {error}\n"));
        }
        if self.missing_points > 0 {
            out.push_str(&format!(
                "error: {} reference points have no candidate at the same bias\n",
                self.missing_points
            ));
        }
        if self.extra_points > 0 {
            out.push_str(&format!(
                "error: {} candidate points are at biases the reference lacks\n",
                self.extra_points
            ));
        }
        out.push_str(if self.passed() { "PASS\n" } else { "FAIL\n" });
        out
    }
}

/// Compare `candidate` against `reference` under `tolerances`.
pub fn compare(
    reference: &ReferenceTable,
    candidate: &ReferenceTable,
    tolerances: &Tolerances,
) -> Result<Comparison, String> {
    let mut structural = Vec::new();
    for key in [
        "pdk",
        "device",
        "corner",
        "temp_c",
        "w_um",
        "l_um",
        "terminals",
    ] {
        match (reference.get(key), candidate.get(key)) {
            (Some(a), Some(b)) if a == b => {}
            (a, b) => structural.push(format!("{key} differs: reference {a:?}, candidate {b:?}")),
        }
    }
    let mut by_bias: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (index, point) in candidate.points.iter().enumerate() {
        by_bias.entry(bias_key(point)).or_default().push(index);
    }
    let mut classes = vec![
        empty_report(Class::Current, tolerances.atol_current),
        empty_report(Class::Conductance, tolerances.atol_conductance),
        empty_report(Class::Capacitance, tolerances.atol_capacitance),
    ];
    let mut matched = vec![false; candidate.points.len()];
    let mut missing = 0;
    for point in &reference.points {
        let found = by_bias
            .get(&bias_key(point))
            .and_then(|indices| indices.first());
        let Some(&other) = found else {
            missing += 1;
            continue;
        };
        matched[other] = true;
        let candidate_point = &candidate.points[other];
        for (index, report) in classes.iter_mut().enumerate() {
            let floor = report.floor;
            let (names, refs, cands): (Vec<String>, Vec<f64>, Vec<f64>) = match index {
                0 => (
                    TERMINALS.iter().map(|t| format!("i_{t}")).collect(),
                    point.current.to_vec(),
                    candidate_point.current.to_vec(),
                ),
                1 => (
                    matrix_names("g"),
                    flatten(&point.conductance),
                    flatten(&candidate_point.conductance),
                ),
                _ => (
                    matrix_names("c"),
                    flatten(&point.capacitance),
                    flatten(&candidate_point.capacitance),
                ),
            };
            for ((name, r), c) in names.into_iter().zip(refs).zip(cands) {
                judge(report, &name, r, c, floor, tolerances.rtol, point);
            }
        }
    }
    let extra = matched.iter().filter(|m| !**m).count();
    Ok(Comparison {
        classes,
        missing_points: missing,
        extra_points: extra,
        structural_errors: structural,
    })
}

fn empty_report(class: Class, floor: f64) -> ClassReport {
    ClassReport {
        class,
        floor,
        checked: 0,
        failed: 0,
        below_floor: 0,
        undefined: 0,
        max_error: 0.0,
        worst: None,
    }
}

fn matrix_names(prefix: &str) -> Vec<String> {
    let mut names = Vec::with_capacity(N * N);
    for row in TERMINALS {
        for column in TERMINALS {
            names.push(format!("{prefix}_{row}{column}"));
        }
    }
    names
}

fn flatten(matrix: &[[f64; N]; N]) -> Vec<f64> {
    matrix.iter().flatten().copied().collect()
}

fn bias_key(point: &Point) -> [i64; 3] {
    [
        (point.vgs * 1e9).round() as i64,
        (point.vds * 1e9).round() as i64,
        (point.vbs * 1e9).round() as i64,
    ]
}

fn judge(
    report: &mut ClassReport,
    name: &str,
    r: f64,
    c: f64,
    floor: f64,
    rtol: f64,
    point: &Point,
) {
    if !r.is_finite() {
        report.undefined += 1;
        return;
    }
    if r.abs() <= floor && c.abs() <= floor {
        report.below_floor += 1;
        return;
    }
    let error = if c.is_finite() {
        (c - r).abs() / r.abs().max(c.abs()).max(floor)
    } else {
        f64::INFINITY
    };
    report.checked += 1;
    if error > report.max_error {
        report.max_error = error;
        report.worst = Some(Worst {
            bias: point.bias(),
            quantity: name.to_string(),
            reference: r,
            candidate: c,
            error,
        });
    }
    if error > rtol {
        report.failed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::Point;

    fn point(vgs: f64, current: [f64; N], conductance: [[f64; N]; N]) -> Point {
        Point {
            vgs,
            vds: 1.0,
            vbs: 0.0,
            current,
            conductance,
            capacitance: [[0.0; N]; N],
        }
    }

    fn table(points: Vec<Point>) -> ReferenceTable {
        ReferenceTable {
            meta: vec![
                ("pdk".to_string(), "sky130".to_string()),
                ("device".to_string(), "d".to_string()),
                ("corner".to_string(), "tt".to_string()),
                ("temp_c".to_string(), "27".to_string()),
                ("w_um".to_string(), "1".to_string()),
                ("l_um".to_string(), "0.15".to_string()),
                ("terminals".to_string(), "d,g,s,b".to_string()),
            ],
            points,
        }
    }

    fn consistent(vgs: f64, id: f64, gm: f64) -> Point {
        let mut g = [[0.0; N]; N];
        g[0][1] = gm;
        g[2][1] = -gm;
        point(vgs, [id, 0.0, -id, 0.0], g)
    }

    #[test]
    fn identical_tables_pass() {
        let t = table(vec![
            consistent(0.5, 1e-3, 1e-4),
            consistent(1.0, 2e-3, 2e-4),
        ]);
        let result = compare(&t, &t, &Tolerances::default()).unwrap();
        assert!(result.passed(), "{}", result.report());
        assert_eq!(
            result.classes[0].checked, 4,
            "drain and source of two points; gate and bulk are below the floor"
        );
        assert_eq!(result.classes[0].max_error, 0.0);
    }

    #[test]
    fn relative_error_and_floors() {
        let reference = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        let mut candidate = table(vec![consistent(0.5, 1e-3 * 1.0005, 1e-4 * 1.002)]);
        candidate.points[0].current[1] = 5e-13;
        candidate.points[0].current[3] = 1e-13;
        let result = compare(&reference, &candidate, &Tolerances::default()).unwrap();
        assert!(!result.passed());
        let current = &result.classes[0];
        assert_eq!(
            current.failed, 0,
            "the drain and source currents moved by 0.05 %"
        );
        assert_eq!(
            current.below_floor, 2,
            "gate and bulk currents are under 1 pA in both"
        );
        assert_eq!(current.checked, 2);
        assert_eq!(result.classes[1].failed, 2, "gm moved by 0.2 %");
        assert!((result.classes[1].max_error - 1.996e-3).abs() < 1e-5);
        assert!(current.worst.as_ref().unwrap().error < 1e-3);

        let loose = compare(
            &reference,
            &candidate,
            &Tolerances {
                rtol: 1e-2,
                ..Tolerances::default()
            },
        )
        .unwrap();
        assert!(loose.passed());
    }

    #[test]
    fn a_non_finite_candidate_fails_its_entry() {
        let reference = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        let mut candidate = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        candidate.points[0].current[0] = f64::NAN;
        let result = compare(&reference, &candidate, &Tolerances::default()).unwrap();
        assert_eq!(result.classes[0].failed, 1);
        assert_eq!(result.classes[0].max_error, f64::INFINITY);
        assert!(!result.passed());
    }

    #[test]
    fn a_value_below_the_floor_in_one_table_only_is_judged() {
        let reference = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        let mut candidate = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        candidate.points[0].current[1] = 1e-10;
        let result = compare(&reference, &candidate, &Tolerances::default()).unwrap();
        assert_eq!(
            result.classes[0].failed, 1,
            "1e-10 A of gate current against 0"
        );
    }

    #[test]
    fn points_are_matched_by_bias() {
        let reference = table(vec![
            consistent(0.5, 1e-3, 1e-4),
            consistent(1.0, 2e-3, 1e-4),
        ]);
        let mut other = table(vec![
            consistent(1.0, 2e-3, 1e-4),
            consistent(0.5, 1e-3, 1e-4),
        ]);
        other.points[1].vgs = 0.5 + 1e-12;
        let result = compare(&reference, &other, &Tolerances::default()).unwrap();
        assert!(result.passed(), "{}", result.report());

        let short = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        let result = compare(&reference, &short, &Tolerances::default()).unwrap();
        assert_eq!(result.missing_points, 1);
        assert!(!result.passed());
        let result = compare(&short, &reference, &Tolerances::default()).unwrap();
        assert_eq!(result.extra_points, 1);
        assert!(!result.passed());
    }

    #[test]
    fn undefined_reference_values_are_not_judged() {
        let mut reference = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        reference.points[0].current[2] = f64::NAN;
        let candidate = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        let result = compare(&reference, &candidate, &Tolerances::default()).unwrap();
        assert_eq!(result.classes[0].undefined, 1);
        assert!(result.passed());
    }

    #[test]
    fn mismatched_header_is_structural() {
        let reference = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        let mut other = table(vec![consistent(0.5, 1e-3, 1e-4)]);
        other.meta[2] = ("corner".to_string(), "ss".to_string());
        let result = compare(&reference, &other, &Tolerances::default()).unwrap();
        assert!(!result.passed());
        assert_eq!(result.structural_errors.len(), 1);
    }
}
