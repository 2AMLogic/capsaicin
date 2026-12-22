//! The multipliers of nested subcircuit calls against the pinned oracle,
//! on decks that need no PDK (#147, #154). Each deck is committed as
//! `tests/fixtures/<name>.sp` and run unchanged.
//!
//! `stacked.sp`: `xtop ... outer m=3` calls `x0 ... leaf m=2`, and neither
//! subcircuit declares `m`. ngspice-47 in its default mode reports `m = 3`
//! for the MOSFET: the outer call's multiplier is the device's, and the
//! ones below it, the inner call's and the MOSFET line's own, count for
//! nothing. Under `set ngbehavior=hsa` they multiply, and it reports 6.
//!
//! The other decks are about a nested call that carries no `m`. Measured
//! on ngspice-47 in both modes:
//!
//! - `pair.sp`: the call's `m` does not reach a MOSFET behind a nested
//!   call without one. Both print 1.
//! - `sibling.sp`, `taker.sp` and `deep.sp` with `m=2` on its first
//!   call: it does when some call gives the nested call's subcircuit a
//!   multiplier, an `m` of its own on a call to that subcircuit anywhere
//!   below the instance. Then every call to that subcircuit takes it,
//!   and a call to another subcircuit does not.
//! - `deep.sp`: it stops at the first call without an `m`, though a call
//!   below that one carries one.
//! - `uncalled.sp`: a definition that no call reaches does not count.
//! - `declared.sp`: a subcircuit that declares `m` takes the call's `m`
//!   as its parameter, and nothing is left for the calls below it.
//! - `parameterless.sp`: a nested call whose subcircuit declares no
//!   parameter at all is refused, `Mismatch: 0 formal but 1 actual
//!   params`, wherever in the wrapper the call is written and whether
//!   or not the subcircuit holds a MOSFET.
//! - `given.sp`: the same shape with a sibling call that gives that
//!   subcircuit a multiplier. Both calls take it, 3 and 3 in the default
//!   mode and 3 and 6 under `hsa`, and nothing is refused.
//! - `parameter.sp`: the multiplier a nested call does not take is a
//!   parameter `m` inside its subcircuit, and goes no further.
//! - `elsewhere.sp`: ngspice lets a call in another instance of the deck
//!   count too. The reader is given one instance, so it cannot see that
//!   one; the test records the difference.
//!
//! Without the oracle these tests print why and pass. The reader's values
//! on the same decks are checked without it, in
//! `the_outermost_call_multiplier_is_the_mosfets` and
//! `a_call_without_m_takes_nothing_that_ngspice_does_not_pass_it`.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

use capsaicin_modelcard::{BinRule, Instance, Library, ResolvedInstance, SeriesResistance};
use common::{close, ngspice, run_deck, Oracle};

/// A deck as committed. Its title is its first line, so nothing is
/// written above it.
const DECK: &str = include_str!("fixtures/stacked.sp");
const PAIR: &str = include_str!("fixtures/pair.sp");
const SIBLING: &str = include_str!("fixtures/sibling.sp");
const PARAMETERLESS: &str = include_str!("fixtures/parameterless.sp");
const GIVEN: &str = include_str!("fixtures/given.sp");
const UNCALLED: &str = include_str!("fixtures/uncalled.sp");
const DEEP: &str = include_str!("fixtures/deep.sp");
const DECLARED: &str = include_str!("fixtures/declared.sp");
const TAKER: &str = include_str!("fixtures/taker.sp");
const PARAMETER: &str = include_str!("fixtures/parameter.sp");
const ELSEWHERE: &str = include_str!("fixtures/elsewhere.sp");

/// ngspice's settings for the mode each rule follows.
const SETTINGS: [(BinRule, &str); 2] = [
    (BinRule::Ngspice, ""),
    (BinRule::Hspice, "set ngbehavior=hsa\n"),
];

/// What ngspice prints when a subcircuit that declares nothing is given
/// the multiplier of the call above it.
const MISMATCH: &str = "Mismatch: 0 formal but 1 actual params";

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

/// The reader on the definitions of `deck`, in `rule`'s mode.
fn reader(deck: &str, rule: BinRule) -> Library {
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
    lib
}

/// The reader on `deck` in `rule`'s mode, asked for `outer`, the
/// subcircuit the deck instantiates, with the `m` the deck gives it.
fn resolve(deck: &str, rule: BinRule, m: Option<f64>) -> ResolvedInstance {
    let lib = reader(deck, rule);
    let instance = match m {
        Some(m) => Instance::subckt("outer").m(m),
        None => Instance::subckt("outer"),
    };
    lib.resolve(&instance)
        .unwrap_or_else(|e| panic!("resolving outer: {e}"))
}

/// The reader's instance for the deck's top-level call, its `xtop` line:
/// four nodes, the subcircuit, then its parameters as plain numbers.
fn top_call(deck: &str) -> Instance {
    let line = deck
        .lines()
        .find(|line| line.starts_with("xtop "))
        .expect("the deck calls `xtop`");
    let mut words = line.split_whitespace().skip(1);
    let nodes: Vec<&str> = words.by_ref().take(4).collect();
    assert_eq!(nodes.len(), 4, "{line}");
    let mut instance = Instance::subckt(
        words
            .next()
            .unwrap_or_else(|| panic!("{line} names a subcircuit")),
    );
    for word in words {
        let (name, value) = word
            .split_once('=')
            .unwrap_or_else(|| panic!("`{word}` in `{line}` is no parameter"));
        let value: f64 = value
            .parse()
            .unwrap_or_else(|e| panic!("`{word}` in `{line}`: {e}"));
        instance = instance.with(name, value);
    }
    instance
}

/// The reader's `m` for every MOSFET below `instance`, in the order the
/// subcircuits write them.
fn every_m(lib: &Library, instance: &Instance) -> Vec<f64> {
    lib.resolve_each(instance)
        .unwrap_or_else(|e| panic!("resolving {}: {e}", instance.name))
        .iter()
        .map(|fet| fet.instance_param("m").unwrap())
        .collect()
}

/// The value ngspice printed for a MOSFET parameter.
fn printed(out: &str, mos: &str, param: &str) -> Option<f64> {
    scalar(out, &format!("@{mos}[{param}]"))
}

/// A scalar from a control-block print command.
fn scalar(out: &str, name: &str) -> Option<f64> {
    let prefix = format!("{name} =");
    out.lines()
        .find_map(|line| line.strip_prefix(&prefix))?
        .trim()
        .parse()
        .ok()
}

/// The decks ngspice refuses as `parameterless.sp` is: also when a MOSFET
/// of the wrapper is written before the call, and when the call goes to
/// a subcircuit that holds no MOSFET.
fn refused() -> Vec<(&'static str, String)> {
    let later = changed(
        PARAMETERLESS,
        ".subckt outer d g s b\n",
        ".subckt outer d g s b\nm9 d g s b n w=1u l=1u\n",
    );
    let passive = changed(PAIR, "xb d g s b dev_n l = {l} w = {w}", "xr d g s b rsub");
    let passive = changed(
        &passive,
        "vdd d 0 1",
        ".subckt rsub d g s b\nr0 d 0 1k\n.ends rsub\nvdd d 0 1",
    );
    vec![
        ("parameterless", PARAMETERLESS.to_owned()),
        ("parameterless-after-a-mosfet", later),
        ("parameterless-passive", passive),
    ]
}

/// A parameter of the reader's, read off a resolved MOSFET, to compare
/// with what ngspice prints for it.
type Read = fn(&ResolvedInstance) -> f64;

/// The reader's `m`.
fn m_of(fet: &ResolvedInstance) -> f64 {
    fet.instance_param("m").unwrap()
}

/// Runs `deck` in `rule`'s mode and checks `params` of every MOSFET the
/// reader finds below `instance` against what ngspice prints for it,
/// the instance being `top` in ngspice's names. Returns the reader's
/// values, per MOSFET in the order the subcircuits write them and per
/// parameter in the order given.
fn check_all(
    oracle: &Oracle,
    name: &str,
    deck: &str,
    rule: BinRule,
    instance: &Instance,
    top: &str,
    params: &[(&str, Read)],
) -> Vec<Vec<f64>> {
    let settings = SETTINGS.iter().find(|(r, _)| *r == rule).unwrap().1;
    let out = run_deck(name, deck, settings, oracle).expect("ngspice run");
    let fets = reader(deck, rule)
        .resolve_each(instance)
        .unwrap_or_else(|e| panic!("resolving {}: {e}", instance.name));
    fets.iter()
        .map(|fet| {
            let mos = fet.ngspice_name(top);
            params
                .iter()
                .map(|(param, mine)| {
                    let mine = mine(fet);
                    let reference = printed(&out, &mos, param)
                        .unwrap_or_else(|| panic!("no `{mos}[{param}]` in:\n{out}"));
                    assert!(
                        close(mine, reference),
                        "{name}, {rule:?}: {mos}[{param}]: mine {mine}, ngspice {reference}"
                    );
                    mine
                })
                .collect()
        })
        .collect()
}

/// [`check_all`] on `m` alone, for the deck's top-level call.
fn check_m(oracle: &Oracle, name: &str, deck: &str, rule: BinRule) -> Vec<f64> {
    check_all(
        oracle,
        name,
        deck,
        rule,
        &top_call(deck),
        "xtop",
        &[("m", m_of)],
    )
    .into_iter()
    .map(|values| values[0])
    .collect()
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
    eprintln!(
        "oracle: {} ({})",
        oracle.identified.version(),
        oracle.source
    );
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
fn a_call_multiplier_scales_each_series_resistor_in_its_scope() {
    let deck = include_str!("fixtures/series_multiplier.sp");
    let declared = changed(deck, ".subckt drive d g s b", ".subckt drive d g s b m=1");
    let own = changed(deck, "d tap 20", "d tap 20 m=7");
    let own = changed(&own, "r='100+v(di,s)'", "r='100+v(di,s)' m=7");
    let oracle = oracle();

    for (rule, settings) in SETTINGS {
        // In default mode the call wins on the fixed resistor and the
        // explicit line multiplier wins on the behavioural resistor.
        let own_factors = match rule {
            BinRule::Ngspice => (2.0, 7.0),
            BinRule::Hspice => (14.0, 14.0),
        };
        for (name, deck, (lead, feed)) in [
            ("implicit", deck, (2.0, 2.0)),
            ("declared", declared.as_str(), (1.0, 1.0)),
            ("own", own.as_str(), own_factors),
        ] {
            let lib = reader(deck, rule);
            let resistance = |terminal| 20.0 / lead + (100.0 + terminal) / feed;
            let mut terminal = 0.8;
            if let Some(oracle) = &oracle {
                let out = run_deck(&format!("series-{name}-{rule:?}"), deck, settings, oracle)
                    .expect("ngspice run");
                terminal = scalar(&out, "terminal").expect("internal drain voltage");
                let measured = scalar(&out, "ohms").expect("drain drop divided by current");
                assert!(
                    close(resistance(terminal), measured),
                    "{name}, {rule:?}: {out}"
                );
            }
            let volts = |node: &str| match node {
                SeriesResistance::TERMINAL => terminal,
                "s" => 0.0,
                other => panic!("unexpected voltage read at {other}"),
            };
            for call in [top_call(deck), Instance::subckt("drive").m(2.0)] {
                for fet in [
                    lib.resolve(&call).unwrap(),
                    lib.resolve_each(&call).unwrap().remove(0),
                ] {
                    let drain = fet.series[0].as_ref().unwrap();
                    let ohms = drain.ohms_at(27.0, &volts).unwrap();
                    let expected = resistance(terminal);
                    assert!(
                        close(ohms, expected),
                        "{name}, {rule:?}, {}: {ohms} Ω, expected {expected} Ω",
                        call.name
                    );
                }
            }
        }
    }
}

#[test]
fn dc_resistor_expressions_keep_their_multiplier_precedence() {
    let deck = include_str!("fixtures/series_multiplier.sp");
    // The resistor reads the built-ins even when local parameters share their names.
    let deck = changed(deck, "rlead d tap 20", ".param time=11 hertz=13");
    let oracle = oracle();
    for (rule, settings) in SETTINGS {
        for (expr, default_ohms, hspice_ohms) in [
            ("100+time", 100.0 / 7.0, 100.0 / 14.0),
            ("100+hertz", 100.0 / 7.0, 100.0 / 14.0),
            ("100+1", 101.0 / 2.0, 101.0 / 14.0),
        ] {
            let deck = changed(
                &deck,
                "rfeed tap di r='100+v(di,s)'",
                &format!("rfeed d di r='{expr}' m=7"),
            );
            let expected = match rule {
                BinRule::Ngspice => default_ohms,
                BinRule::Hspice => hspice_ohms,
            };
            if let Some(oracle) = &oracle {
                let out = run_deck("series-dc", &deck, settings, oracle).expect("ngspice run");
                let measured = scalar(&out, "ohms").expect("drain drop divided by current");
                assert!(close(measured, expected), "{expr}, {rule:?}: {out}");
            }
            let lib = reader(&deck, rule);
            let call = top_call(&deck);
            for fet in [
                lib.resolve(&call).unwrap(),
                lib.resolve_each(&call).unwrap().remove(0),
            ] {
                let ohms = fet.series[0]
                    .as_ref()
                    .unwrap()
                    .ohms_at(27.0, &|node| panic!("unexpected voltage read at {node}"))
                    .unwrap();
                assert!(
                    close(ohms, expected),
                    "{expr}, {rule:?}: {ohms} Ω, expected {expected} Ω"
                );
            }
        }
    }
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
}

#[test]
fn a_nested_call_without_m_drops_the_multiplier_of_its_call() {
    let Some(oracle) = oracle() else {
        return;
    };
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        assert_eq!(check_m(&oracle, "pair", PAIR, rule), [1.0, 1.0], "{rule:?}");
        assert_eq!(
            check_m(&oracle, "uncalled", UNCALLED, rule),
            [1.0, 1.0],
            "{rule:?}"
        );
        assert_eq!(
            check_m(&oracle, "deep", DEEP, rule),
            [5.0, 1.0, 5.0, 1.0],
            "{rule:?}"
        );
        assert_eq!(
            check_m(&oracle, "declared", DECLARED, rule),
            [4.0, 1.0, 1.0],
            "{rule:?}"
        );
    }
}

#[test]
fn a_call_with_m_lets_the_calls_to_its_subcircuit_take_the_multiplier() {
    let Some(oracle) = oracle() else {
        return;
    };
    // `xb` and `xa` call `dev_n`, which `xa` gives a multiplier; `xc`
    // calls another subcircuit and takes nothing.
    assert_eq!(
        check_m(&oracle, "sibling", SIBLING, BinRule::Ngspice),
        [4.0, 1.0, 4.0]
    );
    assert_eq!(
        check_m(&oracle, "sibling-hsa", SIBLING, BinRule::Hspice),
        [4.0, 1.0, 8.0]
    );
    // One level down: `xb` takes the multiplier of the call above it,
    // and passes it on to both calls inside `dev_n`.
    let carried = changed(
        DEEP,
        "xa d g s b dev_n l = {l} w = {w}",
        "xa d g s b dev_n l = {l} w = {w} m=2",
    );
    assert_eq!(
        check_m(&oracle, "deep-carried", &carried, BinRule::Ngspice),
        [4.0, 4.0, 4.0, 4.0]
    );
    assert_eq!(
        check_m(&oracle, "deep-carried-hsa", &carried, BinRule::Hspice),
        [40.0, 8.0, 20.0, 4.0]
    );
    // The call that gives `dev_n` a multiplier sits under the other
    // call: `xa` takes the multiplier, and `xc`, which leads to it, does
    // not, so `xm` keeps its own 2.
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        assert_eq!(
            check_m(&oracle, "taker", TAKER, rule),
            [4.0, 2.0],
            "{rule:?}"
        );
    }
}

#[test]
fn a_subcircuit_that_declares_nothing_refuses_the_multiplier_above_it() {
    let Some(oracle) = oracle() else {
        return;
    };
    for (rule, settings) in SETTINGS {
        for (name, deck) in refused() {
            let err = run_deck(&format!("{name}-{rule:?}"), &deck, settings, &oracle)
                .expect_err("ngspice refuses the deck");
            assert!(err.contains(MISMATCH), "{name}, {rule:?}: {err}");
        }
    }
    // The same shape, with a sibling call that gives `leaf` a multiplier:
    // both calls take it and nothing is refused.
    assert_eq!(
        check_m(&oracle, "given", GIVEN, BinRule::Ngspice),
        [3.0, 3.0]
    );
    assert_eq!(
        check_m(&oracle, "given-hsa", GIVEN, BinRule::Hspice),
        [3.0, 6.0]
    );
}

#[test]
fn the_multiplier_a_call_does_not_take_is_a_parameter_inside_its_subcircuit() {
    let Some(oracle) = oracle() else {
        return;
    };
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        // `mdev_n` reads the `m` its call was given and did not take;
        // `mdev2`, one call further down, sees nothing of it.
        assert_eq!(
            check_all(
                &oracle,
                "parameter",
                PARAMETER,
                rule,
                &top_call(PARAMETER),
                "xtop",
                &[("m", m_of), ("w", |fet| fet.w)],
            ),
            [[1.0, 4.0], [1.0, 1e-6]],
            "{rule:?}"
        );
    }
}

#[test]
fn a_call_with_m_in_another_instance_counts_for_ngspice() {
    let Some(oracle) = oracle() else {
        return;
    };
    let second = Instance::subckt("pair2").w(1.0).l(0.5).m(4.0);
    for (rule, settings) in SETTINGS {
        // `xt2` calls `pair2`, whose `xa` gives `dev_n` a multiplier, and
        // ngspice then lets `xtop`'s calls to `dev_n` take its multiplier
        // too: 4 in both modes, where `pair.sp` gives 1.
        let out = run_deck("elsewhere", ELSEWHERE, settings, &oracle).expect("ngspice run");
        for mos in ["m.xtop.xa.mdev_n", "m.xtop.xb.mdev_n"] {
            assert_eq!(
                printed(&out, mos, "m"),
                Some(4.0),
                "{rule:?}: {mos} in\n{out}"
            );
        }
        // `xt2`'s call is the sibling deck, and the reader agrees on it.
        let own = if rule == BinRule::Hspice { 8.0 } else { 4.0 };
        assert_eq!(
            check_all(
                &oracle,
                "elsewhere",
                ELSEWHERE,
                rule,
                &second,
                "xt2",
                &[("m", m_of)]
            ),
            [[own], [4.0]],
            "{rule:?}"
        );
    }
}

#[test]
fn a_call_without_m_takes_nothing_that_ngspice_does_not_pass_it() {
    let m = |deck: &str, rule: BinRule| every_m(&reader(deck, rule), &top_call(deck));
    let carried = changed(
        DEEP,
        "xa d g s b dev_n l = {l} w = {w}",
        "xa d g s b dev_n l = {l} w = {w} m=2",
    );
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        assert_eq!(m(PAIR, rule), [1.0, 1.0], "{rule:?}");
        assert_eq!(m(UNCALLED, rule), [1.0, 1.0], "{rule:?}");
        assert_eq!(m(DEEP, rule), [5.0, 1.0, 5.0, 1.0], "{rule:?}");
        assert_eq!(m(DECLARED, rule), [4.0, 1.0, 1.0], "{rule:?}");
        assert_eq!(m(TAKER, rule), [4.0, 2.0], "{rule:?}");
    }
    assert_eq!(m(SIBLING, BinRule::Ngspice), [4.0, 1.0, 4.0]);
    assert_eq!(m(SIBLING, BinRule::Hspice), [4.0, 1.0, 8.0]);
    assert_eq!(m(&carried, BinRule::Ngspice), [4.0; 4]);
    assert_eq!(m(&carried, BinRule::Hspice), [40.0, 8.0, 20.0, 4.0]);
}

#[test]
fn a_subcircuit_that_declares_nothing_is_refused_without_the_oracle() {
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        for (name, deck) in refused() {
            let lib = reader(&deck, rule);
            let instance = top_call(&deck);
            // `resolve` does not stop at a MOSFET written before the call.
            for err in [
                lib.resolve(&instance).unwrap_err(),
                lib.resolve_each(&instance).unwrap_err(),
            ] {
                assert!(err.message().contains(MISMATCH), "{name}, {rule:?}: {err}");
            }
        }
    }
    // With a sibling that gives the subcircuit a multiplier, the shape is
    // taken.
    let m = |rule: BinRule| every_m(&reader(GIVEN, rule), &top_call(GIVEN));
    assert_eq!(m(BinRule::Ngspice), [3.0, 3.0]);
    assert_eq!(m(BinRule::Hspice), [3.0, 6.0]);
}

#[test]
fn a_multiplier_a_call_does_not_take_is_a_parameter_the_reader_binds() {
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        let lib = reader(PARAMETER, rule);
        let fets = lib
            .resolve_each(&top_call(PARAMETER))
            .unwrap_or_else(|e| panic!("resolving: {e}"));
        assert_eq!(m_of(&fets[0]), 1.0, "{rule:?}");
        assert_eq!(
            fets[0].w, 4.0,
            "{rule:?}: `w = {{w*m}}` reads the `m` the call did not take"
        );
        assert_eq!(m_of(&fets[1]), 1.0, "{rule:?}: it goes no further");
    }
}

#[test]
fn a_call_with_m_in_another_instance_is_beyond_the_reader() {
    // The reader is given the definitions and one instance. `xt2` is not
    // among them, so `xtop` resolves as it does in `pair.sp`: 1, where
    // ngspice gives 4 (`a_call_with_m_in_another_instance_counts_for_ngspice`).
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        let mine = every_m(&reader(ELSEWHERE, rule), &top_call(ELSEWHERE));
        assert_eq!(mine, [1.0, 1.0], "{rule:?}");
    }
}
