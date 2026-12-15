//! The contract between the tree and the two documents that describe it,
//! `docs/architecture.md` and `README.md`: the "What exists" table names
//! every workspace member and nothing the tree does not hold, the `docs/`
//! row covers every document under `docs/`, a planned document does not
//! exist yet, a planned path that is already in the tree is listed as
//! existing too, and the Documentation section of `README.md` links every
//! document under `docs/` and nothing the tree does not hold.
//!
//! `CONTRIBUTING.md` sends a new session to that document for what exists,
//! `AGENTS.md` to `README.md` for the plan, and their lists drifted while
//! crates and documents landed without them. So the tree is the reference
//! here and the documents follow it: a change that adds a workspace member, a
//! directory of the engine's own material or a document under `docs/`
//! updates `docs/architecture.md` and `README.md` in the same commit, and the
//! tests below fail until it does, each naming the row or the link to add.
//! These files belong to the repository, not to the crate: a packaged crate
//! carries this test without them, and the tests then skip.
//!
//! The documents are read as they are written, not as Markdown in general: a
//! path in the first column of a table is the text between its backticks, a
//! related document is a link in the "Related documents" section, a planned
//! document is a name in backticks on its "Planned" line, a subtree the
//! `docs/` row covers as a whole is named there in backticks with its slash,
//! and a document of the README is a link in its "Documentation" section
//! whose target starts with `docs/`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const ARCHITECTURE: &str = "docs/architecture.md";
const README: &str = "README.md";
const THIS_DOCUMENT: &str = "architecture.md";
const DOCS: &str = "docs";
const MANIFEST: &str = "Cargo.toml";
const RELATED: &str = "Related documents";
const DOCUMENTATION: &str = "Documentation";
const WHAT_EXISTS: [&str; 2] = ["Path", "Contents"];
const PLANNED: [&str; 2] = ["Crate or directory", "Holds"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits inside the repository")
        .to_path_buf()
}

/// Whether the crate sits in a git checkout, which carries the repository's
/// files; a packaged crate does not.
fn in_checkout() -> bool {
    repo_root().join(".git").exists()
}

/// Reads a file at the repository root, or `None` outside a git checkout.
fn repo_file(relative: &str) -> Option<String> {
    if !in_checkout() {
        eprintln!("skipping: {relative} belongs to the repository, not the crate");
        return None;
    }
    let contents = fs::read_to_string(repo_root().join(relative))
        .unwrap_or_else(|error| panic!("failed to read {relative}: {error}"));
    Some(contents)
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

/// The first table in `text` whose header carries every one of
/// `header_parts`, as its header and its rows.
fn table(text: &str, header_parts: &[&str]) -> (Vec<String>, Vec<Vec<String>>) {
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if !line.trim_start().starts_with('|') {
            continue;
        }
        let header = cells(line);
        let wanted = header_parts
            .iter()
            .all(|part| header.iter().any(|cell| cell == part));
        if !wanted || !lines.get(index + 1).is_some_and(|next| is_separator(next)) {
            continue;
        }
        let rows: Vec<Vec<String>> = lines[index + 2..]
            .iter()
            .take_while(|line| line.trim_start().starts_with('|'))
            .map(|line| cells(line))
            .collect();
        assert!(
            !rows.is_empty(),
            "the table with header {header:?} has no rows"
        );
        return (header, rows);
    }
    panic!("no table with header parts {header_parts:?} in {ARCHITECTURE}")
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

/// The text between the backticks of `text`, in order.
fn code_spans(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The path a table cell names: the text between its backticks, without a
/// trailing slash, so that `capsaicin` and `capsaicin/` are the same path. A
/// cell with no backticks names none: a planned stage whose home is not
/// decided.
fn named_path(cell: &str) -> Option<String> {
    let spans = code_spans(cell);
    spans
        .first()
        .map(|path| path.trim_end_matches('/').to_string())
}

/// The path a row of the "What exists" table names, which every row does.
fn path_of(row: &[String]) -> String {
    named_path(&row[0]).unwrap_or_else(|| {
        panic!(
            "the first column names a path in backticks, not {:?}",
            row[0]
        )
    })
}

/// The `members` of the workspace manifest, read as written: quoted paths
/// between the brackets of `members = [`, on the line of the key or below it.
fn workspace_members(manifest: &str) -> Vec<String> {
    let lines: Vec<&str> = manifest.lines().map(str::trim).collect();
    let is_members = |line: &&str| {
        line.split_once('=')
            .is_some_and(|(key, _)| key.trim() == "members")
    };
    let start = lines
        .iter()
        .position(is_members)
        .unwrap_or_else(|| panic!("{MANIFEST} lists no members"));
    let closing = lines[start..]
        .iter()
        .position(|line| line.contains(']'))
        .unwrap_or_else(|| panic!("{MANIFEST}: the members list does not close"));
    let list = lines[start..=start + closing].join(" ");
    let open = list
        .find('[')
        .unwrap_or_else(|| panic!("{MANIFEST}: the members list does not open"));
    let close = open + list[open..].find(']').expect("the closing bracket");
    list[open + 1..close]
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.strip_prefix('"')
                .and_then(|item| item.strip_suffix('"'))
                .unwrap_or_else(|| {
                    panic!("{MANIFEST} lists {item} among its members; only quoted paths are read")
                })
                .to_string()
        })
        .collect()
}

/// The lines of the section headed `## {title}` of `document`, up to the next
/// heading of the same depth or the end of the document.
fn section<'a>(text: &'a str, document: &str, title: &str) -> Vec<&'a str> {
    let lines: Vec<&str> = text.lines().collect();
    let heading = format!("## {title}");
    let start = lines
        .iter()
        .position(|line| line.trim() == heading)
        .unwrap_or_else(|| panic!("no {heading} heading in {document}"));
    lines[start + 1..]
        .iter()
        .copied()
        .take_while(|line| !line.starts_with("## "))
        .collect()
}

/// The targets of the Markdown links among the lines, each without its
/// `#fragment`, so that a link names a file and an anchor names nothing.
fn link_targets(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.split("](").skip(1))
        .map(|rest| rest.split(')').next().unwrap_or_default())
        .map(|target| target.split('#').next().unwrap_or_default())
        .map(str::trim)
        .filter(|target| !target.is_empty())
        .map(str::to_string)
        .collect()
}

/// The documents the lines link, as paths under `docs/`. A link out of
/// `docs/` names no document under it.
fn linked_documents(lines: &[&str]) -> Vec<PathBuf> {
    link_targets(lines)
        .into_iter()
        .filter(|target| !target.starts_with("../"))
        .map(|target| PathBuf::from(target.trim_start_matches("./")))
        .collect()
}

/// The first component of `path`, a path under `docs/`: what a link names to
/// cover it. A document directly under `docs/` is covered by a link to itself
/// alone, and a document below a subtree by any link into that subtree.
fn top_level_name(path: &Path) -> String {
    path.components()
        .next()
        .expect("a path with components")
        .as_os_str()
        .to_string_lossy()
        .into_owned()
}

/// What the lines' links cover under `docs/`, for a document at the
/// repository root, where a link to a document there starts with `docs/`.
fn covered_under_docs(lines: &[&str]) -> Vec<String> {
    link_targets(lines)
        .into_iter()
        .filter_map(|target| target.strip_prefix("docs/").map(str::to_string))
        .filter(|rest| !rest.is_empty())
        .map(|rest| top_level_name(Path::new(&rest)))
        .collect()
}

/// The documents named on the "Planned" line among the lines: a list item
/// that may wrap onto the lines below it.
fn planned_documents(lines: &[&str]) -> Vec<String> {
    let Some(start) = lines
        .iter()
        .position(|line| line.trim_start().starts_with("- Planned:"))
    else {
        return Vec::new();
    };
    let mut item = String::new();
    for line in &lines[start..] {
        let trimmed = line.trim();
        if !item.is_empty()
            && (trimmed.is_empty() || trimmed.starts_with("- ") || trimmed.starts_with('#'))
        {
            break;
        }
        item.push_str(trimmed);
        item.push(' ');
    }
    code_spans(&item)
        .into_iter()
        .filter(|span| span.ends_with(".md"))
        .collect()
}

/// Every Markdown file under `dir`, as its path relative to `dir`, sorted.
fn markdown_files_under(dir: &Path) -> Vec<PathBuf> {
    fn visit(dir: &Path, root: &Path, paths: &mut Vec<PathBuf>) {
        let entries = fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", dir.display()));
        for entry in entries {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                visit(&path, root, paths);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                paths.push(
                    path.strip_prefix(root)
                        .expect("the path is under the directory")
                        .to_path_buf(),
                );
            }
        }
    }
    let mut paths = Vec::new();
    visit(dir, dir, &mut paths);
    paths.sort();
    paths
}

#[test]
fn the_members_list_is_read_from_one_line_or_several() {
    let one_line = "[workspace]\nmembers = [\"capsaicin\", \"capsaicin-diff\"]\n";
    let several = "[workspace]\nmembers = [\n    \"capsaicin\",\n    \"capsaicin-diff\",\n]\n";
    assert_eq!(workspace_members(one_line), ["capsaicin", "capsaicin-diff"]);
    assert_eq!(workspace_members(several), ["capsaicin", "capsaicin-diff"]);
}

#[test]
fn a_planned_line_is_read_across_its_wrapped_lines() {
    let related = [
        "- [`sweeps.md`](sweeps.md): the sweep job model.",
        "- Planned: `solver.md` (#15) and",
        "  `models.md` (#19).",
        "",
        "After the list: `elsewhere.md`.",
    ];
    assert_eq!(planned_documents(&related), ["solver.md", "models.md"]);
    assert_eq!(link_targets(&related), ["sweeps.md"]);
    assert_eq!(
        linked_documents(&related),
        [PathBuf::from("sweeps.md")],
        "a name in backticks is not a link"
    );
}

#[test]
fn a_link_into_a_subtree_covers_its_documents() {
    let documentation = [
        "- [`docs/mna.md`](docs/mna.md): the MNA formulation.",
        "- [`docs/specs/`](docs/specs/README.md): the specifications, and",
        "  the note on [`docs/benchmarks.md`](docs/benchmarks.md#results).",
        "- [`CONTRIBUTING.md`](CONTRIBUTING.md): the rules.",
    ];
    assert_eq!(
        covered_under_docs(&documentation),
        ["mna.md", "specs", "benchmarks.md"],
        "a link out of docs/ covers nothing under it"
    );
    assert_eq!(top_level_name(Path::new("specs/README.md")), "specs");
}

#[test]
fn a_cell_without_backticks_names_no_path() {
    assert_eq!(named_path("`capsaicin/`").as_deref(), Some("capsaicin"));
    assert_eq!(named_path("undecided"), None);
}

#[test]
fn what_exists_names_every_workspace_member() {
    let (Some(manifest), Some(architecture)) = (repo_file(MANIFEST), repo_file(ARCHITECTURE))
    else {
        return;
    };
    let (_, rows) = table(&architecture, &WHAT_EXISTS);
    let named: Vec<String> = rows.iter().map(|row| path_of(row)).collect();
    let unlisted: Vec<String> = workspace_members(&manifest)
        .into_iter()
        .filter(|member| !named.contains(member))
        .collect();
    assert!(
        unlisted.is_empty(),
        "workspace members without a row in the What exists table of {ARCHITECTURE}: {unlisted:?}"
    );
}

#[test]
fn what_exists_names_only_what_the_tree_holds() {
    let Some(architecture) = repo_file(ARCHITECTURE) else {
        return;
    };
    let (_, rows) = table(&architecture, &WHAT_EXISTS);
    let absent: Vec<String> = rows
        .iter()
        .map(|row| path_of(row))
        .filter(|path| !repo_root().join(path).exists())
        .collect();
    assert!(
        absent.is_empty(),
        "the What exists table in {ARCHITECTURE} names paths the tree does not hold: {absent:?}"
    );
}

#[test]
fn every_planned_path_in_the_tree_is_in_what_exists() {
    let Some(architecture) = repo_file(ARCHITECTURE) else {
        return;
    };
    let (_, what_exists) = table(&architecture, &WHAT_EXISTS);
    let named: Vec<String> = what_exists.iter().map(|row| path_of(row)).collect();
    let (_, planned) = table(&architecture, &PLANNED);
    let only_planned: Vec<String> = planned
        .iter()
        .filter_map(|row| named_path(&row[0]))
        .filter(|path| repo_root().join(path).exists())
        .filter(|path| !named.contains(path))
        .collect();
    assert!(
        only_planned.is_empty(),
        "in the tree but named only by the Planned table in {ARCHITECTURE}, so each needs a What exists row: {only_planned:?}"
    );
}

#[test]
fn every_related_document_exists() {
    let Some(architecture) = repo_file(ARCHITECTURE) else {
        return;
    };
    let docs = repo_root().join(DOCS);
    let dangling: Vec<String> = link_targets(&section(&architecture, ARCHITECTURE, RELATED))
        .into_iter()
        .filter(|target| !target.contains("://"))
        .filter(|target| !docs.join(target).exists())
        .collect();
    assert!(
        dangling.is_empty(),
        "{RELATED} in {ARCHITECTURE} links what is not under {DOCS}/: {dangling:?}"
    );
}

#[test]
fn every_document_in_docs_is_a_related_document() {
    let Some(architecture) = repo_file(ARCHITECTURE) else {
        return;
    };
    let linked = linked_documents(&section(&architecture, ARCHITECTURE, RELATED));
    let unlinked: Vec<String> = markdown_files_under(&repo_root().join(DOCS))
        .into_iter()
        .filter(|path| path.components().count() == 1 && path.as_path() != Path::new(THIS_DOCUMENT))
        .filter(|path| !linked.contains(path))
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        unlinked.is_empty(),
        "under {DOCS}/ but not linked by {RELATED} in {ARCHITECTURE}: {unlinked:?}"
    );
}

#[test]
fn every_subtree_under_docs_is_named_in_the_docs_row() {
    let Some(architecture) = repo_file(ARCHITECTURE) else {
        return;
    };
    let (header, rows) = table(&architecture, &WHAT_EXISTS);
    let docs_row = rows
        .iter()
        .find(|row| path_of(row) == DOCS)
        .unwrap_or_else(|| panic!("the What exists table has no `{DOCS}/` row"));
    let named = code_spans(column(&header, docs_row, "Contents"));
    let subtrees: BTreeSet<String> = markdown_files_under(&repo_root().join(DOCS))
        .into_iter()
        .filter(|path| path.components().count() > 1)
        .map(|path| {
            let first = path.components().next().expect("a path with components");
            format!("{}/", first.as_os_str().to_string_lossy())
        })
        .collect();
    let unnamed: Vec<String> = subtrees
        .into_iter()
        .filter(|subtree| !named.contains(subtree))
        .collect();
    assert!(
        unnamed.is_empty(),
        "under {DOCS}/ but not named by the `{DOCS}/` row of the What exists table in {ARCHITECTURE}: {unnamed:?}"
    );
}

#[test]
fn planned_documents_do_not_exist_yet() {
    let Some(architecture) = repo_file(ARCHITECTURE) else {
        return;
    };
    let docs = repo_root().join(DOCS);
    let landed: Vec<String> = planned_documents(&section(&architecture, ARCHITECTURE, RELATED))
        .into_iter()
        .filter(|name| docs.join(name).exists())
        .collect();
    assert!(
        landed.is_empty(),
        "planned in {ARCHITECTURE} but already under {DOCS}/, so each needs a link as a related document: {landed:?}"
    );
}

#[test]
fn every_document_in_docs_is_linked_by_the_readme() {
    let Some(readme) = repo_file(README) else {
        return;
    };
    let linked = covered_under_docs(&section(&readme, README, DOCUMENTATION));
    let unlinked: Vec<String> = markdown_files_under(&repo_root().join(DOCS))
        .into_iter()
        .filter(|path| !linked.contains(&top_level_name(path)))
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        unlinked.is_empty(),
        "under {DOCS}/ but not linked by {DOCUMENTATION} in {README}: {unlinked:?}"
    );
}

#[test]
fn every_link_in_the_readme_documentation_exists() {
    let Some(readme) = repo_file(README) else {
        return;
    };
    let root = repo_root();
    let dangling: Vec<String> = link_targets(&section(&readme, README, DOCUMENTATION))
        .into_iter()
        .filter(|target| !target.contains("://"))
        .filter(|target| !root.join(target).exists())
        .collect();
    assert!(
        dangling.is_empty(),
        "{DOCUMENTATION} in {README} links what the tree does not hold: {dangling:?}"
    );
}
