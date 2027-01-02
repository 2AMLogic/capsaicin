//! The expression probes, read through this crate.
//!
//! Both crates evaluate expressions with `capsaicin_netlist::expr`. Each
//! crate reads the probe decks through its own parser. The decks under
//! `capsaicin-netlist/tests/probes` are that crate's: each holds `.param`
//! cards, and its `.expected` file the values ngspice printed for the same
//! deck. This crate reads every deck of the `v(o<id>)` convention as a
//! library and compares each parameter with the oracle's value.
//!
//! `NOT_COMPARED` lists the exceptions. Any other deck outside the
//! convention fails the test.
//!
//! - `unscaled_c.sp` drives `obare` with a bare literal and `oparam` with the
//!   parameter `cval`, so neither node is `v(o<id>)` for a parameter `id`.
//! - `subckt_enclosing_params.sp`, `subckt_parameter_collisions.sp`,
//!   `subckt_parameter_shadowing.sp`, `subckt_params.sp` and
//!   `subckt_temper_parameters.sp` probe parameters that the expander
//!   resolves per subcircuit call. This test reads only global parameters.
//! - `endl_other_name.sp` reads `vslow`, `vfast`, `vtyp` and `vleak` out of
//!   `.lib` sections into nodes of other names.
//!
//! The netlist test in `tests/probes.rs` compares every deck with the
//! recorded values.
//!
//! `atan2` and `hypot` have no oracle value: ngspice's `.param` evaluator
//! does not define them. Their decks are here, with what the oracle printed
//! beside them (`*.refused`), and both crates evaluate them to the
//! mathematical value.

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin_modelcard::{Library, LibraryBuilder};
use capsaicin_netlist::{expand, parse_str, FlatElement};

mod common;

/// A path from the repository root.
fn repo(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(relative)
}

/// The title line of every deck whose `v(o<id>)` nodes each hold the
/// parameter `id`.
const CONVENTION: &str = "every value is v(o<id>) at the operating point";

/// The decks of that directory deliberately not compared here; the module
/// comment says why. Any other deck outside the convention fails the test.
const NOT_COMPARED: [&str; 7] = [
    "endl_other_name.sp",
    "subckt_enclosing_params.sp",
    "subckt_parameter_collisions.sp",
    "subckt_parameter_shadowing.sp",
    "subckt_params.sp",
    "subckt_temper_parameters.sp",
    "unscaled_c.sp",
];

/// `(parameter, value)` for each `v(o<id>) = value` line of an `.expected`
/// file.
fn oracle_values(expected: &Path) -> Vec<(String, f64)> {
    fs::read_to_string(expected)
        .unwrap_or_else(|e| panic!("{}: {e}", expected.display()))
        .lines()
        .filter(|line| line.starts_with("v("))
        .map(|line| {
            let (node, value) = line.split_once(") = ").expect("a `v(node) = value` line");
            (
                node.trim_start_matches("v(o").to_string(),
                value.trim().parse().expect("a float"),
            )
        })
        .collect()
}

fn load(deck: &Path) -> Library {
    LibraryBuilder::new()
        .include(deck)
        .load()
        .unwrap_or_else(|e| panic!("{}: {e}", deck.display()))
}

fn dc_at(flat: &[FlatElement], node: &str) -> Option<f64> {
    flat.iter().find_map(|e| match e {
        FlatElement::VoltageSource {
            n_plus,
            n_minus,
            dc,
            ..
        } if n_plus == node && n_minus == "0" => Some(*dc),
        _ => None,
    })
}

/// Relative to the larger value, with a floor far below the smallest scale
/// factor (the atto suffix is 1e-18), so a value off by orders of magnitude
/// near zero, such as `0` or `1e-15` for `1e-18`, is not accepted.
fn close(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-12 * a.abs().max(b.abs()) + 1e-30
}

/// Every expression probe deck of `capsaicin-netlist`, each parameter as
/// this crate reads it against the value ngspice printed for the deck.
#[test]
fn the_netlist_probe_decks_evaluate_to_the_oracle_values_through_this_crate() {
    let dir = repo("capsaicin-netlist/tests/probes");
    let (mut decks, mut compared) = (0, 0);
    for entry in fs::read_dir(&dir).expect("tests/probes of capsaicin-netlist") {
        let deck = entry.expect("a deck").path();
        if deck.extension().is_none_or(|e| e != "sp") {
            continue;
        }
        let text = fs::read_to_string(&deck).unwrap();
        if !text
            .lines()
            .next()
            .is_some_and(|title| title.contains(CONVENTION))
        {
            let name = deck.file_name().unwrap().to_string_lossy();
            assert!(
                NOT_COMPARED.contains(&name.as_ref()),
                "{}: outside the convention and not in NOT_COMPARED",
                deck.display()
            );
            continue;
        }
        decks += 1;
        let library = load(&deck);
        for (id, expected) in oracle_values(&deck.with_extension("expected")) {
            let got = library
                .global(&id)
                .unwrap_or_else(|| panic!("{}: no parameter `{id}`", deck.display()));
            assert!(
                close(got, expected),
                "{}: {id} = {got:e} here, {expected:e} in ngspice",
                deck.display()
            );
            compared += 1;
        }
    }
    assert!(decks >= 9, "only {decks} expression probe decks");
    assert!(compared >= 184, "only {compared} values compared");
}

/// The extensions ngspice refuses: its refusal is on record, and both
/// crates evaluate them to the same mathematical value.
#[test]
fn the_extensions_ngspice_refuses_evaluate_the_same_in_both_crates() {
    let dir = repo("capsaicin-modelcard/tests/probes");
    for (deck, values) in [
        (
            "atan2.sp",
            vec![
                ("atan2_unit", std::f64::consts::FRAC_PI_4),
                ("atan2_order", 0.5f64.atan()),
            ],
        ),
        ("hypot.sp", vec![("hypot_3_4", 5.0), ("hypot_5_12", 13.0)]),
    ] {
        let deck = dir.join(deck);
        let library = load(&deck);
        let flat = expand(&parse_str(&fs::read_to_string(&deck).unwrap()).unwrap()).unwrap();
        for (id, expected) in values {
            let got = library
                .global(id)
                .unwrap_or_else(|| panic!("{}: no parameter `{id}`", deck.display()));
            assert!(
                close(got, expected),
                "{}: {id} = {got:e} in capsaicin-modelcard, {expected:e} expected",
                deck.display()
            );
            let node = format!("o{id}");
            let got = dc_at(&flat.elements, &node)
                .unwrap_or_else(|| panic!("{}: nothing drives node {node}", deck.display()));
            assert!(
                close(got, expected),
                "{}: v({node}) = {got:e} in capsaicin-netlist, {expected:e} expected",
                deck.display()
            );
        }
        let name = deck.file_stem().unwrap().to_string_lossy();
        let refused = fs::read_to_string(deck.with_extension("refused")).unwrap();
        assert!(
            refused.contains(&format!("Undefined parameter [{name}]")),
            "{name}.refused does not record the oracle's refusal:\n{refused}"
        );
    }
}

/// Re-derives the recorded refusals from a live oracle and checks that the
/// committed files still match. The oracle is `CAPSAICIN_NGSPICE`, else the
/// pinned one; without one, this prints why and passes.
#[test]
#[ignore = "needs ngspice; run with CAPSAICIN_NGSPICE set"]
fn the_recorded_refusals_match_a_live_ngspice() {
    let Some(oracle) = common::ngspice() else {
        return;
    };
    let dir = repo("capsaicin-modelcard/tests/probes");
    let work = std::env::temp_dir().join(format!(
        "capsaicin-modelcard-refusals-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("tests/probes of capsaicin-modelcard") {
        let deck = entry.expect("a deck").path();
        if deck.extension().is_none_or(|e| e != "sp") {
            continue;
        }
        let name = deck.file_stem().unwrap().to_string_lossy().into_owned();
        let text = fs::read_to_string(&deck).unwrap();
        let nodes = text
            .lines()
            .find_map(|l| l.strip_prefix("* observe:"))
            .expect("an `* observe:` line");
        let run = work.join(&name).with_extension("sp");
        let printed = work.join(&name).with_extension("out");
        fs::write(
            &run,
            format!(
                "{}.control\nset numdgt=15\nrun\nprint {}\n.endc\n.end\n",
                text,
                nodes
                    .split_whitespace()
                    .map(|n| format!("v({n}) "))
                    .collect::<String>()
            ),
        )
        .unwrap();
        let output = std::process::Command::new(&oracle.identified.path)
            .args(["-n", "-b", "-o"])
            .arg(&printed)
            .arg(&run)
            .output()
            .expect("run the oracle");
        let live = [
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
            fs::read_to_string(&printed).unwrap_or_default(),
        ]
        .concat();
        let recorded = fs::read_to_string(deck.with_extension("refused"))
            .unwrap()
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(String::from)
            .collect::<Vec<_>>();
        assert_eq!(
            recorded,
            [format!("Undefined parameter [{name}]")],
            "{}.refused",
            name
        );
        assert!(
            live.contains(&recorded[0]),
            "{name}: the oracle ({}) no longer prints `{}`:\n{live}",
            oracle.source,
            recorded[0]
        );
        checked += 1;
    }
    fs::remove_dir_all(&work).unwrap();
    assert_eq!(checked, 2, "two extension probe decks");
}
