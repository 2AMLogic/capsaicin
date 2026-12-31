//! Read hand-written cards directly, independently of the PDK digest checks.
mod common;

use capsaicin_modelcard::Asap7Corner;
use std::fs;

// A complete mixed-case corner. Only the card under test has extra parameters.
fn fixture() -> String {
    let mut cards = String::new();
    for kind in ["NMOS", "pMOS"] {
        for variant in ["RVT", "LVT", "SLVT", "SRAM"] {
            cards.push_str(&format!(
                ".Model {kind}_{variant} {kind} Level=72\n* continuation follows\n\
                 + vERsion = 107 L=21e-9 Tfin=7e-9 fpitch=30e-9\n"
            ));
            if kind == "pMOS" && variant == "LVT" {
                cards.push_str("+ qmtcencv=0   lINT = -2.5e-9 $ extra parameters\n");
            }
        }
    }
    cards
}

fn read(cards: &str) -> Result<Asap7Corner, capsaicin_modelcard::Error> {
    let root = common::scratch_dir("asap7");
    let models = root.join("models/hspice");
    fs::create_dir_all(&models).unwrap();
    fs::write(models.join("7nm_FF_160803.pm"), cards).unwrap();
    let result = Asap7Corner::read(&root, "fF");
    fs::remove_dir_all(root).unwrap();
    result
}

#[test]
fn maps_metadata_and_only_overrides_length() {
    let corner = read(&fixture()).unwrap();
    let values = corner.instance_parameters("PMOS_lvt", 20e-9, 3).unwrap();
    assert_eq!(
        values,
        [
            ("DEVTYPE", 0.0),
            ("L", 20e-9),
            ("NFIN", 3.0),
            ("TFIN", 7e-9),
            ("FPITCH", 30e-9),
            ("QMTCENCV", 0.0),
            ("LINT", -2.5e-9),
        ]
        .map(|(k, v)| (k.to_owned(), v))
        .into()
    );
    assert_eq!(
        corner.instance_parameters("nmos_rvt", 21e-9, 1).unwrap()["DEVTYPE"],
        1.0
    );
}

#[test]
fn reports_unknown_names_and_invalid_instance_geometry() {
    let corner = read(&fixture()).unwrap();
    assert!(corner
        .instance_parameters("nmos_lvt", f64::NAN, 3)
        .unwrap_err()
        .message()
        .contains("instance L"));
    assert!(corner
        .instance_parameters("nmos_lvt", 20e-9, 0)
        .unwrap_err()
        .message()
        .contains("NFIN"));
    assert!(corner
        .instance_parameters("nmos_test", 20e-9, 3)
        .unwrap_err()
        .message()
        .contains("nmos_test"));
    assert!(Asap7Corner::read(".".as_ref(), "slow")
        .unwrap_err()
        .message()
        .contains("SLOW"));
}

#[test]
fn refuses_bad_cards_at_the_assignment() {
    for (was, now, parameter) in [
        ("Level=72", "Level=54", "LEVEL"),
        ("vERsion = 107", "vERsion = 108", "VERSION"),
        ("L=21e-9", "L=1e-", "L"),
        ("Tfin=7e-9", "Tfin=nan", "TFIN"),
        ("fpitch=30e-9", "fpitch=1e999", "FPITCH"),
        ("Tfin=7e-9", "Tfin 7e-9", "TFIN"),
        ("Tfin=7e-9", "Tfin=7e-9 tFin=8e-9", "TFIN"),
        ("NMOS_RVT NMOS", "NMOS_RVT PMOS", "model type"),
        ("NMOS_RVT", "NMOS_test", "unknown model"),
        ("NMOS_RVT", "NMOS_LVT", "duplicate"),
    ] {
        let err = read(&fixture().replacen(was, now, 1))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("7nm_FF_160803.pm") && err.contains("nmos_") && err.contains(parameter),
            "{err}"
        );
    }
    assert!(read("")
        .unwrap_err()
        .message()
        .contains("missing ASAP7 FF card"));
}
