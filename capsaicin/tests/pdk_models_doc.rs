use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const KNOWN_LICENCES: [&str; 5] = [
    "Apache-2.0",
    "BSD-3-Clause",
    "ECL-2.0",
    "CMC in-code statement",
    "Accellera Verilog-AMS",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate directory has a parent")
        .to_path_buf()
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn is_separator(line: &str) -> bool {
    let cell = line.trim().trim_start_matches('|');
    cell.starts_with("---") && cell.trim_end_matches('|').ends_with('-')
}

fn tables(doc: &str) -> Vec<Vec<Vec<String>>> {
    let mut result = Vec::new();
    let mut current: Vec<Vec<String>> = Vec::new();
    let mut in_table = false;
    for line in doc.lines() {
        if line.starts_with('|') {
            if !is_separator(line) {
                current.push(cells(line));
            }
            in_table = true;
        } else if in_table {
            result.push(std::mem::take(&mut current));
            in_table = false;
        }
    }
    if in_table {
        result.push(current);
    }
    result
}

fn table_with_header(doc: &str, first_cell: &str) -> Vec<Vec<String>> {
    let mut matches: Vec<Vec<Vec<String>>> = tables(doc)
        .into_iter()
        .filter(|rows| rows[0][0] == first_cell)
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one table whose header starts with {first_cell:?}"
    );
    matches.remove(0)
}

fn count_citations(text: &str, key: &str) -> usize {
    text.matches(key).count()
}

fn source_keys(text: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find("[S") {
        let Some(end) = rest[start..].find(']') else {
            break;
        };
        let key = &rest[start..start + end + 1];
        if key[2..key.len() - 1].chars().all(|c| c.is_ascii_digit()) {
            keys.insert(key.to_string());
        }
        rest = &rest[start + end..];
    }
    keys
}

fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '`' | '[' | ']'))
        .filter(|token| !token.is_empty())
}

fn is_hex(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_revision(token: &str) -> bool {
    (token.len() == 40 && is_hex(token))
        || (token.starts_with("sha256:") && token.len() == 7 + 64 && is_hex(&token[7..]))
}

fn is_date(text: &str) -> bool {
    let bytes = tokens(text).next().unwrap_or("").as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

#[test]
fn revisions_table_is_complete() {
    let doc = read("docs/pdk-models.md");
    let rows = table_with_header(&doc, "Key");
    assert_eq!(
        rows[0],
        ["Key", "Source", "Revision", "Licence", "Date read"].map(String::from)
    );
    assert!(rows.len() > 1, "the revisions table has no rows");
    for row in &rows[1..] {
        assert_eq!(row.len(), 5, "row {row:?} does not have five cells");
        assert!(
            row[0].starts_with("[S") && row[0].ends_with(']'),
            "key {:?} is not of the form [Sn]",
            row[0]
        );
        assert!(!row[1].is_empty(), "{} has no source", row[0]);
        assert!(
            tokens(&row[2]).any(is_revision),
            "{} revision {:?} is not a commit hash or a sha256 digest",
            row[0],
            row[2]
        );
        assert!(
            KNOWN_LICENCES
                .iter()
                .any(|licence| row[3].contains(licence)),
            "{} licence {:?} names no known licence",
            row[0],
            row[3]
        );
        assert!(
            is_date(&row[4]),
            "{} date {:?} is not YYYY-MM-DD",
            row[0],
            row[4]
        );
    }
}

#[test]
fn every_cited_source_is_in_the_revisions_table() {
    let doc = read("docs/pdk-models.md");
    let rows = table_with_header(&doc, "Key");
    let known: BTreeSet<String> = rows[1..].iter().map(|row| row[0].clone()).collect();
    let citations = source_keys(&doc);
    for key in &citations {
        assert!(known.contains(key), "{key} is cited but has no row");
    }
    for key in &known {
        let count = count_citations(&doc, key);
        assert!(
            citations.contains(key) && count >= 2,
            "{key} is registered but never cited outside its own row ({count} occurrence)"
        );
    }
}

#[test]
fn every_device_row_names_a_model_form_licence_and_source() {
    let doc = read("docs/pdk-models.md");
    let revisions = table_with_header(&doc, "Key");
    let known: BTreeSet<String> = revisions[1..].iter().map(|row| row[0].clone()).collect();
    let mut device_tables = 0;
    for rows in tables(&doc) {
        if rows[0][0] != "Device" {
            continue;
        }
        device_tables += 1;
        let header = &rows[0];
        let licence = header
            .iter()
            .position(|cell| cell == "Licence")
            .expect("device table has no Licence column");
        let source = header
            .iter()
            .position(|cell| cell == "Source")
            .expect("device table has no Source column");
        assert!(header.iter().any(|cell| cell.contains("Ships as")));
        for row in &rows[1..] {
            assert_eq!(row.len(), header.len(), "row {row:?} is ragged");
            for (index, cell) in row.iter().enumerate() {
                assert!(
                    !cell.is_empty(),
                    "empty {:?} cell in {row:?}",
                    header[index]
                );
            }
            assert!(
                KNOWN_LICENCES
                    .iter()
                    .any(|known| row[licence].contains(known)),
                "licence {:?} in {:?} names no known licence",
                row[licence],
                row[0]
            );
            let cited = source_keys(&row[source]);
            assert!(!cited.is_empty(), "no source cited in {row:?}");
            for key in cited {
                assert!(
                    known.contains(&key),
                    "{key} cited in {:?} but not registered",
                    row[0]
                );
            }
        }
    }
    assert_eq!(device_tables, 4, "expected one device table per PDK");
}

#[test]
fn feature_inventory_table_is_fully_populated() {
    let doc = read("docs/pdk-models.md");
    let rows = table_with_header(&doc, "Feature");
    assert!(
        rows.len() > 40,
        "the feature inventory has only {} rows",
        rows.len()
    );
    for row in &rows[1..] {
        assert_eq!(row.len(), rows[0].len(), "row {row:?} is ragged");
        for cell in &row[1..] {
            assert!(
                cell.chars().all(|c| c.is_ascii_digit()) && !cell.is_empty(),
                "count {cell:?} for {:?} is not a non-negative integer",
                row[0]
            );
        }
    }
}

#[test]
fn survey_revisions_are_registered_in_sources() {
    let survey = read("docs/pdk-models.md");
    let register = read("docs/sources.md");
    let rows = table_with_header(&survey, "Key");
    for row in &rows[1..] {
        for revision in tokens(&row[2]).filter(|token| is_revision(token)) {
            assert!(
                register.contains(revision),
                "{} revision {revision} is missing from docs/sources.md",
                row[0]
            );
        }
    }
}
