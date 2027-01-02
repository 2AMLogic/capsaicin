//! Every error names its file, line and column, and nothing unsupported
//! is skipped silently.

use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use capsaicin_netlist::{
    expand, parse_str, ErrorKind, FileResolver, FlatElement, MemResolver, Parser, PathKind,
    SaveCard, SaveVector, Statement,
};

fn err(text: &str) -> capsaicin_netlist::Error {
    parse_str(text).expect_err("the deck must not parse")
}

#[test]
fn errors_report_file_line_and_column() {
    let cases: &[(&str, &str)] = &[
        (
            "t\n  M1 d g s b mosmod W=1u L=0.1u\n",
            "<string>:2:3: error[unsupported_element]: unsupported element 'm1': element type 'm' is outside the linear subset (r l c v i k e f g h x)",
        ),
        (
            "t\nQ1 c b e mod\n",
            "<string>:2:1: error[unsupported_element]: unsupported element 'q1': element type 'q' is outside the linear subset (r l c v i k e f g h x)",
        ),
        (
            "t\nR1 1 0 1k\n.model mosmod nmos\n",
            "<string>:3:1: error[unsupported_card]: unsupported card '.model': it is not part of the linear subset",
        ),
        (
            "t\n.print v(1)\n",
            "<string>:2:1: error[unsupported_card]: unsupported card '.print': it is not part of the linear subset",
        ),
        (
            "t\nV1 1 0 AM(1 2 3)\n",
            "<string>:2:8: error[unsupported_waveform]: unsupported waveform 'am': supported are pulse, sin, pwl and exp",
        ),
        (
            "t\nE1 1 0 poly(2) 1 0 2 0 0 1 2\n",
            "<string>:2:8: error[unsupported_syntax]: poly(...) controlled sources are not supported",
        ),
        (
            "t\nR1 1 0 1k 2k\n",
            "<string>:2:11: error[trailing_tokens]: expected end of line, found '2k'",
        ),
        (
            "t\nR1 1 0\n",
            "<string>:2:7: error[unexpected_token]: expected a value, found end of line",
        ),
        (
            "t\nR1 1 0 1k5\n",
            "<string>:2:8: error[malformed_number]: '1k5' looks like a number but is not a valid one",
        ),
        (
            "t\nR1 1 0 1k bogus=2\n",
            "<string>:2:11: error[unknown_parameter]: unknown parameter 'bogus'; allowed: ac m temp dtemp tc tc1 tc2 l w noisy scale",
        ),
        (
            "t\nR1 1 0 {1 +}\n",
            "<string>:2:12: error[unexpected_token]: expected a number, parameter or '(', found end of expression",
        ),
        (
            "t\nR1 1 0 {nosuch(1)}\n",
            "<string>:2:9: error[unknown_function]: 'nosuch' is not a parameter and not a known function",
        ),
        (
            "t\nR1 1 0 {2^--(2)}\n",
            "<string>:2:16: error[unexpected_token]: expected a number for '-' to negate, found end of expression",
        ),
        (
            "t\nR1 1 0 {1\n",
            "<string>:2:8: error[unclosed_brace]: '{' without a matching '}'",
        ),
        (
            "t\n+ 2k\n",
            "<string>:2:1: error[unexpected_continuation]: continuation line with no statement to continue",
        ),
        (
            "t\nR1 1 0 1k\n+ 2k\n",
            "<string>:3:3: error[trailing_tokens]: expected end of line, found '2k'",
        ),
        (
            "t\n.param a 1\n",
            "<string>:2:10: error[unexpected_token]: expected '=' after the parameter name, found '1'",
        ),
        (
            "t\n.dc V1 0 5\n",
            "<string>:2:11: error[unexpected_token]: expected a value, found end of line",
        ),
        (
            "t\n.ac db 10 1 100\n",
            "<string>:2:5: error[unexpected_token]: expected 'dec', 'oct' or 'lin', found 'db'",
        ),
        (
            "t\n.tran 1u 1m 0 1u 2u\n",
            "<string>:2:18: error[trailing_tokens]: .tran takes tstep tstop [tstart [tmax]] [uic]",
        ),
        (
            "t\n.ic i(v1)=0\n",
            "<string>:2:5: error[unsupported_syntax]: only v(node)=value is supported in .ic and .nodeset",
        ),
        (
            "t\n.save\n",
            "<string>:2:1: error[unexpected_token]: .save needs at least one vector: all, v(name) or i(name)",
        ),
        (
            "t\n.save out\n",
            "<string>:2:7: error[unexpected_token]: expected 'all', v(name) or i(name) in .save, found 'out'",
        ),
        (
            "t\n.save vm(out)\n",
            "<string>:2:7: error[unsupported_syntax]: only v(name) and i(name) are supported in .save, not 'vm(...)'",
        ),
        (
            "t\n.save v(out\n",
            "<string>:2:12: error[unexpected_token]: expected ')' after the name, found end of line",
        ),
        (
            "t\n.save v()\n",
            "<string>:2:9: error[unexpected_token]: expected a node or source name, found ')'",
        ),
        (
            "t\n.save v(out)*2\n",
            "<string>:2:13: error[unexpected_token]: expected 'all', v(name) or i(name) in .save, found '*2'",
        ),
        (
            "t\n.subckt s a\n.save v(m)\n.ends\n",
            "<string>:3:1: error[card_not_allowed_in_subckt]: .save is not allowed inside a .subckt",
        ),
        (
            "t\n.subckt s a\n.ends other\n",
            "<string>:3:1: error[misplaced_ends]: .ends other does not match the open .subckt 's'",
        ),
        (
            "t\n.subckt s a\n",
            "<string>:2:1: error[unclosed_subckt]: .subckt 's' is never closed with .ends",
        ),
        (
            "t\n.ends\n",
            "<string>:2:1: error[misplaced_ends]: .ends with no open .subckt",
        ),
        (
            "t\n.subckt s a\n.global g\n.ends\n",
            "<string>:3:1: error[card_not_allowed_in_subckt]: .global is not allowed inside a .subckt",
        ),
        (
            "t\n.subckt s a param: x=1 x=2\n.ends\n",
            "<string>:2:24: error[duplicate_name]: parameter 'x' is given twice in .subckt s",
        ),
        (
            "t\nX1 a s x=1 x=2\n",
            "<string>:2:12: error[duplicate_name]: parameter 'x' is given twice",
        ),
        (
            "t\n.include \"missing.sp\"\n",
            "<string>:2:1: error[io]: cannot read 'missing.sp': No such file or directory (os error 2)",
        ),
        (
            "t\n.lib missing.sp\n",
            "<string>:2:1: error[unexpected_token]: .lib missing.sp names no section: use .lib file section, or .include file to read a whole file",
        ),
        (
            "t\n.endl\n",
            "<string>:2:1: error[misplaced_endl]: .endl outside a library section",
        ),
    ];
    for (text, expected) in cases {
        let e = err(text);
        assert_eq!(e.to_string(), *expected, "deck:\n{text}");
    }
}

#[test]
fn errors_point_into_the_included_file() {
    let mut resolver = MemResolver::new();
    resolver
        .add("lib/parts.sp", "R1 1 0 1k\n  J1 d g s\n")
        .add("lib/corners.sp", ".lib fast\n.param a=1\n.endl fast\n");
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let e = parser.parse_str("t\n.include lib/parts.sp\n").unwrap_err();
    assert_eq!(e.kind, ErrorKind::UnsupportedElement);
    assert_eq!(e.to_string(), "lib/parts.sp:2:3: error[unsupported_element]: unsupported element 'j1': element type 'j' is outside the linear subset (r l c v i k e f g h x)");
    assert_eq!((e.path(), e.line(), e.column()), ("lib/parts.sp", 2, 3));
}

/// A `.save` card is a statement wherever a card is allowed: at the top
/// level, in an included file and in a library section. An error in it
/// names that file.
#[test]
fn a_save_card_is_read_where_a_card_is_allowed() {
    let mut resolver = MemResolver::new();
    resolver
        .add("lib/parts.sp", "R1 1 0 1k\n.save i(v1)\n")
        .add(
            "lib/corners.sp",
            ".lib fast\n.save v(out)\n.endl fast\n.lib slow\n.save vm(out)\n.endl slow\n",
        );
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let deck = parser
        .parse_str("t\nV1 1 0\n.include lib/parts.sp\n.lib lib/corners.sp fast\n")
        .unwrap();
    let saves: Vec<&SaveCard> = deck
        .statements
        .iter()
        .filter_map(|statement| match statement {
            Statement::Save(card) => Some(card),
            _ => None,
        })
        .collect();
    assert_eq!(
        saves.len(),
        2,
        "one card from the include, one from the section"
    );
    assert_eq!(
        (saves[0].vectors.clone(), saves[1].vectors.clone()),
        (
            vec![SaveVector::Current("v1".into())],
            vec![SaveVector::Voltage("out".into())]
        )
    );

    let mut resolver = MemResolver::new();
    resolver.add("lib/corners.sp", ".lib slow\n.save vm(out)\n.endl slow\n");
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let e = parser
        .parse_str("t\n.lib lib/corners.sp slow\n")
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "lib/corners.sp:2:7: error[unsupported_syntax]: only v(name) and i(name) are supported in .save, not 'vm(...)'"
    );
}

#[test]
fn include_cycles_missing_sections_and_depth_limits_are_errors() {
    let mut resolver = MemResolver::new();
    resolver
        .add("a.sp", ".include b.sp\n")
        .add("b.sp", ".include a.sp\n");
    let e = Parser::with_resolver(Box::new(resolver))
        .parse_str("t\n.include a.sp\n")
        .unwrap_err();
    assert_eq!(e.kind, ErrorKind::IncludeCycle);
    assert_eq!(
        e.to_string(),
        "b.sp:1:1: error[include_cycle]: include cycle: a.sp -> b.sp -> a.sp"
    );

    let mut resolver = MemResolver::new();
    resolver.add("c.sp", ".lib fast\n.endl fast\n");
    let e = Parser::with_resolver(Box::new(resolver))
        .parse_str("t\n.lib c.sp slow\n")
        .unwrap_err();
    assert_eq!(e.kind, ErrorKind::LibSectionNotFound);
    assert_eq!(
        e.to_string(),
        "<string>:2:1: error[lib_section_not_found]: library section 'slow' not found"
    );

    let mut resolver = MemResolver::new();
    resolver
        .add("d.sp", ".include e.sp\n")
        .add("e.sp", ".include d.sp\n");
    let mut parser = Parser::with_resolver(Box::new(resolver));
    parser.options().max_include_depth = 1;
    let e = parser.parse_str("t\n.include d.sp\n").unwrap_err();
    assert_eq!(e.kind, ErrorKind::IncludeTooDeep);

    let mut parser = Parser::new();
    parser.options().max_file_bytes = 11;
    let e = parser.parse_str("t\nR1 1 0 1k\n").unwrap_err();
    assert_eq!(e.kind, ErrorKind::FileTooLarge);
}

fn speed_of(text: &str, library: &str) -> f64 {
    let mut resolver = MemResolver::new();
    resolver.add("lib/corners.sp", library);
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let deck = parser.parse_str(text).unwrap();
    let flat = expand(&deck).unwrap();
    let [FlatElement::Resistor { ohms, .. }] = flat.elements[..] else {
        panic!("{:?}", flat.elements)
    };
    ohms
}

#[test]
fn an_endl_closes_the_section_whatever_its_name() {
    let library = ".lib fast\n.param speed=2\n.endl slow\n.param speed=0.5\n.lib slow\n.param speed=0.5\n.endl slow\n";
    assert_eq!(
        speed_of("t\n.lib lib/corners.sp fast\nR1 1 0 {speed}\n", library),
        2.0,
        "the section ends at its `.endl slow`; what follows is not read"
    );
    assert_eq!(
        speed_of("t\n.lib lib/corners.sp slow\nR1 1 0 {speed}\n", library),
        0.5
    );
    assert_eq!(
        speed_of(
            "t\n.lib lib/corners.sp fast\nR1 1 0 {speed}\n",
            ".endl\n.lib fast\n.param speed=2\n.endl\n"
        ),
        2.0,
        "an `.endl` outside the selected section, and a bare one closing it, are accepted"
    );

    let mut resolver = MemResolver::new();
    resolver.add("lib/stray.sp", ".param speed=1\n.endl\n");
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let e = parser.parse_str("t\n.include lib/stray.sp\n").unwrap_err();
    assert_eq!(e.kind, ErrorKind::MisplacedEndl);
    assert_eq!(
        e.to_string(),
        "lib/stray.sp:2:1: error[misplaced_endl]: .endl outside a library section"
    );
}

#[test]
fn a_lib_card_that_names_no_section_is_an_error_before_the_file_is_read() {
    let mut resolver = MemResolver::new();
    resolver.add("lib/plain_inc.sp", ".param v=3\n");
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let e = parser
        .parse_str("t\n.lib lib/plain_inc.sp\nR1 1 0 {v}\n")
        .unwrap_err();
    assert_eq!(e.kind, ErrorKind::UnexpectedToken);
    assert_eq!(
        e.to_string(),
        "<string>:2:1: error[unexpected_token]: .lib lib/plain_inc.sp names no section: use .lib file section, or .include file to read a whole file"
    );

    let mut resolver = MemResolver::new();
    resolver.add("inc/params.sp", ".lib lib/plain_inc.sp\n");
    let mut parser = Parser::with_resolver(Box::new(resolver));
    let e = parser.parse_str("t\n.include inc/params.sp\n").unwrap_err();
    assert_eq!(e.kind, ErrorKind::UnexpectedToken);
    assert_eq!(
        e.to_string(),
        "inc/params.sp:1:1: error[unexpected_token]: .lib lib/plain_inc.sp names no section: use .lib file section, or .include file to read a whole file"
    );
}

#[test]
fn section_headers_inside_a_library_are_not_lib_cards() {
    let library =
        ".lib fast\n.param speed=2\n.endl fast\n.lib slow\n.param speed=0.5\n.endl slow\n";
    assert_eq!(
        speed_of("t\n.lib lib/corners.sp slow\nR1 1 0 {speed}\n", library),
        0.5,
        "the `.lib fast` header of the other section is not a `.lib file` card"
    );
    assert_eq!(
        speed_of("t\n.include lib/corners.sp\nR1 1 0 {v}\n", ".param v=3\n"),
        3.0,
        "`.include` reads a whole file"
    );
}

#[test]
fn a_one_word_lib_inside_the_section_being_read_is_an_error() {
    const REFUSAL: &str =
        "error[unexpected_token]: .lib devices.sp names no section: use .lib file section, or .include file to read a whole file";
    let parse = |library: &str, text: &str| {
        let mut resolver = MemResolver::new();
        resolver
            .add("lib/corners.sp", library)
            .add("lib/devices.sp", ".param v=3\n");
        Parser::with_resolver(Box::new(resolver)).parse_str(text)
    };
    let issue = ".lib slow\n.lib devices.sp\n.param speed=0.5\n.endl slow\n";
    let e = parse(issue, "t\n.lib lib/corners.sp slow\nR1 1 0 {speed}\n").unwrap_err();
    assert_eq!(e.kind, ErrorKind::UnexpectedToken);
    assert_eq!(e.to_string(), format!("lib/corners.sp:2:1: {REFUSAL}"));
    let e = parse(
        issue,
        "t\n.param speed=9\n.lib lib/corners.sp slow\nR1 1 0 {speed}\n",
    )
    .unwrap_err();
    assert_eq!(
        e.to_string(),
        format!("lib/corners.sp:2:1: {REFUSAL}"),
        "the error is the card, not a parameter that only the dropped lines would have defined"
    );

    let unended = ".lib slow\n.param speed=0.5\n.lib fast\n.param speed=2\n.endl fast\n";
    let e = parse(unended, "t\n.lib lib/corners.sp slow\nR1 1 0 {speed}\n").unwrap_err();
    assert_eq!(
        e.to_string(),
        "lib/corners.sp:3:1: error[unexpected_token]: .lib fast names no section: use .lib file section, or .include file to read a whole file",
        "a header inside the requested section is refused at the card"
    );
    assert_eq!(
        speed_of("t\n.lib lib/corners.sp fast\nR1 1 0 {speed}\n", unended),
        2.0,
        "the same card is a section header when its section is the one requested"
    );

    let other = ".lib fast\n.lib devices.sp\n.param speed=2\n.endl fast\n.lib slow\n.param speed=0.5\n.endl slow\n";
    assert_eq!(
        speed_of("t\n.lib lib/corners.sp slow\nR1 1 0 {speed}\n", other),
        0.5,
        "a one-word `.lib` in a section that is not being read is not a card"
    );
}

#[test]
fn a_lib_card_inside_a_section_still_reads_the_file_it_names() {
    let read = |corners: &str, more: &str| {
        let mut resolver = MemResolver::new();
        resolver
            .add("lib/corners.sp", corners)
            .add("lib/more.sp", more);
        let deck = Parser::with_resolver(Box::new(resolver))
            .parse_str("t\n.lib lib/corners.sp slow\nV1 o 0 {v}\nR1 o 0 {speed}\n")
            .unwrap();
        let [FlatElement::VoltageSource { dc, .. }, FlatElement::Resistor { ohms, .. }] =
            expand(&deck).unwrap().elements[..]
        else {
            panic!("{:?}", deck.statements)
        };
        (dc, ohms)
    };
    assert_eq!(
        read(
            ".lib slow\n.lib more.sp inner\n.param speed=0.5\n.endl slow\n",
            ".lib inner\n.param v=3\n.endl inner\n",
        ),
        (3.0, 0.5),
        "a `.lib file section` inside a section reads that section"
    );
    assert_eq!(
        read(
            ".lib slow\n.include more.sp\n.param speed=0.5\n.endl slow\n",
            ".param v=3\n",
        ),
        (3.0, 0.5),
        "an `.include` inside a section reads the file"
    );
}

#[test]
fn a_file_name_keeps_its_case_on_include_inc_and_lib_cards() {
    let parse = |card: &str| {
        let mut resolver = MemResolver::new();
        resolver
            .add("Case/Deck.sp", format!("t\n{card}\nV1 O 0 {{V}}\n"))
            .add("Case/Lib/More.sp", ".PARAM V=3\n")
            .add(
                "Case/Lib/Corners.sp",
                ".lib tt\n.param v=3\n.endl tt\n.lib ss\n.param v=5\n.endl ss\n\
                 .lib \"Fast\"\n.param v=7\n.endl Fast\n",
            );
        Parser::with_resolver(Box::new(resolver)).parse_file("Case/Deck.sp")
    };
    let cases = [
        ("a `.include`", ".include Lib/More.sp", 3.0),
        (
            "an `.inc` with a `..` component",
            ".inc ./Lib/../Lib/More.sp",
            3.0,
        ),
        ("a `.lib file section`", ".lib Lib/Corners.sp tt", 3.0),
        ("a section name in capitals", ".lib Lib/Corners.sp TT", 3.0),
        (
            "another section name in capitals",
            ".lib Lib/Corners.sp Ss",
            5.0,
        ),
        (
            "a quoted section selector matching the header's case",
            ".lib Lib/Corners.sp \"Fast\"",
            7.0,
        ),
        (
            "a quoted section selector in a different case",
            ".lib \"Lib/Corners.sp\" \"FAST\"",
            7.0,
        ),
        ("a card name in capitals", ".INCLUDE Lib/More.sp", 3.0),
        (
            "a `.lib` card name in capitals",
            ".LIB Lib/Corners.sp tt",
            3.0,
        ),
    ];
    for (what, card, expected) in cases {
        assert_eq!(dc_of(parse(card).unwrap()), expected, "{what}: {card}");
    }
    let e = parse(".include lib/more.sp").unwrap_err();
    assert_eq!(e.kind, ErrorKind::Io);
    assert_eq!(
        e.to_string(),
        "Case/Deck.sp:2:1: error[io]: cannot read 'Case/lib/more.sp': Case/lib/more.sp",
        "a path is read as written: the lowercased spelling does not find `Lib/More.sp`"
    );
}

/// An in-memory tree whose root is the working directory and whose deck is
/// `top/dx.sp`, so that directory differs from the deck's and the library's.
#[derive(Default, Clone)]
struct Tree(Vec<(&'static str, String)>);

impl Tree {
    fn add(&mut self, path: &'static str, text: impl Into<String>) -> &mut Self {
        self.0.push((path, text.into()));
        self
    }

    fn with(&self, copies: &[(&'static str, &str)]) -> Tree {
        let mut tree = self.clone();
        for (path, text) in copies {
            tree.add(path, *text);
        }
        tree
    }

    fn files(&self) -> MemResolver {
        let mut resolver = MemResolver::new();
        for (path, text) in &self.0 {
            resolver.add(path, text.as_str());
        }
        resolver
    }

    fn deck(&self) -> capsaicin_netlist::Result<capsaicin_netlist::Deck> {
        Parser::with_resolver(Box::new(self.files())).parse_file("top/dx.sp")
    }
}

/// The DC value of `V1`, the one element of every deck below.
fn dc_of(deck: capsaicin_netlist::Deck) -> f64 {
    let [FlatElement::VoltageSource { dc, .. }] = expand(&deck).unwrap().elements[..] else {
        panic!("{:?}", deck.statements)
    };
    dc
}

fn voltage(tree: &Tree) -> f64 {
    dc_of(tree.deck().unwrap())
}

#[test]
fn a_nested_relative_include_is_looked_up_as_ngspice_looks_it_up() {
    struct Card {
        what: &'static str,
        deck: &'static str,
        corners: &'static str,
        more: &'static str,
        at: &'static str,
    }
    const CARDS: [Card; 2] = [
        Card {
            what: "a `.lib file section` inside a section",
            deck: "t\n.lib lib/corners.sp slow\nV1 o 0 {v}\n",
            corners: ".lib slow\n.lib more.sp inner\n.param speed=0.5\n.endl slow\n",
            more: ".lib inner\n.param v=V\n.endl inner\n",
            at: "top/lib/corners.sp:2:1",
        },
        Card {
            what: "an `.include` inside a file",
            deck: "t\n.include lib/corners.sp\nV1 o 0 {v}\n",
            corners: ".include more.sp\n.param speed=0.5\n",
            more: ".param v=V\n",
            at: "top/lib/corners.sp:1:1",
        },
    ];
    for card in CARDS {
        let Card {
            what,
            deck,
            corners,
            more,
            at,
        } = card;
        let mut base = Tree::default();
        base.add("top/dx.sp", deck)
            .add("top/lib/corners.sp", corners);
        let copy = |v: &str| more.replace('V', v);
        assert_eq!(
            voltage(&base.with(&[("top/more.sp", &copy("3"))])),
            3.0,
            "{what}: a copy beside the deck only is found"
        );
        assert_eq!(
            voltage(&base.with(&[("top/lib/more.sp", &copy("5"))])),
            5.0,
            "{what}: a copy beside the including file only is found"
        );
        assert_eq!(
            voltage(&base.with(&[("top/more.sp", &copy("3")), ("top/lib/more.sp", &copy("5")),])),
            3.0,
            "{what}: a copy beside the deck wins over one beside the including file"
        );
        assert_eq!(
            voltage(&base.with(&[("more.sp", &copy("9"))])),
            9.0,
            "{what}: a copy in the working directory only is found"
        );
        assert_eq!(
            voltage(&base.with(&[
                ("more.sp", &copy("9")),
                ("top/more.sp", &copy("3")),
                ("top/lib/more.sp", &copy("5")),
            ])),
            9.0,
            "{what}: a copy in the working directory wins over both"
        );
        let e = base.deck().unwrap_err();
        assert_eq!(e.kind, ErrorKind::Io, "{what}");
        assert_eq!(
            e.to_string(),
            format!("{at}: error[io]: cannot read 'top/lib/more.sp': top/lib/more.sp"),
            "{what}: a target that is nowhere names the including file's copy"
        );
    }
}

#[test]
fn the_directories_of_the_files_read_so_far_stay_in_the_include_search() {
    let mut chain = Tree::default();
    chain
        .add("top/dx.sp", "t\n.include lib/a.sp\nV1 o 0 {v}\n")
        .add("top/lib/a.sp", ".include sub/b.sp\n")
        .add("top/lib/sub/b.sp", ".include more.sp\n");
    assert_eq!(
        voltage(&chain.with(&[
            ("top/more.sp", ".param v=3\n"),
            ("top/lib/more.sp", ".param v=7\n"),
            ("top/lib/sub/more.sp", ".param v=5\n"),
        ])),
        3.0,
        "two levels down, a copy beside the deck still comes first"
    );
    assert_eq!(
        voltage(&chain.with(&[("top/lib/more.sp", ".param v=7\n")])),
        7.0,
        "the directory of a file between the deck and the including file is searched"
    );
    assert_eq!(
        voltage(&chain.with(&[
            ("top/lib/more.sp", ".param v=7\n"),
            ("top/lib/sub/more.sp", ".param v=5\n"),
        ])),
        7.0,
        "the directory reached first is searched first"
    );

    let mut sibling = Tree::default();
    sibling
        .add(
            "top/dx.sp",
            "t\n.include lib/a.sp\n.include sub/b.sp\nV1 o 0 {v}\n",
        )
        .add("top/lib/a.sp", ".param a=1\n")
        .add("top/sub/b.sp", ".include more.sp\n");
    assert_eq!(
        voltage(&sibling.with(&[("top/lib/more.sp", ".param v=7\n")])),
        7.0,
        "the directory of an earlier file is still searched once it has been read"
    );

    let mut reopened = Tree::default();
    reopened
        .add(
            "top/dx.sp",
            "t\n.include xa/a.sp\n.include yb/b.sp\n.include xa/c.sp\nV1 o 0 {v}\n",
        )
        .add("top/xa/a.sp", ".param a=1\n")
        .add("top/yb/b.sp", ".param b=1\n")
        .add("top/xa/c.sp", ".include more.sp\n");
    assert_eq!(
        voltage(&reopened.with(&[
            ("top/xa/more.sp", ".param v=3\n"),
            ("top/yb/more.sp", ".param v=5\n"),
        ])),
        3.0,
        "a directory keeps the place of its first read"
    );
    let e = reopened.deck().unwrap_err();
    assert_eq!(
        e.to_string(),
        "top/xa/c.sp:1:1: error[io]: cannot read 'top/xa/more.sp': top/xa/more.sp",
        "a target that is nowhere names the copy beside the file that carries the card"
    );
}

/// Serves a tree but cannot read `top/more.sp`. With `there` set, that is
/// a file beside the deck that exists but is unreadable; without it, a
/// path nothing can be found at, as in a directory that cannot be searched.
struct Unreadable {
    tree: MemResolver,
    there: bool,
}

impl FileResolver for Unreadable {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        if path == Path::new("top/more.sp") {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "more.sp"));
        }
        self.tree.read(path)
    }

    fn kind(&self, path: &Path) -> PathKind {
        if path == Path::new("top/more.sp") {
            if self.there {
                PathKind::File
            } else {
                PathKind::Missing
            }
        } else {
            self.tree.kind(path)
        }
    }
}

#[test]
fn a_copy_that_is_there_but_unreadable_is_an_error_not_a_reason_to_read_another() {
    let mut tree = Tree::default();
    tree.add("top/dx.sp", "t\n.include lib/corners.sp\nV1 o 0 {v}\n")
        .add("top/lib/corners.sp", ".include more.sp\n")
        .add("top/lib/more.sp", ".param v=5\n");
    let parser = |there| {
        Parser::with_resolver(Box::new(Unreadable {
            tree: tree.files(),
            there,
        }))
    };
    let e = parser(true).parse_file("top/dx.sp").unwrap_err();
    assert_eq!(e.kind, ErrorKind::Io);
    assert_eq!(
        e.to_string(),
        "top/lib/corners.sp:1:1: error[io]: cannot read 'top/more.sp': more.sp",
        "a copy beside the deck that is there but unreadable is an error, not a reason to read the one in lib/"
    );
    assert_eq!(
        dc_of(parser(false).parse_file("top/dx.sp").unwrap()),
        5.0,
        "a path where nothing can be found is passed over for the copy in lib/"
    );
}

/// A tree on the real file system, in a directory of its own that goes
/// away with it. `MemResolver` holds files only, so the rules about a
/// reference that names a directory are pinned against the disk.
struct Scratch {
    dir: PathBuf,
}

/// Numbers the scratch directories, so trees that overlap do not share one.
static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Scratch {
    fn new(name: &str) -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-netlist-{name}-{}-{n}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn mkdir(&self, name: &str) {
        std::fs::create_dir_all(self.dir.join(name)).unwrap();
    }

    fn remove(&self, name: &str) {
        let _ = std::fs::remove_dir_all(self.dir.join(name));
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Writes `lib/root.sp` and the deck `work/dx.sp` that reads it by
/// absolute path, and returns `v(o)` of that deck: the deck and the
/// observable of the oracle measurements in `docs/netlist-subset.md`.
fn v_of(scratch: &Scratch, root: &str) -> capsaicin_netlist::Result<f64> {
    scratch.write("lib/root.sp", root);
    let deck = format!(
        "t\n.include \"{}\"\nV1 o 0 {{v}}\n",
        scratch.dir.join("lib/root.sp").display()
    );
    scratch.write("work/dx.sp", &deck);
    Parser::new()
        .parse_file(scratch.dir.join("work/dx.sp"))
        .map(dc_of)
}

/// The oracle's layout for a card `last` that reads `models`, with
/// `lib/other/models` holding `models`: `lib/root.sp` sets `v=3`, reads
/// `other/seed.sp`, which puts `lib/other/` into the search, and ends with
/// `last`. Returns the tree and the text of `lib/root.sp`.
fn measured(last: &str, models: &str) -> (Scratch, String) {
    let scratch = Scratch::new("directory");
    scratch.write("lib/other/seed.sp", ".param w=2\n");
    scratch.write("lib/other/models", models);
    let root = format!(".param v=3\n.include other/seed.sp\n{last}\n");
    (scratch, root)
}

#[test]
fn a_reference_that_names_a_directory_ends_the_search() {
    let (include, root) = measured(".include models", ".param v=5\n");
    include.mkdir("lib/models");
    assert_eq!(
        v_of(&include, &root).unwrap(),
        3.0,
        "`.include models` with `lib/models/` a directory reads nothing from the card: \
         the later file `lib/other/models` is not reached"
    );
    include.write("lib/models/inside.sp", ".param v=1\n");
    assert_eq!(
        v_of(&include, &root).unwrap(),
        3.0,
        "a directory with a file in it contributes as little as an empty one"
    );
    include.remove("lib/models");
    assert_eq!(
        v_of(&include, &root).unwrap(),
        5.0,
        "without the directory the same card reads `lib/other/models`"
    );

    let (lib, root) = measured(".lib models tt", ".lib tt\n.param v=5\n.endl\n");
    lib.mkdir("lib/models");
    let e = v_of(&lib, &root).unwrap_err();
    assert_eq!(e.kind, ErrorKind::LibSectionNotFound);
    assert_eq!(
        e.to_string(),
        format!(
            "{}:3:1: error[lib_section_not_found]: library section 'tt' not found: '{}' is a directory",
            lib.dir.join("lib/root.sp").display(),
            lib.dir.join("lib/models").display()
        ),
        "`.lib models tt` with `lib/models/` a directory reports the missing section and names the directory"
    );
    lib.remove("lib/models");
    assert_eq!(
        v_of(&lib, &root).unwrap(),
        5.0,
        "without the directory the same card reads section tt of `lib/other/models`"
    );
}

#[cfg(unix)]
#[test]
fn an_unreadable_directory_is_an_io_error_for_both_cards() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    for (card, models) in [
        (".include models", ".param v=5\n"),
        (".lib models tt", ".lib tt\n.param v=5\n.endl\n"),
    ] {
        let (scratch, root) = measured(card, models);
        scratch.mkdir("lib/models");
        let path = scratch.dir.join("lib/models");
        let permissions = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let open = fs::read_dir(&path);
        let result = v_of(&scratch, &root);
        fs::set_permissions(&path, permissions).unwrap();

        let Err(error) = open else {
            eprintln!("skipping mode-000 check: this process can open the directory");
            return;
        };
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(
            result.unwrap_err().to_string(),
            format!(
                "{}:3:1: error[io]: cannot open directory '{}': {error}",
                scratch.dir.join("lib/root.sp").display(),
                path.display()
            ),
            "{card} must report the open failure at the card"
        );
    }
}

#[test]
fn the_directory_include_spelling_selects_the_next_search_directory() {
    let scratch = Scratch::new("directory spelling");
    scratch.write("lib/other/seed.sp", ".param w=2\n");
    scratch.write("lib/sub/more.sp", ".param v=7\n");
    scratch.write("lib/sub/models/more.sp", ".param v=9\n");
    for (target, expected) in [
        ("sub/models", 7.0),
        ("sub/models/", 9.0),
        ("sub/models/.", 9.0),
    ] {
        let root =
            format!(".param v=3\n.include other/seed.sp\n.include {target}\n.include more.sp\n");
        assert_eq!(
            v_of(&scratch, &root).unwrap(),
            expected,
            ".include {target}"
        );
    }

    let root = ".param v=3\n.include other/seed.sp\n.include sub/models\n.include more.sp\n";
    scratch.remove("lib/sub/models");
    let e = v_of(&scratch, root).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Io);
    assert_eq!(
        e.to_string(),
        format!(
            "{}:3:1: error[io]: cannot read '{}': No such file or directory (os error 2)",
            scratch.dir.join("lib/root.sp").display(),
            scratch.dir.join("lib/sub/models").display()
        ),
        "without the directory the card that named it is a missing file"
    );
}

#[test]
fn expression_errors_report_line_and_column_inside_braces() {
    let e = err("t\n.param a = {1 + 2 * (3 - )}\n");
    assert_eq!(
        e.to_string(),
        "<string>:2:26: error[unexpected_token]: expected a number, parameter or '(', found ')'"
    );
    let e = err("t\n.param a = {2 @ 3}\n");
    assert_eq!(
        e.to_string(),
        "<string>:2:15: error[unexpected_char]: character '@' is not part of an expression"
    );
    let e = err("t\n.param a = {-2^}\n");
    assert_eq!(e.to_string(), "<string>:2:16: error[unexpected_token]: expected a number, parameter or '(', found end of expression");
}

/// Every `.save` form this parser does not read is an error at the token
/// that is not accepted, with the kinds `docs/netlist-subset.md` records.
#[test]
fn save_refuses_every_form_it_does_not_read() {
    let cases: &[(&str, ErrorKind)] = &[
        ("t\n.save\n", ErrorKind::UnexpectedToken),
        ("t\n.save ,\n", ErrorKind::UnexpectedToken),
        ("t\n.save allv\n", ErrorKind::UnexpectedToken),
        ("t\n.save alli\n", ErrorKind::UnexpectedToken),
        ("t\n.save out\n", ErrorKind::UnexpectedToken),
        ("t\n.save time v(out)\n", ErrorKind::UnexpectedToken),
        ("t\n.save v1#branch\n", ErrorKind::UnexpectedToken),
        ("t\n.save @r1[i]\n", ErrorKind::UnexpectedToken),
        ("t\n.save 2+2\n", ErrorKind::UnexpectedToken),
        ("t\n.save {v(out)}\n", ErrorKind::UnexpectedToken),
        ("t\n.save \"v(out)\"\n", ErrorKind::UnexpectedToken),
        ("t\n.save all(out)\n", ErrorKind::UnexpectedToken),
        ("t\n.save v\n", ErrorKind::UnexpectedToken),
        ("t\n.save i\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(out) =1\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(out) i\n", ErrorKind::UnexpectedToken),
        ("t\n.save v()\n", ErrorKind::UnexpectedToken),
        ("t\n.save i()\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(in,out)\n", ErrorKind::UnexpectedToken),
        ("t\n.save v((out)\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(out))\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(out)(\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(out\n", ErrorKind::UnexpectedToken),
        ("t\n.save v(out)*2\n", ErrorKind::UnexpectedToken),
        ("t\n.save vm(out)\n", ErrorKind::UnsupportedSyntax),
        ("t\n.save p(out)\n", ErrorKind::UnsupportedSyntax),
        ("t\n.save vi(out)\n", ErrorKind::UnsupportedSyntax),
        ("t\n.save v(out) vv(in)\n", ErrorKind::UnsupportedSyntax),
    ];
    for (text, kind) in cases {
        assert_eq!(err(text).kind, *kind, "{text}");
    }
}

#[test]
fn nothing_is_skipped_silently() {
    for (text, kind) in [
        ("t\nB1 1 0 v(1)\n", ErrorKind::UnsupportedElement),
        ("t\nD1 1 0 mod\n", ErrorKind::UnsupportedElement),
        ("t\nT1 1 0 2 0 z0=50\n", ErrorKind::UnsupportedElement),
        ("t\nO1 1 2 gnd mod\n", ErrorKind::UnsupportedElement),
        ("t\nU1 1 2 mod\n", ErrorKind::UnsupportedElement),
        ("t\nS1 1 2 3 4 swmod\n", ErrorKind::UnsupportedElement),
        ("t\nW1 1 0 swmod\n", ErrorKind::UnsupportedElement),
        ("t\n.control\nrun\n.endc\n", ErrorKind::UnsupportedCard),
        ("t\n.meas tran vpp pp v(1)\n", ErrorKind::UnsupportedCard),
        ("t\n.title Something\n", ErrorKind::UnsupportedCard),
        ("t\n.saves all\n", ErrorKind::UnsupportedCard),
        ("t\n.saveall\n", ErrorKind::UnsupportedCard),
    ] {
        assert_eq!(err(text).kind, kind, "{text}");
    }
}

#[test]
fn expansion_errors_name_the_offending_statement() {
    let cases: &[(&str, &str)] = &[
        (
            "t\nX1 a b s\n",
            "<string>:2:1: error[unknown_subcircuit]: subcircuit 's' is not defined",
        ),
        (
            "t\n.subckt s a\n.ends\nX1 a b s\n",
            "<string>:4:1: error[arity_mismatch]: subcircuit 's' has 1 nodes, instance 'x1' connects 2",
        ),
        (
            "t\nR1 1 0 {r}\n",
            "<string>:2:9: error[undefined_parameter]: undefined parameter 'r'",
        ),
        (
            "t\n.param r=1k\n.param r={r*2}\nR1 1 0 {r}\n",
            "<string>:3:11: error[undefined_parameter]: undefined parameter 'r'",
        ),
        (
            "t\nR1 1 0 1k\nR1 2 0 1k\n",
            "<string>:3:1: error[duplicate_name]: element 'r1' is defined twice",
        ),
        (
            "t\n.subckt s a b\nX1 a b s\n.ends\nX1 1 0 s\n",
            "<string>:3:1: error[recursive_subcircuit]: subcircuit 's' instantiates itself: s",
        ),
        (
            "t\n.param a=1 b={2/0}\nR1 1 0 {a}\nR2 2 0 {b}\n",
            "<string>:4:9: error[non_finite_value]: resistor value evaluated to inf; infinity and not-a-number are not valid element values",
        ),
        (
            "t\nF1 0 1 v9 2\n",
            "<string>:2:1: error[unknown_voltage_source]: no voltage source 'v9' is visible from ''",
        ),
        (
            "t\nK1 l1 l2 0.9\n",
            "<string>:2:1: error[unknown_inductor]: no inductor 'l1' is visible from ''",
        ),
        (
            "t\n.subckt inner a\nF1 a 0 v9 2\n.ends inner\n.subckt outer a\nX1 a inner\n.ends outer\nX1 1 outer\n",
            "<string>:3:1: error[unknown_voltage_source]: no voltage source 'v9' is visible from 'x1.x1.'",
        ),
        (
            "t\n.subckt s a b params: p=1\n.ends\nX1 1 0 s q=2\n",
            "<string>:4:12: error[unknown_parameter]: 'q' is not a parameter of subcircuit 's'",
        ),
        (
            // A body parameter alone cannot be passed on the call.
            "t\n.subckt s a b params: p=1\n.param q=3\n.ends\nX1 1 0 s q=2\n",
            "<string>:5:12: error[unknown_parameter]: 'q' is not a parameter of subcircuit 's'",
        ),
        (
            // As in ngspice-47, neither the global `g` nor the value on the
            // call breaks the cycle.
            "t\n.param g=7\n.subckt s a params: p={g} g={p}\nR1 a 0 {p}\n.ends\nX1 1 s p=20\n",
            "<string>:3:24: error[undefined_parameter]: parameter 'p' reads 'g', which a circular definition leaves undefined",
        ),
        (
            // The header must be acyclic even if the body replaces g.
            "t\n.subckt s a params: p={g} g={p}\n.param g=3\nR1 a 0 {p}\n.ends\nX1 1 s\n",
            "<string>:2:24: error[undefined_parameter]: parameter 'p' reads 'g', which a circular definition leaves undefined",
        ),
        (
            // ngspice-47 evaluates the comparison before the local g=3.
            "t\n.subckt s a params: p={4>g}\n.param g=3\nV1 a 0 {p}\n.ends\nX1 1 s\n",
            "<string>:2:26: error[undefined_parameter]: undefined parameter 'g'",
        ),
        (
            // The second sign keeps g={+-5} after p, as in ngspice-47.
            "t\n.subckt s a params: p=0 g={+-5}\nV1 a 0 {p}\n.ends\nX1 1 s p={g}\n",
            "<string>:5:11: error[undefined_parameter]: undefined parameter 'g'",
        ),
        (
            // Changing the source in the unused probe to {p} forces the
            // deferred default. The explicit 9 cannot supply its value.
            "t\n.param p=50\nX1 z s p=9 q={p}\n.subckt s out params: p={temper} q=0\nV1 out 0 {p}\n.ends\n",
            "<string>:4:26: error[undefined_parameter]: undefined parameter 'temper'",
        ),
        (
            // ngspice-47 substitutes a definition reading `temper` into
            // itself and fails, whatever the global p or the call says.
            "t\n.param p=7\n.subckt s a params: p={p+temper} temper=3\nV1 a 0 {p}\n.ends\nX1 1 s p=1\n",
            "<string>:3:24: error[undefined_parameter]: parameter 'p' depends on 'temper' and cannot read itself",
        ),
        (
            // `x` is a number and is bound first, but `p` is evaluated before `y`.
            "t\n.subckt s a params: p=0 y=0 x=0\nR1 a 0 {p}\n.ends\nX1 1 s p={y} y={x} x=3\n",
            "<string>:5:11: error[undefined_parameter]: undefined parameter 'y'",
        ),
        (
            "t\n.subckt s a\n.ends\n.subckt s a\n.ends\n",
            "<string>:4:1: error[duplicate_name]: subcircuit 's' is defined twice",
        ),
    ];
    for (text, expected) in cases {
        let deck = parse_str(text).unwrap();
        let e = expand(&deck).expect_err("expansion must fail");
        assert_eq!(e.to_string(), *expected, "deck:\n{text}");
    }
}
