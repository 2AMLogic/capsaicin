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

/// The fixture with every `from` replaced, loaded from a scratch file.
fn edited(file: &str, from: &str, to: &str) -> Library {
    let text = include_str!("fixtures/sg13_hbt.lib");
    assert!(text.contains(from), "{from}");
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    std::fs::write(&path, text.replace(from, to)).unwrap();
    Library::load_section(path, "example").unwrap()
}

#[test]
fn a_conditional_wrapper_body_cannot_supply_an_unconditional_binding() {
    for (file, from, to) in [
        (
            "hbt_conditional_shunt.lib",
            "Rloss 0 heat r=10meg",
            ".if (0)\nRloss 0 heat r=10meg\n.endif",
        ),
        (
            "hbt_conditional_param.lib",
            "Q1 c b e inner heat test",
            ".if (0)\n.param selft=0\n.endif\nQ1 c b e inner heat test",
        ),
    ] {
        let library = edited(file, from, to);
        let error = library
            .resolve_sg13_hbt(&Instance::subckt("npn13g2"), 27.0)
            .unwrap_err();
        assert!(error.message().contains(".if"), "{error}");
    }
}

#[test]
fn rejects_a_card_parameter_in_either_spelling() {
    for (file, spelling, unknown) in [
        ("hbt_spaced.lib", "xikf 4", "`xikf 4`"),
        ("hbt_assigned.lib", "xikf=4", "`xikf`"),
    ] {
        let to = format!("npn {spelling} level=9");
        let library = edited(file, "npn level=9", &to);
        let err = library
            .resolve_sg13_hbt(&Instance::subckt("npn13g2"), 27.0)
            .unwrap_err();
        assert!(err.message().contains(unknown), "{err}");
    }
}

#[test]
fn parenthesized_level_9_cards_preserve_values_and_reject_unparsed_words() {
    let call = Instance::subckt("npn13g2").with("Nx", 3.0);
    let card = ".model test npn level=9 xrb=1.25 xrc=0.25 vce_max=2 is={1e-17*vbic_is}\n\
                + rcx={2*Nx*corner} tf={(temper+1)*1p} rth={selft*400}";
    let grouped = format!("{})", card.replacen("npn ", "npn (", 1));
    let resolved = edited("hbt_grouped.lib", card, &grouped)
        .resolve_sg13_hbt(&call, 65.0)
        .unwrap();
    assert_eq!(resolved, library().resolve_sg13_hbt(&call, 65.0).unwrap());

    let invalid = grouped.replacen("level=9", "xikf 4 level=9", 1);
    let error = edited("hbt_unparsed_grouped.lib", card, &invalid)
        .resolve_sg13_hbt(&call, 65.0)
        .unwrap_err();
    assert!(error.message().contains("`xikf 4`"), "{error}");
    assert_eq!(error.location().unwrap().column, 18);
}

#[test]
fn rejects_draws_even_when_their_shifts_cancel() {
    let cancelling = "1+agauss(0,0.1,1)-agauss(0,0.1,1)";
    for (file, from, to) in [
        // Through a corner parameter into the model card.
        (
            "hbt_corner_draw.lib",
            "corner=7",
            format!("corner={{{cancelling}}}"),
        ),
        // Into a wrapper switch that no card expression reads.
        (
            "hbt_switch_draw.lib",
            "sw_nqs=0",
            format!("sw_nqs={{{cancelling}-1}}"),
        ),
    ] {
        let library = edited(file, from, &to);
        let err = library
            .resolve_sg13_hbt(&Instance::subckt("npn13g2"), 27.0)
            .unwrap_err();
        assert!(err.message().contains("statistical"), "{err}");
    }
}

#[test]
fn rejects_three_argument_limit_in_a_used_corner_parameter() {
    let library = edited(
        "hbt_limit_corner.lib",
        ".endl",
        ".param vbic_is={limit(2,0.1,0.5)}\n.endl",
    );
    let err = library
        .resolve_sg13_hbt(&Instance::subckt("npn13g2"), 27.0)
        .unwrap_err();
    assert!(err.message().contains("statistical"), "{err}");

    // The other card in this library does not use vbic_is.
    library
        .resolve_sg13_hbt(&Instance::subckt("npn13g2l_5t"), 27.0)
        .unwrap();
}

#[test]
fn rejects_temperature_in_scalar_parameter_definitions() {
    for (file, from, to, parameter) in [
        (
            "hbt_temper_corner.lib",
            ".endl",
            ".param vbic_is={1+(temper-27)/100}\n.endl",
            "vbic_is",
        ),
        (
            "hbt_temper_alias.lib",
            ".param vbic_is=1",
            ".param thermal_factor={1+(temper-27)/100}\n.param vbic_is=thermal_factor",
            "thermal_factor",
        ),
        (
            "hbt_temper_local.lib",
            "sw_nqs=0",
            "sw_nqs={0*(temper-27)}",
            "sw_nqs",
        ),
    ] {
        let library = edited(file, from, to);
        for temperature in [27.0, 75.0] {
            let err = library
                .resolve_sg13_hbt(&Instance::subckt("npn13g2"), temperature)
                .unwrap_err();
            assert!(err.message().contains("temper"), "{err}");
            assert!(err.message().contains(parameter), "{err}");
        }
    }
}
