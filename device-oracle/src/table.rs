//! The reference table: metadata plus one row per bias point.

use std::fmt::Write as _;
use std::path::Path;

use crate::request::TERMINALS;

/// Bumped whenever the meaning of a column or of G and C changes.
pub const SCHEMA_VERSION: u32 = 1;

/// The opening of every table's first line; what follows is the schema.
const SCHEMA_LINE_PREFIX: &str = "# capsaicin device oracle reference table (schema ";

fn schema_line() -> String {
    format!("{SCHEMA_LINE_PREFIX}{SCHEMA_VERSION})")
}

/// Terminal order of every row: drain, gate, source, bulk.
pub const N: usize = 4;

/// One bias point of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub vgs: f64,
    pub vds: f64,
    pub vbs: f64,
    /// Terminal currents in amperes, positive into the device.
    pub current: [f64; N],
    /// `conductance[i][j]` is `dI_i / dV_j` in siemens.
    pub conductance: [[f64; N]; N],
    /// `capacitance[i][j]` is `dQ_i / dV_j` in farads.
    pub capacitance: [[f64; N]; N],
}

impl Point {
    pub fn bias(&self) -> [f64; 3] {
        [self.vgs, self.vds, self.vbs]
    }
}

/// The table: an ordered `key: value` header and the points in grid order.
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceTable {
    pub meta: Vec<(String, String)>,
    pub points: Vec<Point>,
}

/// Column names in file order.
pub fn columns() -> Vec<String> {
    let mut names = vec!["v_gs".to_string(), "v_ds".to_string(), "v_bs".to_string()];
    for terminal in TERMINALS {
        names.push(format!("i_{terminal}"));
    }
    for (prefix, _) in [("g", 0), ("c", 1)] {
        for row in TERMINALS {
            for column in TERMINALS {
                names.push(format!("{prefix}_{row}{column}"));
            }
        }
    }
    names
}

impl ReferenceTable {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.meta
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "{}", schema_line());
        for (key, value) in &self.meta {
            let _ = writeln!(out, "# {key}: {value}");
        }
        out.push('#');
        out.push_str(&columns().join(","));
        out.push('\n');
        for point in &self.points {
            let mut fields = vec![
                point.vgs.to_string(),
                point.vds.to_string(),
                point.vbs.to_string(),
            ];
            fields.extend(point.current.iter().map(f64::to_string));
            for row in &point.conductance {
                fields.extend(row.iter().map(f64::to_string));
            }
            for row in &point.capacitance {
                fields.extend(row.iter().map(f64::to_string));
            }
            out.push_str(&fields.join(","));
            out.push('\n');
        }
        out
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut meta = Vec::new();
        let mut header = None;
        let mut rows = Vec::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            if line.starts_with(SCHEMA_LINE_PREFIX) {
                if line != schema_line() {
                    return Err(format!(
                        "unexpected schema line {line:?}; this harness reads {:?}",
                        schema_line()
                    ));
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("# ") {
                if let Some((key, value)) = rest.split_once(": ") {
                    meta.push((key.to_string(), value.to_string()));
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix('#') {
                header = Some(rest.to_string());
                continue;
            }
            rows.push((number + 1, line));
        }
        let header = header.ok_or_else(|| "the table has no column header line".to_string())?;
        if header != columns().join(",") {
            return Err(format!(
                "unexpected column header {header:?}; this harness expects {:?}",
                columns().join(",")
            ));
        }
        let width = columns().len();
        let mut points = Vec::with_capacity(rows.len());
        for (number, line) in rows {
            let fields: Vec<&str> = line.split(',').collect();
            if fields.len() != width {
                return Err(format!(
                    "line {number}: {width} fields expected, {} found",
                    fields.len()
                ));
            }
            let mut values = [0.0; 39];
            for (slot, field) in values.iter_mut().zip(fields) {
                *slot = field
                    .trim()
                    .parse()
                    .map_err(|_| format!("line {number}: {field:?} is not a number"))?;
            }
            let mut it = values.into_iter();
            let vgs = it.next().unwrap();
            let vds = it.next().unwrap();
            let vbs = it.next().unwrap();
            let mut current = [0.0; N];
            for slot in &mut current {
                *slot = it.next().unwrap();
            }
            let mut matrix = || {
                let mut m = [[0.0; N]; N];
                for row in &mut m {
                    for slot in row.iter_mut() {
                        *slot = it.next().unwrap();
                    }
                }
                m
            };
            let conductance = matrix();
            let capacitance = matrix();
            points.push(Point {
                vgs,
                vds,
                vbs,
                current,
                conductance,
                capacitance,
            });
        }
        if points.is_empty() {
            return Err("the table has no data rows".to_string());
        }
        Ok(ReferenceTable { meta, points })
    }

    pub fn read_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Self::parse(&text)
    }

    pub fn write_file(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        std::fs::write(path, self.to_text())
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ReferenceTable {
        let mut point = Point {
            vgs: 0.5,
            vds: 1.0,
            vbs: -0.25,
            current: [1e-3, 0.0, -1e-3, 1e-12],
            conductance: [[0.0; N]; N],
            capacitance: [[0.0; N]; N],
        };
        point.conductance[0][1] = 1.5e-4;
        point.capacitance[1][1] = -2.25e-15;
        ReferenceTable {
            meta: vec![("key".to_string(), "abc".to_string())],
            points: vec![point.clone(), point],
        }
    }

    #[test]
    fn round_trips_exactly() {
        let table = sample();
        let text = table.to_text();
        assert!(text.starts_with(&format!(
            "# capsaicin device oracle reference table (schema {SCHEMA_VERSION})\n# key: abc\n#v_gs,v_ds,v_bs,i_d,i_g,i_s,i_b,"
        )));
        assert_eq!(ReferenceTable::parse(&text).unwrap(), table);
    }

    #[test]
    fn rejects_a_table_from_another_schema() {
        let text = sample().to_text();
        let foreign = text.replacen(
            &format!("(schema {SCHEMA_VERSION})"),
            &format!("(schema {})", SCHEMA_VERSION + 1),
            1,
        );
        let error = ReferenceTable::parse(&foreign).unwrap_err();
        assert!(
            error.contains(&format!("(schema {})", SCHEMA_VERSION + 1)),
            "{error}"
        );
        let without_the_line = text.lines().skip(1).collect::<Vec<_>>().join("\n");
        assert_eq!(ReferenceTable::parse(&without_the_line).unwrap(), sample());
    }

    #[test]
    fn rejects_a_foreign_layout() {
        let text = sample().to_text();
        let broken = text.replace("g_dd,g_dg", "g_dg,g_dd");
        assert!(ReferenceTable::parse(&broken).is_err());
        assert!(ReferenceTable::parse("v_gs\n1\n").is_err());
        assert!(ReferenceTable::parse("#a,b\n1,x\n").is_err());
    }

    #[test]
    fn meta_lookup() {
        assert_eq!(sample().get("key"), Some("abc"));
        assert_eq!(sample().get("nope"), None);
    }
}
