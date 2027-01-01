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
fn lists_the_diodes_of_a_subcircuit_with_the_calls_parameters() {
    let lib = library(
        "diodes",
        "* a wrapper with diodes
.subckt cell d s b area=8
rdrift d d1 10
D1 b d1 dcard area='area/2' m=2
d2 b 0 dcard
.model dcard d level=3 js='1e-3*2'
.ends
",
    );
    let diodes = lib
        .resolve_diodes(&Instance::subckt("cell").with("area", 10.0))
        .unwrap();
    assert_eq!(diodes.len(), 2);
    assert_eq!(diodes[0].element, "d1");
    assert_eq!(
        diodes[0].nodes,
        [WrapperNode::Port(2), WrapperNode::Internal("d1".into())]
    );
    assert_eq!(diodes[0].instance_params["area"], 5.0);
    assert_eq!(diodes[0].instance_params["m"], 2.0);
    assert_eq!(diodes[0].model_params["js"], 2e-3);
    assert_eq!(diodes[1].nodes, [WrapperNode::Port(2), WrapperNode::Ground]);
    assert!(lib.resolve_diodes(&Instance::subckt("none")).is_err());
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
fn only_globals_from_the_root_and_called_wrapper_override_ports() {
    let wrapper = |directive: &str| {
        format!(
            ".subckt d a b\n{directive}N1 a b sheet\n.model sheet smoke_resistor r=2000\n.ends\n"
        )
    };
    let outside = ".subckt other p q\n.global B\nR0 p q 1k\n.ends\n";
    let lib = library("unused-global", &format!("*\n{outside}{}", wrapper("")));
    let device = lib.resolve_wrapper(&Instance::subckt("d")).unwrap();
    assert_eq!(device.nodes, [WrapperNode::Port(0), WrapperNode::Port(1)]);

    for (name, root, local) in [
        ("root-global", ".global B\n", ""),
        ("active-global", "", ".global B\n"),
    ] {
        let lib = library(name, &format!("*\n{root}{}", wrapper(local)));
        let device = lib.resolve_wrapper(&Instance::subckt("d")).unwrap();
        assert_eq!(
            device.nodes,
            [WrapperNode::Port(0), WrapperNode::Global("b".into())]
        );
    }
}

#[test]
fn binds_parenthesized_model_card_parameters() {
    for (name, params) in [
        ("parenthesized", "(r=2000)"),
        ("continued", "(\n+ r = {1000*sqrt(4)}\n+ )"),
    ] {
        let lib = library(
            name,
            &format!(
                "*\n.subckt d a b\nN1 a b sheet\n.model sheet smoke_resistor {params}\n.ends\n"
            ),
        );
        let device = lib.resolve_wrapper(&Instance::subckt("d")).unwrap();
        assert_eq!(device.model_type, "smoke_resistor");
        assert_eq!(device.model_params.get("r"), Some(&2000.0), "{name}");
    }
}

#[test]
fn reports_unparsed_model_text_at_the_card() {
    for (name, card, column) in [
        ("unparsed", "smoke_resistor (extra r=2000)", 30),
        ("unclosed", "smoke_resistor (r=2000", 29),
        ("adjacent", "smoke_resistor(r=2000)", 14),
    ] {
        let lib = library(
            name,
            &format!("*\n.subckt d a b\nN1 a b sheet\n.model sheet {card}\n.ends\n"),
        );
        let error = lib.resolve_wrapper(&Instance::subckt("d")).unwrap_err();
        assert_eq!(error.message(), "unparsed text on `.model sheet`");
        let location = error.location().unwrap();
        assert_eq!((location.line, location.column), (4, column), "{name}");
    }
}

#[test]
fn counts_elements_included_by_the_inc_alias() {
    let extra = std::env::temp_dir().join(format!("wrapper-{}-extra.lib", std::process::id()));
    std::fs::write(&extra, "R2 a b 2k\n").unwrap();
    let lib = library(
        "include-alias",
        &format!(
            "*\n.subckt d a b\nN1 a b sheet\n.InC \"{}\"\n.model sheet smoke_resistor r=2000\n.ends\n",
            extra.file_name().unwrap().to_str().unwrap()
        ),
    );
    std::fs::remove_file(&extra).unwrap();
    let error = resolve(&lib, Instance::subckt("d"));
    assert!(error.contains("2 elements"), "{error}");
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

#[test]
fn a_calls_multiplier_reaches_the_diodes_as_ngspice_passes_it() {
    // The `m` ngspice-47 reports for each of these under a call with `m = 4`.
    let cases = [
        ("undeclared", "", "", "", 4.0),
        ("undeclared-written", "", "", "m=2", 4.0),
        ("declared", "m=1", "", "", 1.0),
        ("declared-written", "m=1", "", "m=2", 2.0),
        ("declared-read", "m=1", "", "m={m}", 4.0),
        ("declared-in-body", "", ".param m=1\n", "", 1.0),
    ];
    for (name, header, body, line, want) in cases {
        let lib = library(
            &format!("m-{name}"),
            &format!("*\n.subckt cell a k {header}\n{body}d1 a k md {line}\n.ends\n.model md d\n"),
        );
        let call = Instance::subckt("cell").with("m", 4.0);
        let diodes = lib.resolve_diodes(&call).unwrap();
        let m = diodes[0].instance_params.get("m").copied().unwrap_or(1.0);
        assert_eq!(m, want, "{name}");
    }
}

#[test]
fn refuses_a_diode_it_cannot_resolve_faithfully() {
    let conditional = library(
        "diode-if",
        "*\n.subckt cell a k choose=1\n.if (choose)\n.model md d is=1e-8\n.else\n\
         .model md d is=1e-14\n.endif\nd1 a k md\n.ends\n",
    );
    let call = Instance::subckt("cell").with("choose", 0.0);
    let error = conditional.resolve_diodes(&call).unwrap_err().to_string();
    assert!(error.contains("inside `.if`"), "{error}");

    let wrong = library(
        "diode-kind",
        "*\n.subckt cell a k\nd1 a k md\n.ends\n.model md nmos\n",
    );
    let error = wrong.resolve_diodes(&Instance::subckt("cell")).unwrap_err();
    let error = error.to_string();
    assert!(
        error.contains("`d1`") && error.contains("`nmos`"),
        "{error}"
    );
}
