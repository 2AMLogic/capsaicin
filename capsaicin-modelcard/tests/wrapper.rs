//! `resolve_wrapper` on self-authored libraries: what it binds, and what it
//! refuses. `tools/oracle/sg13-wrappers` holds it to ngspice on the SG13G2
//! wrappers.

use capsaicin_modelcard::{BinRule, Instance, Library, LibraryBuilder, WrapperNode};

fn library(name: &str, text: &str) -> Library {
    let path = std::env::temp_dir().join(format!("wrapper-{}-{name}.lib", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let library = LibraryBuilder::new().include(&path).load();
    std::fs::remove_file(&path).unwrap();
    library.unwrap()
}

const CAP: &str = "* a wrapper
.param none=0 same=1 sheet=7
.subckt cap plus minus w=5u feed=same
.param m=1 half={w/2}
N1 plus minus 0 th card w={half} feed={feed} m={m}
+ draw='agauss(0, 1, 1)'
.model card compiled r={sheet*2}
.ends
";

fn resolve(library: &Library, instance: Instance) -> String {
    library.resolve_wrapper(&instance).unwrap_err().to_string()
}

#[test]
fn binds_the_nodes_and_the_parameters_of_the_line_and_the_card() {
    let lib = library("bind", CAP);
    let device = lib.resolve_wrapper(&Instance::subckt("CAP")).unwrap();
    assert_eq!(device.element, "n1");
    assert_eq!(device.card, "card");
    assert_eq!(device.model_type, "compiled");
    assert_eq!(
        device.nodes,
        [
            WrapperNode::Port(0),
            WrapperNode::Port(1),
            WrapperNode::Ground,
            WrapperNode::Internal("th".into()),
        ]
    );
    assert!((device.instance_params["w"] / 2.5e-6 - 1.0).abs() < 1e-12);
    assert_eq!(device.instance_params["feed"], 1.0);
    assert_eq!(device.model_params["r"], 14.0);
    assert_eq!(device.multiplier, 1.0);
    assert_eq!(device.statistical, ["draw"]);

    let device = lib
        .resolve_wrapper(&Instance::subckt("cap").w(8e-6).m(3.0).with("feed", 0.0))
        .unwrap();
    assert!((device.instance_params["w"] / 4e-6 - 1.0).abs() < 1e-12);
    assert_eq!(device.instance_params["feed"], 0.0);
    assert_eq!(device.multiplier, 3.0);
}

#[test]
fn ground_and_global_nodes_take_precedence_over_formal_ports() {
    let lib = library(
        "global-ports",
        "*\n.global BN\n.subckt d a 0 bn\nN1 a Bn 0 th card\n.model card x\n.ends\n",
    );
    // X1 in other_ground other_substrate d still connects N1 to bn and 0.
    let device = lib.resolve_wrapper(&Instance::subckt("d")).unwrap();
    assert_eq!(
        device.nodes,
        [
            WrapperNode::Port(0),
            WrapperNode::Global("bn".into()),
            WrapperNode::Ground,
            WrapperNode::Internal("th".into()),
        ]
    );
}

#[test]
fn refuses_what_it_does_not_bind() {
    let lib = library("refuse", CAP);
    let unknown = resolve(&lib, Instance::subckt("cap").with("nf", 2.0));
    assert!(unknown.contains("declares no parameter `nf`"), "{unknown}");
    let nonfinite = resolve(&lib, Instance::subckt("cap").w(f64::NAN));
    assert!(nonfinite.contains("not finite"), "{nonfinite}");
    let absent = resolve(&lib, Instance::subckt("res"));
    assert!(absent.contains("not a subcircuit"), "{absent}");

    for (name, body, message) in [
        ("two", "N1 a card\nR1 a 0 1\n.model card x", "2 elements"),
        ("resistor", "R1 a 0 1", "not a compiled device"),
        ("model", "N1 a card", "undefined model `card`"),
        ("param", "N1 a card w={gone}\n.model card x", "gone"),
        ("twice", "N1 a card w=1 w=2\n.model card x", "written twice"),
    ] {
        let lib = library(name, &format!("*\n.subckt d a\n{body}\n.ends\n"));
        let error = resolve(&lib, Instance::subckt("d"));
        assert!(error.contains(message), "{name}: {error}");
    }
}

#[test]
fn a_card_outside_the_wrapper_reads_its_own_scope() {
    let lib = library(
        "outer",
        "*\n.param rho=1000\n.model sheet compiled r={rho}\n\
         .subckt d a b\n.param rho=2000\nN1 a b sheet w={rho}\n.ends\n",
    );
    let device = lib.resolve_wrapper(&Instance::subckt("d")).unwrap();
    assert_eq!(device.model_params["r"], 1000.0);
    assert_eq!(device.instance_params["w"], 2000.0);
}

#[test]
fn a_declared_multiplier_applies_once() {
    let lib = library(
        "once",
        "*\n.subckt d a\n.param m=1\nN1 a card m={m}\n.model card x\n.ends\n",
    )
    .with_bin_rule(BinRule::Hspice);
    let device = lib.resolve_wrapper(&Instance::subckt("d").m(3.0)).unwrap();
    assert_eq!(device.multiplier, 3.0);
}

#[test]
fn draws_that_move_together_are_still_reported() {
    let lib = library(
        "cancel",
        "*\n.param x='agauss(0,10,1)' y='agauss(0,10,1)'\n.subckt d a\n\
         N1 a card w={x-y}\n.model card x r='1000+agauss(0,10,1)-agauss(0,10,1)'\n.ends\n",
    );
    let device = lib.resolve_wrapper(&Instance::subckt("d")).unwrap();
    assert_eq!(device.model_params["r"], 1000.0);
    assert_eq!(device.statistical, ["w", "r"]);
}

#[test]
fn refuses_conditionals_and_temperature() {
    for (name, text, message) in [
        (
            "if",
            ".subckt d a\n.if (0)\nN1 a card\n.endif\n.model card x\n.ends",
            "`.if` is not supported",
        ),
        (
            "if-root",
            ".if (0)\n.param g=1\n.endif\n.subckt d a\nN1 a card\n.model card x\n.ends",
            "`.if` is not supported",
        ),
        (
            "temper-card",
            ".subckt d a\nN1 a card\n.model card x r={1000+temper}\n.ends",
            "follows `temper`",
        ),
        (
            "temper-bound",
            ".param t={temper}\n.subckt d a\n.param u={t*2}\nN1 a card w={u}\n\
             .model card x\n.ends",
            "follows `temper`",
        ),
    ] {
        let lib = library(name, &format!("*\n{text}\n"));
        let error = resolve(&lib, Instance::subckt("d"));
        assert!(error.contains(message), "{name}: {error}");
    }
}

#[test]
fn tracks_dependencies_through_names_that_shadow_expression_constants() {
    for name in ["e", "pi", "time", "hertz"] {
        let local = library(
            name,
            &format!(
                "*\n.subckt d a\n.param {name}={{temper}}\nN1 a card\n\
                 .model card x r={{1000+{name}}}\n.ends\n"
            ),
        );
        let error = resolve(&local, Instance::subckt("d"));
        assert!(error.contains("follows `temper`"), "{name}: {error}");
        let device = local
            .resolve_wrapper(&Instance::subckt("d").with(name, 50.0))
            .unwrap();
        assert_eq!(device.model_params["r"], 1050.0);

        let global = library(
            name,
            &format!(
                "*\n.param {name}={{temper}} g={{{name}}}\n.model card x r={{1000+g}}\n\
                 .subckt d a {name}=50\nN1 a card\n.ends\n"
            ),
        );
        let error = resolve(&global, Instance::subckt("d"));
        assert!(error.contains("follows `temper`"), "{name}: {error}");

        let undeclared = library(
            name,
            &format!(
                "*\n.subckt d a\n.param g={{{name}}}\nN1 a card w={{g}}\n.model card x\n.ends\n"
            ),
        );
        let error = resolve(&undeclared, Instance::subckt("d"));
        assert!(
            error.contains(&format!("undefined parameter `{name}`")),
            "{name}: {error}"
        );
    }
}

#[test]
fn refuses_function_definitions_visible_to_the_wrapper() {
    let function = ".FuNc sqrt(x) {x*2}\n";
    for (name, root, local) in [("func-local", "", function), ("func-root", function, "")] {
        let lib = library(
            name,
            &format!(
                "*\n{root}.subckt d a\n{local}N1 a card\n.model card x r={{1000*sqrt(4)}}\n.ends\n"
            ),
        );
        let error = resolve(&lib, Instance::subckt("d"));
        assert!(error.contains("`.func`"), "{name}: {error}");
    }
}
