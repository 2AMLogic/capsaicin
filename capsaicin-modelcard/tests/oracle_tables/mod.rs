//! Reading what ngspice reports for a device: the `showmod` and `show`
//! tables of its control language.
//!
//! Both commands print fixed-width tables. The header line carries one
//! label per column (`model` for `showmod`, `device` for `show`); each
//! following line holds a parameter name and one right-aligned value per
//! column, 22 characters apart, ending where the header's labels end. A
//! value ngspice cannot print, such as an unset `lintnoi`, comes out as
//! `<<NAN, error = 7>>` and is read as absent.

#![allow(dead_code)]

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
