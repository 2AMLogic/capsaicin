//! The circuit temperature against the pinned oracle, on decks that need
//! no PDK (#411). Each deck is committed as `tests/fixtures/<name>.sp`
//! and run unchanged; the two under `.temp 125` are derived from those.
//!
//! ngspice-47 keeps `temper` the circuit temperature, whatever parameter
//! bears that name. Measured with `w = {temper*1u}` on the MOSFET:
//!
//! - `temper_local.sp`, the deck of #411: a `.param temper = 7` in the
//!   subcircuit, read through a parameter, prints `2.700000e-05`, and
//!   under `.temp 125`, `1.250000e-04`.
//! - `temper_global.sp`: the same parameter at the root, 27e-6.
//! - `temper_header.sp`: a default `temper = 7` on the header of `stage`,
//!   and a default of 5 on `over` that its call overrides with 7, both
//!   27e-6. A call that passes `temper = 7` to a subcircuit that declares
//!   none is refused, `Mismatch: 0 formal but 1 actual params`.
//! - `temper_resistor.sp`: a series resistor whose expression reads
//!   `temper` under a local parameter of that name measures 10 Ω from the
//!   drop it leaves at the current it carries, and 10.98 Ω under
//!   `.temp 125`.
//!
//! `temper` alone. With a local `.param` named `pi`, `e`, `time` or
//! `hertz` set to 7, `w = {name*1u}` prints `7.000000e-06` for each
//! (`builtin_names.sp`): there the parameter replaces the built-in.
//!
//! Without the oracle these tests print why and pass. The reader's values
//! on the same decks are checked without it, in
//! `temper_is_the_circuit_temperature_whatever_parameter_bears_its_name`,
//! `a_parameter_named_pi_e_time_or_hertz_replaces_the_built_in` and
//! `a_series_resistor_under_a_parameter_named_temper_follows_the_temperature`.

mod common;

use capsaicin_modelcard::{Instance, Library, ResolvedInstance, SeriesResistance};
use common::{close, ngspice, run_deck, scratch_dir, Oracle};

const TEMPER_LOCAL: &str = include_str!("fixtures/temper_local.sp");
const TEMPER_GLOBAL: &str = include_str!("fixtures/temper_global.sp");
const TEMPER_HEADER: &str = include_str!("fixtures/temper_header.sp");
const TEMPER_RESISTOR: &str = include_str!("fixtures/temper_resistor.sp");
const BUILTIN_NAMES: &str = include_str!("fixtures/builtin_names.sp");

/// The width `w = {temper*1u}` takes at 27 °C, ngspice's default
/// temperature and the one the reader resolves at.
const AT_27: f64 = 27e-6;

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

/// `deck` with its circuit at 125 °C: `.temp 125` after the line `top`,
/// the deck's last line before the control block.
fn at_125(deck: &str, top: &str) -> String {
    changed(deck, top, &format!("{top}\n.temp 125"))
}

/// What the reader needs from a deck: its model, parameters and
/// subcircuits, which are everything before the control block.
fn definitions(deck: &str) -> String {
    let before = deck.split(".control").next().unwrap();
    format!("{before}.end\n")
}

/// The reader on the definitions of `deck`, in ngspice's default mode.
fn reader(deck: &str) -> Library {
    let dir = scratch_dir("temper");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("deck.spice");
    std::fs::write(&file, definitions(deck)).unwrap();
    let lib = Library::load(&file).unwrap_or_else(|e| panic!("loading the deck: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    lib
}

fn resolve(lib: &Library, instance: &Instance) -> ResolvedInstance {
    lib.resolve(instance)
        .unwrap_or_else(|e| panic!("resolving {}: {e}", instance.name))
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

/// The value ngspice printed for a MOSFET parameter.
fn printed(out: &str, mos: &str, param: &str) -> Option<f64> {
    scalar(out, &format!("@{mos}[{param}]"))
}

/// Each way a parameter named `temper` can be bound: the deck, the
/// instance that resolves the subcircuit it is bound in, and the name of
/// the call ngspice gives that subcircuit.
fn bound() -> Vec<(&'static str, &'static str, Instance, &'static str)> {
    vec![
        (
            "temper-local",
            TEMPER_LOCAL,
            Instance::subckt("stage"),
            "x1",
        ),
        (
            "temper-global",
            TEMPER_GLOBAL,
            Instance::subckt("stage"),
            "x1",
        ),
        (
            "temper-header",
            TEMPER_HEADER,
            Instance::subckt("stage"),
            "x1",
        ),
        (
            "temper-call",
            TEMPER_HEADER,
            Instance::subckt("over").with("temper", 7.0),
            "x2",
        ),
    ]
}

/// The series resistor of `temper_resistor.sp`, on the drain of the MOSFET.
fn resistor(fet: &ResolvedInstance) -> &SeriesResistance {
    let drain = fet.series[0].as_ref().expect("the drain reaches its port");
    assert_eq!(drain.port, "d");
    assert_eq!(drain.names().collect::<Vec<_>>(), ["r1"]);
    assert!(
        !drain.reads_port_voltages() && !drain.reads_terminal(),
        "the resistor reads the temperature alone"
    );
    drain
}

/// The resistor at `celsius`, with no port asked for.
fn ohms_at(drain: &SeriesResistance, celsius: f64) -> f64 {
    drain
        .ohms_at(celsius, &|node| {
            panic!("the resistor reads no voltage at {node}")
        })
        .unwrap()
}

#[test]
fn temper_is_the_circuit_temperature_whatever_parameter_bears_its_name() {
    for (name, deck, instance, _) in bound() {
        let fet = resolve(&reader(deck), &instance);
        assert!(
            close(fet.w, AT_27),
            "{name}: w = {:e} m, expected {AT_27:e} m",
            fet.w
        );
    }
}

#[test]
fn a_parameter_named_pi_e_time_or_hertz_replaces_the_built_in() {
    let fets = reader(BUILTIN_NAMES)
        .resolve_each(&Instance::subckt("stage"))
        .unwrap();
    assert_eq!(fets.len(), 4);
    for fet in &fets {
        assert!(close(fet.w, 7e-6), "{}: w = {:e}", fet.mos, fet.w);
    }
}

#[test]
fn a_series_resistor_under_a_parameter_named_temper_follows_the_temperature() {
    let fet = resolve(&reader(TEMPER_RESISTOR), &Instance::subckt("stage"));
    let drain = resistor(&fet);
    // 10 * (1 + 0.001 * (temper - 27)).
    for (celsius, ohms) in [(27.0, 10.0), (125.0, 10.98)] {
        let got = ohms_at(drain, celsius);
        assert!(
            close(got, ohms),
            "{celsius} °C: {got:e} Ω, expected {ohms:e} Ω"
        );
    }
}

#[test]
fn temper_is_the_circuit_temperature_as_ngspice_reads_it() {
    let Some(oracle) = oracle() else {
        return;
    };
    eprintln!(
        "oracle: {} ({})",
        oracle.identified.version(),
        oracle.source
    );
    for (name, deck, instance, top) in bound() {
        let out = run_deck(name, deck, "", &oracle).expect("ngspice run");
        let fet = resolve(&reader(deck), &instance);
        let mos = fet.ngspice_name(top);
        let reference =
            printed(&out, &mos, "w").unwrap_or_else(|| panic!("no `{mos}[w]` in:\n{out}"));
        assert!(
            close(reference, AT_27),
            "{name}: ngspice prints {reference:e}"
        );
        assert!(
            close(fet.w, reference),
            "{name}: {mos}[w]: mine {:e}, ngspice {reference:e}",
            fet.w
        );
    }
    // Under `.temp 125` ngspice reads 125: the circuit's temperature, not
    // a constant. The reader resolves at 27 °C, so the row is the oracle's.
    let hot = at_125(TEMPER_LOCAL, "X1 0 0 0 0 stage");
    let out = run_deck("temper-temp", &hot, "", &oracle).expect("ngspice run");
    let reference = printed(&out, "m.x1.m1", "w").unwrap_or_else(|| panic!("no width in:\n{out}"));
    assert!(close(reference, 125e-6), "ngspice prints {reference:e}");
}

#[test]
fn builtin_names_match_ngspice() {
    let Some(oracle) = oracle() else {
        return;
    };
    let out = run_deck("builtin-names", BUILTIN_NAMES, "", &oracle).expect("ngspice run");
    let fets = reader(BUILTIN_NAMES)
        .resolve_each(&Instance::subckt("stage"))
        .unwrap();
    for fet in &fets {
        let mos = fet.ngspice_name("x1");
        let reference =
            printed(&out, &mos, "w").unwrap_or_else(|| panic!("no `{mos}[w]` in:\n{out}"));
        assert!(
            close(reference, 7e-6),
            "{mos}: ngspice prints {reference:e}"
        );
        assert!(
            close(fet.w, reference),
            "{mos}[w]: mine {:e}, ngspice {reference:e}",
            fet.w
        );
    }
}

#[test]
fn a_series_resistor_under_temper_is_what_ngspice_measures() {
    let Some(oracle) = oracle() else {
        return;
    };
    let decks = [
        (27.0, TEMPER_RESISTOR.to_owned()),
        (125.0, at_125(TEMPER_RESISTOR, "xtop d g 0 0 stage")),
    ];
    for (celsius, deck) in decks {
        let out = run_deck("temper-resistor", &deck, "", &oracle).expect("ngspice run");
        let measured = scalar(&out, "ohms").expect("drain drop divided by current");
        let fet = resolve(&reader(&deck), &Instance::subckt("stage"));
        let mine = ohms_at(resistor(&fet), celsius);
        assert!(
            close(mine, measured),
            "{celsius} °C: mine {mine:e} Ω, ngspice {measured:e} Ω\n{out}"
        );
    }
}
