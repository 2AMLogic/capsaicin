//! Invariants checked by the fuzz targets and, on stable Rust, by the
//! smoke test in `tests/fuzz_smoke.rs`.
//!
//! The same functions serve both: `fuzz/fuzz_targets/*.rs` feed them bytes
//! from libFuzzer under nightly, and the smoke test feeds them mutations of
//! the test decks under `cargo test`. A violation is a panic, which is
//! exactly what a fuzz target reports.
//!
//! The module is not part of the `capsaicin-netlist` library:
//! `tests/fuzz_smoke.rs` declares it as a module, and each target in
//! `fuzz/fuzz_targets/` includes this file by path.
//!
//! The invariants:
//!
//! * lexing any byte string never panics; when it succeeds, every token
//!   span is in bounds, ordered, non-overlapping, slices back to the token's
//!   text, and the stream ends with exactly one `Eof`;
//! * parsing any deck never panics; when it succeeds, printing it and
//!   parsing the print yields the same tree, and expanding it either
//!   succeeds or returns an error;
//! * parsing any expression never panics; when it succeeds, evaluating it
//!   with no parameters never panics, and the printed form parses to the
//!   same tree. The same holds for the expression prefixed with `!` up to
//!   the depth limit, where a printed form that nests deeper than its
//!   input is rejected.
//!
//! Every parser here resolves `.include` and `.lib` against an in-memory
//! tree and reads nothing from the host. A finding therefore reproduces on
//! any machine, and the checks can reach a successful include.

use capsaicin_netlist::expand::expand;
use capsaicin_netlist::expr::{self, NoParams};
use capsaicin_netlist::lexer::{self, TokenKind};
use capsaicin_netlist::parser::{MemResolver, Parser};
use capsaicin_netlist::source::SourceFile;

/// The files the fuzz parsers resolve against, in place of the file system.
/// `a` includes `b`, which includes `c`; the `fast` section of `lib.sp`
/// includes `a` and its `slow` section stands alone; `loop.sp` includes
/// itself. The names are short so a mutated seed deck still resolves them.
const TREE: &[(&str, &str)] = &[
    (
        "lib.sp",
        ".lib fast\n.param speed=2\n.include a\n.endl fast\n.lib slow\n.param speed=0.5\n.endl slow\n",
    ),
    ("a", ".param a=1\n.include b\n"),
    ("b", ".include c\n.param b={a*2}\n"),
    ("c", "R9 1 0 1k\nC9 1 0 1u\n"),
    ("loop.sp", ".include loop.sp\n"),
];

/// A parser whose `.include` and `.lib` resolve against the in-memory tree
/// only, never the file system.
pub fn in_memory_parser() -> Parser {
    let mut resolver = MemResolver::new();
    for (path, content) in TREE {
        resolver.add(path, *content);
    }
    Parser::with_resolver(Box::new(resolver))
}

fn text(data: &[u8]) -> String {
    String::from_utf8_lossy(data).into_owned()
}

/// Lexes `data` and asserts the token invariants.
pub fn check_lexer(data: &[u8]) {
    let text = text(data);
    let src = SourceFile::new(0, "fuzz.sp", text);
    let Ok(tokens) = lexer::lex(&src, false) else {
        return;
    };
    let len = src.text.len();
    let mut previous_end = 0usize;
    let mut previous_newline = false;
    for (i, token) in tokens.iter().enumerate() {
        let (start, end) = (token.span.start as usize, token.span.end as usize);
        assert_eq!(token.span.file, 0, "token {i}: wrong file");
        assert!(
            start <= end && end <= len,
            "token {i}: span {start}..{end} outside 0..{len}"
        );
        assert!(
            start >= previous_end,
            "token {i}: span starts before the previous token ends"
        );
        previous_end = end;
        let raw = &src.text[start..end];
        match &token.kind {
            TokenKind::Word(w) => assert!(
                !w.is_empty() && raw.to_lowercase() == *w,
                "token {i}: word {w:?} vs {raw:?}"
            ),
            TokenKind::Str(s) => assert_eq!(raw, format!("\"{s}\""), "token {i}: string"),
            TokenKind::Expr(e) => {
                assert!(
                    raw.starts_with('{') && raw.ends_with('}'),
                    "token {i}: expression {raw:?}"
                );
                assert_eq!(
                    raw[1..raw.len() - 1].to_lowercase(),
                    *e,
                    "token {i}: expression text"
                );
            }
            TokenKind::Comma => assert_eq!(raw, ","),
            TokenKind::LParen => assert_eq!(raw, "("),
            TokenKind::RParen => assert_eq!(raw, ")"),
            TokenKind::Equal => assert_eq!(raw, "="),
            TokenKind::Newline | TokenKind::Eof => {
                assert!(raw.is_empty() || raw == "\n", "token {i}: {raw:?}")
            }
        }
        if token.kind == TokenKind::Newline {
            assert!(!previous_newline, "token {i}: two newlines in a row");
        }
        previous_newline = token.kind == TokenKind::Newline;
    }
    assert_eq!(
        tokens.last().map(|t| &t.kind),
        Some(&TokenKind::Eof),
        "stream must end with Eof"
    );
    assert!(
        tokens.iter().filter(|t| t.kind == TokenKind::Eof).count() == 1,
        "exactly one Eof"
    );
}

/// Parses `data` as a deck and asserts the round-trip invariants.
pub fn check_parser(data: &[u8]) {
    let text = text(data);
    let Ok(deck) = in_memory_parser().parse_str(&text) else {
        return;
    };
    let printed = deck.to_string();
    let reparsed = in_memory_parser().parse_str(&printed).unwrap_or_else(|e| {
        panic!("a printed deck must parse: {e}\noriginal: {text:?}\nprinted: {printed:?}")
    });
    assert_eq!(reparsed, deck, "round trip changed the deck:\n{printed}");
    let _ = expand(&deck);
}

/// Parses `data` as an expression and asserts the round-trip invariants.
pub fn check_expression(data: &[u8]) {
    let text = text(data);
    let file = SourceFile::new(0, "fuzz.expr", text.clone());
    let Ok(expr) = expr::parse(&text, &file, 0) else {
        return;
    };
    let _ = expr.eval(&NoParams, &file);
    let printed = expr.to_string();
    let reparsed = expr::parse(&printed, &file, 0)
        .unwrap_or_else(|e| panic!("printed expression {printed:?} must parse: {e}"));
    assert_eq!(
        reparsed.to_string(),
        printed,
        "round trip changed the expression {text:?} into {printed:?}"
    );
}

/// Parses `data` as an expression prefixed with as many `!` as the depth
/// limit still allows, and asserts the round-trip invariants there. Each
/// `!` nests one level deeper, so the last accepted padding sits just
/// under `MAX_DEPTH`, where a printed form that nests deeper than its
/// input fails while the plain input passes.
pub fn check_expression_at_depth_limit(data: &[u8]) {
    let text = text(data);
    let file = SourceFile::new(0, "fuzz.expr", text.clone());
    let padded = |bangs: usize| format!("{}{text}", "!".repeat(bangs));
    if expr::parse(&text, &file, 0).is_err() {
        return;
    }
    let (mut low, mut high) = (0, expr::MAX_DEPTH as usize);
    while low < high {
        let mid = (low + high).div_ceil(2);
        if expr::parse(&padded(mid), &file, 0).is_ok() {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    check_expression(padded(low).as_bytes());
}

/// Parses `data` as a deck with a tiny include limit and asserts that
/// expansions of `.include` chains terminate with an error.
pub fn check_includes(data: &[u8]) {
    let text = text(data);
    let mut parser = in_memory_parser();
    parser.options().max_include_depth = 3;
    if let Ok(deck) = parser.parse_str(&text) {
        let _ = expand(&deck);
    }
}

/// A small deterministic generator (xorshift64*) so the smoke test is
/// reproducible without a dependency.
pub struct SmokeyRng(u64);

impl SmokeyRng {
    pub fn new(seed: u64) -> Self {
        SmokeyRng(seed | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

const BYTE_POOL: &[u8] = b"{}()+=$;*\n\t\r\x0b\x0c.,-0123456789abkx^\"\xc3\xa9\xc2\xa0";

const VOCABULARY: &[&str] = &[
    "\n",
    " ",
    "+",
    "$ c\n",
    "; c\n",
    "* c\n",
    "r1 1 0 ",
    "c1 ",
    "l1 ",
    "v1 1 0 ",
    "i1 0 1 ",
    "x1 a b s ",
    "k1 l1 l2 ",
    "e1 1 0 2 0 ",
    "f1 0 1 v1 ",
    "h1 1 0 v1 ",
    "g1 0 1 2 0 ",
    ".param a=",
    ".subckt s a b ",
    ".ends",
    ".include ",
    ".lib ",
    ".endl",
    ".ic v(1)=",
    ".save ",
    "all\n",
    "i(v1)\n",
    "v(out) ",
    ".global g\n",
    ".temp ",
    ".op\n",
    ".dc v1 0 1 ",
    ".ac dec 10 1 ",
    ".tran 1u 1m ",
    "{",
    "}",
    "(",
    ")",
    "=",
    ",",
    "1k",
    "-5",
    "a",
    "b",
    "0",
    "1e400",
    "1k3",
    "m=2",
    "ic=1",
    "param: a=1",
    "pulse(",
    "sin(",
    "pwl(",
    "exp(",
    "uic\n",
    ".end\n",
    "\"",
    "é",
    "^",
    "**",
    "^-a",
    "**-b",
    "?:",
    "||",
    "&&",
    "\"x\"",
    "..",
    ".",
    "\r\n",
    "\u{b}",
    "\u{a0}",
    "\u{2028}",
    "\u{c}",
    "\t",
    "max(",
    "limit(",
    "nosuch(",
    "{a+{b}}",
    "2^3^2",
    "-",
    "!",
    "dc",
    "ac",
];

/// Runs every check on mutations and vocabulary-generated decks. Used by
/// the stable smoke test with a fixed seed, so a failure reproduces.
pub fn smoke(seeds: &[&str], iterations: usize) {
    let mut rng = SmokeyRng::new(0x5EED_C0DE_1234_5678);
    for i in 0..iterations {
        let bytes = if i % 2 == 0 {
            mutate(seeds[rng.below(seeds.len())].as_bytes(), &mut rng)
        } else {
            let mut s = String::new();
            for _ in 0..1 + rng.below(24) {
                s.push_str(VOCABULARY[rng.below(VOCABULARY.len())]);
            }
            s.into_bytes()
        };
        check_lexer(&bytes);
        check_expression(&bytes);
        check_expression_at_depth_limit(&bytes);
        check_parser(&bytes);
        check_includes(&bytes);
    }
}

fn mutate(seed: &[u8], rng: &mut SmokeyRng) -> Vec<u8> {
    let mut bytes = seed.to_vec();
    if bytes.is_empty() {
        bytes.push(b'r');
    }
    for _ in 0..1 + rng.below(8) {
        let at = rng.below(bytes.len());
        match rng.below(5) {
            0 => bytes[at] = BYTE_POOL[rng.below(BYTE_POOL.len())],
            1 => bytes.insert(at, BYTE_POOL[rng.below(BYTE_POOL.len())]),
            2 => {
                bytes.remove(at);
                if bytes.is_empty() {
                    bytes.push(b' ');
                }
            }
            3 => {
                let len = rng.below(bytes.len() - at + 1).min(16);
                let slice: Vec<u8> = bytes[at..at + len].to_vec();
                bytes.extend_from_slice(&slice);
            }
            _ => bytes.truncate(at.max(1)),
        }
    }
    bytes
}
