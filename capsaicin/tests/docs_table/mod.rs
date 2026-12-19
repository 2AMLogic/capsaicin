//! The Markdown table reader shared by the tests that read the documents
//! under `docs/`, which read them as they are written, not as Markdown in
//! general. A table is a header line, a separator row and the rows below
//! it, and it ends at the first line that does not start with a pipe. A
//! cell is the text between two pipes, trimmed, and every cell of a
//! separator row is three dashes, with or without colons at either end.

#![allow(dead_code)]

pub fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

pub fn is_separator(line: &str) -> bool {
    let row = cells(line);
    !row.is_empty()
        && row
            .iter()
            .all(|cell| cell.trim_start_matches(':').trim_end_matches(':') == "---")
}

pub fn tables_with_header(
    text: &str,
    header_parts: &[&str],
) -> Vec<(Vec<String>, Vec<Vec<String>>)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut tables = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if !line.trim_start().starts_with('|') {
            index += 1;
            continue;
        }
        let header = cells(line);
        let wanted = header_parts
            .iter()
            .all(|part| header.iter().any(|cell| cell == part));
        let separator = lines.get(index + 1).is_some_and(|next| is_separator(next));
        if !wanted || !separator {
            index += 1;
            continue;
        }
        let mut rows = Vec::new();
        for row in lines.iter().skip(index + 2) {
            let trimmed = row.trim();
            if !trimmed.starts_with('|') {
                break;
            }
            rows.push(cells(row));
        }
        assert!(!rows.is_empty(), "table with header {header:?} has no rows");
        index += 2 + rows.len();
        tables.push((header, rows));
    }
    tables
}

pub fn column<'a>(header: &'a [String], row: &'a [String], name: &str) -> &'a str {
    let index = header
        .iter()
        .position(|cell| cell == name)
        .unwrap_or_else(|| panic!("no column {name:?} in {header:?}"));
    assert_eq!(
        row.len(),
        header.len(),
        "row {row:?} does not match header {header:?}"
    );
    row[index].as_str()
}
