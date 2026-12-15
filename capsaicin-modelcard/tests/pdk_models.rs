//! Every MOSFET model of both PDKs, in every corner the library defines,
//! parses and resolves: each bin is selected for its own centre and every
//! card parameter evaluates to a finite number.
//!
//! Needs `PDK_ROOT` (an install of 2AMLogic/pdks); without it the test
//! prints why and passes. Run it in release: it resolves a few thousand
//! bins per corner.

mod common;

use capsaicin_modelcard::{Instance, Pdk, ResolveKind};
use common::{library, pdks, sections};

/// The gf180mcu sections that hold MOSFETs; the rest are diodes, resistors,
/// capacitors and BJTs.
fn mos_sections(pdk: Pdk, all: &[String]) -> Vec<String> {
    match pdk {
        Pdk::Sky130 => all.to_vec(),
        Pdk::Gf180mcu => all
            .iter()
            .filter(|s| {
                matches!(
                    s.as_str(),
                    "typical" | "ff" | "ss" | "fs" | "sf" | "statistical"
                )
            })
            .cloned()
            .collect(),
    }
}

/// Whether a wrapper hands the `l` and `w` it is given to its MOSFET, probed
/// at the centre of the first bin that has one.
fn passes_sizes_unchanged(
    lib: &capsaicin_modelcard::Library,
    device: &capsaicin_modelcard::MosDevice<'_>,
) -> bool {
    let scale = lib.scale();
    device
        .bins
        .iter()
        .filter_map(|bin| bin.centre())
        .any(|(l, w)| {
            lib.resolve(&Instance::subckt(device.subckt).l(l / scale).w(w / scale))
                .map(|r| (r.l - l).abs() <= 1e-9 * l && (r.w - w).abs() <= 1e-9 * w)
                .unwrap_or(false)
        })
}

#[test]
fn every_mosfet_model_parses_and_resolves_in_every_corner() {
    if pdks().is_none() {
        eprintln!("skipping: set PDK_ROOT to an install of 2AMLogic/pdks");
        return;
    }
    let mut bins_checked = 0;
    let mut corners_checked = 0;
    for pdk in Pdk::ALL {
        let Some(all) = sections(pdk) else {
            return;
        };
        let corners = mos_sections(pdk, &all);
        assert!(!corners.is_empty(), "{} has no `.lib` sections", pdk.name());
        for corner in &corners {
            let Some(lib) = library(pdk, corner) else {
                panic!("{} {corner} did not load", pdk.name());
            };
            let devices = lib.mos_devices();
            assert!(
                !devices.is_empty(),
                "{} {corner} holds no MOSFET",
                pdk.name()
            );
            let mut levels = std::collections::BTreeMap::new();
            for device in &devices {
                // A model family takes `l` and `w` on its `M` line. A wrapper
                // may take them too and pass them to the MOSFET unchanged, in
                // which case each bin is reached by asking for its centre.
                // The others resolve once with their own defaults: the sky130
                // MOS capacitors and RF devices have a fixed geometry, and
                // its 20 V devices trim a drift region off the size they
                // are given.
                let by_centre = device.subckt.is_empty() || passes_sizes_unchanged(&lib, device);
                let targets: Vec<Option<(f64, f64)>> = if by_centre {
                    device
                        .bins
                        .iter()
                        .map(|bin| Some(bin.centre().unwrap_or((1e-6, 1e-6))))
                        .collect()
                } else {
                    vec![None]
                };
                for (bin, target) in device.bins.iter().zip(targets) {
                    let (l, w) = target.unwrap_or((1e-6, 1e-6));
                    let scale = lib.scale();
                    let direct = device.subckt.is_empty();
                    let mut instance = Instance {
                        name: if direct {
                            device.family.to_owned()
                        } else {
                            device.subckt.to_owned()
                        },
                        kind: if direct {
                            ResolveKind::Mos
                        } else {
                            ResolveKind::Subckt
                        },
                        params: Vec::new(),
                    };
                    if target.is_some() {
                        instance = instance.l(l / scale).w(w / scale);
                    }
                    let who_name = if direct { device.family } else { device.subckt };
                    let resolved = lib
                        .resolve(&instance)
                        .unwrap_or_else(|e| panic!("{} {corner} {who_name}: {e}", pdk.name()));
                    let who = format!("{} {corner} {who_name} at l = {l:e}, w = {w:e}", pdk.name());
                    if target.is_some() {
                        assert_eq!(&*resolved.bin, bin.name, "{who}");
                        // The size went through the library's unit and back.
                        assert!(
                            (resolved.l - l).abs() <= 1e-9 * l,
                            "{who}: l {}",
                            resolved.l
                        );
                        assert!(
                            (resolved.w - w).abs() <= 1e-9 * w,
                            "{who}: w {}",
                            resolved.w
                        );
                    } else {
                        assert!(
                            device.bins.iter().any(|b| b.name == &*resolved.bin),
                            "{who}: resolved to {}, which is not one of its bins",
                            resolved.bin
                        );
                    }
                    assert_eq!(resolved.kind.as_str(), bin.kind, "{who}");
                    assert_eq!(resolved.level, bin.level, "{who}");
                    assert!(!resolved.params.is_empty(), "{who}: no parameters");
                    for (name, value) in &resolved.params {
                        assert!(value.is_finite(), "{who}: {name} = {value}");
                    }
                    *levels
                        .entry(resolved.level.map(|l| format!("{l}")).unwrap_or_default())
                        .or_insert(0usize) += 1;
                    bins_checked += 1;
                }
            }
            corners_checked += 1;
            eprintln!(
                "{} {corner}: {} MOS devices, {} bins resolved, levels {:?}, loaded from {} files",
                pdk.name(),
                devices.len(),
                bins_checked,
                levels,
                lib.stats().files
            );
        }
    }
    assert!(corners_checked >= 10, "checked {corners_checked} corners");
    assert!(bins_checked > 1000, "checked {bins_checked} bins");
}

#[test]
fn the_pinned_libraries_are_the_ones_measured() {
    // Counts as of 2AMLogic/pdks main @ b48ea90: sky130 open_pdks f6eeac7
    // (sky130_fd_pr 403964dc), gf180mcu_fd_pr b6866b82. A change here means
    // the PDK moved and the measurements in docs/modelcard.md need redoing.
    let Some(_) = pdks() else {
        return;
    };
    let sky = library(Pdk::Sky130, "tt").unwrap();
    assert_eq!(sky.stats().files, 170);
    assert_eq!(sky.stats().models, 1019);
    assert_eq!(sky.stats().subckts, 188);
    assert_eq!(sky.scale(), 1e-6);
    let gf = library(Pdk::Gf180mcu, "typical").unwrap();
    assert_eq!(gf.stats().files, 2);
    assert_eq!(gf.stats().models, 40);
    assert_eq!(gf.scale(), 1.0);
}

/// The example in `docs/modelcard.md`, kept true.
#[test]
fn the_documented_example_holds() {
    let Some(_) = pdks() else {
        return;
    };
    let sky = library(Pdk::Sky130, "tt").unwrap();
    let fet = sky
        .resolve(&Instance::subckt("sky130_fd_pr__nfet_01v8").w(1.0).l(0.15))
        .unwrap();
    assert_eq!(fet.bin, "sky130_fd_pr__nfet_01v8__model.62");
    assert_eq!(fet.l, 1.5e-7);
    assert_eq!(fet.param("vth0"), Some(0.031_881_430_43));

    let gf = library(Pdk::Gf180mcu, "typical").unwrap();
    let fet = gf
        .resolve(&Instance::mos("nfet_03v3").w(1e-6).l(2.8e-7))
        .unwrap();
    assert_eq!(fet.bin, "nfet_03v3.4");
    assert_eq!(sky.scale(), 1e-6);
    assert_eq!(gf.scale(), 1.0);
}
