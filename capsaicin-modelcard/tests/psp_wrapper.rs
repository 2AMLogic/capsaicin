//! PSP wrappers: `.if` arms, the `N` line and its card. The library is
//! written here, after the shape of IHP SG13G2's wrappers; the PDK's own are
//! checked against ngspice by `tools/oracle/sg13-mos`.

use capsaicin_modelcard::{Instance, Library};

const LIBRARY: &str = "\
.lib tt
.param nvfb = 2.0
.subckt nfet d g s b
+ w=1u l=0.2u ng=1 m=1 as=0 spare=0 rfmode=0 wmin=0.15u
.model card psp103va type=+1 vfbo='-0.5*nvfb' toxo=2e-9
.model card_rf pspnqs103va type=+1
.if (rfmode == 0)
  .if(as <= 1e-50)
    Nfet d g s b card w=w l=l nf='ng' mult='m' as='max(w/ng,wmin)*2'
  .else
    Nfet d g s b card w=w l=l nf='ng' mult='m' as='as'
  .endif
.else
  Nfet d g s b card_rf w=w l=l
.endif
.ends
.subckt swapped d g s b
.model pcard psp103va type=-1
Nfet s g d b pcard w=1u l=1u
.ends
.subckt other d g s b
+ k=0
.if (k == 0)
  .param hidden = 1
.endif
.model card psp103va type=1
Nfet d g s b card w=1u l=1u
.ends
.subckt nested d g s b w=1u k=0
.model card.1 nmos level=1
.subckt core d g s b cw=1u
.model card psp103va type=1
Nfet d g s b card w=cw l=1u
.ends
Xcore d g s b core cw=w
.ends
.subckt arms d g s b w=1u as=0 ad=0
.model card psp103va type=1
.if (as <= 1e-50)
  Nfet d g s b card w=w l=1u ad='w*2'
.else
  Nfet d g s b card w=w l=1u ad='ad'
.endif
.ends
.subckt bare d g s b
.model card psp103va type=1
Nfet d g s b card w=1u l=1u
.ends
.subckt own d g s b
.model card psp103va type=1
Nfet d g s b card w=1u l=1u _mfactor=3 m=2
.ends
.subckt other_order d g s b
.model card psp103va type=1
Nfet d g s b card w=1u l=1u m=2 _mfactor=3
.ends
.subckt shadow d g s b e=1u
.model card psp103va type=1
Nfet d g s b card w=e l=1u
.ends
.subckt mline d g s b
.model card psp103va type=1
Mfet d g s b card w=1u l=1u
.ends
.subckt drawn d g s b
.model card psp103va type=1
.if (agauss(0,1,1) > 0.2)
  Nfet d g s b card w=2u l=1u
.else
  Nfet d g s b card w=1u l=1u
.endif
.ends
.subckt hot d g s b temper=10 w='1u*temper'
.model card psp103va type=1
.if (temper > 40)
  Nfet d g s b card w=2u l=1u
.else
  Nfet d g s b card w=1u l=1u
.endif
.ends
.subckt warm d g s b temper=10
.model card psp103va type=1
Nfet d g s b card w='1u*temper' l=1u
.ends
.subckt untempered d g s b
.model card psp103va type=1
.if (temper > 40)
  Nfet d g s b card w=2u l=1u
.endif
.ends
.subckt modelonly d g s b
.model card psp103va type=1
Nfet d g s b card w=1u l=1u type=-1
.ends
.subckt missing d g s b
.model card psp103va type=1
Nfet d g s b card w=1u l=1u
Nbad d g s b nowhere
.ends
.subckt inner d g s b
Nbad d g s b nowhere
.ends
.subckt calls_missing d g s b
.model card psp103va type=1
Nfet d g s b card w=1u l=1u
Xbad d g s b inner
.ends
.subckt cardw d g s b
.model card psp103va type=1 w=5u
Nfet d g s b card l=0.3u
.ends
.subckt defaults d g s b
.model card psp103va
Nfet d g s b card
.ends
.subckt clamp VDD VSS w=168u m=1
.model card psp103va type=1 toxo=2e-9
Npmos VDD VSS VSS VSS card w=w l=0.36u mult='m'
.ends
.subckt unresolved G SUB
.model card psp103va type=1 vfbo='-1*corner_vfbo'
Nfet SUB G SUB SUB card w=1u l=1u
.ends
.endl tt
.lib scaled
.option scale=0.5
.subckt nfet d g s b w=1u l=0.2u
.model card psp103va type=1
Nfet d g s b card w=w l=l as='w*l' pd='2*w'
.ends
.endl scaled
";

fn library(tag: &str) -> Library {
    section(tag, "tt")
}

fn section(tag: &str, name: &str) -> Library {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-modelcard-psp-{}-{tag}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("psp.lib");
    std::fs::write(&path, LIBRARY).unwrap();
    let library = Library::load_section(&path, name);
    std::fs::remove_dir_all(&dir).unwrap();
    library.unwrap()
}

#[test]
fn the_arm_taken_gives_the_line_and_the_card() {
    let lib = library("arms");
    let instance = Instance::subckt("nfet").m(3.0).with("spare", 1.0);
    let device = lib.resolve_psp(&instance).unwrap();
    assert_eq!(device.polarity, 1);
    assert_eq!(device.ports, ["d", "g", "s", "b"]);
    assert_eq!(device.mfactor, 1.0);
    assert_eq!(device.resolved.ngspice_name("x1"), "n.x1.nfet");
    assert_eq!(
        device.resolved.ngspice_model_name("x1").as_deref(),
        Some("x1:card")
    );
    assert_eq!(device.resolved.instance_param("mult"), Some(3.0));
    assert_eq!(device.resolved.instance_param("as"), Some(1e-6 * 2.0));
    assert_eq!(device.resolved.param("vfbo"), Some(-1.0));
    assert_eq!(device.unused_inputs, ["spare"]);
    let given = lib
        .resolve_psp(&Instance::subckt("nfet").with("as", 5e-13))
        .unwrap();
    assert_eq!(given.resolved.instance_param("as"), Some(5e-13));

    let arguments = device.arguments(&["TYPE", "VFBO", "W", "L", "NF", "MULT", "AS"]);
    assert!(arguments.arguments.contains(&("MULT", 3.0)));
    assert!(arguments.arguments.contains(&("TYPE", 1.0)));
    assert_eq!(arguments.unhandled, [("toxo".to_owned(), 2e-9)]);
}

#[test]
fn rfmode_selects_the_non_quasi_static_card() {
    let device = library("rf")
        .resolve_psp(&Instance::subckt("nfet").with("rfmode", 1.0))
        .unwrap();
    assert_eq!(device.resolved.kind, "pspnqs103va");
    assert_eq!(device.resolved.bin, "card_rf");
    assert_eq!(device.ports, ["d", "g", "s", "b"]);
    assert!(
        device.unused_inputs.is_empty(),
        "{:?}",
        device.unused_inputs
    );
}

#[test]
fn terminals_follow_the_order_of_the_line() {
    let device = library("swap")
        .resolve_psp(&Instance::subckt("swapped"))
        .unwrap();
    assert_eq!(device.polarity, -1);
    assert_eq!(device.ports, ["s", "g", "d", "b"]);
}

#[test]
fn what_is_not_supported_is_named() {
    let lib = library("errors");
    let error = lib.resolve_psp(&Instance::subckt("other")).unwrap_err();
    assert!(error.message().contains("inside `.if`"), "{error}");
}

#[test]
fn option_scale_leaves_a_compiled_devices_dimensions() {
    let lib = section("scale", "scaled");
    let device = lib.resolve_psp(&Instance::subckt("nfet")).unwrap();
    assert_eq!((device.resolved.w, device.resolved.l), (1e-6, 0.2e-6));
    assert_eq!(device.resolved.instance_param("as"), Some(1e-6 * 0.2e-6));
    assert_eq!(device.resolved.instance_param("pd"), Some(2e-6));
}

#[test]
fn a_nested_card_is_read_in_the_scope_that_declares_it() {
    let device = library("nested")
        .resolve_psp(&Instance::subckt("nested").w(2e-6).with("k", 1.0))
        .unwrap();
    assert_eq!(device.resolved.w, 2e-6);
    assert_eq!(device.unused_inputs, ["k"]);
}

#[test]
fn a_guard_only_restricts_generic_binding_of_its_own_wrapper() {
    let lib = library("guard-scope");
    let guarded = Instance::subckt("arms").with("as", 5e-13);
    let psp = lib.resolve_psp(&guarded).unwrap();
    assert_eq!(psp.resolved.instance_param("ad"), Some(0.0));
    let error = lib.resolve_wrapper(&guarded).unwrap_err();
    assert!(
        error.message().contains("`.if` is not supported"),
        "{error}"
    );

    let bare = lib.resolve_wrapper(&Instance::subckt("bare")).unwrap();
    assert_eq!(bare.model_type, "psp103va");
}

#[test]
fn an_input_only_the_other_arm_reads_is_unused() {
    let lib = library("inactive");
    let instance = Instance::subckt("arms").with("ad", 9e-12);
    let device = lib.resolve_psp(&instance).unwrap();
    assert_eq!(device.unused_inputs, ["ad"]);
    let device = lib.resolve_psp(&instance.with("as", 5e-13)).unwrap();
    assert!(
        device.unused_inputs.is_empty(),
        "{:?}",
        device.unused_inputs
    );
}

#[test]
fn only_the_lines_own_multiplier_reaches_a_compiled_device() {
    let lib = library("multiplier");
    let device = lib.resolve_psp(&Instance::subckt("bare").m(3.0)).unwrap();
    assert_eq!(device.mfactor, 1.0);
    assert_eq!(device.unused_inputs, ["m"]);
    for (name, mfactor) in [("own", 2.0), ("other_order", 3.0)] {
        let device = lib.resolve_psp(&Instance::subckt(name).m(5.0)).unwrap();
        assert_eq!(device.mfactor, mfactor, "{name}");
        assert_eq!(device.resolved.instance_param("_mfactor"), None);
    }
}

#[test]
fn a_parameter_shadowing_a_constant_is_read() {
    let device = library("shadow")
        .resolve_psp(&Instance::subckt("shadow").with("e", 2e-6))
        .unwrap();
    assert_eq!(device.resolved.w, 2e-6);
    assert!(
        device.unused_inputs.is_empty(),
        "{:?}",
        device.unused_inputs
    );
}

#[test]
fn an_m_line_on_a_psp_card_is_refused() {
    let error = library("mline")
        .resolve_psp(&Instance::subckt("mline"))
        .unwrap_err();
    assert!(error.message().contains("incorrect model type"), "{error}");
}

#[test]
fn a_branch_taken_on_a_draw_is_statistical() {
    let lib = library("drawn");
    let device = lib.resolve_psp(&Instance::subckt("drawn")).unwrap();
    assert_eq!(device.resolved.w, 1e-6);
    assert!(device.resolved.statistical);
    let device = lib.resolve_psp(&Instance::subckt("bare")).unwrap();
    assert!(!device.resolved.statistical);
}

#[test]
fn a_condition_reads_a_parameter_named_temper() {
    let lib = library("temper");
    let instance = Instance::subckt("hot").with("temper", 100.0);
    let device = lib.resolve_psp(&instance).unwrap();
    assert_eq!(device.resolved.w, 2e-6);
    assert!(
        device.unused_inputs.is_empty(),
        "{:?}",
        device.unused_inputs
    );
    let device = lib.resolve_psp(&Instance::subckt("hot")).unwrap();
    assert_eq!(device.resolved.w, 1e-6);
    let error = lib
        .resolve_psp(&Instance::subckt("untempered"))
        .unwrap_err();
    assert!(error.message().contains("temper"), "{error}");
}

#[test]
fn a_value_reading_temper_does_not_read_the_parameter() {
    let device = library("warm")
        .resolve_psp(&Instance::subckt("warm").with("temper", 500.0))
        .unwrap();
    assert!((device.resolved.w - 27e-6).abs() < 1e-18);
    assert_eq!(device.unused_inputs, ["temper"]);
}

#[test]
fn a_model_parameter_on_the_line_is_refused() {
    let error = library("modelonly")
        .resolve_psp(&Instance::subckt("modelonly"))
        .unwrap_err();
    assert!(
        error.message().contains("unknown parameter `type`"),
        "{error}"
    );
}

#[test]
fn a_line_on_a_missing_model_is_reported() {
    let lib = library("missing");
    for name in ["missing", "calls_missing"] {
        let error = lib.resolve_psp(&Instance::subckt(name)).unwrap_err();
        assert!(
            error
                .message()
                .contains("unable to find definition of model `nowhere`"),
            "{name}: {error}"
        );
    }
}

#[test]
fn the_card_and_psp_give_what_the_line_leaves_out() {
    let lib = library("defaults");
    let device = lib.resolve_psp(&Instance::subckt("cardw")).unwrap();
    assert!((device.resolved.w - 5e-6).abs() < 1e-18);
    assert_eq!(device.resolved.l, 0.3e-6);
    assert_eq!(device.resolved.instance_param("w"), None);
    let device = lib.resolve_psp(&Instance::subckt("defaults")).unwrap();
    assert_eq!((device.resolved.w, device.resolved.l), (10e-6, 10e-6));
    assert_eq!(device.polarity, 1);
    assert_eq!(device.resolved.param("type"), None);
}

#[test]
fn a_two_port_wrapper_wires_terminals_to_its_ports() {
    let device = library("clamp")
        .resolve_psp(&Instance::subckt("clamp").m(2.0))
        .unwrap();
    assert_eq!(device.ports, ["VDD", "VSS", "VSS", "VSS"]);
    assert_eq!(device.resolved.instance_param("mult"), Some(2.0));
}

#[test]
fn an_unhandled_or_unresolved_card_input_is_named() {
    let lib = library("complete");
    let device = lib.resolve_psp(&Instance::subckt("clamp")).unwrap();
    let declared = ["TYPE", "TOXO", "W", "L", "MULT"];
    assert_eq!(device.complete_arguments(&declared).unwrap().len(), 5);
    let error = device
        .complete_arguments(&["TYPE", "W", "L", "MULT"])
        .unwrap_err();
    assert!(error.message().contains("`toxo`"), "{error}");
    let error = lib
        .resolve_psp(&Instance::subckt("unresolved"))
        .unwrap_err();
    assert!(error.message().contains("corner_vfbo"), "{error}");
}
