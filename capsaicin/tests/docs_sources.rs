use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const REGISTER: &str = "docs/sources.md";
const PAGE: &str = "docs/bsim4.md";
const SKY130_ROOT: &str = "CAPSAICIN_BSIM4_SKY130_ROOT";
const GF180MCU_ROOT: &str = "CAPSAICIN_BSIM4_GF180MCU_ROOT";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn read_doc(relative: &str) -> Option<String> {
    let root = repo_root();
    if !root.join(".git").exists() {
        eprintln!("skipping: {relative} belongs to the repository, not the crate");
        return None;
    }
    let path = root.join(relative);
    Some(fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())))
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
    let row = cells(line);
    !row.is_empty()
        && row
            .iter()
            .all(|cell| cell.trim_start_matches(':').trim_end_matches(':') == "---")
}

fn tables_with_header(text: &str, header_parts: &[&str]) -> Vec<(Vec<String>, Vec<Vec<String>>)> {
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

fn first_table(text: &str, header_parts: &[&str]) -> (Vec<String>, Vec<Vec<String>>) {
    tables_with_header(text, header_parts)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no table with header parts {header_parts:?}"))
}

fn column<'a>(header: &'a [String], row: &'a [String], name: &str) -> &'a str {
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

fn manual_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("BSIM4.") {
        let candidate = &rest[start + "BSIM4.".len()..];
        let mut numbers = 1;
        let mut length = 0;
        let mut chars = candidate.chars().peekable();
        while let Some(&character) = chars.peek() {
            if character.is_ascii_digit() {
                length += character.len_utf8();
                chars.next();
            } else if character == '.' {
                let mut lookahead = chars.clone();
                lookahead.next();
                if lookahead.peek().is_some_and(|next| next.is_ascii_digit()) {
                    length += 1;
                    chars.next();
                    numbers += 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        if numbers >= 2 {
            tokens.push(format!("BSIM4.{}", &candidate[..length]));
        }
        rest = &candidate[length.min(candidate.len())..];
    }
    tokens
}

fn is_iso_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .all(|byte| byte.is_ascii_digit() || *byte == b'-')
    {
        return false;
    }
    let month: u32 = text[5..7].parse().unwrap();
    let day: u32 = text[8..10].parse().unwrap();
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

#[test]
fn register_rows_carry_licence_date_and_access() {
    let Some(register) = read_doc(REGISTER) else {
        return;
    };
    let tables = tables_with_header(&register, &["Source", "Licence", "Date read", "Access"]);
    assert!(!tables.is_empty(), "{REGISTER} has no register table");
    for (header, rows) in &tables {
        for row in rows {
            let source = column(header, row, "Source");
            let licence = column(header, row, "Licence");
            let date = column(header, row, "Date read");
            let access = column(header, row, "Access");
            assert!(!source.is_empty(), "row without a source: {row:?}");
            assert!(
                !licence.is_empty() && licence != "—",
                "{source}: licence missing ({licence:?})"
            );
            assert!(
                is_iso_date(date),
                "{source}: date {date:?} is not YYYY-MM-DD"
            );
            assert!(
                !access.is_empty() && access != "—",
                "{source}: access verdict missing ({access:?})"
            );
        }
    }
}

#[test]
fn every_manual_the_bsim4_page_cites_is_registered() {
    let (Some(page), Some(register)) = (read_doc(PAGE), read_doc(REGISTER)) else {
        return;
    };
    let (header, rows) = first_table(&page, &["PDK", "Manual"]);
    let tables = tables_with_header(&register, &["Source", "Licence", "Date read", "Access"]);
    assert!(!tables.is_empty(), "{REGISTER} has no register table");
    for row in &rows {
        for token in manual_tokens(column(&header, row, "Manual")) {
            let registered = tables.iter().any(|(register_header, register_rows)| {
                register_rows.iter().any(|register_row| {
                    column(register_header, register_row, "Source").contains(&token)
                })
            });
            assert!(
                registered,
                "{token} is named as a manual to read but has no row in {REGISTER}"
            );
        }
    }
}

#[test]
fn selector_table_covers_every_declared_version() {
    let Some(page) = read_doc(PAGE) else {
        return;
    };
    let (versions_header, versions) = first_table(&page, &["PDK", "Manual", "`version`"]);
    let selector_tables = tables_with_header(&page, &["PDK", "`mobmod`", "`version`"]);
    assert!(
        selector_tables.len() >= 2,
        "expected one generated selector table per PDK, found {}",
        selector_tables.len()
    );
    for row in &versions {
        let pdk = column(&versions_header, row, "PDK");
        let version = column(&versions_header, row, "`version`");
        let covered = selector_tables.iter().any(|(header, rows)| {
            rows.iter().any(|selector_row| {
                column(header, selector_row, "PDK") == pdk
                    && column(header, selector_row, "`version`") == version
            })
        });
        assert!(
            covered,
            "{pdk} declares `version` = {version} but no selector table has a row for it"
        );
    }
}

fn python3() -> Option<PathBuf> {
    let output = Command::new("python3").arg("--version").output().ok()?;
    output.status.success().then(|| PathBuf::from("python3"))
}

#[test]
fn selector_extractor_self_test() {
    let Some(python) = python3() else {
        eprintln!("skipping: python3 not found, so the selector extractor was not exercised");
        return;
    };
    let output = Command::new(python)
        .arg(
            repo_root()
                .join("scripts")
                .join("tests")
                .join("test_bsim4_selectors.py"),
        )
        .output()
        .expect("failed to run the selector extractor self-test");
    assert!(
        output.status.success(),
        "selector extractor self-test failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn selector_extractor_reproduces_the_committed_table() {
    let (Ok(sky130_roots), Ok(gf180mcu_root)) = (env::var(SKY130_ROOT), env::var(GF180MCU_ROOT))
    else {
        eprintln!("skipping: {SKY130_ROOT} and {GF180MCU_ROOT} do not both name a pinned checkout");
        return;
    };
    let python = python3().expect("the PDK roots are set but python3 is missing");
    let output = Command::new(python)
        .arg(repo_root().join("scripts").join("bsim4_selectors.py"))
        .arg("--check")
        .arg(repo_root().join(PAGE))
        .arg("--pdk")
        .arg(format!("sky130={sky130_roots}"))
        .arg("--pdk")
        .arg(format!("gf180mcu={gf180mcu_root}"))
        .output()
        .expect("failed to run the selector extractor");
    assert!(
        output.status.success(),
        "committed selector table differs from the pinned model cards:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
