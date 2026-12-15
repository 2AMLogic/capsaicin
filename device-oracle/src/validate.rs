//! Self-consistency checks on an extracted table. They catch an oracle run
//! that did not converge, a mis-wired deck or a device whose small-signal
//! behaviour is not quasi-static, before a table can be trusted.

use crate::table::{Point, N};

/// A current residual is judged against the larger of the point's currents
/// and this (amperes): below a microamp the model's own roundoff dominates.
pub const CURRENT_FLOOR: f64 = 1e-6;
/// Conductance rows or columns whose largest entry is below this (siemens)
/// are not checked for summing to zero.
pub const G_FLOOR: f64 = 1e-9;
/// Capacitance rows or columns whose largest entry is below this (farads)
/// are not checked for summing to zero.
pub const C_FLOOR: f64 = 1e-15;
/// Conductances below this (siemens) are not compared across the probe
/// frequencies: the oracle's own roundoff and residual non-quasi-static
/// terms live here.
pub const QS_G_FLOOR: f64 = 1e-11;
/// Capacitances below this (farads) are not compared across the frequencies.
pub const QS_C_FLOOR: f64 = 1e-17;
/// Largest accepted relative residual of a current sum.
pub const CURRENT_TOL: f64 = 1e-9;
/// Largest accepted relative residual of a matrix sum, and relative drift of
/// G or C across the probe decade.
pub const MATRIX_TOL: f64 = 1e-6;

/// The residuals of one table, each relative to the largest magnitude it is
/// measured against.
#[derive(Clone, Copy, Debug, Default)]
pub struct Validation {
    pub points: usize,
    /// `|sum of terminal currents| / max |terminal current|`, over all points.
    pub kcl_max_rel: f64,
    /// Largest relative spread of a DC current across the four device copies.
    pub copies_max_rel: f64,
    /// Largest relative drift of Re(Y) across the probe frequencies.
    pub qs_max_dev_g: f64,
    /// Largest relative drift of Im(Y)/w across the probe frequencies.
    pub qs_max_dev_c: f64,
    pub column_sum_max_rel_g: f64,
    pub column_sum_max_rel_c: f64,
    pub row_sum_max_rel_g: f64,
    pub row_sum_max_rel_c: f64,
}

impl Validation {
    /// The residuals that depend on the table alone; the harness adds the
    /// copy and frequency checks while it reads the oracle output.
    pub fn from_points(points: &[Point]) -> Result<Self, String> {
        let mut validation = Validation {
            points: points.len(),
            ..Validation::default()
        };
        for point in points {
            for value in point
                .current
                .iter()
                .chain(point.conductance.iter().flatten())
                .chain(point.capacitance.iter().flatten())
            {
                if !value.is_finite() {
                    return Err(format!(
                        "the oracle produced a non-finite value at vgs={} vds={} vbs={}",
                        point.vgs, point.vds, point.vbs
                    ));
                }
            }
            let sum: f64 = point.current.iter().sum();
            validation.kcl_max_rel =
                validation
                    .kcl_max_rel
                    .max(relative_to_floor(sum, &point.current, CURRENT_FLOOR));
            let (col_g, row_g) = matrix_sums(&point.conductance, G_FLOOR);
            let (col_c, row_c) = matrix_sums(&point.capacitance, C_FLOOR);
            validation.column_sum_max_rel_g = validation.column_sum_max_rel_g.max(col_g);
            validation.column_sum_max_rel_c = validation.column_sum_max_rel_c.max(col_c);
            validation.row_sum_max_rel_g = validation.row_sum_max_rel_g.max(row_g);
            validation.row_sum_max_rel_c = validation.row_sum_max_rel_c.max(row_c);
        }
        Ok(validation)
    }

    pub fn absorb(&mut self, other: &Validation) {
        self.copies_max_rel = self.copies_max_rel.max(other.copies_max_rel);
        self.qs_max_dev_g = self.qs_max_dev_g.max(other.qs_max_dev_g);
        self.qs_max_dev_c = self.qs_max_dev_c.max(other.qs_max_dev_c);
    }

    /// The errors that make a table unusable.
    pub fn check(&self) -> Result<(), String> {
        let mut problems = Vec::new();
        if self.points == 0 {
            problems.push("the table has no points".to_string());
        }
        if self.kcl_max_rel > CURRENT_TOL {
            problems.push(format!(
                "terminal currents do not sum to zero (residual {:.3e} relative to the larger of the currents and {CURRENT_FLOOR:.0e} A, limit {CURRENT_TOL:.0e}): the operating point did not converge",
                self.kcl_max_rel
            ));
        }
        if self.copies_max_rel > CURRENT_TOL {
            problems.push(format!(
                "the four device copies of a point disagree (spread {:.3e}, limit {CURRENT_TOL:.0e}): the deck is mis-wired",
                self.copies_max_rel
            ));
        }
        if self.qs_max_dev_g > MATRIX_TOL || self.qs_max_dev_c > MATRIX_TOL {
            problems.push(format!(
                "G or C drifts across the probe decade (G {:.3e}, C {:.3e}, limit {MATRIX_TOL:.0e}): the device is not quasi-static there; lower --freq-lo",
                self.qs_max_dev_g, self.qs_max_dev_c
            ));
        }
        if self.column_sum_max_rel_g > MATRIX_TOL {
            problems.push(format!(
                "conductance columns do not sum to zero (relative residual {:.3e}): KCL is violated, the extraction is wrong",
                self.column_sum_max_rel_g
            ));
        }
        if self.column_sum_max_rel_c > MATRIX_TOL {
            problems.push(format!(
                "capacitance columns do not sum to zero (relative residual {:.3e}): the model does not conserve charge, or the extraction is wrong",
                self.column_sum_max_rel_c
            ));
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("\n"))
        }
    }

    /// The header fields a table carries for these residuals.
    pub fn meta(&self) -> Vec<(String, String)> {
        vec![
            ("points".to_string(), self.points.to_string()),
            ("kcl_max_rel".to_string(), self.kcl_max_rel.to_string()),
            (
                "copies_max_rel".to_string(),
                self.copies_max_rel.to_string(),
            ),
            ("qs_max_dev_g".to_string(), self.qs_max_dev_g.to_string()),
            ("qs_max_dev_c".to_string(), self.qs_max_dev_c.to_string()),
            (
                "column_sum_max_rel_g".to_string(),
                self.column_sum_max_rel_g.to_string(),
            ),
            (
                "column_sum_max_rel_c".to_string(),
                self.column_sum_max_rel_c.to_string(),
            ),
            (
                "row_sum_max_rel_g".to_string(),
                self.row_sum_max_rel_g.to_string(),
            ),
            (
                "row_sum_max_rel_c".to_string(),
                self.row_sum_max_rel_c.to_string(),
            ),
        ]
    }

    pub fn summary(&self) -> String {
        format!(
            "{} points; residuals: kcl {:.2e}, copies {:.2e}, frequency drift g {:.2e} c {:.2e}, column sums g {:.2e} c {:.2e}, row sums g {:.2e} c {:.2e}",
            self.points,
            self.kcl_max_rel,
            self.copies_max_rel,
            self.qs_max_dev_g,
            self.qs_max_dev_c,
            self.column_sum_max_rel_g,
            self.column_sum_max_rel_c,
            self.row_sum_max_rel_g,
            self.row_sum_max_rel_c
        )
    }

    /// Rebuild a validation record from a table's header fields.
    pub fn from_meta(table: &crate::table::ReferenceTable) -> Option<Self> {
        let number = |key: &str| table.get(key).and_then(|v| v.parse::<f64>().ok());
        Some(Validation {
            points: table.get("points")?.parse().ok()?,
            kcl_max_rel: number("kcl_max_rel")?,
            copies_max_rel: number("copies_max_rel")?,
            qs_max_dev_g: number("qs_max_dev_g")?,
            qs_max_dev_c: number("qs_max_dev_c")?,
            column_sum_max_rel_g: number("column_sum_max_rel_g")?,
            column_sum_max_rel_c: number("column_sum_max_rel_c")?,
            row_sum_max_rel_g: number("row_sum_max_rel_g")?,
            row_sum_max_rel_c: number("row_sum_max_rel_c")?,
        })
    }
}

fn relative_to_floor(value: f64, others: &[f64], floor: f64) -> f64 {
    let max = others.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    value.abs() / max.max(floor)
}

/// `(column, row)`: the largest `|sum| / max|entry|` over the columns and
/// over the rows, skipping any whose largest entry is below `floor`.
fn matrix_sums(matrix: &[[f64; N]; N], floor: f64) -> (f64, f64) {
    let mut column: f64 = 0.0;
    let mut row: f64 = 0.0;
    for j in 0..N {
        let sum: f64 = (0..N).map(|i| matrix[i][j]).sum();
        let max = (0..N).fold(0.0f64, |m, i| m.max(matrix[i][j].abs()));
        if max > floor {
            column = column.max(sum.abs() / max);
        }
    }
    for matrix_row in matrix {
        let sum: f64 = matrix_row.iter().sum();
        let max = matrix_row.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if max > floor {
            row = row.max(sum.abs() / max);
        }
    }
    (column, row)
}

/// Spread of the same current across the four device copies of a point,
/// relative to the larger of its magnitude and `CURRENT_FLOOR`.
pub fn copy_spread(copies: &[[f64; N]; N]) -> f64 {
    let mut worst: f64 = 0.0;
    for t in 0..N {
        let max = copies.iter().fold(0.0f64, |m, c| m.max(c[t].abs()));
        let lo = copies.iter().map(|c| c[t]).fold(f64::INFINITY, f64::min);
        let hi = copies
            .iter()
            .map(|c| c[t])
            .fold(f64::NEG_INFINITY, f64::max);
        worst = worst.max((hi - lo) / max.max(CURRENT_FLOOR));
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(current: [f64; N], conductance: [[f64; N]; N]) -> Point {
        Point {
            vgs: 0.0,
            vds: 0.0,
            vbs: 0.0,
            current,
            conductance,
            capacitance: [[0.0; N]; N],
        }
    }

    #[test]
    fn a_consistent_point_passes_and_a_leaky_one_fails() {
        let mut g = [[0.0; N]; N];
        g[0][1] = 1e-4;
        g[3][1] = 1e-9;
        g[2][1] = -(1e-4 + 1e-9);
        let good = point([1e-3, 0.0, -1e-3, 0.0], g);
        let validation = Validation::from_points(std::slice::from_ref(&good)).unwrap();
        assert!(validation.check().is_ok(), "{validation:?}");
        assert!(validation.column_sum_max_rel_g < 1e-12);
        assert!(
            validation.row_sum_max_rel_g > 0.9,
            "rows need not sum to zero"
        );

        let leaky = point([1e-3, 0.0, -9e-4, 0.0], g);
        let validation = Validation::from_points(&[leaky]).unwrap();
        assert!(validation.check().is_err());
    }

    #[test]
    fn non_finite_values_are_refused() {
        let bad = point([f64::NAN, 0.0, 0.0, 0.0], [[0.0; N]; N]);
        assert!(Validation::from_points(&[bad]).is_err());
    }

    #[test]
    fn frequency_drift_and_copy_spread_are_reported() {
        let mut validation = Validation::from_points(&[point([0.0; N], [[0.0; N]; N])]).unwrap();
        validation.absorb(&Validation {
            qs_max_dev_c: 0.5,
            copies_max_rel: 1e-3,
            ..Validation::default()
        });
        assert!(validation.check().is_err());
        assert_eq!(validation.points, 1);

        let mut copies = [[0.0; N]; N];
        for copy in &mut copies {
            copy[0] = 1e-3;
        }
        copies[2][0] += 1e-15;
        let spread = copy_spread(&copies);
        assert!(spread > 5e-13 && spread < 5e-12, "{spread}");
        for copy in &mut copies {
            copy[0] = 1e-3;
            copy[1] = 1e-13;
        }
        copies[0][1] += 1e-19;
        assert!(
            (copy_spread(&copies) - 1e-13).abs() < 1e-20,
            "sub-microamp currents are judged against the floor"
        );
    }

    #[test]
    fn meta_round_trips() {
        let table = crate::table::ReferenceTable {
            meta: vec![
                ("points".to_string(), "3".to_string()),
                ("kcl_max_rel".to_string(), "1e-15".to_string()),
                ("copies_max_rel".to_string(), "2e-16".to_string()),
                ("qs_max_dev_g".to_string(), "1e-13".to_string()),
                ("qs_max_dev_c".to_string(), "1e-14".to_string()),
                ("column_sum_max_rel_g".to_string(), "1e-15".to_string()),
                ("column_sum_max_rel_c".to_string(), "1e-15".to_string()),
                ("row_sum_max_rel_g".to_string(), "1".to_string()),
                ("row_sum_max_rel_c".to_string(), "1".to_string()),
            ],
            points: vec![],
        };
        let validation = Validation::from_meta(&table).unwrap();
        assert_eq!(validation.points, 3);
        assert_eq!(validation.qs_max_dev_c, 1e-14);
    }
}
