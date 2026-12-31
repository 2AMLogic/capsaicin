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
.endl tt
";

fn library(tag: &str) -> Library {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-modelcard-psp-{}-{tag}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("psp.lib");
    std::fs::write(&path, LIBRARY).unwrap();
    let library = Library::load_section(&path, "tt");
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
    let error = lib
        .resolve_psp(&Instance::subckt("nfet").with("rfmode", 1.0))
        .unwrap_err();
    assert!(error.message().contains("rfmode = 1"), "{error}");
    assert!(error.message().contains("pspnqs103va"), "{error}");
    let error = lib.resolve_psp(&Instance::subckt("other")).unwrap_err();
    assert!(error.message().contains("inside `.if`"), "{error}");
}
