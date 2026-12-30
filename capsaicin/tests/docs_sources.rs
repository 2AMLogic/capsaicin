use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod docs_table;
use docs_table::{column, tables_with_header};

const REGISTER: &str = "docs/sources.md";
const PAGE: &str = "docs/bsim4.md";
const CORPUS_README: &str = "corpus/README.md";
const MANIFEST: &str = "corpus/manifest.toml";
const SKY130_ROOT: &str = "CAPSAICIN_BSIM4_SKY130_ROOT";
const GF180MCU_ROOT: &str = "CAPSAICIN_BSIM4_GF180MCU_ROOT";
const PINNED_DOCS: [&str; 7] = [
    PAGE,
    "docs/modelcard.md",
    "docs/models.md",
    "docs/monte-carlo.md",
    "docs/pdk-models.md",
    REGISTER,
    CORPUS_README,
];
const INSTALL_SKY130: &str = "403964dc7f9cca5ec1a8cc7b4f2a6f532b781676";
const INSTALL_MARKERS: [&str; 4] = ["open_pdks", "sky130A", "pdks", "install"];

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

fn first_table(text: &str, header_parts: &[&str]) -> (Vec<String>, Vec<Vec<String>>) {
    tables_with_header(text, header_parts)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no table with header parts {header_parts:?}"))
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

/// Distinct subcircuits called by a four-port RF oracle fixture. Several
/// biases, AC drives or finger counts can all call the same subcircuit.
fn rf_core_calls(deck: &str) -> BTreeSet<String> {
    deck.lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with(['x', 'X']))
        .map(|line| {
            line.split_whitespace()
                .nth(5)
                .expect("an RF call has four ports and a subcircuit name")
                .to_ascii_lowercase()
        })
        .collect()
}

#[test]
fn rf_core_inventory_counts_the_subcircuits_in_the_dc_and_ac_decks() {
    let Some(page) = read_doc(PAGE) else {
        return;
    };
    let directory = repo_root().join("capsaicin/tests/bsim4_decks");
    let ac = fs::read_to_string(directory.join("charge_ac/rf_sky130.sp")).unwrap();
    let mut remaining = rf_core_calls(&ac);
    let (header, calls) = first_table(&page, &["Points", "Core", "`nf`"]);
    let documented: BTreeSet<_> = calls
        .iter()
        .map(|row| {
            let core = column(&header, row, "Core").trim_matches('`');
            format!("sky130_fd_pr__{core}").to_ascii_lowercase()
        })
        .collect();
    assert_eq!(
        documented, remaining,
        "RF subcircuits listed in the AC sample"
    );

    let (header, rows) = first_table(
        &page,
        &["RF device", "DC core subcircuits", "AC core subcircuits"],
    );
    for row in rows {
        let device = column(&header, &row, "RF device").trim_matches('`');
        let dc = fs::read_to_string(directory.join(format!("pinned_sky130_{device}.sp"))).unwrap();
        let cores = rf_core_calls(&dc);
        let sampled = cores.intersection(&remaining).count();
        assert_eq!(
            column(&header, &row, "DC core subcircuits"),
            cores.len().to_string(),
            "{device}"
        );
        assert_eq!(
            column(&header, &row, "AC core subcircuits"),
            sampled.to_string(),
            "{device}"
        );
        remaining.retain(|core| !cores.contains(core));
    }
    assert!(
        remaining.is_empty(),
        "undocumented RF AC cores: {remaining:?}"
    );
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

fn selector_roots() -> Option<(String, String)> {
    let set = |name: &str| env::var(name).ok().filter(|value| !value.is_empty());
    let sky130 = set(SKY130_ROOT).or_else(|| {
        set("CAPSAICIN_PDK_SKY130").map(|root| format!("{root}/models,{root}/cells"))
    })?;
    let gf180mcu = set(GF180MCU_ROOT).or_else(|| set("CAPSAICIN_PDK_GF180MCU"))?;
    Some((sky130, gf180mcu))
}

#[test]
fn selector_extractor_reproduces_the_committed_table() {
    let Some((sky130_roots, gf180mcu_root)) = selector_roots() else {
        eprintln!(
            "skipping: neither {SKY130_ROOT} and {GF180MCU_ROOT} nor CAPSAICIN_PDK_SKY130 and CAPSAICIN_PDK_GF180MCU are set"
        );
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

fn sky130_pin(manifest: &str) -> Option<String> {
    let mut in_source = false;
    let mut id = String::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_source = line == "[[source]]";
            id.clear();
        } else if in_source {
            if let Some(value) = line.strip_prefix("id = ") {
                id = value.trim_matches('"').to_string();
            } else if id == "sky130_fd_pr" {
                if let Some(value) = line.strip_prefix("revision = ") {
                    return Some(value.trim_matches('"').to_string());
                }
            }
        }
    }
    None
}

fn blocks(text: &str) -> impl Iterator<Item = &str> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|block| !block.is_empty())
}

fn names_revision(block: &str, revision: &str) -> bool {
    let short = &revision[..8];
    block.match_indices(short).any(|(at, _)| {
        let joined = block[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_hexdigit());
        let rest = &block[at + short.len()..];
        let token_end = rest
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(rest.len());
        !joined && revision.starts_with(&block[at..at + short.len() + token_end])
    })
}

#[test]
fn the_sky130_pin_the_docs_name_is_the_manifest_s() {
    let (Some(manifest), Some(page), Some(readme)) =
        (read_doc(MANIFEST), read_doc(PAGE), read_doc(CORPUS_README))
    else {
        return;
    };
    let pin = sky130_pin(&manifest).expect("{MANIFEST} records a sky130_fd_pr source");
    let (header, rows) = first_table(&page, &["PDK", "Upstream", "Commit"]);
    let commit = rows
        .iter()
        .find(|row| column(&header, row, "PDK") == "sky130")
        .map(|row| column(&header, row, "Commit"))
        .unwrap_or_else(|| panic!("no sky130 row in the pin table of {PAGE}"));
    assert!(
        commit.contains(&format!("`{pin}`")),
        "{PAGE}: the pin table names {commit}; {MANIFEST} pins {pin}"
    );
    assert!(
        blocks(&page).any(|block| {
            block.contains("`corpus/manifest.toml`") && block.contains("single source of")
        }),
        "{PAGE} does not say that {MANIFEST} is the single source of the pin"
    );
    let (header, rows) = first_table(&readme, &["upstream", "revision"]);
    let revision = rows
        .iter()
        .find(|row| column(&header, row, "`source`") == "`sky130_fd_pr`")
        .map(|row| column(&header, row, "revision").trim_matches('`'))
        .unwrap_or_else(|| panic!("no sky130_fd_pr row in the source table of {CORPUS_README}"));
    assert!(
        pin.starts_with(revision),
        "{CORPUS_README}: the sky130_fd_pr source names {revision}; {MANIFEST} pins {pin}"
    );
}

#[test]
fn the_install_sky130_revision_is_only_named_as_the_install_s() {
    let mut named = 0;
    for doc in PINNED_DOCS {
        let Some(text) = read_doc(doc) else {
            // A source archive carries no docs: every read is None.
            return;
        };
        for block in blocks(&text).filter(|block| names_revision(block, INSTALL_SKY130)) {
            named += 1;
            let says_whose = INSTALL_MARKERS.iter().any(|marker| block.contains(marker));
            assert!(
                says_whose,
                "{doc} names the install's sky130 revision without saying it is the install's:\n{block}"
            );
        }
    }
    assert!(
        named > 0,
        "no doc names the install's sky130 revision; drop it from this test"
    );
}
