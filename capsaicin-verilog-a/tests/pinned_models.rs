//! The front end against a compact model the oracle compiles, when the
//! checkout has one. Nothing from the model is committed: the tests read the
//! directory that `CAPSAICIN_VA_ROOT` names, `libs.tech/verilog-a` of
//! `IHP-GmbH/IHP-Open-PDK` at the revision `tools/oracle/osdi.lock` pins, and
//! are skipped without it. Run them with
//! `CAPSAICIN_VA_ROOT=<dir> cargo test -p capsaicin-verilog-a --test pinned_models -- --ignored --nocapture`.

use std::path::{Path, PathBuf};

use capsaicin_verilog_a::ast::{AliasTarget, Description, Item, StatementKind};
use capsaicin_verilog_a::{Config, FsProvider, Lowerer, Parser, Preprocessor, TokenKind};

/// The configuration of the quasi-static module the oracle compiles: the top
/// file of `psp103/`, the two include paths, and no define beyond the
/// preprocessor's own (`tools/oracle/osdi` passes `-D__NGSPICE__`, which
/// selects nothing in these files).
fn quasi_static(root: &Path) -> (Config, PathBuf) {
    let config = Config::default()
        .with_include_path(root.join("psp103"))
        .with_include_path(root.join("mosvar"));
    (config, root.join("psp103").join("psp103.va"))
}

#[test]
#[ignore = "needs CAPSAICIN_VA_ROOT, the verilog-a directory of IHP-Open-PDK"]
fn psp103_preprocesses_without_a_diagnostic() {
    let root = match std::env::var_os("CAPSAICIN_VA_ROOT") {
        Some(root) => PathBuf::from(root),
        None => {
            eprintln!("skipping: CAPSAICIN_VA_ROOT is not set");
            return;
        }
    };
    let config = Config::default()
        .with_include_path(root.join("psp103"))
        .with_include_path(root.join("mosvar"));
    let mut preprocessor = Preprocessor::new(config, Box::new(FsProvider));
    for top in ["psp103.va", "psp103_nqs.va", "psp103t.va", "juncap200.va"] {
        let path = root.join("psp103").join(top);
        let stream = preprocessor
            .preprocess_file(&path)
            .unwrap_or_else(|diagnostics| panic!("{top}: {diagnostics}"));
        assert!(
            stream
                .tokens()
                .iter()
                .any(|token| token.kind == TokenKind::Keyword("module")),
            "{top} holds a module"
        );
        eprintln!(
            "{}: {} tokens from {} files",
            top,
            stream.tokens().len(),
            stream.sources().files().len()
        );
    }
}

/// Every diagnostic the lowering of the pinned quasi-static PSP leaves, as
/// it prints, with the paths relative to `CAPSAICIN_VA_ROOT`: the constructs
/// that issue #283 lowers. Each is `not lowered` and names what it is, or
/// needs an equation the module's own equations do not give; none is an
/// unresolved name, a type error or a dropped statement. When a construct
/// here is lowered, remove its lines; when one is added, the count of the
/// diagnostics of its kind is what fails.
const PSP103_REMAINING: &[&str] = &[
    r#"psp103/PSP103_macrodefs.include:77:9: error[unsupported_operation]: $param_given is not lowered: whether the instance overrides a parameter is not an input of the graph"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:591:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:592:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:593:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:594:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:595:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:596:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:597:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:598:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:599:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:600:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:601:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:602:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:603:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:604:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:605:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:606:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:607:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:608:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:609:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:610:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:611:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:612:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:613:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:614:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:615:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:616:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:617:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:618:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:619:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_module.include:620:9"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_scaling.include:88:1"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_scaling.include:115:1"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_scaling.include:122:1"#,
    r#"  while expanding macro `DefACparam invoked at psp103/PSP103_scaling.include:126:1"#,
    r#"psp103/PSP103_module.include:642:24: error[unsupported_operation]: $simparam is not lowered: a simulation parameter is not an input of the graph"#,
    r#"psp103/PSP103_scaling.include:636:9: error[unsupported_operation]: the 'while' loop is not lowered: the graph has no loop, and evaluates each statement once"#,
    r#"psp103/PSP103_macrodefs.include:268:22: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1718:13"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1719:13"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1720:13"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1721:13"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1722:13"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1723:13"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1724:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(G, GP) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1718:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(S, SI) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1719:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(D, DI) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1720:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(BP, BI) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1721:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(BS, BI) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1722:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(BD, BI) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1723:13"#,
    r#"psp103/PSP103_macrodefs.include:270:9: error[implicit_equation]: a contribution to the potential V(B, BI) is zero: shorting a branch, which collapses its nodes into one, is not supported"#,
    r#"  while expanding macro `CollapsableR invoked at psp103/PSP103_module.include:1724:13"#,
    r#"psp103/PSP103_module.include:1942:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1947:62: error[implicit_equation]: a flow such as I(a, b) cannot be read in an expression: where nothing contributes to the branch it is a probe, which needs an implicit equation, and the value of a contribution is not available to expressions"#,
    r#"psp103/PSP103_module.include:1948:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1949:30: error[unsupported_operation]: flicker_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1950:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1951:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1952:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1953:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1954:30: error[unsupported_operation]: flicker_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:1955:30: error[unsupported_operation]: white_noise is not lowered: a noise source is not in the graph"#,
    r#"psp103/PSP103_module.include:2032:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2033:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2034:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2035:46: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2036:46: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2037:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2038:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2039:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2041:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2042:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2043:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2045:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2046:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2047:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2049:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2050:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2051:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2053:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2054:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2055:70: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2056:70: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2057:70: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2059:71: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2060:71: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2061:71: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2121:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2122:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2123:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2124:46: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2125:46: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2126:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2127:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2128:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2130:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2131:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2132:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2134:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2135:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2136:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2138:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2139:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2140:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2142:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2143:58: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2144:71: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2145:71: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2146:71: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2148:70: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2149:70: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2150:70: error[unsupported_operation]: ddx is not lowered: a derivative with respect to a branch probe is not in the graph"#,
    r#"psp103/PSP103_module.include:2183:66: error[unsupported_operation]: $mfactor is not lowered: the multiplier of the instance is not an input of the graph"#,
    r#"psp103/PSP103_module.include:2184:51: error[unsupported_operation]: $mfactor is not lowered: the multiplier of the instance is not an input of the graph"#,
];

#[test]
#[ignore = "needs CAPSAICIN_VA_ROOT, the verilog-a directory of IHP-Open-PDK at the pinned revision"]
fn the_quasi_static_psp_parses_and_resolves_to_the_pinned_diagnostics() {
    let Some(root) = std::env::var_os("CAPSAICIN_VA_ROOT") else {
        eprintln!("skipping: CAPSAICIN_VA_ROOT is not set");
        return;
    };
    let root = PathBuf::from(root);
    let (config, top) = quasi_static(&root);
    let stream = Preprocessor::new(config, Box::new(FsProvider))
        .preprocess_file(&top)
        .unwrap_or_else(|diagnostics| panic!("{}: {diagnostics}", top.display()));
    assert_eq!(
        (stream.tokens().len(), stream.sources().files().len()),
        (106_124, 11)
    );
    // The parser reads the whole module: the two aliases and the loop are
    // in the tree, not skipped.
    let tree = Parser::default()
        .parse(stream)
        .unwrap_or_else(|diagnostics| panic!("parse: {diagnostics}"));
    let module = tree
        .descriptions
        .iter()
        .find_map(|description| match description {
            Description::Module(module) if module.name.text == "PSP103VA" => Some(module),
            _ => None,
        })
        .expect("the module PSP103VA, beside the natures and disciplines of discipline.h");
    let aliases: Vec<(&str, &str)> = module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Alias(alias) => {
                let AliasTarget::Parameter(target) = &alias.target else {
                    panic!("a parameter")
                };
                Some((alias.name.text.as_str(), target.text.as_str()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(aliases, [("DTEMP", "TRISE"), ("TREF", "TR")]);
    let loops = count_while(&module.items);
    assert_eq!(loops, 1, "one while loop, in the scaling block");

    // The semantic resolution covers the whole module: what is left is
    // exactly the list above, and nothing else.
    let diagnostics = Lowerer::new()
        .lower(&tree)
        .expect_err("the constructs of issue #283 are not lowered");
    let prefix = format!("{}/", root.to_string_lossy().trim_end_matches('/'));
    let printed = diagnostics.to_string().replace(&prefix, "");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines, PSP103_REMAINING, "{diagnostics}");
}

/// The `while` loops among the analog statements of `items`, nested ones
/// included.
fn count_while(items: &[Item]) -> usize {
    fn statements(statement: &capsaicin_verilog_a::ast::Statement) -> usize {
        match &statement.kind {
            StatementKind::While { body, .. } => 1 + statements(body),
            StatementKind::Block(block) => block.statements.iter().map(statements).sum(),
            StatementKind::If(if_statement) => {
                if_statement
                    .arms
                    .iter()
                    .map(|(_, arm)| statements(arm))
                    .sum::<usize>()
                    + if_statement
                        .otherwise
                        .iter()
                        .map(|arm| statements(arm))
                        .sum::<usize>()
            }
            _ => 0,
        }
    }
    items
        .iter()
        .filter_map(|item| match item {
            Item::Analog(block) => Some(statements(&block.body)),
            _ => None,
        })
        .sum()
}
