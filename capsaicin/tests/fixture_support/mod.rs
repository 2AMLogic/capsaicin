//! The fixture-loading rules the bipolar and diode oracle suites share, so
//! that both read the same syntax the same way.

use std::fmt::Display;
use std::path::{Path, PathBuf};

use capsaicin_modelcard::{Library, LibraryBuilder};

/// The logical lines of a card file: comments dropped, `+` lines joined.
pub fn lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.split(" $").next().unwrap().trim();
        if line.is_empty() || line.starts_with('*') || line.starts_with('$') {
            continue;
        }
        match (line.strip_prefix('+'), lines.last_mut()) {
            (Some(rest), Some(last)) => {
                last.push(' ');
                last.push_str(rest);
            }
            _ => lines.push(line.to_owned()),
        }
    }
    lines
}

/// `$CAPSAICIN_PDK_<ID>/rest` with the variable read, or the variable's name
/// when it is unset.
pub fn pdk_path(text: &str) -> Result<PathBuf, String> {
    let text = text.trim_matches('"');
    let rest = text.strip_prefix('$').expect("a $CAPSAICIN_PDK_ path");
    let (variable, rest) = rest.split_once('/').expect("a path under the variable");
    match std::env::var_os(variable) {
        Some(root) => Ok(Path::new(&root).join(rest)),
        None => Err(variable.to_owned()),
    }
}

/// The library of a deck's `.include` (no section) and `.lib` files, added
/// in order; `None` when the deck names none. A load failure reports `deck`.
pub fn library(files: &[(PathBuf, Option<String>)], deck: impl Display) -> Option<Library> {
    (!files.is_empty()).then(|| {
        files
            .iter()
            .fold(
                LibraryBuilder::new(),
                |builder, (file, section)| match section {
                    Some(section) => builder.lib_section(file, section.clone()),
                    None => builder.include(file),
                },
            )
            .load()
            .unwrap_or_else(|e| panic!("{deck}: {e}"))
    })
}
