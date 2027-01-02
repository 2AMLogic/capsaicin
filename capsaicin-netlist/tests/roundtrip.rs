//! Every deck in `tests/decks` parses, expands and round-trips through the
//! debug printer: printing the tree and parsing the print yields the same
//! tree again, and the print is a fixed point.

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin_netlist::{
    expand, parse_str, Deck, Element, ExprKind, FlatElement, Parser, SaveCard, SaveVector,
    Statement,
};

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/decks")
}

fn corpus() -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(decks_dir())
        .expect("tests/decks exists")
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

#[test]
fn the_corpus_is_not_empty() {
    assert!(
        corpus().len() >= 8,
        "the test set should hold a representative set of linear decks"
    );
}

#[test]
fn every_deck_parses_expands_and_round_trips() {
    for path in corpus() {
        let deck = Parser::new()
            .parse_file(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let flat = expand(&deck).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            !flat.elements.is_empty(),
            "{}: no elements after expansion",
            path.display()
        );
        for element in &flat.elements {
            assert!(
                element.nodes().iter().all(|n| !n.is_empty()),
                "{}: empty node name",
                path.display()
            );
        }
        let printed = deck.to_string();
        let reparsed = parse_str(&printed).unwrap_or_else(|e| {
            panic!(
                "{}: printed deck does not parse: {e}\n{printed}",
                path.display()
            )
        });
        assert_eq!(
            reparsed,
            deck,
            "{}: round trip changed the tree",
            path.display()
        );
        assert_eq!(
            reparsed.to_string(),
            printed,
            "{}: printer is not a fixed point",
            path.display()
        );
    }
}

#[test]
fn included_files_are_inlined_and_named_in_the_source_map() {
    let deck = Parser::new()
        .parse_file(decks_dir().join("include_lib.sp"))
        .unwrap();
    let paths: Vec<&str> = deck
        .sources
        .files()
        .iter()
        .map(|f| f.path.as_str())
        .collect();
    assert_eq!(paths.len(), 4, "{paths:?}");
    assert!(paths[1].ends_with("lib/rc_section.sp"), "{paths:?}");
    assert!(
        paths[2].ends_with("lib/corners.sp") && paths[3].ends_with("lib/corners.sp"),
        "{paths:?}"
    );
    let flat = expand(&deck).unwrap();
    let names: Vec<&str> = flat.elements.iter().map(|e| e.name()).collect();
    assert_eq!(
        names,
        ["v1", "x1.r1", "x1.c1", "x2.r1", "x2.c1", "rload", "rl2"]
    );
    let nodes = flat.node_names();
    assert_eq!(
        nodes,
        ["0", "fast", "in", "slow"],
        "ports map to the nodes the instance connects"
    );
    let x1c1 = flat.elements.iter().find(|e| e.name() == "x1.c1").unwrap();
    assert_eq!(x1c1.nodes(), ["fast", "0"]);
    let r = flat.elements.iter().find(|e| e.name() == "x1.r1").unwrap();
    let capsaicin_netlist::FlatElement::Resistor { ohms, .. } = r else {
        panic!()
    };
    assert_eq!(*ohms, 1000.0);
}

#[test]
fn parse_str_and_parse_file_agree_on_the_same_text() {
    for path in corpus() {
        let text = fs::read_to_string(&path).unwrap();
        if text
            .lines()
            .any(|l| l.trim_start().starts_with(".include") || l.trim_start().starts_with(".lib "))
        {
            continue;
        }
        let from_str = parse_str(&text).unwrap();
        let from_file = Parser::new().parse_file(&path).unwrap();
        assert_eq!(from_str.title, from_file.title);
        assert_eq!(from_str.to_string(), from_file.to_string());
    }
}

#[test]
fn printed_decks_are_valid_decks() {
    for path in corpus() {
        let deck: Deck = Parser::new().parse_file(&path).unwrap();
        let printed = deck.to_string();
        assert!(
            printed.ends_with(".end\n") || !text_has_end_card(&fs::read_to_string(&path).unwrap()),
            "{path:?}"
        );
        for line in printed.lines().skip(1) {
            assert!(
                !line.starts_with('+'),
                "continuation lines must be joined: {line:?}"
            );
            assert!(!line.contains(" .end "), "{line:?}");
        }
    }
}

fn text_has_end_card(text: &str) -> bool {
    text.lines()
        .any(|l| l.trim_start().eq_ignore_ascii_case(".end"))
}

/// The DC value of every voltage source after expansion.
fn source_volts(deck: &Deck) -> Vec<f64> {
    expand(deck)
        .unwrap()
        .elements
        .iter()
        .filter_map(|e| match e {
            FlatElement::VoltageSource { dc, .. } => Some(*dc),
            _ => None,
        })
        .collect()
}

#[test]
fn printing_preserves_subcircuit_parameter_order() {
    for text in [
        include_str!("probes/subckt_parameter_collisions.sp"),
        include_str!("probes/subckt_temper_parameters.sp"),
    ] {
        let deck = parse_str(text).unwrap();
        let printed = deck.to_string();
        let reparsed = parse_str(&printed).unwrap();
        assert_eq!(source_volts(&reparsed), source_volts(&deck));
        assert_eq!(reparsed.to_string(), printed);
    }
}

#[test]
fn edited_equalities_use_the_current_expression_for_substitution() {
    let mut deck = parse_str(
        "t\n.param p=50\nX1 a b s q=8\n.subckt s a b params: q={(p)==3} p={temper} temper=3\n\
         V1 a 0 {q}\nV2 b 0 {(p)==3}\n.ends\n",
    )
    .unwrap();
    assert_eq!(source_volts(&deck), [1.0, 1.0]);
    let replacement = parse_str("t\n.param x={p==3}\n").unwrap();
    let Statement::Param(card) = &replacement.statements[0] else {
        panic!("a .param card")
    };
    let Statement::SubcktDef(def) = &mut deck.statements[2] else {
        panic!("the definition of s")
    };
    let Statement::Element(Element::VoltageSource(source)) = &mut def.body[1] else {
        panic!("the second source")
    };
    // Retain both outer spans. In both places the new spelling is p==3.
    def.params[0].1.kind = card.assignments[0].1.kind.clone();
    source.dc.as_mut().unwrap().kind = card.assignments[0].1.kind.clone();
    assert_eq!(source_volts(&deck), [8.0, 0.0]);
    assert_eq!(
        source_volts(&parse_str(&deck.to_string()).unwrap()),
        [8.0, 0.0]
    );
}

/// Finding the order of a call reparses its values. That must not happen at
/// the bottom of a chain of instances, where the parser's recursion adds to
/// the expander's and overflows a test thread's default stack.
#[test]
fn a_nested_value_expands_at_the_bottom_of_a_deep_instance_chain() {
    const DEPTH: usize = 80;
    let nested = |digit: u32| format!("{}{digit}{}", "(".repeat(120), ")".repeat(120));
    let mut text = String::from("t\nX0 z s0\n");
    for i in 0..DEPTH - 1 {
        text += &format!(".subckt s{i} out\nX1 out s{}", i + 1);
        if i == DEPTH - 2 {
            text += &format!(" p={{{}}}", nested(1));
        }
        // Definitions stay shallow: only the instances nest.
        text += "\n.ends\n";
    }
    text += &format!(
        ".subckt s{} out params: p=0 q={{{}}}\n.param r={{{}}}\nV1 out 0 {{p+q+r}}\n.ends\n.end\n",
        DEPTH - 1,
        nested(2),
        nested(4),
    );
    let deck = parse_str(&text).unwrap();
    assert_eq!(source_volts(&deck), [7.0]);
}

/// A caller may replace a parameter's value and leave its span alone. The
/// new value, not the text it replaced, then sets the order of the call.
#[test]
fn an_edited_parameter_expands_as_it_prints() {
    let number = ExprKind::Num(3.0);
    let sum = parse_str("t\n.param x={1+2}\n").unwrap();
    let Statement::Param(card) = &sum.statements[0] else {
        panic!("a .param card")
    };
    let sum = card.assignments[0].1.kind.clone();
    for (written, edited, before, after) in [
        // A number is bound before p={g} and a sum after it.
        ("{2+3}", &number, 7.0, 3.0),
        ("{+-5}", &number, 7.0, 3.0),
        ("5", &sum, 5.0, 7.0),
    ] {
        let mut deck = parse_str(&format!(
            "t\n.param g=7\nX1 z s p={{g}}\n.subckt s out params: p=0 g={written}\n\
             V1 out 0 {{p}}\n.ends\n.end\n"
        ))
        .unwrap();
        assert_eq!(source_volts(&deck), [before], "{written}");
        let Statement::SubcktDef(def) = &mut deck.statements[2] else {
            panic!("the definition of s")
        };
        def.params[1].1.kind = edited.clone();
        assert_eq!(source_volts(&deck), [after], "{written} edited");
        let printed = deck.to_string();
        let reparsed = parse_str(&printed).unwrap();
        assert_eq!(source_volts(&reparsed), [after], "{printed}");
        assert_eq!(reparsed.to_string(), printed);
    }
}

/// A negation after an operator negates the next number, so the printer
/// must keep a bracketed negation together: printing, reparsing and
/// expanding gives the same source voltage.
#[test]
fn printed_negations_keep_their_operands_in_operator_positions() {
    for (text, volts) in [
        ("2*(-(3+1))+1", -7.0),
        ("1?(-abs(3)):4", -3.0),
        ("0?4:(-abs(3))", -3.0),
        ("1+2*(-(3+1))", -7.0),
        ("2^(-(3))+1", 1.125),
        ("max(-(3+1), -(2))", -2.0),
        ("-(3+1)*2", -8.0),
    ] {
        let deck = parse_str(&format!("t\nV1 o 0 {{{text}}}\nR1 o 0 1\n.end\n")).unwrap();
        assert_eq!(source_volts(&deck), [volts], "{text}");
        let printed = deck.to_string();
        let reparsed = parse_str(&printed)
            .unwrap_or_else(|e| panic!("{text}: printed deck does not parse: {e}\n{printed}"));
        assert_eq!(
            source_volts(&reparsed),
            [volts],
            "{text} printed as\n{printed}"
        );
        assert_eq!(reparsed.to_string(), printed, "{text}");
    }
}

#[test]
fn a_signed_power_base_round_trips_at_the_depth_limit() {
    let expr = "1+".repeat(251) + "2^-(3)+1^2";
    let deck = parse_str(&format!("t\nV1 o 0 {{{expr}}}\n.end\n")).unwrap();
    assert_eq!(source_volts(&deck), [260.0]);
    let reparsed = parse_str(&deck.to_string()).unwrap();
    assert_eq!(source_volts(&reparsed), [260.0]);
}

fn voltage(name: &str) -> SaveVector {
    SaveVector::Voltage(name.to_string())
}

/// The `.save` lines of the corpus decks, as written there, parse. Three
/// of the four decks are refused before their `.save` card (a PDK
/// library, or MOSFETs), so each line is read on its own in a linear
/// deck; the fourth is linear and is parsed whole.
#[test]
fn the_save_lines_of_the_corpus_decks_parse() {
    let decks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/decks");
    let cases: [(&str, Vec<SaveVector>); 4] = [
        (
            "generic/rc-ladder-1000-tran-long.spice",
            vec![voltage("in"), voltage("n500"), voltage("n1000")],
        ),
        (
            "generic/ring-osc-1001-tran-long.spice",
            vec![
                voltage("x0"),
                voltage("x500"),
                voltage("x1000"),
                voltage("vdd#branch"),
            ],
        ),
        (
            "sky130/ring-osc-201-tran.spice",
            vec![
                voltage("x0"),
                voltage("x100"),
                voltage("x200"),
                voltage("vdd#branch"),
            ],
        ),
        (
            "gf180mcu/ring-osc-201-tran.spice",
            vec![
                voltage("x0"),
                voltage("x100"),
                voltage("x200"),
                voltage("vdd#branch"),
            ],
        ),
    ];
    for (relative, vectors) in cases {
        let path = decks.join(relative);
        let text = fs::read_to_string(&path).unwrap();
        let mut saves = text
            .lines()
            .filter(|line| line.trim_start().to_ascii_lowercase().starts_with(".save"));
        let save = saves.next().expect("a .save line");
        assert!(saves.next().is_none(), "{relative}: one .save line");
        let deck = parse_str(&format!(
            "t\nV1 in 0 1\nR1 in 0 1k\nX1 in 0 s\n.subckt s a\nR2 a 0 1k\nV2 vdd 0 0\n.ends s\n{save}\n.tran 1u 2u\n"
        ))
        .unwrap_or_else(|e| panic!("{relative}: {e}"));
        let Statement::Save(card) = &deck.statements[4] else {
            panic!("{relative}: .save is not read")
        };
        assert_eq!(card.vectors, vectors, "{relative}");
        assert_eq!(parse_str(&deck.to_string()).unwrap(), deck, "{relative}");
    }

    let deck = Parser::new()
        .parse_file(decks.join("generic/rc-ladder-1000-tran-long.spice"))
        .unwrap();
    let saves: Vec<&SaveCard> = deck
        .statements
        .iter()
        .filter_map(|statement| match statement {
            Statement::Save(card) => Some(card),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 1);
    assert_eq!(
        saves[0].vectors,
        [voltage("in"), voltage("n500"), voltage("n1000")]
    );
    assert_eq!(expand(&deck).unwrap().elements.len(), 2001);
    assert_eq!(parse_str(&deck.to_string()).unwrap(), deck);
}
