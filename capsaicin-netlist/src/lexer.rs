//! The netlist lexer: one source file becomes a flat token stream.
//!
//! The lexer handles the physical line structure of a SPICE deck so the
//! parser only sees whole statements:
//!
//! * a line whose first non-blank character is `*` is a comment;
//! * `$` or `;` starts a comment that runs to the end of the physical line;
//! * a line starting with `+` continues the previous statement; blank and
//!   comment-only lines between a statement and its continuation are
//!   transparent;
//! * `{...}` is captured as one [`TokenKind::Expr`] holding the text between
//!   the braces (nesting allowed), for the expression parser;
//! * every word is lowercased, because names in SPICE are case-insensitive.
//!
//! Each token carries the [`Span`] of the bytes it came from.

use crate::error::{Error, ErrorKind, Result};
use crate::source::{SourceFile, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A maximal run of characters that are neither ASCII whitespace nor
    /// delimiters, lowercased.
    Word(String),
    /// A double-quoted string without its quotes, case preserved.
    Str(String),
    /// The text between balanced braces `{...}`, without the braces and
    /// lowercased.
    Expr(String),
    Comma,
    LParen,
    RParen,
    Equal,
    /// End of a logical line: the statement boundary.
    Newline,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    /// A short human-readable rendering used in error messages.
    pub fn describe(&self) -> String {
        match &self.kind {
            TokenKind::Word(w) => format!("'{w}'"),
            TokenKind::Str(s) => format!("\"{s}\""),
            TokenKind::Expr(e) => format!("'{{{e}}}'"),
            TokenKind::Comma => "','".to_string(),
            TokenKind::LParen => "'('".to_string(),
            TokenKind::RParen => "')'".to_string(),
            TokenKind::Equal => "'='".to_string(),
            TokenKind::Newline => "end of line".to_string(),
            TokenKind::Eof => "end of file".to_string(),
        }
    }
}

/// Characters that always end a word.
const DELIMITERS: &[char] = &[',', '(', ')', '=', '{', '}', '$', ';', '"'];

/// Tokenizes `src`.
///
/// With `skip_first_line` the first physical line is not lexed: in a deck it
/// is the title, which the parser reads verbatim. Included files pass
/// `false`.
pub fn lex(src: &SourceFile, skip_first_line: bool) -> Result<Vec<Token>> {
    let text = src.text.as_str();
    let n = text.len();
    let mut tokens: Vec<Token> = Vec::new();
    let mut i = if skip_first_line {
        src.after_first_line()
    } else {
        0
    };
    let mut at_line_start = true;

    let err = |kind, start: usize, end: usize, msg: String| {
        Error::new(kind, Span::new(src.id, start, end), src, msg)
    };

    while i < n {
        let c = text[i..].chars().next().unwrap_or('\0');
        let line_start = at_line_start;
        at_line_start = false;
        match c {
            c if c.is_ascii_whitespace() && c != '\n' => {
                i += c.len_utf8();
                at_line_start = line_start;
            }
            '*' if line_start => {
                i = text[i..].find('\n').map_or(n, |k| i + k);
            }
            '+' if line_start => {
                return Err(err(
                    ErrorKind::UnexpectedContinuation,
                    i,
                    i + 1,
                    "continuation line with no statement to continue".to_string(),
                ));
            }
            '\n' => {
                let mut j = i + 1;
                let mut continuation = None;
                while j < n {
                    let line_end = text[j..].find('\n').map_or(n, |k| j + k);
                    let line = &text[j..line_end];
                    let first = line.trim_start_matches([' ', '\t', '\r']);
                    if first.is_empty()
                        || first.starts_with('*')
                        || first.starts_with('$')
                        || first.starts_with(';')
                    {
                        j = if line_end < n { line_end + 1 } else { n };
                        continue;
                    }
                    if first.starts_with('+') {
                        continuation = Some(j + (line.len() - first.len()) + 1);
                    }
                    break;
                }
                match continuation {
                    Some(after_plus) => {
                        let last_ended = tokens.last().is_none_or(|t| t.kind == TokenKind::Newline);
                        if last_ended {
                            return Err(err(
                                ErrorKind::UnexpectedContinuation,
                                after_plus - 1,
                                after_plus,
                                "continuation line with no statement to continue".to_string(),
                            ));
                        }
                        i = after_plus;
                    }
                    None => {
                        if !tokens.last().is_none_or(|t| t.kind == TokenKind::Newline) {
                            tokens.push(Token {
                                kind: TokenKind::Newline,
                                span: Span::new(src.id, i, i + 1),
                            });
                        }
                        i = j;
                        at_line_start = true;
                        continue;
                    }
                }
            }
            ',' => push(&mut tokens, src.id, TokenKind::Comma, i, i + 1, &mut i),
            '(' => push(&mut tokens, src.id, TokenKind::LParen, i, i + 1, &mut i),
            ')' => push(&mut tokens, src.id, TokenKind::RParen, i, i + 1, &mut i),
            '=' => push(&mut tokens, src.id, TokenKind::Equal, i, i + 1, &mut i),
            '{' => {
                let start = i;
                let mut depth = 0usize;
                let mut k = i;
                while k < n {
                    match text.as_bytes()[k] {
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    k += 1;
                }
                if k >= n {
                    return Err(err(
                        ErrorKind::UnclosedBrace,
                        start,
                        start + 1,
                        "'{' without a matching '}'".to_string(),
                    ));
                }
                tokens.push(Token {
                    kind: TokenKind::Expr(text[start + 1..k].to_lowercase()),
                    span: Span::new(src.id, start, k + 1),
                });
                i = k + 1;
            }
            '}' => {
                return Err(err(
                    ErrorKind::UnexpectedChar,
                    i,
                    i + 1,
                    "'}' without a matching '{'".to_string(),
                ));
            }
            '$' | ';' => {
                i = text[i..].find('\n').map_or(n, |k| i + k);
            }
            '"' => {
                let start = i;
                let rest = &text[start + 1..];
                match rest.find('"') {
                    Some(0) => {
                        return Err(err(
                            ErrorKind::UnexpectedToken,
                            start,
                            start + 2,
                            "empty quoted string".to_string(),
                        ));
                    }
                    Some(len) if !rest[..len].contains('\n') => {
                        tokens.push(Token {
                            kind: TokenKind::Str(rest[..len].to_string()),
                            span: Span::new(src.id, start, start + len + 2),
                        });
                        i = start + len + 2;
                    }
                    _ => {
                        return Err(err(
                            ErrorKind::UnterminatedQuote,
                            start,
                            start + 1,
                            "double quote without a closing quote on the same line".to_string(),
                        ));
                    }
                }
            }
            _ => {
                let start = i;
                while i < n {
                    let c = text[i..].chars().next().unwrap_or('\0');
                    if c.is_ascii_whitespace() || DELIMITERS.contains(&c) {
                        break;
                    }
                    i += c.len_utf8();
                }
                if i == start {
                    return Err(err(
                        ErrorKind::UnexpectedChar,
                        start,
                        start + c.len_utf8(),
                        "character that cannot start a token".to_string(),
                    ));
                }
                tokens.push(Token {
                    kind: TokenKind::Word(text[start..i].to_lowercase()),
                    span: Span::new(src.id, start, i),
                });
            }
        }
    }
    if !tokens.last().is_none_or(|t| t.kind == TokenKind::Newline) {
        tokens.push(Token {
            kind: TokenKind::Newline,
            span: Span::new(src.id, n, n),
        });
    }
    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(src.id, n, n),
    });
    Ok(tokens)
}

fn push(
    tokens: &mut Vec<Token>,
    file: crate::source::FileId,
    kind: TokenKind,
    start: usize,
    end: usize,
    i: &mut usize,
) {
    tokens.push(Token {
        kind,
        span: Span::new(file, start, end),
    });
    *i = end;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<TokenKind> {
        let src = SourceFile::new(0, "t.sp", text.to_string());
        lex(&src, false)
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    fn words(text: &str) -> Vec<String> {
        kinds(text)
            .into_iter()
            .map(|k| match k {
                TokenKind::Word(w) => w,
                TokenKind::Expr(e) => format!("{{{e}}}"),
                TokenKind::Newline => "\\n".to_string(),
                TokenKind::Eof => "<eof>".to_string(),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn splits_words_and_delimiters_and_lowercases() {
        assert_eq!(
            kinds("R1 1,2={A+B} \"X.SPV\"\n"),
            vec![
                TokenKind::Word("r1".into()),
                TokenKind::Word("1".into()),
                TokenKind::Comma,
                TokenKind::Word("2".into()),
                TokenKind::Equal,
                TokenKind::Expr("a+b".into()),
                TokenKind::Str("X.SPV".into()),
                TokenKind::Newline,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn title_line_is_skipped_on_request() {
        let src = SourceFile::new(0, "t.sp", "The Title\nR1 1 0 1k\n".to_string());
        let toks = lex(&src, true).unwrap();
        assert_eq!(toks[0].kind, TokenKind::Word("r1".into()));
        assert_eq!(toks[0].span, Span::new(0, 10, 12));
    }

    #[test]
    fn comments_are_dropped() {
        assert_eq!(
            words("* leading comment\nR1 1 0 1k $ trailing\nR2 1 0 1k ; other\n*last"),
            vec!["r1", "1", "0", "1k", "\\n", "r2", "1", "0", "1k", "\\n", "<eof>"]
        );
    }

    #[test]
    fn continuation_lines_join_and_blank_or_comment_lines_are_transparent() {
        assert_eq!(
            words("R1 1 0\n+ 1k\n* comment\n$ comment\n; comment\n\n+ 5%\nR2 1 0 2k\n"),
            vec!["r1", "1", "0", "1k", "5%", "\\n", "r2", "1", "0", "2k", "\\n", "<eof>"]
        );
    }

    #[test]
    fn blank_lines_do_not_produce_statements() {
        assert_eq!(
            words("R1 1 0 1k\n\n\n\nR2 1 0 1k\n\n"),
            vec!["r1", "1", "0", "1k", "\\n", "r2", "1", "0", "1k", "\\n", "<eof>"]
        );
    }

    #[test]
    fn braces_capture_nested_text_as_one_token() {
        assert_eq!(
            words("B1 1 0 {v(1)*{2+3}}\n"),
            vec!["b1", "1", "0", "{v(1)*{2+3}}", "\\n", "<eof>"]
        );
    }

    #[test]
    fn errors_carry_a_span() {
        let src = SourceFile::new(0, "t.sp", "R1 1 0 {1\n".to_string());
        let err = lex(&src, false).unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnclosedBrace);
        assert_eq!(
            err.to_string(),
            "t.sp:1:8: error[unclosed_brace]: '{' without a matching '}'"
        );

        let src = SourceFile::new(0, "t.sp", "+ 1k\n".to_string());
        let err = lex(&src, false).unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnexpectedContinuation);

        let src = SourceFile::new(0, "t.sp", "R1 } 0\n".to_string());
        let err = lex(&src, false).unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnexpectedChar);

        let src = SourceFile::new(0, "t.sp", ".include \"x\n".to_string());
        let err = lex(&src, false).unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnterminatedQuote);
    }

    #[test]
    fn last_statement_is_terminated_even_without_a_final_newline() {
        let src = SourceFile::new(7, "t.sp", "R1 1 0 1k".to_string());
        let toks = lex(&src, false).unwrap();
        assert_eq!(toks.last().unwrap().span, Span::new(7, 9, 9));
        assert_eq!(toks[toks.len() - 2].kind, TokenKind::Newline);
    }

    #[test]
    fn non_ascii_words_keep_their_characters() {
        assert_eq!(
            words("Ré1 1 0 1k\n"),
            vec!["ré1", "1", "0", "1k", "\\n", "<eof>"]
        );
    }

    #[test]
    fn colon_and_dot_stay_inside_words() {
        assert_eq!(
            words(".subckt a b param: x=1\n"),
            vec![".subckt", "a", "b", "param:", "x", "Equal", "1", "\\n", "<eof>"]
        );
    }

    #[test]
    fn crlf_line_endings_are_handled() {
        assert_eq!(
            words("R1 1 0 1k\r\n+ 2k\r\n"),
            vec!["r1", "1", "0", "1k", "2k", "\\n", "<eof>"]
        );
    }

    #[test]
    fn token_spans_slice_back_to_their_text() {
        let src = SourceFile::new(0, "t.sp", "R1 1 0 {2 * 3} \"a b\"\n".to_string());
        for t in lex(&src, false).unwrap() {
            let raw = &src.text[t.span.start as usize..t.span.end as usize];
            match &t.kind {
                TokenKind::Word(w) => assert_eq!(raw.to_lowercase(), *w),
                TokenKind::Expr(e) => assert_eq!(raw, format!("{{{e}}}")),
                TokenKind::Str(s) => assert_eq!(raw, format!("\"{s}\"")),
                _ => {}
            }
        }
        let src = SourceFile::new(0, "t.sp", "x{a+b}y\n".to_string());
        let toks = lex(&src, false).unwrap();
        assert_eq!(toks[1].span, Span::new(0, 1, 6));
        assert_eq!(toks[2].span, Span::new(0, 6, 7));
    }
}
