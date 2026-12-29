//! The tree the parser builds for input the subset accepts, shape by shape:
//! ports, branches, parameters, variables, statements, access functions,
//! operators, calls and where each of them was written. The inputs are
//! short and written here; the tree is in memory.

mod common;

use capsaicin_verilog_a::ast::*;
use capsaicin_verilog_a::{Config, Limits, Parser};
use common::{module, parse_with, tree};

/// The module called `name` of a tree.
fn find_module<'a>(tree: &'a capsaicin_verilog_a::SyntaxTree, name: &str) -> &'a Module {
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

/// The statements of the analog block of a module, in source order.
fn statements(module: &Module) -> Vec<&Statement> {
    analog(module).body.flatten()
}

fn declarations(module: &Module) -> Vec<&Declaration> {
    module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Declaration(declaration) => Some(declaration),
            _ => None,
        })
        .collect()
}

fn interval(value_range: &ValueRange) -> &Interval {
    match &value_range.bound {
        RangeBound::Interval(interval) => interval,
        RangeBound::Single(_) => panic!("expected an interval, found {value_range}"),
    }
}

fn parameters(module: &Module) -> Vec<&ParameterDeclaration> {
    declarations(module)
        .into_iter()
        .filter_map(|declaration| match declaration {
            Declaration::Parameter(parameter) => Some(parameter),
            Declaration::Variables(_) => None,
        })
        .collect()
}

fn branches(module: &Module) -> Vec<&BranchDeclaration> {
    module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Branch(branch) => Some(branch),
            _ => None,
        })
        .collect()
}

fn assignment(statement: &Statement) -> (&Expr, &Expr) {
    match &statement.kind {
        StatementKind::Assignment { target, value } => (target, value),
        other => panic!("expected an assignment, found {other:?}"),
    }
}

fn contribution(statement: &Statement) -> (&Expr, &Expr) {
    match &statement.kind {
        StatementKind::Contribution { target, value } => (target, value),
        other => panic!("expected a contribution, found {other:?}"),
    }
}

/// The value of the one assignment of the analog block of a module.
fn value_of(source: &str) -> (capsaicin_verilog_a::SyntaxTree, Expr) {
    let tree = tree(source);
    let value = {
        let module = find_module(&tree, "m");
        let statements = statements(module);
        let [statement] = statements.as_slice() else {
            panic!("one statement in {source}")
        };
        assignment(statement).1.clone()
    };
    (tree, value)
}

fn printed(source: &str) -> String {
    value_of(source).1.to_string()
}

/// The structure of an expression, without its positions: `(+ a (* b c))`.
fn shape(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::Ident(name) => name.text.clone(),
        ExprKind::Integer(text) | ExprKind::Real(text) => text.clone(),
        ExprKind::Paren(inner) => format!("(paren {})", shape(inner)),
        ExprKind::Unary(op, inner) => format!("({} {})", op.symbol(), shape(inner)),
        ExprKind::Binary(op, left, right) => {
            format!("({} {} {})", op.symbol(), shape(left), shape(right))
        }
        ExprKind::Conditional(condition, then, otherwise) => format!(
            "(?: {} {} {})",
            shape(condition),
            shape(then),
            shape(otherwise)
        ),
        ExprKind::String(value) => format!("\"{value}\""),
        other => format!("({other:?}"),
    }
}

#[test]
fn the_ports_keep_the_order_of_the_header_and_the_body_gives_their_direction() {
    let m = module("module m(c, a, b); input a; inout b, c; electrical a, b, c; endmodule");
    assert_eq!(
        m.ports
            .iter()
            .map(|port| port.name.text.as_str())
            .collect::<Vec<_>>(),
        ["c", "a", "b"],
        "the order of the header"
    );
    assert!(m
        .ports
        .iter()
        .all(|port| port.direction.is_none() && port.discipline.is_none()));
    assert_eq!(m.name.text, "m");
    let [Item::Ports(input), Item::Ports(inout), Item::Nets(nets)] = m.items.as_slice() else {
        panic!("{:?}", m.items)
    };
    assert_eq!(input.direction, Direction::Input);
    assert_eq!(texts(&input.names), ["a"]);
    assert_eq!(inout.direction, Direction::Inout);
    assert_eq!(texts(&inout.names), ["b", "c"]);
    assert_eq!(nets.discipline.text, "electrical");
    assert_eq!(texts(&nets.names), ["a", "b", "c"]);

    let m = module("module m(inout electrical a, b, input c); endmodule");
    let ports: Vec<_> = m
        .ports
        .iter()
        .map(|port| {
            (
                port.direction,
                port.discipline.as_ref().map(|d| d.text.as_str()),
            )
        })
        .collect();
    assert_eq!(
        ports,
        [
            (Some(Direction::Inout), Some("electrical")),
            (Some(Direction::Inout), Some("electrical")),
            (Some(Direction::Input), None),
        ]
    );
    let m = module("module m(); endmodule");
    assert!(m.ports.is_empty());
    let m = module("module m; endmodule");
    assert!(m.ports.is_empty());
}

#[test]
fn a_named_branch_keeps_its_endpoints_in_order() {
    let m = module(
        "module m; electrical p, n; branch (p, n) fwd; branch (n, p) rev; branch (p) down; \
         branch (<p>) probe; branch (p, n) a, b; endmodule",
    );
    let found = branches(&m);
    assert_eq!(found.len(), 5);
    let endpoints: Vec<(&str, Option<&str>)> = found
        .iter()
        .map(|branch| {
            let (first, second) = branch
                .endpoints()
                .expect("a branch has one or two terminals");
            (
                first.name().text.as_str(),
                second.map(|t| t.name().text.as_str()),
            )
        })
        .collect();
    assert_eq!(
        endpoints,
        [
            ("p", Some("n")),
            ("n", Some("p")),
            ("p", None),
            ("p", None),
            ("p", Some("n"))
        ]
    );
    assert_ne!(
        found[0].terminals, found[1].terminals,
        "reversing the endpoints gives another branch"
    );
    assert!(
        matches!(found[3].terminals[0], Terminal::Port(_)),
        "branch (<p>) is across a port"
    );
    assert_eq!(texts(&found[4].names), ["a", "b"]);
    assert_eq!(
        found[2].endpoints().unwrap().1,
        None,
        "one terminal means the other is ground"
    );
}

#[test]
fn the_parameters_keep_their_types_defaults_and_ranges() {
    let m = module(concat!(
        "module m;",
        "parameter real r = 1.0k from (0.0:inf);",
        "parameter real gain = 1 from [1:1000] exclude 7.5;",
        "parameter real v = 0 from [0:inf) exclude (10:20) exclude (30:40];",
        "parameter real neg = -15 from [-50:0);",
        "parameter real wide = 0.0 from [-inf:inf);",
        "parameter integer size = 16;",
        "parameter w = 2 * 3;",
        "localparam real half = 0.5;",
        "parameter string name = \"nmos\", other = \"pmos\";",
        "parameter real a = 1.0, b = a * 2.0 from (0:a);",
        "endmodule"
    ));
    let declared = parameters(&m);
    assert_eq!(declared.len(), 10);
    assert!(declared[..7]
        .iter()
        .all(|d| d.keyword == ParameterKeyword::Parameter));
    assert_eq!(declared[7].keyword, ParameterKeyword::Localparam);
    assert!(declared[8..]
        .iter()
        .all(|d| d.keyword == ParameterKeyword::Parameter));

    let types: Vec<Option<ParameterType>> = declared.iter().map(|d| d.r#type).collect();
    assert_eq!(
        types,
        [
            Some(ParameterType::Real),
            Some(ParameterType::Real),
            Some(ParameterType::Real),
            Some(ParameterType::Real),
            Some(ParameterType::Real),
            Some(ParameterType::Integer),
            None,
            Some(ParameterType::Real),
            Some(ParameterType::String),
            Some(ParameterType::Real),
        ]
    );
    let defaults: Vec<String> = declared
        .iter()
        .flat_map(|d| d.assignments.iter())
        .map(|a| a.value.to_string())
        .collect();
    assert_eq!(
        defaults,
        [
            "1.0k", "1", "0", "-15", "0.0", "16", "2 * 3", "0.5", "\"nmos\"", "\"pmos\"", "1.0",
            "a * 2.0"
        ]
    );
    let names: Vec<&str> = declared
        .iter()
        .flat_map(|d| d.assignments.iter())
        .map(|a| a.name.text.as_str())
        .collect();
    assert_eq!(
        names,
        ["r", "gain", "v", "neg", "wide", "size", "w", "half", "name", "other", "a", "b"]
    );

    let a = |d: usize, n: usize| &declared[d].assignments[n];

    assert_eq!(a(0, 0).ranges.len(), 1);
    assert_eq!(a(0, 0).ranges[0].keyword, RangeKeyword::From);
    let open = interval(&a(0, 0).ranges[0]);
    assert!(
        !open.low_included && !open.high_included,
        "parentheses exclude both ends"
    );
    assert_eq!(open.low.to_string(), "0.0");
    assert_eq!(open.high, Bound::Inf);

    let closed = interval(&a(1, 0).ranges[0]);
    assert!(
        closed.low_included && closed.high_included,
        "brackets include both ends"
    );
    assert_eq!(closed.low.to_string(), "1");
    assert_eq!(closed.high.to_string(), "1000");
    assert_eq!(a(1, 0).ranges[1].keyword, RangeKeyword::Exclude);
    assert_eq!(
        a(1, 0).ranges[1].bound.to_string(),
        "7.5",
        "exclude followed by one value"
    );

    let half_open = interval(&a(2, 0).ranges[0]);
    assert!(
        half_open.low_included && !half_open.high_included,
        "[0:inf) includes 0 only"
    );
    let [excluded, again] = &a(2, 0).ranges[1..] else {
        panic!("two exclusions")
    };
    assert!(excluded.keyword == RangeKeyword::Exclude && again.keyword == RangeKeyword::Exclude);
    let excluded = interval(excluded);
    assert!(!excluded.low_included && !excluded.high_included);
    let again = interval(again);
    assert!(
        !again.low_included && again.high_included,
        "(30:40] includes 40 only"
    );
    assert_eq!(again.low.to_string(), "30");

    let negative = interval(&a(3, 0).ranges[0]);
    assert!(
        negative.low_included && !negative.high_included,
        "[-50:0) includes -50 only"
    );
    assert_eq!(negative.low.to_string(), "-50");
    assert_eq!(negative.high.to_string(), "0");
    assert!(matches!(
        a(3, 0).value.kind,
        ExprKind::Unary(UnaryOp::Minus, _)
    ));

    let wide = interval(&a(4, 0).ranges[0]);
    assert_eq!(wide.low, Bound::NegInf);
    assert_eq!(wide.high, Bound::Inf);
    assert!(wide.low_included && !wide.high_included);

    assert!(a(5, 0).ranges.is_empty());
    assert!(a(6, 0).ranges.is_empty());
    assert!(a(7, 0).ranges.is_empty());
    assert!(a(8, 0).ranges.is_empty() && a(8, 1).ranges.is_empty());
    let from_parameter = interval(&a(9, 1).ranges[0]);
    assert_eq!(
        from_parameter.high.to_string(),
        "a",
        "a bound can name a parameter"
    );
    assert_eq!(from_parameter.low.to_string(), "0");
}

#[test]
fn an_exclusion_can_start_with_a_parenthesised_constant_expression() {
    let m = module(concat!(
        "module m; parameter real r = 0 exclude (2) exclude (1 + 1) * 2 ",
        "exclude (a ? b : c) exclude ((a ? b : c) + 1:9] ",
        "exclude (a ? b : c:9); endmodule",
    ));
    let ranges = &parameters(&m)[0].assignments[0].ranges;
    let [simple, product, conditional, nested_interval, open_interval] = ranges.as_slice() else {
        panic!("five exclusions")
    };
    for (range, expected) in [
        (simple, "(paren 2)"),
        (product, "(* (paren (+ 1 1)) 2)"),
        (conditional, "(paren (?: a b c))"),
    ] {
        let RangeBound::Single(value) = &range.bound else {
            panic!("single value")
        };
        assert_eq!(shape(value), expected);
    }
    assert!(interval(nested_interval).high_included);
    assert_eq!(interval(nested_interval).low.to_string(), "(a ? b : c) + 1");
    assert!(!interval(open_interval).high_included);
    assert_eq!(interval(open_interval).low.to_string(), "a ? b : c");
}

#[test]
fn a_range_on_an_integer_or_a_string_parameter_is_read_the_same_way() {
    let m = module("module m; parameter integer n = 1 exclude 0; endmodule");
    let ValueRange {
        keyword,
        bound: RangeBound::Single(value),
        ..
    } = &parameters(&m)[0].assignments[0].ranges[0]
    else {
        panic!("exclude 0")
    };
    assert_eq!(*keyword, RangeKeyword::Exclude);
    assert_eq!(value.to_string(), "0");
}

#[test]
fn the_variables_keep_their_types_and_initialisers() {
    let m = module("module m; real a, b = 1.5, c; integer i, j = 2 * 3; endmodule");
    let found = declarations(&m);
    let [Declaration::Variables(reals), Declaration::Variables(integers)] = found.as_slice() else {
        panic!("{found:?}")
    };
    assert_eq!(reals.r#type, VariableType::Real);
    assert_eq!(integers.r#type, VariableType::Integer);
    let initialisers: Vec<Option<String>> = reals
        .variables
        .iter()
        .map(|v| v.initial.as_ref().map(ToString::to_string))
        .collect();
    assert_eq!(initialisers, [None, Some("1.5".to_string()), None]);
    assert_eq!(
        texts(
            &reals
                .variables
                .iter()
                .map(|v| v.name.clone())
                .collect::<Vec<_>>()
        ),
        ["a", "b", "c"]
    );
    assert_eq!(
        integers.variables[1]
            .initial
            .as_ref()
            .map(ToString::to_string),
        Some("2 * 3".to_string())
    );
}

#[test]
fn the_analog_block_keeps_its_statements_in_order() {
    let m = module(concat!(
        "module m; real x, y; analog begin\n",
        "x = 1.0;\n",
        "y = x + 2.0;\n",
        "V(a) <+ y;\n",
        "I(a, b) <+ 1.0;\n",
        "if (x > 0.0) begin y = 1.0; end else if (x < 0.0) y = 2.0; else y = 3.0;\n",
        "begin : inner real t; integer k = 0; t = 1.0; x = t; end\n",
        "$strobe(\"x = %g\", x);\n",
        ";\n",
        "end endmodule"
    ));
    let block = analog(&m);
    let StatementKind::Block(block) = &block.body.kind else {
        panic!("the analog block is a begin end block")
    };
    assert!(block.name.is_none());
    assert!(block.declarations.is_empty());
    assert_eq!(block.statements.len(), 8);
    let kinds: Vec<String> = block
        .statements
        .iter()
        .map(|statement| match &statement.kind {
            StatementKind::Assignment { .. } => "assignment",
            StatementKind::Contribution { .. } => "contribution",
            StatementKind::Block(_) => "block",
            StatementKind::If(_) => "if",
            StatementKind::Case(_) => "case",
            StatementKind::While { .. } => "while",
            StatementKind::SystemTask { .. } => "task",
            StatementKind::Empty => "empty",
            StatementKind::InitialStep(_) => "initial_step",
        })
        .map(String::from)
        .collect();
    assert_eq!(
        kinds,
        [
            "assignment",
            "assignment",
            "contribution",
            "contribution",
            "if",
            "block",
            "task",
            "empty"
        ]
    );

    let (target, value) = assignment(&block.statements[0]);
    assert_eq!([target.to_string(), value.to_string()], ["x", "1.0"]);
    let (target, value) = assignment(&block.statements[1]);
    assert_eq!([target.to_string(), value.to_string()], ["y", "x + 2.0"]);
    let (target, value) = contribution(&block.statements[2]);
    assert_eq!([target.to_string(), value.to_string()], ["V(a)", "y"]);
    let (target, value) = contribution(&block.statements[3]);
    assert_eq!([target.to_string(), value.to_string()], ["I(a, b)", "1.0"]);

    let StatementKind::If(condition) = &block.statements[4].kind else {
        panic!("an if")
    };
    assert_eq!(condition.arms.len(), 2, "if and else if are two arms");
    assert_eq!(condition.arms[0].0.to_string(), "x > 0.0");
    assert!(matches!(condition.arms[0].1.kind, StatementKind::Block(_)));
    assert_eq!(condition.arms[1].0.to_string(), "x < 0.0");
    assert_eq!(assignment(&condition.arms[1].1).1.to_string(), "2.0");
    let otherwise = condition.otherwise.as_deref().expect("an else");
    assert_eq!(assignment(otherwise).1.to_string(), "3.0");

    let StatementKind::Block(inner) = &block.statements[5].kind else {
        panic!("a named block")
    };
    assert_eq!(
        inner.name.as_ref().map(|name| name.text.as_str()),
        Some("inner")
    );
    assert_eq!(inner.declarations.len(), 2);
    let [Declaration::Variables(t), Declaration::Variables(k)] = inner.declarations.as_slice()
    else {
        panic!("real t; integer k = 0;")
    };
    assert_eq!(t.r#type, VariableType::Real);
    assert_eq!(
        k.variables[0].initial.as_ref().map(ToString::to_string),
        Some("0".to_string())
    );
    let inner_statements: Vec<String> = inner
        .statements
        .iter()
        .map(|s| match &s.kind {
            StatementKind::Assignment { target, value } => format!("{target} = {value}"),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(inner_statements, ["t = 1.0", "x = t"]);

    let StatementKind::SystemTask { name, arguments } = &block.statements[6].kind else {
        panic!("$strobe")
    };
    assert_eq!(name.text, "$strobe");
    assert_eq!(
        arguments
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["\"x = %g\"", "x"]
    );
    assert!(matches!(block.statements[7].kind, StatementKind::Empty));

    // The flattened walk lists the statements of the nested blocks in
    // order, without the blocks themselves.
    let flat: Vec<String> = statements(&m)
        .iter()
        .map(|s| match &s.kind {
            StatementKind::Assignment { target, .. } => target.to_string(),
            StatementKind::Contribution { target, .. } => target.to_string(),
            StatementKind::If(condition) => format!("if {}", condition.arms[0].0),
            StatementKind::SystemTask { name, .. } => name.text.clone(),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(
        flat,
        [
            "x",
            "y",
            "V(a)",
            "I(a, b)",
            "if x > 0.0",
            "t",
            "x",
            "$strobe",
            "Empty",
        ],
        "the statements of a nested block are listed; the arms of an if are not"
    );
}

#[test]
fn an_analog_block_is_one_statement_with_or_without_begin_and_end() {
    let m = module("module m; analog V(a) <+ 1.0; endmodule");
    assert!(matches!(
        analog(&m).body.kind,
        StatementKind::Contribution { .. }
    ));
    let m = module("module m; analog begin end endmodule");
    assert!(matches!(analog(&m).body.kind, StatementKind::Block(_)));
    let m = module("module m; (* inline *) analog x = 1.0; endmodule");
    assert_eq!(analog(&m).attributes.len(), 1);
    let m = module("module m; analog begin (* op = \"yes\" *) x = 1.0; end endmodule");
    let StatementKind::Block(block) = &analog(&m).body.kind else {
        panic!("a block")
    };
    assert_eq!(block.statements[0].attributes[0].name.text, "op");
    assert_eq!(
        block.statements[0].attributes[0]
            .value
            .as_ref()
            .map(ToString::to_string),
        Some("\"yes\"".to_string())
    );
}

#[test]
fn a_module_can_have_two_analog_blocks_and_they_stay_apart() {
    let m = module("module m; analog x = 1.0; analog y = 2.0; endmodule");
    let blocks: Vec<_> = m
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Analog(block) => Some(block),
            _ => None,
        })
        .collect();
    assert_eq!(blocks.len(), 2);
    assert_eq!(assignment(&blocks[1].body).0.to_string(), "y");
}

#[test]
fn signal_access_keeps_the_function_and_the_order_of_its_arguments() {
    let m = module(concat!(
        "module m; real x; electrical a, b; branch (a, b) br;",
        "analog begin V(a, b) <+ 1.0; I(b, a) <+ 2.0; V(a) <+ 3.0; V(br) <+ 4.0;",
        "potential(a, b) <+ flow(<p>) * 2.0; x = I(<a>); end endmodule"
    ));
    let found = statements(&m);
    let targets: Vec<String> = found
        .iter()
        .map(|s| match &s.kind {
            StatementKind::Contribution { target, .. } => target.to_string(),
            StatementKind::Assignment { target, .. } => format!("{} =", target),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        targets,
        [
            "V(a, b)",
            "I(b, a)",
            "V(a)",
            "V(br)",
            "potential(a, b)",
            "x ="
        ]
    );
    let (target, _) = contribution(found[0]);
    let ExprKind::Call(call) = &target.kind else {
        panic!("V(a, b) is a call")
    };
    assert_eq!(call.callee.name(), "V");
    assert_eq!(
        call.arguments
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
    let (reversed, _) = contribution(found[1]);
    let ExprKind::Call(reversed) = &reversed.kind else {
        panic!("I(b, a) is a call")
    };
    assert_eq!(
        reversed
            .arguments
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["b", "a"]
    );
    let (_, value) = contribution(found[4]);
    let ExprKind::Binary(BinaryOp::Multiply, probe, two) = &value.kind else {
        panic!("{value}")
    };
    assert!(matches!(probe.kind, ExprKind::PortProbe(_)));
    assert_eq!(probe.to_string(), "flow(<p>)");
    assert_eq!(two.to_string(), "2.0");
    let ExprKind::PortProbe(probe) = &assignment(found[5]).1.kind else {
        panic!("I(<a>) is a port probe")
    };
    assert_eq!(probe.function.name(), "I");
    assert_eq!(probe.port.text, "a");
}

#[test]
fn a_contribution_to_a_port_probe_or_from_a_variable_is_not_an_expression_statement() {
    for (source, needle) in [
        (
            "I(<a>) <+ 1.0;",
            "a port probe cannot receive a contribution",
        ),
        ("x <+ 1.0;", "the left side of '<+'"),
        ("V(a) = 1.0;", "the left side of '=' must be a variable"),
    ] {
        let diagnostics = parse_with(
            Config::default(),
            &[],
            &format!("module m; real x; analog begin {source} end endmodule"),
        )
        .expect_err(source);
        assert!(
            diagnostics.to_string().contains(needle),
            "{source}: {diagnostics}"
        );
    }
}

#[test]
fn operators_bind_in_the_order_of_the_lrm_and_associate_to_the_left() {
    let cases = [
        ("a + b * c", "a + b * c"),
        ("a * b + c", "a * b + c"),
        ("a - b - c", "a - b - c"),
        ("a / b * c % d", "a / b * c % d"),
        ("a ** b ** c", "a ** b ** c"),
        ("-a ** b", "-a ** b"),
        ("a ** -b", "a ** -b"),
        ("a + b << 1", "a + b << 1"),
        ("a << 1 + 1", "a << 1 + 1"),
        ("a < b == c < d", "a < b == c < d"),
        ("a & b | c ^ d", "a & b | c ^ d"),
        ("a && b || c && d", "a && b || c && d"),
        ("a ? b : c ? d : e", "a ? b : c ? d : e"),
        ("a + b ? c : d", "a + b ? c : d"),
        ("!a && b", "!a && b"),
        ("a * -b", "a * -b"),
        ("a - -b", "a - -b"),
        ("1 + 2 < 3", "1 + 2 < 3"),
        ("a == b ? c : d", "a == b ? c : d"),
        ("~a + b", "~a + b"),
        ("a < b && c <= d || e > f", "a < b && c <= d || e > f"),
        ("a ? b : c + d", "a ? b : c + d"),
        ("a > b ? a : b", "a > b ? a : b"),
    ];
    for (source, expected) in cases {
        assert_eq!(
            printed(&format!("module m; analog x = {source}; endmodule")),
            expected,
            "{source}"
        );
    }
}

#[test]
fn the_tree_shows_which_operand_each_operator_takes() {
    let cases = [
        ("a + b * c", "(+ a (* b c))"),
        ("a * b + c", "(+ (* a b) c)"),
        ("a - b - c", "(- (- a b) c)"),
        ("a ** b ** c", "(** (** a b) c)"),
        ("-a ** b", "(** (- a) b)"),
        ("a ** -b", "(** a (- b))"),
        ("a - (b - c)", "(- a (paren (- b c)))"),
        ("(a - b) - c", "(- (paren (- a b)) c)"),
        ("a < b == c < d", "(== (< a b) (< c d))"),
        ("a & b | c ^ d", "(| (& a b) (^ c d))"),
        ("a ? b : c ? d : e", "(?: a b (?: c d e))"),
        ("a ? b ? c : d : e", "(?: a (?: b c d) e)"),
    ];
    for (source, expected) in cases {
        let (_, value) = value_of(&format!("module m; analog x = {source}; endmodule"));
        assert_eq!(shape(&value), expected, "{source}");
    }
}

#[test]
fn parentheses_are_kept_and_cover_their_text() {
    let (tree, value) = value_of("module m; analog x = (a + b) * c; endmodule");
    assert_eq!(value.to_string(), "(a + b) * c");
    let ExprKind::Binary(BinaryOp::Multiply, left, right) = value.kind else {
        panic!("a multiplication")
    };
    assert!(matches!(right.kind, ExprKind::Ident(_)));
    let ExprKind::Paren(inner) = left.kind else {
        panic!("the left operand is parenthesised")
    };
    assert_eq!(inner.to_string(), "a + b");
    let span = left.site.span().expect("one file");
    assert_eq!(tree.sources.text(span), "(a + b)");
    assert_eq!(tree.position(&left.site), "<string>:1:22");

    let (tree, value) = value_of("module m; analog x = a * ((b)); endmodule");
    assert_eq!(value.to_string(), "a * ((b))");
    let ExprKind::Binary(_, _, right) = value.kind else {
        panic!("a multiplication")
    };
    let ExprKind::Paren(inner) = right.kind else {
        panic!("parenthesised")
    };
    assert!(
        matches!(inner.kind, ExprKind::Paren(_)),
        "each pair is kept"
    );
    let span = right.site.span().expect("one file");
    assert_eq!(tree.sources.text(span), "((b))");

    let (_, value) = value_of("module m; analog x = a - (b - c); endmodule");
    assert_eq!(value.to_string(), "a - (b - c)");
    let (_, value) = value_of("module m; analog x = (a - b) - c; endmodule");
    assert_eq!(value.to_string(), "(a - b) - c");
}

#[test]
fn calls_keep_their_callee_and_their_arguments() {
    let (tree, value) = value_of(
        "module m; analog x = ddt(V(a, b), current) + exp(y) * pow(x, 2) \
         + white_noise(4.0 * k * $temperature, \"thermal\") + $vt + $simparam(\"gmin\", 1e-12) \
         + limexp(z) + f(a, b) + max(a, b) + $finish(); endmodule",
    );
    let calls: Vec<(Site, &Call)> = {
        let mut found = Vec::new();
        value.walk(&mut |expr| {
            if let ExprKind::Call(call) = &expr.kind {
                found.push((expr.site.clone(), call.as_ref()));
            }
        });
        found
    };
    let shown: Vec<String> = calls.iter().map(|(_, call)| call.to_string()).collect();
    assert_eq!(
        shown,
        [
            "ddt(V(a, b), current)",
            "V(a, b)",
            "exp(y)",
            "pow(x, 2)",
            "white_noise(4.0 * k * $temperature, \"thermal\")",
            "$temperature",
            "$vt",
            "$simparam(\"gmin\", 1e-12)",
            "limexp(z)",
            "f(a, b)",
            "max(a, b)",
            "$finish",
        ],
        "a walk visits a call before its arguments"
    );
    assert_eq!(calls[0].1.callee, Callee::Keyword("ddt"));
    assert_eq!(calls[0].1.arguments.len(), 2);
    assert_eq!(calls[1].1.callee.name(), "V");
    assert_eq!(calls[2].1.callee, Callee::Keyword("exp"));
    assert_eq!(
        calls[5].1.callee,
        Callee::System("$temperature".to_string())
    );
    assert!(
        calls[5].1.arguments.is_empty(),
        "a system function can stand without an argument list"
    );
    assert_eq!(calls[9].1.callee.name(), "f");
    assert_eq!(calls[10].1.callee, Callee::Keyword("max"));
    assert_eq!(calls[11].1.callee, Callee::System("$finish".to_string()));
    let ExprKind::String(thermal) = &calls[4].1.arguments[1].kind else {
        panic!("a string argument")
    };
    assert_eq!(thermal, "thermal");
    assert_eq!(
        tree.position(&calls[2].0),
        "<string>:1:46",
        "a call starts at its callee"
    );
}

#[test]
fn numbers_are_kept_as_written() {
    let m = module(
        "module m; parameter integer b = 4'sb1010 + 'h 3F + 27_195_000 + 659; \
         parameter real x = 1.2 + 39e8 + 24.7K + 1.3u; endmodule",
    );
    assert_eq!(
        parameters(&m)[0].assignments[0].value.to_string(),
        "4'sb1010 + 'h3F + 27_195_000 + 659"
    );
    let mut based = Vec::new();
    parameters(&m)[0].assignments[0].value.walk(&mut |expr| {
        if let ExprKind::Based { .. } = &expr.kind {
            based.push(expr.to_string());
        }
    });
    assert_eq!(
        based,
        ["4'sb1010", "'h3F"],
        "a size before a based constant is part of it"
    );
    assert_eq!(
        parameters(&m)[1].assignments[0].value.to_string(),
        "1.2 + 39e8 + 24.7K + 1.3u"
    );
}

#[test]
fn escaped_identifiers_and_strings_keep_their_meaning_when_printed() {
    let m = module(r"module m; parameter real \$vt = $vt; endmodule");
    let parameter = &parameters(&m)[0].assignments[0];
    assert_eq!(parameter.name.text, "$vt");
    assert_eq!(parameter.value.to_string(), "$vt");

    for expression in [
        r#""a\"b\\c\n\t\015\000""#,
        r"\a+b ",
        r"\exp (\$vt )",
        r"\flow (<\p+n >)",
    ] {
        let source = |expr: &str| format!("module m; analog x = {expr}; endmodule");
        let formatted = printed(&source(expression));
        assert_eq!(formatted, expression);
        assert_eq!(printed(&source(&formatted)), expression);
    }
}

#[test]
fn adjacent_unary_operators_keep_their_token_boundaries_when_printed() {
    for expression in ["& &a", "| |a", "~ &a", "~ |a", "~ ^a", "^ ~a", "~& &a"] {
        let source = |expr: &str| format!("module m; analog x = {expr}; endmodule");
        let (_, original) = value_of(&source(expression));
        let (_, reparsed) = value_of(&source(&original.to_string()));
        assert_eq!(shape(&reparsed), shape(&original), "{expression}");
    }
}

#[test]
fn both_xnor_spellings_parse_in_each_arity_and_print_its_canonical_spelling() {
    for (written, expected, expected_shape) in [
        ("a ^~ b", "a ^~ b", "(^~ a b)"),
        ("a ~^ b", "a ^~ b", "(^~ a b)"),
        ("^~a", "~^a", "(~^ a)"),
        ("~^a", "~^a", "(~^ a)"),
    ] {
        let source = |expr: &str| format!("module m; analog x = {expr}; endmodule");
        let (_, value) = value_of(&source(written));
        assert_eq!(value.to_string(), expected, "{written}");
        assert_eq!(shape(&value), expected_shape, "{written}");
        let (_, reparsed) = value_of(&source(&value.to_string()));
        assert_eq!(shape(&reparsed), expected_shape, "{written}");
    }
}

#[test]
fn attributes_and_string_parameters_are_parsed() {
    let m = module(
        "(* desc = \"a module\", optimize *) module m; \
         (* desc = \"r\", units = \"Ohms\", flag *) parameter real r = 1.0; \
         parameter string kind = \"NMOS\"; \
         (* op = \"yes\" *) (* multiplicity = \"divide\" *) real g; \
         endmodule",
    );
    let shown: Vec<(String, Option<String>)> = m
        .attributes
        .iter()
        .map(|a| {
            (
                a.name.text.clone(),
                a.value.as_ref().map(ToString::to_string),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("desc".to_string(), Some("\"a module\"".to_string())),
            ("optimize".to_string(), None)
        ]
    );
    let shown: Vec<(String, Option<String>)> = parameters(&m)[0]
        .attributes
        .iter()
        .map(|a| {
            (
                a.name.text.clone(),
                a.value.as_ref().map(ToString::to_string),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("desc".to_string(), Some("\"r\"".to_string())),
            ("units".to_string(), Some("\"Ohms\"".to_string())),
            ("flag".to_string(), None),
        ]
    );
    assert_eq!(parameters(&m)[1].r#type, Some(ParameterType::String));
    assert_eq!(
        parameters(&m)[1].assignments[0].value.to_string(),
        "\"NMOS\""
    );
    let Some(Declaration::Variables(g)) = declarations(&m)
        .into_iter()
        .find(|declaration| matches!(declaration, Declaration::Variables(_)))
    else {
        panic!("real g;")
    };
    let names: Vec<&str> = g.attributes.iter().map(|a| a.name.text.as_str()).collect();
    assert_eq!(
        names,
        ["op", "multiplicity"],
        "two attribute instances are one list, in order"
    );
}

#[test]
fn a_string_list_in_a_range_does_not_pass_the_lexer() {
    // The choice for `from '{ ... }`: the assignment pattern is not a token
    // the lexer produces, so the parser never sees it.
    let diagnostics = common::run(
        &[],
        "module m; parameter string kind = \"NMOS\" from '{ \"NMOS\", \"PMOS\" }; endmodule",
    )
    .expect_err("the apostrophe is not followed by a base");
    assert_eq!(
        diagnostics.to_string(),
        "<string>:1:47: error[malformed_number]: an apostrophe must be followed by a base: b, o, d or h"
    );
}

#[test]
fn nature_and_discipline_declarations_are_parsed() {
    let tree = tree(concat!(
        "nature Current; units = \"A\"; access = I; idt_nature = Charge; abstol = 1e-12; endnature\n",
        "nature HighVoltage : Voltage; abstol = 1.0; endnature\n",
        "nature FromDiscipline : electrical.flow; endnature\n",
        "discipline electrical;\n  domain continuous;\n  potential Voltage;\n  flow Current;\n  flow.abstol = 10u;\nenddiscipline\n",
        "discipline domainless enddiscipline\n",
        "module m; endmodule\n"
    ));
    let [Description::Nature(current), Description::Nature(high), Description::Nature(from_discipline), Description::Discipline(electrical), Description::Discipline(domainless), Description::Module(_)] =
        tree.descriptions.as_slice()
    else {
        panic!("six descriptions: {:?}", tree.descriptions.len())
    };
    assert!(current.parent.is_none());
    let attributes: Vec<(String, String)> = current
        .attributes
        .iter()
        .map(|a| {
            (
                a.name.text.clone(),
                a.value
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        attributes,
        [
            ("units".to_string(), "\"A\"".to_string()),
            ("access".to_string(), "I".to_string()),
            ("idt_nature".to_string(), "Charge".to_string()),
            ("abstol".to_string(), "1e-12".to_string()),
        ]
    );
    match &high.parent {
        Some(Parent::Nature(parent)) => assert_eq!(parent.text, "Voltage"),
        other => panic!("derived from a nature: {other:?}"),
    }
    assert_eq!(high.attributes.len(), 1);
    match &from_discipline.parent {
        Some(Parent::Discipline { discipline, aspect }) => {
            assert_eq!(discipline.text, "electrical");
            assert_eq!(*aspect, Aspect::Flow);
        }
        other => panic!("derived from a discipline: {other:?}"),
    }
    assert_eq!(electrical.items.len(), 4);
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
    assert!(matches!(
        &electrical.items[0],
        DisciplineItem::Domain {
            discrete: false,
            ..
        }
    ));
    assert!(matches!(
        &electrical.items[3],
        DisciplineItem::Override {
            aspect: Aspect::Flow,
            ..
        }
    ));
    assert!(domainless.items.is_empty());
}

#[test]
fn an_empty_input_is_an_empty_tree_and_comments_and_directives_leave_nothing() {
    assert!(tree("").descriptions.is_empty());
    assert!(tree("// nothing\n`timescale 1ns/1ps\n")
        .descriptions
        .is_empty());
    let t = tree("`define N 4\nmodule m; parameter n = `N; endmodule");
    let [Description::Module(m)] = t.descriptions.as_slice() else {
        panic!("one module")
    };
    assert_eq!(parameters(m)[0].assignments[0].value.to_string(), "4");
}

#[test]
fn a_construct_from_a_macro_points_into_the_macro_and_names_the_invocation() {
    let tree = tree("`define TWICE(x) ((x) + (x))\nmodule m;\n  real v;\n  analog begin\n    v = `TWICE(v);\n  end\nendmodule\n");
    let m = find_module(&tree, "m");
    let found = statements(m);
    let [statement] = found.as_slice() else {
        panic!("one statement")
    };
    let (target, value) = assignment(statement);
    assert_eq!(
        tree.position(&statement.site),
        "<string>:5:5",
        "the statement starts where `v` is written"
    );
    assert_eq!(tree.position(&target.site), "<string>:5:5");
    assert!(tree.notes(&statement.site).is_empty());
    assert_eq!(
        value.to_string(),
        "((v) + (v))",
        "the macro's text, parentheses and all"
    );
    assert_eq!(
        tree.position(&value.site),
        "<string>:1:18",
        "the value is the macro's text"
    );
    assert_eq!(
        tree.notes(&value.site),
        vec!["while expanding macro `TWICE invoked at <string>:5:9".to_string()]
    );
    let ExprKind::Paren(inner) = &value.kind else {
        panic!("the macro text is parenthesised")
    };
    let ExprKind::Binary(BinaryOp::Add, left, right) = &inner.kind else {
        panic!("a sum")
    };
    assert_eq!(tree.position(&left.site), "<string>:1:19");
    assert_eq!(tree.notes(&left.site).len(), 1);
    // The argument is the caller's own text: it keeps its position and
    // records no invocation.
    let ExprKind::Paren(argument) = &left.kind else {
        panic!("(x)")
    };
    assert_eq!(tree.position(&argument.site), "<string>:5:16");
    assert!(tree.notes(&argument.site).is_empty());
    assert_eq!(tree.position(&right.site), "<string>:1:25");
    // The statement ends at its semicolon, which is the module's own text.
    assert_eq!(
        tree.sources.location(statement.site.end).to_string(),
        "<string>:5:18"
    );
    // The statement's own ends are in the module; the value's are in the
    // macro, where its span covers the macro's text.
    let written = value
        .site
        .span()
        .map(|span| tree.sources.text(span).to_string());
    assert_eq!(written, Some("((x) + (x))".to_string()));
}

#[test]
fn a_construct_can_start_in_one_file_and_end_in_another() {
    let files = [("expr.va", "(1.0 + 2.0);\n"), ("body.va", "w = 2.0;")];
    let text = "module m;\n  real v, w;\n  analog begin\n    v = `include \"expr.va\"\n    `include \"body.va\"\n  end\nendmodule\n";
    let tree = common::parsed(&files, text);
    let m = find_module(&tree, "m");
    let found = statements(m);
    assert_eq!(found.len(), 2);
    let (target, value) = assignment(found[0]);
    assert_eq!(target.to_string(), "v");
    assert_eq!(
        tree.position(&target.site),
        "<string>:4:5",
        "the target is the module's text"
    );
    assert_eq!(tree.position(&value.site), "expr.va:1:1");
    assert!(
        tree.notes(&value.site).is_empty(),
        "an include is not a macro expansion"
    );
    assert_eq!(tree.position(&found[0].site), "<string>:4:5");
    assert_eq!(
        tree.sources.location(found[0].site.end).to_string(),
        "expr.va:1:12",
        "the semicolon is in the included file"
    );
    assert_eq!(found[0].site.span(), None, "the statement spans two files");
    assert_eq!(tree.position(&found[1].site), "body.va:1:1");
    assert_eq!(
        tree.sources.text(found[1].site.span().expect("one file")),
        "w = 2.0;"
    );
    assert_eq!(
        tree.position(&m.site),
        "<string>:1:1",
        "the module starts in the top-level file"
    );
    assert_eq!(
        tree.position(&Site {
            start: m.site.end,
            ..m.site.clone()
        }),
        "<string>:7:1",
        "and ends at its endmodule"
    );
}

#[test]
fn deeply_nested_input_is_a_diagnostic_and_not_a_crash() {
    let depth = 20_000;
    let parens = format!("{}1.0{}", "(".repeat(depth), ")".repeat(depth));
    let diagnostics = parse_with(
        Config::default(),
        &[],
        &format!("module m; analog x = {parens}; endmodule"),
    )
    .expect_err("too deep");
    // The diagnostic points at the first token past the limit.
    assert_eq!(
        diagnostics.to_string(),
        "<string>:1:221: error[nesting_too_deep]: nested deeper than the limit of 200"
    );
    let begins = format!("{}x = 1.0;{}", "begin ".repeat(depth), " end".repeat(depth));
    let diagnostics = parse_with(
        Config::default(),
        &[],
        &format!("module m; analog {begins} endmodule"),
    )
    .expect_err("too deep");
    assert!(
        diagnostics.to_string().contains("error[nesting_too_deep]"),
        "{diagnostics}"
    );
    let minuses = "-".repeat(100_000);
    let diagnostics = parse_with(
        Config::default(),
        &[],
        &format!("module m; analog x = {minuses}1.0; endmodule"),
    )
    .expect_err("too deep");
    assert!(
        diagnostics.to_string().contains("error[nesting_too_deep]"),
        "{diagnostics}"
    );
    let conditionals = "a ? b : ".repeat(depth);
    let diagnostics = parse_with(
        Config::default(),
        &[],
        &format!("module m; analog x = {conditionals}c; endmodule"),
    )
    .expect_err("too deep");
    assert!(
        diagnostics.to_string().contains("error[nesting_too_deep]"),
        "{diagnostics}"
    );

    // A statement is one level, the expression it assigns another, and each
    // parenthesised expression below that one more: `x = (a + b)` is three
    // and `x = (a + (b * c))` is four.
    let tight = |max_nesting_depth: usize| Config {
        limits: Limits {
            max_nesting_depth,
            ..Limits::default()
        },
        ..Config::default()
    };
    let ok =
        parse_with(tight(3), &[], "module m; analog x = (a + b); endmodule").expect("three levels");
    assert_eq!(ok.descriptions.len(), 1);
    let diagnostics = parse_with(
        tight(3),
        &[],
        "module m; analog x = (a + (b * c)); endmodule",
    )
    .expect_err("four levels");
    assert_eq!(
        diagnostics.to_string(),
        "<string>:1:28: error[nesting_too_deep]: nested deeper than the limit of 3"
    );
}

#[test]
fn the_parser_exposes_its_limits() {
    let limits = Limits::default();
    assert_eq!(Parser::new(limits).limits(), &limits);
    assert_eq!(Parser::default().limits(), &Limits::default());
}

/// `module m; analog x = <expr>; endmodule`
fn assigning(expr: &str) -> String {
    format!("module m; analog x = {expr}; endmodule")
}

/// A chain of `operators` additions, a tree of `operators + 1` levels.
fn chain(operators: usize) -> String {
    format!("1{}", " + 1".repeat(operators))
}

#[test]
fn an_expression_higher_than_the_limit_is_a_diagnostic() {
    let limit = Limits::default().max_expression_depth;
    // The height adds up through parentheses, unary operators, calls and
    // conditionals, which the nesting counter alone does not see.
    let mut stacked = "1".to_string();
    for _ in 0..100 {
        stacked = format!("({stacked}{})", " + 1".repeat(100));
    }
    for expr in [
        chain(limit),
        chain(100_000),
        stacked,
        format!("-({})", chain(limit - 2)),
        format!("exp({})", chain(limit - 1)),
        format!("a ? {} : b", chain(limit - 1)),
    ] {
        let diagnostics = parse_with(Config::default(), &[], &assigning(&expr))
            .expect_err("too high")
            .to_string();
        assert!(
            diagnostics
                .ends_with("error[nesting_too_deep]: expression deeper than the limit of 500"),
            "{diagnostics}"
        );
    }
}

#[test]
fn a_tree_at_the_limit_can_be_walked_printed_cloned_compared_and_dropped() {
    let limit = Limits::default().max_expression_depth;
    // The stack a spawned thread has by default.
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    let run = move || {
        let text = chain(limit - 1);
        let tree = parse_with(Config::default(), &[], &assigning(&text)).expect("at the limit");
        let copy = tree.descriptions.clone();
        assert_eq!(copy, tree.descriptions);
        assert!(!format!("{copy:?}").is_empty());
        let Description::Module(module) = &tree.descriptions[0] else {
            panic!("a module");
        };
        let Item::Analog(analog) = &module.items[0] else {
            panic!("an analog block");
        };
        let StatementKind::Assignment { value, .. } = &analog.body.kind else {
            panic!("an assignment");
        };
        assert_eq!(value.to_string(), text);
        let mut visited = 0;
        value.walk(&mut |_| visited += 1);
        assert_eq!(visited, 2 * limit - 1);
    };
    thread
        .spawn(run)
        .expect("a thread")
        .join()
        .expect("no panic");
}

#[test]
fn any_number_of_controls_before_an_unread_statement_takes_no_stack() {
    for control in ["for (;;) ", "@(x) ", "#1 ", "forever "] {
        let text = format!(
            "module m; analog casex (x) endcase analog @(y) {}x = 1; endmodule",
            control.repeat(100_000)
        );
        parse_with(Config::default(), &[], &text).expect_err("unsupported");
    }
}

#[test]
fn an_attribute_from_a_macro_does_not_move_the_start_of_what_it_is_on() {
    let tree = tree("`define FLAG keep\nmodule m;\n(* `FLAG *) real x;\nendmodule\n");
    let module = find_module(&tree, "m");
    let declarations = declarations(module);
    let [Declaration::Variables(v)] = declarations.as_slice() else {
        panic!("one declaration")
    };
    assert_eq!(tree.position(&v.site), "<string>:3:13");
    assert!(tree.notes(&v.site).is_empty());
    let attribute = &v.attributes[0].site;
    assert_eq!(tree.position(attribute), "<string>:1:14");
    assert_eq!(tree.notes(attribute).len(), 1);
}

#[test]
fn every_attributed_construct_starts_at_its_own_first_token() {
    let tree = tree(
        "`define A (* keep *)\n`A module m(p, n);\n`A inout p, n;\n`A electrical p, n;\n\
         `A branch (p, n) b;\n`A parameter real r = 1;\n`A real x;\n`A analog\n`A x = r;\n\
         endmodule\n",
    );
    let module = find_module(&tree, "m");
    let block = analog(module);
    let mut sites = vec![&module.site, &block.site, &block.body.site];
    sites.extend(module.items.iter().filter_map(|item| match item {
        Item::Ports(ports) => Some(&ports.site),
        Item::Nets(nets) => Some(&nets.site),
        Item::Branch(branch) => Some(&branch.site),
        Item::Declaration(Declaration::Parameter(parameter)) => Some(&parameter.site),
        Item::Declaration(Declaration::Variables(variables)) => Some(&variables.site),
        _ => None,
    }));
    assert_eq!(sites.len(), 8);
    for site in sites {
        assert!(tree.notes(site).is_empty(), "{}", tree.position(site));
    }
}

#[test]
fn a_range_reads_inf_as_a_bound() {
    let m = module("module m; parameter real r = 0 from (-inf:inf); endmodule");
    let range = &parameters(&m)[0].assignments[0].ranges[0];
    assert_eq!(interval(range).low, Bound::NegInf);
    assert_eq!(interval(range).high, Bound::Inf);
}

#[test]
fn contributions_and_port_probes_accept_access_shapes() {
    for statement in [
        "I(p, n) <+ V(p, n);",
        "V(br) <+ 0;",
        "potential(p, n) <+ 0;",
        "flow(br) <+ 0;",
        "x = I(<p>);",
        "x = flow(<p>);",
    ] {
        tree(&format!("module m; analog begin {statement} end endmodule"));
    }
    tree("module m(p); input p; endmodule");
}

#[test]
fn a_while_loop_keeps_its_condition_and_its_statement() {
    let t = tree(
        "module m; real x;\n  analog begin\n    while (x > 0.0) x = x - 1.0;\n  end\nendmodule\n",
    );
    let m = find_module(&t, "m");
    let found = statements(m);
    let [statement] = found.as_slice() else {
        panic!("one statement")
    };
    let StatementKind::While { condition, body } = &statement.kind else {
        panic!("a while loop")
    };
    assert_eq!(condition.to_string(), "x > 0.0");
    assert_eq!(t.position(&condition.site), "<string>:3:12");
    assert_eq!(assignment(body).1.to_string(), "x - 1.0");
    assert_eq!(
        t.sources.text(statement.site.span().expect("one file")),
        "while (x > 0.0) x = x - 1.0;",
        "the statement runs from 'while' to the end of its body"
    );

    // The body is any statement: a named block with declarations of its
    // own, attributes included, or another loop.
    let t = tree(concat!(
        "module m; integer i; real x;\n",
        "  analog begin\n",
        "    (* note = \"loop\" *) while (i < 4) begin : body\n",
        "      real t = 0.0;\n",
        "      while (t < 2.0) t = t + 1.0;\n",
        "      i = i + 1;\n",
        "    end\n",
        "  end\nendmodule\n"
    ));
    let m = find_module(&t, "m");
    let found = statements(m);
    let [outer] = found.as_slice() else {
        panic!("one statement")
    };
    assert_eq!(outer.attributes.len(), 1, "the attributes precede the loop");
    let StatementKind::While { condition, body } = &outer.kind else {
        panic!("a while loop")
    };
    assert_eq!(condition.to_string(), "i < 4");
    assert_eq!(t.position(&condition.site), "<string>:3:32");
    let StatementKind::Block(block) = &body.kind else {
        panic!("a block")
    };
    assert_eq!(
        block.name.as_ref().map(|name| name.text.as_str()),
        Some("body")
    );
    assert_eq!(block.statements.len(), 2);
    let StatementKind::While {
        condition: inner,
        body: step,
    } = &block.statements[0].kind
    else {
        panic!("a loop inside the loop")
    };
    assert_eq!(inner.to_string(), "t < 2.0");
    assert_eq!(assignment(step).1.to_string(), "t + 1.0");
    assert_eq!(assignment(&block.statements[1]).1.to_string(), "i + 1");
    // An empty statement is a statement.
    tree("module m; analog while (1) ; endmodule");
}

#[test]
fn an_else_binds_to_the_nearest_if_inside_a_while() {
    let t = tree(concat!(
        "module m; real x, y;\n  analog begin\n",
        "    while (x > 0.0) if (y > 0.0) x = 1.0; else y = 2.0;\n",
        "    if (x > 0.0) while (y > 0.0) begin y = 1.0; end else y = 3.0;\n",
        "  end\nendmodule\n"
    ));
    let m = find_module(&t, "m");
    let statements = statements(m);
    let [loop_with_if, if_with_loop] = statements.as_slice() else {
        panic!("two statements")
    };
    let StatementKind::While { body, .. } = &loop_with_if.kind else {
        panic!("a while loop")
    };
    let StatementKind::If(inner) = &body.kind else {
        panic!("the loop's statement is an if")
    };
    assert!(matches!(
        inner.arms[0].1.kind,
        StatementKind::Assignment { .. }
    ));
    assert_eq!(
        inner
            .otherwise
            .as_deref()
            .map(|s| assignment(s).1.to_string()),
        Some("2.0".to_string()),
        "the else closes the if inside the loop"
    );
    let StatementKind::If(outer) = &if_with_loop.kind else {
        panic!("an if")
    };
    assert!(matches!(outer.arms[0].1.kind, StatementKind::While { .. }));
    assert_eq!(
        outer
            .otherwise
            .as_deref()
            .map(|s| assignment(s).1.to_string()),
        Some("3.0".to_string()),
        "the else closes the if around the loop"
    );
}

#[test]
fn an_alias_is_a_module_item_that_names_a_parameter_or_a_system_function() {
    let t = tree(concat!(
        "module m;\n",
        "  parameter real dtemp = 0.0;\n",
        "  (* desc = \"rise\" *) aliasparam trise = dtemp;\n",
        "  aliasparam m = $mfactor;\n",
        "endmodule\n"
    ));
    let m = find_module(&t, "m");
    let [Item::Declaration(_), Item::Alias(first), Item::Alias(second)] = m.items.as_slice() else {
        panic!("the parameter and the two aliases, in order: {:?}", m.items)
    };
    assert_eq!(first.name.text, "trise");
    assert_eq!(t.position(&first.name.site), "<string>:3:34");
    assert_eq!(first.attributes.len(), 1);
    assert_eq!(
        first.attributes[0].name.text, "desc",
        "an alias takes attributes, as any module item"
    );
    let AliasTarget::Parameter(parameter) = &first.target else {
        panic!("a parameter")
    };
    assert_eq!(parameter.text, "dtemp");
    assert_eq!(t.position(&parameter.site), "<string>:3:42");
    assert_eq!(
        t.sources.text(first.site.span().expect("one file")),
        "aliasparam trise = dtemp;",
        "the item starts at its own first token, not at its attributes"
    );
    assert_eq!(second.name.text, "m");
    let AliasTarget::System(system) = &second.target else {
        panic!("a system function")
    };
    assert_eq!(system.text, "$mfactor");
    assert_eq!(t.position(&system.site), "<string>:4:18");
    assert!(second.attributes.is_empty());
    // An escaped identifier names a parameter too.
    // An escaped identifier ends at white space, so the semicolon stands apart.
    let m = module("module m; parameter real \\a^b = 1.0; aliasparam \\c^d = \\a^b ; endmodule");
    let [Item::Declaration(_), Item::Alias(alias)] = m.items.as_slice() else {
        panic!("a parameter and an alias")
    };
    assert!(alias.name.escaped);
    assert_eq!(alias.name.text, "c^d");
    let AliasTarget::Parameter(parameter) = &alias.target else {
        panic!("a parameter")
    };
    assert!(parameter.escaped);
    assert_eq!(parameter.text, "a^b");
}
