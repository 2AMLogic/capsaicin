//! The multipliers of nested subcircuit calls against the pinned oracle,
//! on a deck that needs no PDK: `tests/fixtures/stacked.sp`, run as
//! committed (#147).
//!
//! `xtop ... outer m=3` calls `x0 ... leaf m=2`, and neither subcircuit
//! declares `m`. ngspice-47 in its default mode reports `m = 3` for the
//! MOSFET: the outer call's multiplier is the device's, and the ones below
//! it, the inner call's and the MOSFET line's own, count for nothing.
//! Under `set ngbehavior=hsa` they multiply, and it reports 6.
//!
//! Without the oracle these tests print why and pass. The reader's values
//! on the same decks are checked without it, in
//! `the_outermost_call_multiplier_is_the_mosfets`.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

use capsaicin_modelcard::{BinRule, Instance, Library, ResolvedInstance};
use common::{close, ngspice, run_deck, Oracle};

/// The deck as committed. Its title is its first line, so nothing is
/// written above it.
const DECK: &str = include_str!("fixtures/stacked.sp");

/// ngspice's settings for the mode each rule follows.
const SETTINGS: [(BinRule, &str); 2] = [
    (BinRule::Ngspice, ""),
    (BinRule::Hspice, "set ngbehavior=hsa\n"),
];

/// The pinned oracle, or `None` with the reason printed.
fn oracle() -> Option<Oracle> {
    let oracle = ngspice();
    if oracle.is_none() {
        eprintln!("skipping: no ngspice oracle; see CAPSAICIN_NGSPICE");
    }
    oracle
}

/// `deck` with its first `from` changed to `to`, which it must hold.
fn changed(deck: &str, from: &str, to: &str) -> String {
    let changed = deck.replacen(from, to, 1);
    assert_ne!(changed, deck, "the deck has no {from}");
    changed
}

/// What the reader needs from a deck: its model and subcircuits, which
/// are everything before the control block.
fn definitions(deck: &str) -> String {
    let before = deck.split(".control").next().unwrap();
    format!("{before}.end\n")
}

/// Numbers the scratch directories, so tests that run in parallel do not
/// share one.
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The reader on `deck` in `rule`'s mode, asked for `outer`, the
/// subcircuit the deck instantiates, with the `m` the deck gives it.
fn resolve(deck: &str, rule: BinRule, m: Option<f64>) -> ResolvedInstance {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-modelcard-stacked-{}-{n}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("stacked.spice");
    std::fs::write(&file, definitions(deck)).unwrap();
    let lib = Library::load(&file)
        .unwrap_or_else(|e| panic!("loading the deck: {e}"))
        .with_bin_rule(rule);
    let _ = std::fs::remove_dir_all(&dir);
    let instance = match m {
        Some(m) => Instance::subckt("outer").m(m),
        None => Instance::subckt("outer"),
    };
    lib.resolve(&instance)
        .unwrap_or_else(|e| panic!("resolving outer: {e}"))
}

/// The value ngspice printed for a MOSFET parameter.
fn printed(out: &str, mos: &str, param: &str) -> Option<f64> {
    let prefix = format!("@{mos}[{param}] =");
    out.lines()
        .find_map(|line| line.strip_prefix(&prefix))?
        .trim()
        .parse()
        .ok()
}

/// Runs `deck` in `rule`'s mode and checks the reader's `m` against the
/// value ngspice prints for the MOSFET the deck's `xtop` reaches. Returns
/// the reader's `m`.
fn check(oracle: &Oracle, name: &str, deck: &str, rule: BinRule, top: Option<f64>) -> f64 {
    let settings = SETTINGS.iter().find(|(r, _)| *r == rule).unwrap().1;
    let out = run_deck(name, deck, settings, oracle).expect("ngspice run");
    let fet = resolve(deck, rule, top);
    let mos = fet.ngspice_name("xtop");
    let printed = printed(&out, &mos, "m").unwrap_or_else(|| panic!("no `{mos}[m]` in:\n{out}"));
    let mine = fet.instance_param("m").unwrap();
    assert!(
        close(mine, printed),
        "{name}, {rule:?}: {mos}: mine {mine}, ngspice {printed}"
    );
    mine
}

#[test]
fn stacked_deck_matches_ngspice() {
    let Some(oracle) = oracle() else {
        return;
    };
    eprintln!("oracle: {} ({})", common::version(&oracle), oracle.source);
    let mine = check(&oracle, "stacked", DECK, BinRule::Ngspice, Some(3.0));
    assert_eq!(mine, 3.0);
}

#[test]
fn nested_multipliers_multiply_under_hspice_compatibility() {
    let Some(oracle) = oracle() else {
        return;
    };
    let mine = check(&oracle, "stacked-hsa", DECK, BinRule::Hspice, Some(3.0));
    assert_eq!(mine, 6.0);
}

#[test]
fn a_call_multiplier_meets_the_mosfet_line_like_a_nested_call() {
    let Some(oracle) = oracle() else {
        return;
    };
    let line = changed(DECK, "l=1u", "l=1u m=7");
    let mine = check(&oracle, "stacked-line", &line, BinRule::Ngspice, Some(3.0));
    assert_eq!(mine, 3.0);
    let mine = check(
        &oracle,
        "stacked-line-hsa",
        &line,
        BinRule::Hspice,
        Some(3.0),
    );
    assert_eq!(mine, 42.0);
    // With no call carrying `m`, the line's own stands.
    let own = changed(&line, "leaf m=2", "leaf");
    let own = changed(&own, "outer m=3", "outer");
    let mine = check(&oracle, "stacked-own", &own, BinRule::Ngspice, None);
    assert_eq!(mine, 7.0);
}

#[test]
fn a_declared_multiplier_sets_width_and_is_consumed_once() {
    let Some(oracle) = oracle() else {
        return;
    };
    let declared = changed(DECK, ".subckt leaf d g s b", ".subckt leaf d g s b m=5");
    let declared = changed(&declared, "w=1u l=1u", "w='m*1u' l=1u m={m}");
    let declared = changed(
        &declared,
        "print @m.xtop.x0.m0[m]",
        "print @m.xtop.x0.m0[m] @m.xtop.x0.m0[w]",
    );
    let width_only = changed(&declared, " l=1u m={m}", " l=1u");
    for (rule, settings) in SETTINGS {
        for (name, deck) in [("declared", &declared), ("width-only", &width_only)] {
            let out = run_deck(&format!("{name}-{rule:?}"), deck, settings, &oracle)
                .expect("ngspice run");
            let fet = resolve(deck, rule, Some(3.0));
            let mos = fet.ngspice_name("xtop");
            for (param, actual) in [("w", fet.w), ("m", fet.instance_param("m").unwrap())] {
                let reference = printed(&out, &mos, param)
                    .unwrap_or_else(|| panic!("no `{mos}[{param}]` in:\n{out}"));
                assert!(
                    close(actual, reference),
                    "{name}, {rule:?}: {mos}[{param}]: mine {actual}, ngspice {reference}"
                );
            }
        }
    }
}

#[test]
fn the_outermost_call_multiplier_is_the_mosfets() {
    let m =
        |deck: &str, rule: BinRule, top: Option<f64>| resolve(deck, rule, top).instance_param("m");
    // In the default mode the outer call's `m` is the MOSFET's: an
    // explicit 1 replaces the inner 2, and with no outer `m` the inner
    // one is it.
    assert_eq!(m(DECK, BinRule::Ngspice, Some(3.0)), Some(3.0));
    assert_eq!(m(DECK, BinRule::Ngspice, Some(1.0)), Some(1.0));
    assert_eq!(m(DECK, BinRule::Ngspice, None), Some(2.0));
    // Under hsa they multiply.
    assert_eq!(m(DECK, BinRule::Hspice, Some(3.0)), Some(6.0));
    assert_eq!(m(DECK, BinRule::Hspice, None), Some(2.0));
    // A call's `m` meets the MOSFET line's own as it meets a nested
    // call's: it replaces it in the default mode and multiplies under hsa.
    let line = changed(DECK, "l=1u", "l=1u m=7");
    assert_eq!(m(&line, BinRule::Ngspice, Some(3.0)), Some(3.0));
    assert_eq!(m(&line, BinRule::Ngspice, None), Some(2.0));
    assert_eq!(m(&line, BinRule::Hspice, Some(3.0)), Some(42.0));
    assert_eq!(m(&line, BinRule::Hspice, None), Some(14.0));
    let own = changed(&line, "leaf m=2", "leaf");
    let own = changed(&own, "outer m=3", "outer");
    assert_eq!(m(&own, BinRule::Ngspice, None), Some(7.0));
    assert_eq!(m(&own, BinRule::Hspice, None), Some(7.0));
}
