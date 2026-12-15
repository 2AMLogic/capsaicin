//! Reading a SPICE file into logical statements.
//!
//! A statement is one physical line plus every continuation line that
//! follows it: a line whose first non-blank character is `+`. Comment lines
//! (first non-blank character `*`) and blank lines are dropped wherever they
//! appear, including between a statement and its continuation. A `$` or `;`
//! outside quotes ends its own physical line as a comment, so that a
//! continuation line may carry one and the statement still continues.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use crate::error::{Error, Location};

/// One logical statement and the physical line it starts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Statement {
    pub text: String,
    pub line: usize,
}

/// Reads `path` and joins its continuation lines.
pub(crate) fn read_statements(path: &Arc<Path>) -> Result<Vec<Statement>, Error> {
    let bytes = fs::read(path).map_err(|e| Error::io(e, path))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut statements: Vec<Statement> = Vec::new();
    let mut current: Option<Statement> = None;
    for (index, raw) in text.split('\n').enumerate() {
        let line = index + 1;
        let trimmed = raw.trim_end_matches('\r').trim();
        if trimmed.is_empty() || trimmed.starts_with('*') {
            continue;
        }
        // Per physical line: a `;` comment ends one continuation line, and
        // the statement goes on with the next.
        let trimmed = strip_inline_comment(trimmed).trim_end();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('+') {
            match current.as_mut() {
                Some(statement) => {
                    statement.text.push(' ');
                    statement.text.push_str(rest.trim());
                }
                None => {
                    return Err(Error::new("continuation line without a statement")
                        .at(Location::new(path, line, 1)));
                }
            }
            continue;
        }
        flush(&mut current, &mut statements);
        current = Some(Statement {
            text: trimmed.to_owned(),
            line,
        });
    }
    flush(&mut current, &mut statements);
    Ok(statements)
}

fn flush(current: &mut Option<Statement>, statements: &mut Vec<Statement>) {
    if let Some(statement) = current.take() {
        statements.push(statement);
    }
}

/// Cuts `text` at the first `$` or `;` that is outside quotes.
fn strip_inline_comment(text: &str) -> &str {
    let mut quote: Option<char> = None;
    for (index, c) in text.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None => match c {
                '"' | '\'' => quote = Some(c),
                '$' | ';' => return text[..index].trim_end(),
                _ => {}
            },
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(tag: &str) -> Arc<Path> {
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-modelcard-text-{}-{tag}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        Arc::from(dir)
    }

    fn statements(dir: &Arc<Path>, name: &str, text: &str) -> Vec<Statement> {
        let path = Arc::from(dir.join(name));
        fs::write(&*path, text).unwrap();
        read_statements(&path).unwrap()
    }

    #[test]
    fn joins_continuations_and_drops_comments() {
        let dir = scratch_dir("join");
        let found = statements(
            &dir,
            "deck.spice",
            "* title\n\
             .model m.0 nmos\n\
             * a comment inside a card\n\
             + lmin = 1e-7 lmax = 2e-7\n\
             \n\
             + level = 54 $ trailing note\n\
             .ends\r\n",
        );
        let _ = fs::remove_dir_all(&*dir);
        let texts: Vec<&str> = found.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                ".model m.0 nmos lmin = 1e-7 lmax = 2e-7 level = 54",
                ".ends"
            ],
            "continuations join the card; the inline comment is dropped"
        );
        assert_eq!(found[0].line, 2);
        assert_eq!(found[1].line, 7);
    }

    #[test]
    fn a_semicolon_comment_ends_only_its_line() {
        let dir = scratch_dir("semicolon");
        let found = statements(
            &dir,
            "nonfet.spice",
            ".param\n+ a=1 ; Units: farad\n* a comment between continuations\n+ b=2 ; Units: volt\n+ c=3\n",
        );
        let _ = fs::remove_dir_all(&*dir);
        assert_eq!(
            found[0].text, ".param a=1 b=2 c=3",
            "the statement continues past a line's comment"
        );
    }

    #[test]
    fn keeps_dollar_and_semicolon_inside_quotes() {
        assert_eq!(
            strip_inline_comment("x 1 2 sub p='a;b' $ note"),
            "x 1 2 sub p='a;b'"
        );
        assert_eq!(
            strip_inline_comment(".include \"a$b.spice\""),
            ".include \"a$b.spice\""
        );
        assert_eq!(strip_inline_comment(".param a=1;b=2"), ".param a=1");
    }

    #[test]
    fn a_continuation_without_a_statement_is_an_error() {
        let dir = scratch_dir("orphan");
        let path = Arc::from(dir.join("orphan.spice"));
        fs::write(&*path, "+ a=1\n").unwrap();
        let err = read_statements(&path).unwrap_err();
        let _ = fs::remove_dir_all(&*dir);
        assert_eq!(
            err.to_string(),
            format!(
                "{}:1:1: continuation line without a statement",
                path.display()
            )
        );
    }
}
