//! The oracle: ngspice on the installed PDKs.
//!
//! These tests need `PDK_ROOT` (an install of 2AMLogic/pdks) and `ngspice`
//! on `PATH` or in `CAPSAICIN_NGSPICE`; without them they print why and
//! pass. Each deck is written to a temporary directory with the library
//! lines the PDK's own example decks use, so what ngspice reports comes
//! from the same files this crate reads.

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use capsaicin_modelcard::{
    oracle::{parse_show, parse_showmod},
    resolve::{BinRule, ResolveKind},
    Instance, Library, Pdk, ResolvedInstance,
};
use common::{close, pdks, Deck};

/// One instance to resolve and to ask ngspice about.
struct Sample {
    device: &'static str,
    kind: ResolveKind,
    /// Parameters in the unit the PDK's decks write them.
    params: Vec<(&'static str, f64)>,
}

fn sample(device: &'static str, params: &[(&'static str, f64)]) -> Sample {
    Sample {
        device,
        kind: ResolveKind::Subckt,
        params: params.to_vec(),
    }
}

fn mos_sample(device: &'static str, params: &[(&'static str, f64)]) -> Sample {
    Sample {
        device,
        kind: ResolveKind::Mos,
        params: params.to_vec(),
    }
}

/// Writes parameters as the deck does: sky130 sizes are plain micrometres,
/// gf180mcu sizes carry their metre values in exponent form.
fn params_text(pdk: Pdk, params: &[(&'static str, f64)]) -> String {
    params
        .iter()
        .map(|(name, value)| {
            let _ = pdk;
            format!("{name}={value}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The devices sampled per PDK, with a geometry inside their bins.
fn samples(pdk: Pdk) -> Vec<Sample> {
    match pdk {
        Pdk::Sky130 => vec![
            sample("sky130_fd_pr__nfet_01v8", &[("w", 1.0), ("l", 0.15)]),
            sample(
                "sky130_fd_pr__nfet_01v8",
                &[("w", 0.84), ("l", 0.15), ("nf", 2.0)],
            ),
            sample(
                "sky130_fd_pr__nfet_01v8",
                &[("w", 10.0), ("l", 5.0), ("m", 3.0)],
            ),
            sample("sky130_fd_pr__pfet_01v8", &[("w", 1.0), ("l", 0.15)]),
            sample("sky130_fd_pr__pfet_01v8", &[("w", 7.0), ("l", 8.0)]),
            sample("sky130_fd_pr__nfet_01v8_lvt", &[("w", 1.0), ("l", 0.15)]),
            sample("sky130_fd_pr__pfet_01v8_lvt", &[("w", 2.0), ("l", 0.35)]),
            sample("sky130_fd_pr__pfet_01v8_hvt", &[("w", 1.0), ("l", 0.15)]),
            sample("sky130_fd_pr__nfet_g5v0d10v5", &[("w", 1.0), ("l", 0.5)]),
            sample("sky130_fd_pr__pfet_g5v0d10v5", &[("w", 1.0), ("l", 0.5)]),
            sample("sky130_fd_pr__pfet_01v8_mvt", &[("w", 1.68), ("l", 0.15)]),
            sample("sky130_fd_pr__esd_nfet_01v8", &[("w", 20.35), ("l", 0.165)]),
            sample("sky130_fd_pr__nfet_03v3_nvt", &[("w", 1.0), ("l", 0.5)]),
            sample("sky130_fd_pr__nfet_05v0_nvt", &[("w", 10.0), ("l", 0.9)]),
            sample(
                "sky130_fd_pr__special_nfet_01v8",
                &[("w", 1.0), ("l", 0.15)],
            ),
            sample("sky130_fd_pr__nfet_g5v0d16v0", &[("w", 20.0), ("l", 0.7)]),
            sample("sky130_fd_pr__pfet_g5v0d16v0", &[("w", 20.0), ("l", 0.66)]),
            sample("sky130_fd_pr__nfet_20v0", &[("w", 60.0), ("l", 2.0)]),
        ],
        Pdk::Gf180mcu => vec![
            sample("nfet_03v3", &[("w", 1e-6), ("l", 2.8e-7)]),
            sample("nfet_03v3", &[("w", 0.3e-6), ("l", 0.5e-6)]),
            sample("nfet_03v3", &[("w", 10e-6), ("l", 5.0e-6), ("nf", 2.0)]),
            sample("pfet_03v3", &[("w", 1e-6), ("l", 2.8e-7)]),
            sample("pfet_03v3", &[("w", 15e-6), ("l", 20.0e-6), ("m", 4.0)]),
            mos_sample("nfet_03v3", &[("w", 1e-6), ("l", 2.8e-7)]),
            mos_sample("pfet_03v3", &[("w", 1e-6), ("l", 0.3e-6), ("nf", 2.0)]),
            sample("nfet_05v0", &[("w", 10e-6), ("l", 0.7e-6)]),
            sample("pfet_05v0", &[("w", 10e-6), ("l", 0.6e-6)]),
            sample("nfet_06v0", &[("w", 10e-6), ("l", 1.0e-6)]),
            sample("pfet_06v0", &[("w", 10e-6), ("l", 0.6e-6)]),
            mos_sample("nfet_06v0", &[("w", 10e-6), ("l", 1.0e-6)]),
            mos_sample("pfet_06v0", &[("w", 10e-6), ("l", 0.6e-6)]),
            mos_sample("nfet_06v0_nvt", &[("w", 10e-6), ("l", 2.0e-6)]),
            sample("nfet_03v3_dss", &[("w", 10e-6), ("l", 0.28e-6)]),
        ],
    }
}

fn resolve(lib: &Library, s: &Sample) -> ResolvedInstance {
    let mut instance = Instance {
        name: s.device.to_ascii_lowercase(),
        kind: s.kind,
        params: s
            .params
            .iter()
            .map(|(n, v)| (n.to_string().to_ascii_lowercase(), *v))
            .collect(),
    };
    if s.kind == ResolveKind::Subckt {
        instance.kind = ResolveKind::Subckt;
    }
    lib.resolve(&instance)
        .unwrap_or_else(|e| panic!("{} {instance:?}: {e}", lib.scale(),))
}

#[test]
fn resolved_parameters_match_ngspice() {
    let Some(ngspice) = common::ngspice() else {
        eprintln!("skipping: ngspice is not on PATH and CAPSAICIN_NGSPICE is unset");
        return;
    };
    let mut compared = 0;
    for pdk in Pdk::ALL {
        for corner in pdk.corners() {
            let Some(lib) = common::library(pdk, corner) else {
                return;
            };
            let samples = samples(pdk);
            let resolved: Vec<ResolvedInstance> =
                samples.iter().map(|s| resolve(&lib, s)).collect();
            let mut deck = Deck::new(pdk, corner, "params").unwrap();
            for (s, r) in samples.iter().zip(&resolved) {
                let text = params_text(pdk, &s.params);
                let mos = r.ngspice_name("{x}");
                match s.kind {
                    ResolveKind::Subckt => {
                        deck.subckt(s.device, &text, &mos);
                    }
                    _ => {
                        deck.mos(s.device, &text);
                    }
                }
            }
            let out = deck.run(&ngspice).expect("ngspice run");
            let models = parse_showmod(&out);
            let devices = parse_show(&out);
            assert_eq!(models.len(), resolved.len(), "{out}");
            let devices: Vec<_> = devices
                .into_iter()
                .filter(|d| d.label.starts_with("m"))
                .collect();
            assert_eq!(devices.len(), resolved.len(), "{out}");
            let mut mismatches = Vec::new();
            let mut not_printed = BTreeMap::new();
            let rows = resolved.iter().zip(models).zip(devices);
            for (i, ((r, model), device)) in rows.enumerate() {
                let who = format!("{} {} #{} {}", pdk.name(), corner, i + 1, r.device);
                // the bin, by its bounds
                let bin = lib
                    .mos_devices()
                    .into_iter()
                    .filter(|d| d.family == &*r.family)
                    .find_map(|d| d.bins.into_iter().find(|b| b.name == &*r.bin))
                    .unwrap_or_else(|| panic!("{who}: bin {} not found", r.bin));
                for (key, mine) in [
                    ("lmin", bin.lmin),
                    ("lmax", bin.lmax),
                    ("wmin", bin.wmin),
                    ("wmax", bin.wmax),
                ] {
                    match (mine, model.params.get(key)) {
                        (Some(mine), Some(&printed)) => {
                            if !close(mine, printed) {
                                mismatches.push(format!(
                                    "{who}: bin {key}: mine {mine}, ngspice {printed}"
                                ));
                            }
                        }
                        (None, None) => {}
                        (mine, printed) => mismatches.push(format!(
                            "{who}: bin {key}: mine {mine:?}, ngspice {printed:?}"
                        )),
                    }
                }
                for (name, mine) in &r.params {
                    // ngspice stores `tnom` in Kelvin and prints it so;
                    // the card's 30 is 30 °C. The conversion belongs to the
                    // model, not to the reader.
                    if &**name == "tnom" {
                        if let Some(&printed) = model.params.get("tnom") {
                            assert!(
                                close(*mine + 273.15, printed),
                                "{who}: tnom: mine {mine} °C, ngspice {printed} K"
                            );
                        }
                        continue;
                    }
                    match model.params.get(&**name) {
                        Some(&printed) => {
                            compared += 1;
                            if !close(*mine, printed) {
                                mismatches.push(format!(
                                    "{who} [{}]: {name}: mine {mine}, ngspice {printed}",
                                    r.bin
                                ));
                            }
                        }
                        None => {
                            not_printed
                                .entry(&**name)
                                .or_insert_with(Vec::new)
                                .push(who.clone());
                        }
                    }
                }
                for (name, mine) in &r.instance_params {
                    if let Some(&printed) = device.params.get(&**name) {
                        compared += 1;
                        if !close(*mine, printed) {
                            mismatches.push(format!(
                                "{who}: instance {name}: mine {mine}, ngspice {printed}"
                            ));
                        }
                    }
                }
            }
            let mut not_printed: Vec<_> = not_printed.into_iter().collect();
            not_printed.sort_by_key(|(name, who)| (who.len(), name.to_string()));
            eprintln!(
                "{pdk:?} {corner}: {} card parameters are not printed by showmod: {:?}",
                not_printed.len(),
                not_printed
                    .iter()
                    .map(|(n, _)| n.to_string())
                    .collect::<Vec<_>>()
            );
            assert!(
                mismatches.is_empty(),
                "{} mismatches; first 40:\n{}",
                mismatches.len(),
                mismatches
                    .iter()
                    .take(40)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
    }
    let _ = pdks();
    eprintln!("compared {compared} values against ngspice");
}

/// One size on a bin edge: how the deck writes it and how the reader is
/// asked for it.
struct Edge {
    device: &'static str,
    kind: ResolveKind,
    deck: String,
    instance: Instance,
}

fn edge(device: &'static str, deck: &str, params: &[(&'static str, f64)]) -> Edge {
    Edge {
        device,
        kind: ResolveKind::Subckt,
        deck: deck.to_owned(),
        instance: Instance {
            name: device.to_owned(),
            kind: ResolveKind::Subckt,
            params: params
                .iter()
                .map(|(n, v)| (n.to_string().to_ascii_lowercase(), *v))
                .collect(),
        },
    }
}

fn m_edge(model: &'static str, deck: &str, params: &[(&'static str, f64)]) -> Edge {
    Edge {
        kind: ResolveKind::Mos,
        ..edge(model, deck, params)
    }
}

/// Runs `edges` through ngspice on `corner` and checks that the reader
/// picks the bin ngspice reports, by its bounds.
fn check_edges(pdk: Pdk, corner: &str, edges: &[Edge]) {
    let Some(ngspice) = common::ngspice() else {
        eprintln!("skipping: ngspice is not on PATH and CAPSAICIN_NGSPICE is unset");
        return;
    };
    let Some(lib) = common::library(pdk, corner) else {
        return;
    };
    let resolved: Vec<ResolvedInstance> = edges
        .iter()
        .map(|e| {
            let mut instance = e.instance.clone();
            instance.kind = e.kind;
            lib.resolve(&instance)
                .unwrap_or_else(|err| panic!("{} `{}`: {err}", pdk.name(), e.deck))
        })
        .collect();
    let mut deck = Deck::new(pdk, corner, "edges").unwrap();
    for (e, r) in edges.iter().zip(&resolved) {
        let mos = r.ngspice_name("{x}");
        match e.kind {
            ResolveKind::Subckt => {
                deck.subckt(e.device, &e.deck, &mos);
            }
            _ => {
                deck.mos(e.device, &e.deck);
            }
        }
    }
    let out = deck.run(&ngspice).expect("ngspice run");
    let models = parse_showmod(&out);
    assert_eq!(models.len(), edges.len(), "{out}");
    let families = lib.mos_devices();
    let mut mismatches = Vec::new();
    for ((e, r), model) in edges.iter().zip(&resolved).zip(models) {
        let who = format!("{} {} `{}`", pdk.name(), e.device, e.deck);
        let bins = &families
            .iter()
            .find(|d| {
                d.family == &*r.family && d.subckt == &*r.device
                    || d.family == &*r.family && d.subckt.is_empty() && e.kind == ResolveKind::Mos
            })
            .unwrap_or_else(|| panic!("{who}: family {} not found", r.family))
            .bins;
        let bin = bins
            .iter()
            .find(|b| b.name == &*r.bin)
            .unwrap_or_else(|| panic!("{who}: bin {} not found", r.bin));
        for key in ["lmin", "lmax", "wmin", "wmax"] {
            let mine = match key {
                "lmin" => bin.lmin,
                "lmax" => bin.lmax,
                "wmin" => bin.wmin,
                _ => bin.wmax,
            }
            .unwrap();
            let printed = model.params[key];
            if !close(mine, printed) {
                mismatches.push(format!(
                    "{who}: reader picked {} ({key} = {mine:e}), ngspice a bin with {key} = {printed:e}",
                    r.bin
                ));
            }
        }
        eprintln!("{who}: {} -> {}", r.bin, model.label);
    }
    assert!(
        mismatches.is_empty(),
        "{} edge mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

#[test]
fn bin_edges_match_ngspice_on_sky130() {
    let Some(ngspice) = common::ngspice() else {
        eprintln!("skipping: ngspice is not on PATH and CAPSAICIN_NGSPICE is unset");
        return;
    };
    let Some(lib) = common::library(Pdk::Sky130, "tt") else {
        return;
    };
    assert_eq!(
        lib.bin_rule(),
        BinRule::Hspice,
        "sky130's spinit selects hsa"
    );
    let n = "sky130_fd_pr__nfet_01v8";
    let special = "sky130_fd_pr__special_nfet_01v8";
    let mut edges = Vec::new();
    // Literal sizes on the instance line: the bin at or above an edge.
    for (w, l) in [
        (1.0, 0.15),
        (1.26, 0.15),
        (1.68, 0.15),
        (0.84, 0.15),
        (0.42, 0.15),
        (1.0, 0.18),
        (1.0, 0.25),
        (1.0, 0.5),
        (1.0, 1.0),
    ] {
        edges.push(edge(n, &format!("w={w} l={l}"), &[("w", w), ("l", l)]));
    }
    // A size below an edge by a micron's 1e-4 stays in the bin below.
    edges.push(edge(n, "w=0.9999 l=0.15", &[("w", 0.9999), ("l", 0.15)]));
    // The same sizes through a wrapper, or written in braces: the last
    // matching bin, as in the default mode.
    for (w, l) in [(1.0, 0.15), (1.26, 0.15), (1.0, 0.18)] {
        edges.push(edge(
            special,
            &format!("w={w} l={l}"),
            &[("w", w), ("l", l)],
        ));
    }
    // Not covered: a size written in braces on the instance line itself,
    // `w={1} l=0.15`, which ngspice also bins like a parameter-valued one
    // (measured: the bin below, `.71`). The reader takes every number it
    // is given as a literal, and has no way to be told otherwise.
    // Binned on the width per finger.
    edges.push(edge(
        n,
        "w=1 l=0.15 nf=2",
        &[("w", 1.0), ("l", 0.15), ("nf", 2.0)],
    ));
    edges.push(edge(
        n,
        "w=0.84 l=0.15 nf=2",
        &[("w", 0.84), ("l", 0.15), ("nf", 2.0)],
    ));
    edges.push(edge(
        n,
        "w=1.68 l=0.15 nf=4",
        &[("w", 1.68), ("l", 0.15), ("nf", 4.0)],
    ));
    let _: &Path = &ngspice;
    check_edges(Pdk::Sky130, "tt", &edges);
    // A few of the outcomes, written out, so the rule itself is pinned.
    let bin_of = |w: f64, l: f64| {
        lib.resolve(&Instance::subckt(n).w(w).l(l))
            .unwrap()
            .bin
            .to_string()
    };
    assert_eq!(bin_of(1.0, 0.15), "sky130_fd_pr__nfet_01v8__model.62");
    assert_eq!(
        &*lib
            .resolve(&Instance::subckt(special).w(1.0).l(0.15))
            .unwrap()
            .bin,
        "sky130_fd_pr__nfet_01v8__model.71"
    );
    assert_eq!(
        &*lib
            .resolve(&Instance::subckt(n).w(1.0).l(0.15).nf(2.0))
            .unwrap()
            .bin,
        "sky130_fd_pr__nfet_01v8__model.161"
    );
}

#[test]
fn bin_edges_match_ngspice_on_gf180mcu() {
    let Some(ngspice) = common::ngspice() else {
        eprintln!("skipping: ngspice is not on PATH and CAPSAICIN_NGSPICE is unset");
        return;
    };
    let Some(lib) = common::library(Pdk::Gf180mcu, "typical") else {
        return;
    };
    assert_eq!(
        lib.bin_rule(),
        BinRule::Ngspice,
        "gf180mcu sets no parsing mode"
    );
    let mut edges = Vec::new();
    // `0.7u` and `7e-7` spell the same edge; both forms of the device.
    for l in [
        0.6e-6, 0.6999e-6, 0.7e-6, 7.0e-7, 0.7009e-6, 0.7011e-6, 1.0e-6,
    ] {
        edges.push(edge(
            "nfet_06v0",
            &format!("w=1u l={l:e}"),
            &[("w", 1e-6), ("l", l)],
        ));
        edges.push(m_edge(
            "nfet_06v0",
            &format!("w=1u l={l:e}"),
            &[("w", 1e-6), ("l", l)],
        ));
    }
    for l in [4.9899e-7, 4.99e-7, 5e-7, 5.005e-7] {
        edges.push(edge(
            "nfet_03v3",
            &format!("w=0.3u l={l:e}"),
            &[("w", 0.3e-6), ("l", l)],
        ));
    }
    // Binned on the total width: fingers do not move the bin.
    edges.push(edge(
        "nfet_03v3",
        "w=0.3u l=0.28u nf=2",
        &[("w", 0.3e-6), ("l", 0.28e-6), ("nf", 2.0)],
    ));
    let _: &Path = &ngspice;
    check_edges(Pdk::Gf180mcu, "typical", &edges);
    assert_eq!(
        &*lib
            .resolve(&Instance::mos("nfet_06v0").w(1e-6).l(0.7e-6))
            .unwrap()
            .bin,
        "nfet_06v0.1",
        "the last matching card wins, and the 1 nm keeps `0.7u` on its edge"
    );
    assert_eq!(
        &*lib
            .resolve(&Instance::mos("nfet_06v0").w(1e-6).l(7.011e-6 / 10.0))
            .unwrap()
            .bin,
        "nfet_06v0.0"
    );
}
