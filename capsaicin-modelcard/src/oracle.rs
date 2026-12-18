//! Reading what ngspice reports for a device: the `showmod` and `show`
//! tables of its control language.
//!
//! Both commands print fixed-width tables. The header line carries one
//! label per column (`model` for `showmod`, `device` for `show`); each
//! following line holds a parameter name and one right-aligned value per
//! column, 22 characters apart, ending where the header's labels end. A
//! value ngspice cannot print, such as an unset `lintnoi`, comes out as
//! `<<NAN, error = 7>>` and is read as absent.

use std::collections::BTreeMap;

/// Width of one value column.
const COLUMN_WIDTH: usize = 22;

/// One model as `showmod` prints it: its label and numeric parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct ShownModel {
    /// The label on the header line. ngspice cuts it to 21 characters, and
    /// for a device inside a subcircuit prefixes the subcircuit's instance
    /// name, so it identifies the column but may not carry the whole model
    /// name.
    pub label: String,
    pub params: BTreeMap<String, f64>,
}

/// One device as `show` prints it: its label, model label and numeric
/// parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct ShownInstance {
    pub label: String,
    /// The text of the `model` row, as printed.
    pub model: String,
    pub params: BTreeMap<String, f64>,
}

/// Parses every `showmod` table in `text`, one [`ShownModel`] per column,
/// in order. A `model` row inside a `show` table is not a header.
pub fn parse_showmod(text: &str) -> Vec<ShownModel> {
    parse_tables(text)
        .into_iter()
        .filter(|table| table.kind == Kind::Model)
        .flat_map(|table| {
            let numeric = table.numeric();
            table
                .labels
                .into_iter()
                .zip(numeric)
                .map(|(label, params)| ShownModel { label, params })
        })
        .collect()
}

/// Parses every `show` table in `text`, one [`ShownInstance`] per column,
/// in order.
pub fn parse_show(text: &str) -> Vec<ShownInstance> {
    parse_tables(text)
        .into_iter()
        .filter(|table| table.kind == Kind::Device)
        .flat_map(|table| {
            let models = table
                .row("model")
                .map(<[String]>::to_vec)
                .unwrap_or_default();
            let numeric = table.numeric();
            table.labels.into_iter().zip(numeric).enumerate().map(
                move |(column, (label, params))| ShownInstance {
                    label,
                    model: models.get(column).cloned().unwrap_or_default(),
                    params,
                },
            )
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Model,
    Device,
}

/// One table: its kind, column labels and rows of printed values.
struct Table {
    kind: Kind,
    labels: Vec<String>,
    /// `(name, one value per column)` for each row, as printed.
    rows: Vec<(String, Vec<String>)>,
}

impl Table {
    fn row(&self, name: &str) -> Option<&[String]> {
        self.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, values)| values.as_slice())
    }

    /// The numeric values of each column.
    fn numeric(&self) -> Vec<BTreeMap<String, f64>> {
        let mut columns = vec![BTreeMap::new(); self.labels.len()];
        for (name, values) in &self.rows {
            for (column, value) in values.iter().enumerate() {
                if let Ok(number) = value.parse::<f64>() {
                    columns[column].insert(name.clone(), number);
                }
            }
        }
        columns
    }
}

/// Reads every `showmod` and `show` table in `text`.
fn parse_tables(text: &str) -> Vec<Table> {
    let mut tables = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((kind, edge, labels)) = header_of(line) else {
            continue;
        };
        let count = labels.len();
        let mut table = Table {
            kind,
            labels,
            rows: Vec::new(),
        };
        // `showmod` leaves a blank line after its header; a blank line
        // after a row ends the table.
        while let Some(line) = lines.peek() {
            if line.trim().is_empty() {
                if table.rows.is_empty() {
                    lines.next();
                    continue;
                }
                break;
            }
            let line = lines.next().unwrap_or_default();
            let name = line
                .get(..edge.saturating_sub(COLUMN_WIDTH))
                .unwrap_or("")
                .trim();
            if name.is_empty() {
                continue;
            }
            let values = (0..count)
                .map(|column| {
                    let end = edge + COLUMN_WIDTH * column;
                    line.get(end - COLUMN_WIDTH..end.min(line.len()))
                        .unwrap_or("")
                        .trim()
                        .to_owned()
                })
                .collect();
            table.rows.push((name.to_owned(), values));
        }
        tables.push(table);
    }
    tables
}

/// The kind of a header line, the byte offset just past its first label,
/// and its labels; `None` for any other line.
fn header_of(line: &str) -> Option<(Kind, usize, Vec<String>)> {
    let first = line.split_whitespace().next()?;
    let kind = match first {
        "model" => Kind::Model,
        "device" => Kind::Device,
        _ => return None,
    };
    let after = line.find(first)? + first.len();
    let rest = &line[after..];
    let label_start = rest.find(|c: char| !c.is_whitespace())?;
    let rest = &rest[label_start..];
    let first_label = rest.split_whitespace().next()?;
    Some((
        kind,
        after + label_start + first_label.len(),
        rest.split_whitespace().map(str::to_owned).collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOWMOD: &str = "\
 BSIM4v5 models (Berkeley Short Channel IGFET Model-4)
      model           nfet_06v0.1

     capmod                     2
      tvoff                     0
    lintnoi <<NAN, error = 7>>
       wmin                 3e-07
       wmax           0.000100001

 BSIM4v5 models (Berkeley Short Channel IGFET Model-4)
      model x14:sky130_fd_pr__nfe x13:sky130_fd_pr__nfe x12:sky130_fd_pr__nfe

     capmod                     2                     2                     2
       lmin               1.8e-07               1.5e-07               1.5e-07
       lmax               2.5e-07               1.8e-07               1.8e-07
";

    #[test]
    fn showmod_tables() {
        let tables = parse_showmod(SHOWMOD);
        assert_eq!(tables.len(), 4);
        assert_eq!(tables[0].label, "nfet_06v0.1");
        assert_eq!(tables[0].params["capmod"], 2.0);
        assert_eq!(tables[0].params["wmin"], 3e-7);
        assert_eq!(tables[0].params["wmax"], 1.00001e-4);
        assert_eq!(tables[0].params["tvoff"], 0.0);
        assert!(
            !tables[0].params.contains_key("lintnoi"),
            "an unprintable value is absent"
        );
        assert_eq!(tables[1].label, "x14:sky130_fd_pr__nfe");
        assert_eq!(tables[1].params["lmin"], 1.8e-07);
        assert_eq!(tables[1].params["lmax"], 2.5e-07);
        assert_eq!(tables[2].params["lmax"], 1.8e-07);
        assert_eq!(tables[3].params["lmax"], 1.8e-07);
        assert!(parse_showmod("no tables here").is_empty());
    }

    #[test]
    fn a_model_row_inside_a_show_table_is_not_a_header() {
        let text = format!("{SHOWMOD}\n{SHOW}");
        assert_eq!(parse_showmod(&text).len(), 4);
        assert_eq!(parse_show(&text).len(), 2);
    }

    const SHOW: &str = "\
 BSIM4v5: Berkeley Short Channel IGFET Model-4
     device               m.x2.m0               m.x1.m0
      model           nfet_06v0.1           nfet_06v0.0
          l                 7e-07                 1e-06
          w                 1e-06                 1e-06
          m                     1                     1
         nf                     1                     1
         sa                     0                     0
         sb                     0                     0
         sd                     0                     0
        sca                     0                     0
        scb                     0                     0
        scc                     0                     0
         sc                     0                     0
        min                     0                     0
         ad                     0                     0
         as                     0                     0
         pd                     0                     0
         ps                     0                     0
        nrd                     0                     0
        nrs                     0                     0
        off                     0                     0
       rbdb                    50                    50
       rbsb                    50                    50
       rbpb                    50                    50
       rbps                    50                    50
       rbpd                    50                    50
     delvto                    -0                    -0
      mulu0                     1                     1
        xgw                     0                     0
      ngcon                     1                     1
   trnqsmod                     0                     0
   acnqsmod                     0                     0
   rbodymod                     0                     0
   rgatemod                     0                     0
     geomod                     0                     0
    rgeomod                     0                     0
       gmbs           7.51055e-06           5.41591e-06
         gm           1.74806e-05           1.16472e-05
        gds           2.84752e-05           1.89235e-05
      vdsat              0.205421              0.217436
        vth              0.711081               0.71145
         id           4.11434e-06           2.68401e-06

something else
";

    #[test]
    fn show_tables() {
        let shown = parse_show(SHOW);
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].label, "m.x2.m0");
        assert_eq!(shown[0].model, "nfet_06v0.1");
        assert_eq!(shown[0].params["l"], 7e-7);
        assert_eq!(shown[0].params["m"], 1.0);
        assert_eq!(shown[0].params["id"], 4.11434e-6);
        assert_eq!(shown[0].params["delvto"], 0.0);
        assert!(
            !shown[0].params.contains_key("model"),
            "the model row is not a number"
        );
        assert_eq!(shown[1].model, "nfet_06v0.0");
        assert_eq!(shown[1].params["l"], 1e-6);
    }
}
