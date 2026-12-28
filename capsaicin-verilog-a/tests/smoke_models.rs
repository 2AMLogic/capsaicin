//! The smoke-test models on disk, read through the preprocessor and the
//! parser the way a run from a command line reads them. Every file under
//! `tests/fixtures/smoke/` was written for this repository: none is copied
//! from a model or a PDK.

mod common;

use std::path::{Path, PathBuf};

use capsaicin_verilog_a::ast::*;
use capsaicin_verilog_a::{Config, FsProvider, Parser, Preprocessor, SyntaxTree};
use common::{line_column, Shifted};

fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/smoke")
        .join(relative)
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(fixture(relative)).expect("the fixture is read")
}

/// Preprocesses and parses a fixture with no diagnostic, or panics with
/// every diagnostic it has.
fn parse(relative: &str) -> SyntaxTree {
    let stream = Preprocessor::new(Config::default(), Box::new(FsProvider))
        .preprocess_file(fixture(relative))
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"));
    Parser::default()
        .parse(stream)
        .unwrap_or_else(|diagnostics| panic!("{relative}: {diagnostics}"))
}

/// Where the `nth` occurrence (from 0) of `needle` is written in the
/// fixture `relative`, with that fixture's path.
fn at(
    tree: &SyntaxTree,
    relative: &str,
    needle: &str,
    nth: usize,
) -> capsaicin_verilog_a::Location {
    let (line, column) = line_column(&read(relative), needle, nth);
    capsaicin_verilog_a::Location {
        path: tree
            .sources
            .files()
            .iter()
            .find(|file| file.path.ends_with(relative))
            .expect("the fixture was read")
            .path
            .clone(),
        line,
        column,
    }
}

fn module<'a>(tree: &'a SyntaxTree, name: &str) -> &'a Module {
    tree.descriptions
        .iter()
        .find_map(|description| match description {
            Description::Module(module) if module.name.text == name => Some(module),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no module {name}"))
}

fn texts(names: &[Name]) -> Vec<&str> {
    names.iter().map(|name| name.text.as_str()).collect()
}

fn analog(module: &Module) -> &AnalogBlock {
    module
        .items
        .iter()
        .find_map(|item| match item {
            Item::Analog(block) => Some(block),
            _ => None,
        })
        .expect("an analog block")
}

fn parameters(module: &Module) -> Vec<&ParameterDeclaration> {
    module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Declaration(Declaration::Parameter(parameter)) => Some(parameter),
            _ => None,
        })
        .collect()
}

#[test]
fn the_resistor_capacitor_and_diode_parse_with_no_diagnostic() {
    for fixture in ["resistor.va", "capacitor.va", "diode.va"] {
        let tree = parse(fixture);
        assert_eq!(
            tree.descriptions.len(),
            6,
            "{fixture}: four natures, one discipline, one module"
        );
    }
}

#[test]
fn the_disciplines_come_from_the_included_header() {
    let tree = parse("diode.va");
    let natures: Vec<&str> = tree
        .descriptions
        .iter()
        .filter_map(|description| match description {
            Description::Nature(nature) => Some(nature.name.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(natures, ["Charge", "Flux", "Voltage", "Current"]);
    let [Description::Discipline(electrical)] = &tree.descriptions[4..5] else {
        panic!("the fifth description is the discipline");
    };
    assert_eq!(electrical.name.text, "electrical");
    assert_eq!(
        electrical
            .nature(Aspect::Potential)
            .map(|nature| nature.text.as_str()),
        Some("Voltage")
    );
    assert_eq!(
        electrical
            .nature(Aspect::Flow)
            .map(|nature| nature.text.as_str()),
        Some("Current")
    );
    assert_eq!(
        tree.position(&electrical.site),
        at(&tree, "disciplines.va", "discipline electrical", 0).to_string()
    );
    // Every description of the header is written in the header file.
    for description in &tree.descriptions[..5] {
        let site = match description {
            Description::Nature(nature) => &nature.site,
            Description::Discipline(discipline) => &discipline.site,
            Description::Module(module) => &module.site,
        };
        assert!(site.start.file != module(&tree, "smoke_diode").site.start.file);
    }
}

#[test]
fn every_model_lists_its_ports_in_order_with_a_direction_and_a_discipline() {
    let tree = parse("diode.va");
    let diode = module(&tree, "smoke_diode");
    assert_eq!(
        diode
            .ports
            .iter()
            .map(|port| port.name.text.as_str())
            .collect::<Vec<_>>(),
        ["a", "c"],
        "the order of the header"
    );
    assert!(diode.ports.iter().all(|port| port.direction.is_none()));
    let [Item::Ports(direction), Item::Nets(discipline), Item::Branch(_), ..] =
        diode.items.as_slice()
    else {
        panic!(
            "the direction, the discipline and the branch come first: {:?}",
            diode.items
        )
    };
    assert_eq!(direction.direction, Direction::Inout);
    assert_eq!(texts(&direction.names), ["a", "c"]);
    assert_eq!(discipline.discipline.text, "electrical");
    assert_eq!(texts(&discipline.names), ["a", "c"]);
    assert_eq!(
        tree.position(&direction.site),
        at(&tree, "diode.va", "inout a, c;", 0).to_string()
    );

    let tree = parse("resistor.va");
    let resistor = module(&tree, "smoke_resistor");
    assert_eq!(
        resistor
            .ports
            .iter()
            .map(|port| port.name.text.as_str())
            .collect::<Vec<_>>(),
        ["p", "n"]
    );
}

#[test]
fn the_named_branch_keeps_its_endpoints_in_order() {
    let tree = parse("diode.va");
    let diode = module(&tree, "smoke_diode");
    let Some(Item::Branch(branch)) = diode
        .items
        .iter()
        .find(|item| matches!(item, Item::Branch(_)))
    else {
        panic!("a branch is declared: {:?}", diode.items)
    };
    let (first, second) = branch.endpoints().expect("two terminals");
    assert_eq!(first.name().text, "a");
    assert_eq!(
        second.map(|terminal| terminal.name().text.as_str()),
        Some("c")
    );
    assert_eq!(texts(&branch.names), ["jd"]);
    assert_eq!(
        tree.position(&branch.site),
        at(&tree, "diode.va", "branch (a, c) jd;", 0).to_string()
    );
    assert!(
        matches!(first, Terminal::Net(_)) && matches!(second, Some(Terminal::Net(_))),
        "the terminals are nets, not ports"
    );
}

#[test]
fn the_parameters_keep_their_types_defaults_and_ranges() {
    let tree = parse("resistor.va");
    let resistor = module(&tree, "smoke_resistor");
    let declared = parameters(resistor);
    assert_eq!(declared.len(), 4);
    assert!(declared
        .iter()
        .all(|declaration| declaration.keyword == ParameterKeyword::Parameter));

    let [r] = declared[0].assignments.as_slice() else {
        panic!("one assignment per declaration")
    };
    assert_eq!(declared[0].r#type, Some(ParameterType::Real));
    assert_eq!(r.value.to_string(), "1.0k");
    let ValueRange {
        keyword: RangeKeyword::From,
        bound: RangeBound::Interval(interval),
        ..
    } = &r.ranges[0]
    else {
        panic!("from (0.0:inf): {:?}", r.ranges)
    };
    assert!(!interval.low_included && !interval.high_included);
    assert_eq!(interval.high, Bound::Inf);
    assert_eq!(
        interval.low.to_string(),
        "0.0",
        "the lower bound is an expression"
    );
    assert_eq!(interval.high.to_string(), "inf");
    assert_eq!(r.ranges.len(), 1);
    assert_eq!(
        texts(std::slice::from_ref(&r.name)).concat(),
        "r",
        "the parameter is r"
    );

    let [tc1] = declared[1].assignments.as_slice() else {
        panic!("one assignment")
    };
    assert_eq!(tc1.value.to_string(), "0.0");
    let ValueRange {
        bound: RangeBound::Interval(closed),
        ..
    } = &tc1.ranges[0]
    else {
        panic!("from [-0.1:0.1]")
    };
    assert!(
        closed.low_included && closed.high_included,
        "brackets include both ends"
    );
    assert_eq!(
        closed.low.to_string(),
        "-0.1",
        "a negative bound is a negation"
    );
    assert_eq!(closed.high.to_string(), "0.1");

    let [count] = declared[2].assignments.as_slice() else {
        panic!("one assignment")
    };
    assert_eq!(declared[2].r#type, Some(ParameterType::Integer));
    assert_eq!(count.value.to_string(), "1");
    let ValueRange {
        bound: RangeBound::Interval(half_open),
        ..
    } = &count.ranges[0]
    else {
        panic!("from [1:inf)")
    };
    assert!(half_open.low_included && !half_open.high_included);
    assert_eq!(half_open.high, Bound::Inf);
    let ValueRange {
        keyword: RangeKeyword::Exclude,
        bound: RangeBound::Single(excluded),
        ..
    } = &count.ranges[1]
    else {
        panic!("exclude 2")
    };
    assert_eq!(excluded.to_string(), "2");

    let [name] = declared[3].assignments.as_slice() else {
        panic!("one assignment")
    };
    assert_eq!(declared[3].r#type, Some(ParameterType::String));
    assert_eq!(name.value.to_string(), "\"smoke_resistor\"");
    assert!(name.ranges.is_empty());
    assert_eq!(
        tree.position(&declared[0].site),
        at(&tree, "resistor.va", "parameter real r", 0).to_string(),
        "the site of a declaration starts at its keyword, not at an attribute"
    );
    assert_eq!(
        tree.position(&r.value.site),
        at(&tree, "resistor.va", "1.0k", 0).to_string()
    );
    assert_eq!(
        tree.position(&r.ranges[0].site),
        at(&tree, "resistor.va", "from (0.0:inf)", 0).to_string()
    );
}

#[test]
fn the_attributes_are_parsed_with_their_values() {
    let tree = parse("resistor.va");
    let resistor = module(&tree, "smoke_resistor");
    let declared = parameters(resistor);
    assert_eq!(declared[0].attributes.len(), 2);
    let units = &declared[0].attributes[1];
    assert_eq!(
        units.name.text, "units",
        "a reserved word can be an attribute name"
    );
    assert_eq!(
        units.value.as_ref().map(ToString::to_string),
        Some("\"Ohms\"".to_string())
    );
    assert_eq!(
        tree.position(&units.site),
        at(&tree, "resistor.va", "units = \"Ohms\"", 0).to_string()
    );
    let [count] = &declared[2].attributes[..] else {
        panic!("one attribute")
    };
    assert_eq!(count.name.text, "desc");
    assert_eq!(
        count.value.as_ref().map(ToString::to_string),
        Some("\"resistors in series\"".to_string())
    );
    assert!(declared[3].attributes.is_empty());
}

#[test]
fn the_resistor_contributes_current_through_the_series_resistance() {
    let tree = parse("resistor.va");
    let resistor = module(&tree, "smoke_resistor");
    let StatementKind::Block(block) = &analog(resistor).body.kind else {
        panic!("a block")
    };
    let [_, Statement {
        kind: StatementKind::Contribution { target, value },
        ..
    }] = block.statements.as_slice()
    else {
        panic!("an assignment followed by a contribution")
    };
    assert_eq!(target.to_string(), "I(res)");
    assert_eq!(
        value.to_string(),
        "v / (count * r * (1.0 + tc1 * ($temperature - 273.15)))"
    );
}

#[test]
fn the_analog_block_keeps_its_statements_in_order() {
    let tree = parse("diode.va");
    let diode = module(&tree, "smoke_diode");
    let block = analog(diode);
    let StatementKind::Block(block) = &block.body.kind else {
        panic!("the diode's analog block is a begin end block")
    };
    assert_eq!(
        block.name.as_ref().map(|name| name.text.as_str()),
        Some("evaluate")
    );
    assert_eq!(block.declarations.len(), 1);
    let [Declaration::Variables(variables)] = block.declarations.as_slice() else {
        panic!("real vd, id;")
    };
    assert_eq!(variables.r#type, VariableType::Real);
    assert_eq!(
        texts(
            &variables
                .variables
                .iter()
                .map(|v| v.name.clone())
                .collect::<Vec<_>>()
        ),
        ["vd", "id"]
    );
    assert!(variables.variables.iter().all(|v| v.initial.is_none()));

    let statements = &block.statements;
    assert_eq!(statements.len(), 3);
    let StatementKind::Assignment { target, value } = &statements[0].kind else {
        panic!("vd = ...; is an assignment")
    };
    assert_eq!(target.to_string(), "vd");
    assert_eq!(value.to_string(), "V(a, c)");
    let StatementKind::Assignment { target, value } = &statements[1].kind else {
        panic!("id = ...;")
    };
    assert_eq!(target.to_string(), "id");
    assert_eq!(value.to_string(), "is * (exp(vd / (n * $vt)) - 1.0)");
    let StatementKind::Contribution { target, value } = &statements[2].kind else {
        panic!("I(jd) <+ id; is a contribution")
    };
    assert_eq!(target.to_string(), "I(jd)");
    assert_eq!(value.to_string(), "id");

    for (statement, needle) in statements
        .iter()
        .zip(["vd = V(a, c)", "id = is *", "I(jd) <+ id"])
    {
        assert_eq!(
            tree.position(&statement.site),
            at(&tree, "diode.va", needle, 0).to_string(),
            "each statement starts where it is written"
        );
    }
}

#[test]
fn a_contribution_from_a_macro_points_into_the_macro_and_names_the_invocation() {
    let tree = parse("capacitor.va");
    let capacitor = module(&tree, "smoke_capacitor");
    let StatementKind::Block(block) = &analog(capacitor).body.kind else {
        panic!("a block")
    };
    assert_eq!(block.statements.len(), 2);
    let StatementKind::Contribution { target, value } = &block.statements[0].kind else {
        panic!("a contribution")
    };
    assert_eq!(target.to_string(), "I(p, n)");
    assert_eq!(
        tree.position(&target.site),
        at(&tree, "capacitor.va", "I(p, n) <+ `SMOKE", 0).to_string(),
        "the target is the module's own text"
    );
    assert!(tree.notes(&target.site).is_empty());
    // The argument `c` is the caller's own token; the operator and the
    // rest are the macro's text.
    assert_eq!(value.to_string(), "ddt(c * V(p, n))");
    let call = at(&tree, "capacitor.va", "`SMOKE_CAPACITOR_CURRENT(c)", 0);
    let definition = at(&tree, "capacitor.va", "ddt(c * V(p, n))", 0);
    assert_eq!(
        tree.position(&value.site),
        definition.to_string(),
        "the value is the text of the macro, where the macro wrote it"
    );
    assert_eq!(
        tree.notes(&value.site),
        vec![format!(
            "while expanding macro `SMOKE_CAPACITOR_CURRENT invoked at {call}"
        )]
    );
    // The argument is the caller's own text: it keeps the position it was
    // written at and records no invocation.
    let ExprKind::Call(ddt) = &value.kind else {
        panic!("a call to ddt")
    };
    assert_eq!(ddt.callee, Callee::Keyword("ddt"));
    let [charge] = ddt.arguments.as_slice() else {
        panic!("one charge operand")
    };
    let ExprKind::Binary(BinaryOp::Multiply, left, voltage) = &charge.kind else {
        panic!("charge is capacitance times voltage")
    };
    assert_eq!(voltage.to_string(), "V(p, n)");
    assert_eq!(left.to_string(), "c");
    assert_eq!(
        tree.position(&left.site),
        call.clone()
            .shifted_by("`SMOKE_CAPACITOR_CURRENT(".len())
            .to_string()
    );
    assert!(tree.notes(&left.site).is_empty());
}

#[test]
fn a_module_header_with_directions_declares_its_ports() {
    let tree = common::tree("module m(inout electrical a, b, input c); endmodule");
    let [Description::Module(module)] = &tree.descriptions[..] else {
        panic!("one module")
    };
    let ports: Vec<(&str, Option<Direction>, Option<&str>)> = module
        .ports
        .iter()
        .map(|port| {
            (
                port.name.text.as_str(),
                port.direction,
                port.discipline.as_ref().map(|name| name.text.as_str()),
            )
        })
        .collect();
    assert_eq!(
        ports,
        [
            ("a", Some(Direction::Inout), Some("electrical")),
            ("b", Some(Direction::Inout), Some("electrical")),
            ("c", Some(Direction::Input), None),
        ]
    );
}
