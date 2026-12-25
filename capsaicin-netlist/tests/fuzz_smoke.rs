//! The fuzz invariants on stable Rust, without cargo-fuzz: every check in
//! [`fuzz_check`] runs over mutations of the test decks and over
//! vocabulary-generated decks with a fixed seed, so a failure is
//! reproducible. The module sits beside this test, outside the library;
//! under nightly the libFuzzer targets in `fuzz/fuzz_targets` include the
//! same file by path.
//!
//! Every parser the checks build resolves `.include` and `.lib` against the
//! in-memory tree in `fuzz_check`, never the file system, so a run reads
//! the same files wherever it runs.

mod fuzz_check;

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin_netlist::source::SourceFile;
use capsaicin_netlist::{expr, Deck, ErrorKind, Statement};

const SEEDS: &[&str] = &[
    "RC low-pass\nV1 in 0 PULSE(0 5 0 1n 1n 5u 10u)\nR1 in out 1k\nC1 out 0 1n\n.tran 10n 20u uic\n.end\n",
    ".param a=1k b={a*2} c={b^2}\n.subckt s p n params: r=1k c=1n\nR1 p n {r}\nX1 p 0 inner\n.ends s\n",
    "* title\nR1 1 0\n+ 1k $ comment\n; comment\n.include a\n.lib lib.sp fast\n.ic v(1)={a ? 1 : -1}\n",
    "V1 1 0 DC 5 AC 1 90 SIN(0 1 1k 1m 10 45)\nI1 0 2 PWL(0 0 1m 1)\nK1 l1 l2 0.9\nE1 1 0 poly(2)\n",
    "{1+2*3^2-max(1,limit(2,0,3))-((min(3,4)))} é \"unterminated\n\t} ] = ,\n",
    ".tran 1u 1m 0 1u uic\n.dc v1 -5 5 0.5\n.ac dec 10 1 1meg\n.global g\n.temp 27\n.option a b=2\n.nodeset v(1)=1\n.op\n.end\n",
    "Saved\nV1 in 0 1\nR1 in out 1k\n.save all\n.save v(out), i(v1) v(v1#branch) v(x1.m)\n+ v(nothere)\n.tran 1u 2u\n.end\n",
];

#[test]
fn lexer_parser_and_expression_invariants_hold_under_mutation() {
    fuzz_check::smoke(SEEDS, 20_000);
}

#[test]
fn lexer_invariants_hold_on_edge_inputs() {
    let inputs: &[&str] = &[
        "",
        "\n",
        "{",
        "}",
        "{{{{",
        "\"",
        "\"abc",
        "+",
        "+ \n+ \n",
        "*",
        "$",
        ";",
        ".end\n",
        "\u{0}\u{1}\u{2}",
        "é中\n{a} {é} \"中\"\n",
        "\n\n\n\n",
        "\u{b}o",
        "\u{a0}r1\u{2028}1",
        "\u{b}{\u{b}",
        "+\u{b}+",
        ".global a \"\" b\n",
        ".global \"a b\"\n",
        ".include \"\"\n",
        "R1 1 0 {a+b} \n+ {c}\n",
        "t\n.include a\n",
        "t\n.include \"a\"\n",
        "t\n.include ./a\n",
        "t\n.include ../a\n",
        "t\n.include lib.sp\n",
        "t\n.lib lib.sp fast\n",
        "t\n.lib lib.sp slow\n",
        "t\n.lib a fast\n",
        "t\n.include loop.sp\n",
        "t\n.include missing.sp\n",
    ];
    for input in inputs {
        fuzz_check::check_lexer(input.as_bytes());
        fuzz_check::check_parser(input.as_bytes());
        fuzz_check::check_expression(input.as_bytes());
        fuzz_check::check_expression_at_depth_limit(input.as_bytes());
        fuzz_check::check_includes(input.as_bytes());
    }
}

#[test]
fn fuzz_parser_resolves_includes_against_the_in_memory_tree() {
    let deck = fuzz_check::in_memory_parser()
        .parse_str("t\n.include a\n")
        .unwrap();
    assert_eq!(tags(&deck), [".param", "r9", "c9", ".param"]);
    assert_eq!(paths(&deck), ["<string>", "a", "b", "c"]);

    let deck = fuzz_check::in_memory_parser()
        .parse_str("t\n.lib lib.sp fast\n")
        .unwrap();
    assert_eq!(tags(&deck), [".param", ".param", "r9", "c9", ".param"]);
    assert_eq!(paths(&deck), ["<string>", "lib.sp", "a", "b", "c"]);
    assert_eq!(param(&deck, 0, "speed"), "2.0");

    let deck = fuzz_check::in_memory_parser()
        .parse_str("t\n.lib lib.sp slow\n")
        .unwrap();
    assert_eq!(tags(&deck), [".param"]);
    assert_eq!(paths(&deck), ["<string>", "lib.sp"]);
    assert_eq!(param(&deck, 0, "speed"), "0.5");

    let deck = fuzz_check::in_memory_parser()
        .parse_str("t\n.include \"a\"\n.include ./b/../a\n")
        .unwrap();
    assert_eq!(paths(&deck), ["<string>", "a", "b", "c", "a", "b", "c"]);

    fuzz_check::check_parser(SEEDS[2].as_bytes());
    let deck = fuzz_check::in_memory_parser().parse_str(SEEDS[2]).unwrap();
    assert_eq!(
        tags(&deck),
        ["r1", ".param", "r9", "c9", ".param", ".param", ".param", "r9", "c9", ".param", ".ic"]
    );
    assert_eq!(
        paths(&deck),
        ["<string>", "a", "b", "c", "lib.sp", "a", "b", "c"]
    );
}

#[test]
fn fuzz_parser_reads_nothing_from_the_file_system() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let host_files = [
        "Cargo.toml",
        "README.md",
        "src/lib.rs",
        "tests/roundtrip.rs",
    ];
    for file in host_files {
        assert!(
            crate_dir.join(file).is_file(),
            "{file} must exist on the host"
        );
    }
    let miss = |deck: &str| {
        let mut parser = fuzz_check::in_memory_parser();
        parser
            .parse_str(deck)
            .map(|_| ())
            .expect_err("the in-memory tree must miss")
    };
    for target in ["missing.sp", "fast", "/etc/hostname"] {
        let first = miss(&format!("t\n.include {target}\n"));
        assert_eq!(first.kind, ErrorKind::Io, "{target}");
        assert_eq!(
            first.to_string(),
            miss(&format!("t\n.include {target}\n")).to_string(),
            "{target}"
        );
    }
    for file in host_files {
        for deck in [
            format!("t\n.include {file}\n"),
            format!("t\n.include \"{file}\"\n"),
            format!("t\n.lib \"{file}\" fast\n"),
        ] {
            assert_eq!(miss(&deck).kind, ErrorKind::Io, "{deck:?}");
        }
    }
    // Absolute lookups use fixed deck text: interpolating the checkout path
    // would make the test depend on what the checkout directory is called.
    for deck in [
        "t\n.include \"/etc/hostname\"\n",
        "t\n.lib \"/etc/hostname\" fast\n",
    ] {
        assert_eq!(miss(deck).kind, ErrorKind::Io, "{deck:?}");
    }
}

#[test]
fn include_errors_are_reachable_from_the_in_memory_tree() {
    let kind = |deck: &str, max_include_depth: usize| {
        let mut parser = fuzz_check::in_memory_parser();
        parser.options().max_include_depth = max_include_depth;
        parser
            .parse_str(deck)
            .map(|_| ())
            .expect_err("the deck must be an error")
            .kind
    };
    assert_eq!(kind("t\n.lib lib.sp fast\n", 3), ErrorKind::IncludeTooDeep);
    assert_eq!(kind("t\n.include a\n", 2), ErrorKind::IncludeTooDeep);
    assert_eq!(kind("t\n.include loop.sp\n", 3), ErrorKind::IncludeCycle);
    assert_eq!(kind("t\n.include loop.sp\n", 50), ErrorKind::IncludeCycle);
    assert_eq!(kind("t\n.include a b\n", 50), ErrorKind::LibSectionNotFound);
    assert_eq!(
        kind("t\n.lib lib.sp typical\n", 50),
        ErrorKind::LibSectionNotFound
    );
    // Reading the whole file treats its first .lib header as a card with no section.
    assert_eq!(kind("t\n.include lib.sp\n", 50), ErrorKind::UnexpectedToken);
}

fn tags(deck: &Deck) -> Vec<&str> {
    deck.statements
        .iter()
        .map(|statement| match statement {
            Statement::Element(element) => element.name(),
            Statement::Param(_) => ".param",
            Statement::Ic(_) => ".ic",
            other => panic!("unexpected statement {other:?}"),
        })
        .collect()
}

fn paths(deck: &Deck) -> Vec<&str> {
    deck.sources
        .files()
        .iter()
        .map(|file| file.path.as_str())
        .collect()
}

fn param(deck: &Deck, index: usize, name: &str) -> String {
    let Statement::Param(card) = &deck.statements[index] else {
        panic!("statement {index} is not .param")
    };
    assert_eq!(card.assignments[0].0, name);
    card.assignments[0].1.to_string()
}

#[test]
fn deep_nesting_is_an_error_not_a_crash() {
    for depth in [1000usize, 20_000] {
        let deck = format!(
            "t\n{}R1 1 0 1k\n{}",
            ".subckt s a\n".repeat(depth),
            ".ends\n".repeat(depth)
        );
        assert!(
            capsaicin_netlist::parse_str(&deck).is_err(),
            "subckt depth {depth} must be rejected"
        );
        let expr = format!("t\nR1 1 0 {{{}}}\n", "(".repeat(depth));
        assert!(
            capsaicin_netlist::parse_str(&expr).is_err(),
            "parenthesis depth {depth} must be rejected"
        );
        let unary = format!("t\nR1 1 0 {{{}}}\n", "-".repeat(depth));
        assert!(
            capsaicin_netlist::parse_str(&unary).is_err(),
            "unary depth {depth} must be rejected"
        );
        let ternary = format!("t\nR1 1 0 {{{}}}\n", "1 ? 1 : ".repeat(depth));
        assert!(
            capsaicin_netlist::parse_str(&ternary).is_err(),
            "ternary depth {depth} must be rejected"
        );
        let braces = format!(
            "t\nR1 1 0 {{{}}}1{}\n",
            "{".repeat(depth),
            "}".repeat(depth)
        );
        assert!(
            capsaicin_netlist::parse_str(&braces).is_err(),
            "brace depth {depth} must be rejected"
        );
        for (name, op) in [("sum", "1+"), ("product", "1*"), ("power", "1^")] {
            let chain = format!("t\n.param a={{{}1}}\nR1 1 0 {{a}}\n.op\n", op.repeat(depth));
            assert!(
                capsaicin_netlist::parse_str(&chain).is_err(),
                "flat {name} chain of {depth} operators must be rejected"
            );
        }
    }
    // A realistic long chain stays accepted, and the depth counter is
    // restored after each chain.
    let ok = format!(
        "t\n.param a={{{}1}}\nR1 1 0 {{(a)+(a)}}\n.op\n",
        "1+".repeat(100)
    );
    assert!(capsaicin_netlist::parse_str(&ok).is_ok());
}

fn fuzz_regressions_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fuzz_regressions")
}

/// Every `tests/fuzz_regressions/*.expr` is an input that failed a
/// libFuzzer run of the expression target, kept byte for byte. The first
/// is the crash of 2026-12-16: 2,528 bytes, SHA-1
/// `e10cce73db6268def2b699d8bf37072c19f44641`, from
/// https://github.com/2AMLogic/capsaicin/actions/runs/49720609224/job/153162994679.
/// The grouped subtraction chain is 1,587 bytes, SHA-1
/// `0efe025ffa5c2233a38dc7a9e76a0de4db04c5e7`, from
/// https://github.com/2AMLogic/capsaicin/actions/runs/50491554868/job/155795079527.
#[test]
fn recorded_fuzz_crashes_keep_their_invariants() {
    let mut inputs: Vec<PathBuf> = fs::read_dir(fuzz_regressions_dir())
        .expect("tests/fuzz_regressions exists")
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "expr"))
        .collect();
    inputs.sort();
    assert!(!inputs.is_empty(), "no recorded fuzz crashes");
    for path in inputs {
        let data = fs::read(&path).expect("regression input");
        let text = String::from_utf8_lossy(&data).into_owned();
        let file = SourceFile::new(0, "fuzz.expr", text.clone());
        assert!(
            expr::parse(&text, &file, 0).is_ok(),
            "{} no longer parses",
            path.display()
        );
        fuzz_check::check_expression(&data);
        fuzz_check::check_expression_at_depth_limit(&data);
    }
}
