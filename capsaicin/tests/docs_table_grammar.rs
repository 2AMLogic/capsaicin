//! The grammar of the Markdown table reader the docs tests share,
//! `docs_table/mod.rs`, on fixtures of its own: which rows are a separator,
//! what a table needs below its separator, and the width a row must have to
//! give a column. The documents under `docs/` are the reader's other
//! exercise, and they change for their own reasons; these cases hold it to
//! the grammar its doc comment states, where a change to the reader is made.

mod docs_table;
use docs_table::{column, is_separator, tables_with_header};

#[test]
fn a_separator_row_takes_colons_at_either_end() {
    assert!(is_separator("| :--- | ---: | :---: |"));
}

#[test]
fn a_run_of_four_dashes_is_not_a_separator() {
    assert!(!is_separator("|----|----|"));
}

#[test]
#[should_panic(expected = "does not match header")]
fn a_row_shorter_than_its_header_does_not_give_a_column() {
    let header = ["Path", "Contents"].map(String::from);
    let row = ["capsaicin"].map(String::from);
    column(&header, &row, "Path");
}

#[test]
fn a_header_followed_by_a_data_row_is_not_a_table() {
    let text = "| Path | Contents |\n| `capsaicin` | the engine |\n";
    let tables = tables_with_header(text, &["Path", "Contents"]);
    assert!(tables.is_empty(), "{tables:?}");
}

#[test]
#[should_panic(expected = "has no rows")]
fn a_header_and_a_separator_with_no_rows_is_rejected() {
    tables_with_header(
        "| Path | Contents |\n| --- | --- |\n",
        &["Path", "Contents"],
    );
}
