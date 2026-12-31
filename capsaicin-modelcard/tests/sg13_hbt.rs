//! Self-authored wrapper with deliberately distinct port and parameter values.
//! tools/oracle/sg13-hbt exercises the same API on the actual PDK.
use capsaicin_modelcard::{Instance, Library};

fn library() -> Library {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sg13_hbt.lib");
    Library::load_section(file, "example").unwrap()
}

#[test]
fn binds_geometry_corner_temperature_and_both_thermal_connections() {
    let library = library();
    for (name, external) in [("npn13g2", false), ("npn13g2l_5t", true)] {
        let call = Instance::subckt(name).with("Nx", 3.0);
        let hbt = library.resolve_sg13_hbt(&call, 65.0).unwrap();
        assert_eq!(hbt.external_thermal, external);
        assert_eq!(hbt.core_thermal_node("heat"), "heat");
        let off = library
            .resolve_sg13_hbt(&call.with("selft", 0.0), 27.0)
            .unwrap();
        assert_eq!(off.core_thermal_node("heat"), "0");
        assert_eq!(off.parameters["tf"], 28e-12);
        assert_eq!(hbt.substrate_ohms, 21.0);
        assert_eq!(hbt.substrate_farads, 3e-12);
        assert_eq!(hbt.thermal_shunt_ohms, 1e7);
        assert_eq!(hbt.parameters["rcx"], 42.0);
        assert_eq!(hbt.parameters["tf"], 66e-12);
        assert_eq!(hbt.parameters["xrbx"], 1.25);
        assert_eq!(hbt.parameters["xrcx"], 0.25);
        assert_eq!(hbt.parameters["trise"], 4.0);
        assert!(!hbt.parameters.contains_key("xrb"));
        assert!(!hbt.parameters.contains_key("vce_max"));
    }
}

#[test]
fn reports_unmapped_wrapper_and_model_inputs() {
    let library = library();
    for (call, unknown) in [
        (Instance::subckt("npn13g2").m(3.0), "`m=3`"),
        (Instance::subckt("npn13g2").with("nx", 1.5), "Nx=1.5"),
        (Instance::subckt("npn13g2l_5t").with("el", 3.0), "El=3"),
        (Instance::subckt("npn13g2").with("sw_nqs", 1.0), "sw_nqs=1"),
        (Instance::subckt("npn13g2").with("selft", -1.0), "selft=-1"),
        (Instance::subckt("npn13g2v"), "unknown_card_input"),
    ] {
        let err = library.resolve_sg13_hbt(&call, 27.0).unwrap_err();
        assert!(err.message().contains(unknown), "{err}");
    }
}
