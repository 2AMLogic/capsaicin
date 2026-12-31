//! `resolve_wrapper` on self-authored libraries: what it binds, and what it
//! refuses. `tools/oracle/sg13-wrappers` holds it to ngspice on the SG13G2
//! wrappers.

use capsaicin_modelcard::{Instance, Library, LibraryBuilder, WrapperNode};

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
