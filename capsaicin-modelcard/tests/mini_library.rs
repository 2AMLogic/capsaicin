//! The reader on a small hand-written library, in the shape of the two
//! PDKs: a sky130-style wrapper with its family inside and sizes in
//! micrometres, and a gf180mcu-style wrapper over a top-level family with
//! sizes in metres. Runs without the PDKs; the expanded model names are
//! held to ngspice as well when it is installed.

mod common;

use std::path::{Path, PathBuf};

use capsaicin_modelcard::expr::Expr;
use capsaicin_modelcard::{
    oracle, BinRule, Binding, Error, Instance, Library, LibraryBuilder, Resistance,
    ResolvedInstance, SeriesResistance, SeriesResistor, BIN_EDGE_TOLERANCE,
};

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/mini")
        .join(path)
}

/// The sky130-style root: one family inside its wrapper, sizes in µm.
fn root() -> PathBuf {
    fixture("root.spice")
}

/// The gf180mcu-style root: global switches, then a corner; sizes in m.
fn root_m() -> PathBuf {
    fixture("root_m.spice")
}

fn load(corner: &str) -> Library {
    Library::load_section(root(), corner).unwrap_or_else(|e| panic!("loading {corner}: {e}"))
}

fn load_m(corner: &str) -> Library {
    LibraryBuilder::new()
        .include(fixture("design.spice"))
        .lib_section(root_m(), corner)
        .load()
        .unwrap_or_else(|e| panic!("loading {corner}: {e}"))
}

/// The gf180mcu-style design with the mismatch switch on.
fn load_mm(corner: &str) -> Library {
    LibraryBuilder::new()
        .include(fixture("design_mm.spice"))
        .lib_section(root_m(), corner)
        .load()
        .unwrap_or_else(|e| panic!("loading {corner}: {e}"))
}

fn resolve(lib: &Library, instance: &Instance) -> ResolvedInstance {
    lib.resolve(instance)
        .unwrap_or_else(|e| panic!("resolving {}: {e}", instance.name))
}

#[test]
fn section_names_come_in_order() {
    let names = Library::section_names(root()).unwrap();
    assert_eq!(
        names,
        [
            "tt", "tt_mm", "ff", "broken", "missing", "cycle", "wrongend", "bare", "stray",
            "series",
        ]
    );
}

#[test]
fn a_corner_pulls_in_its_own_parameters() {
    let tt = load("tt");
    assert_eq!(tt.scale(), 1e-6, "sky130 sets .option scale in micrometres");
    assert_eq!(tt.global("vth_shift"), Some(0.0));
    assert_eq!(tt.global("vth_slope"), Some(3.356e-3));
    assert_eq!(
        tt.global("VTH_SLOPE"),
        Some(3.356e-3),
        "names are case-insensitive"
    );
    assert_eq!(tt.global("nope"), None);
    let stats = tt.stats();
    assert_eq!(stats.files, 3, "root, the corner and nmos.lib");
    assert_eq!(stats.models, 3, "three nMOS bins");
    assert_eq!(stats.subckts, 3);
    assert!(tt.warnings().is_empty(), "{:?}", tt.warnings());

    let ff = load("ff");
    assert_eq!(ff.global("vth_shift"), Some(0.02), "20m is 20 milli");
    assert_eq!(
        ff.global("vth_slope"),
        Some(2.0 * 1.678e-3),
        "an expression of literals"
    );
}

#[test]
fn a_sky130_style_instance_resolves_to_its_bin_and_parameters() {
    let tt = load("tt");
    let fet = resolve(&tt, &Instance::subckt("dev_n").w(1.0).l(0.15));
    assert_eq!(&*fet.device, "dev_n");
    assert_eq!(&*fet.family, "dev_n__model");
    assert_eq!(
        &*fet.bin, "dev_n__model.0",
        "w = 1 µm is above the 0.5 µm edge"
    );
    assert_eq!(&*fet.kind, "nmos");
    assert_eq!(fet.level, Some(54.0));
    assert_eq!(fet.l, 1.5e-7, "micrometres in, metres out");
    assert_eq!(fet.w, 1e-6);
    assert_eq!(
        fet.param("vth0"),
        Some(0.32),
        "the corner's shift is 0 in tt"
    );
    assert_eq!(fet.param("toxe"), Some(4.1e-9));
    assert_eq!(fet.param("tnom"), Some(30.0));
    assert!(
        !fet.statistical,
        "mc_switch is 0, so the mismatch term is zero"
    );
    assert_eq!(fet.path, ["dev_n"]);
    assert!(fet.calls.is_empty());
    assert_eq!(&*fet.mos, "mdev_n");
    assert_eq!(fet.ngspice_name("x1"), "m.x1.mdev_n");
    assert_eq!(fet.model_scope, Some(1), "the wrapper declares the cards");
    assert_eq!(
        fet.ngspice_model_name("x1").as_deref(),
        Some("x1:dev_n__model.0"),
        "the instance, a colon, the bin"
    );
    assert_eq!(
        fet.instance_param("nf"),
        Some(1.0),
        "the wrapper's default, as the line passes it"
    );
    assert_eq!(fet.instance_param("m"), Some(1.0), "m is always there");

    let fet = resolve(&tt, &Instance::subckt("dev_n").w(0.42).l(0.15));
    assert_eq!(&*fet.bin, "dev_n__model.1");
    assert_eq!(fet.param("vth0"), Some(0.30));
    assert_eq!(
        fet.ngspice_model_name("x1").as_deref(),
        Some("x1:dev_n__model.1"),
        "the bin selected, with its suffix"
    );

    let ff = load("ff");
    let fet = resolve(&ff, &Instance::subckt("dev_n").w(1.0).l(0.15));
    assert_eq!(fet.param("vth0"), Some(0.32 + 0.02));
}

#[test]
fn sizes_are_scaled_like_ngspice_scales_them() {
    let tt = load("tt");
    let fet = resolve(
        &tt,
        &Instance::subckt("dev_n")
            .w(2.0)
            .l(0.15)
            .with("ad", 0.1)
            .with("sa", 0.3)
            .with("nf", 4.0),
    );
    assert_eq!(fet.w, 2e-6);
    assert_eq!(
        fet.instance_param("ad"),
        Some(0.1 * 1e-12),
        "areas by the square"
    );
    assert_eq!(
        fet.instance_param("sa"),
        Some(0.3e-6),
        "stress lengths like l and w"
    );
    assert_eq!(fet.instance_param("nf"), Some(4.0));
}

#[test]
fn a_mismatch_corner_reports_nominal_values() {
    let tt_mm = load("tt_mm");
    let fet = resolve(&tt_mm, &Instance::subckt("dev_n").w(1.0).l(0.15));
    assert!(
        fet.statistical,
        "mc_switch is 1, so the draw reaches the value"
    );
    assert_eq!(
        fet.param("vth0"),
        Some(0.32),
        "and the value is the nominal one"
    );
    assert_eq!(fet.param("toxe"), Some(4.1e-9));
}

#[test]
fn a_gf180mcu_style_instance_resolves_through_its_wrapper() {
    let tt = load_m("typical");
    assert_eq!(tt.scale(), 1.0, "gf180mcu sets no scale: sizes are metres");
    let fet = resolve(&tt, &Instance::subckt("dev_p").w(1e-6).l(5e-7));
    assert_eq!(&*fet.bin, "dev_p.0");
    assert_eq!(&*fet.kind, "pmos");
    assert_eq!(fet.param("vth0"), Some(-0.40));
    assert_eq!(fet.instance_param("delvto"), Some(0.0));
    assert_eq!(fet.instance_param("mulu0"), Some(1.0));
    assert_eq!(fet.instance_param("m"), Some(1.0));
    assert!(!fet.statistical);
    assert_eq!(fet.ngspice_name("x1"), "m.x1.m0");
    assert_eq!(fet.model_scope, Some(0), "the cards are at the top level");
    assert_eq!(
        fet.ngspice_model_name("x1").as_deref(),
        Some("dev_p.0"),
        "a global card takes no instance path"
    );

    // The same family from an M line, which sets the parameters itself.
    let direct = resolve(
        &tt,
        &Instance::mos("dev_p")
            .w(1e-6)
            .l(5e-7)
            .m(3.0)
            .with("delvto", 0.01),
    );
    assert_eq!(&*direct.bin, "dev_p.0");
    assert!(direct.path.is_empty());
    assert!(direct.calls.is_empty() && direct.mos.is_empty());
    assert_eq!(direct.ngspice_name("m1"), "m1");
    assert_eq!(
        direct.ngspice_model_name("m1").as_deref(),
        Some("dev_p.0"),
        "an M line names a global card"
    );
    assert_eq!(direct.instance_param("m"), Some(3.0));
    assert_eq!(direct.instance_param("delvto"), Some(0.01));
    // Auto picks the subcircuit when there is one.
    let auto = resolve(&tt, &Instance::new("dev_p").w(1e-6).l(5e-7));
    assert_eq!(auto.path, ["dev_p"]);

    // The DSS wrapper holds resistors and a nested subcircuit beside the
    // MOSFET; they are listed, not resolved.
    let instance = Instance::subckt("dev_p_dss").w(1e-6).l(5e-7);
    let dss = resolve(&tt, &instance);
    assert_eq!(dss.wrapper, ["x:xr1", "x:xr2"]);
    assert_eq!(dss.ngspice_name("x1"), "m.x1.m0");
    assert_eq!(tt.resolve_each(&instance).unwrap(), [dss]);

    let ff = load_m("ff");
    let fet = resolve(&ff, &Instance::subckt("dev_p").w(1e-6).l(5e-7));
    assert_eq!(fet.param("vth0"), Some(-0.40 + 0.02));
}

#[test]
fn a_draw_bound_as_a_subcircuit_parameter_is_reported_as_statistical() {
    let mm = load_mm("typical");
    // The shape of gf180mcu's `fets_mm`: `.param mis_vth='agauss(0,...)'`
    // in the body, read on the MOSFET line.
    let fet = resolve(&mm, &Instance::subckt("dev_p").w(1e-6).l(5e-7));
    assert!(
        fet.statistical,
        "a draw in a body `.param` reaches the MOSFET line"
    );
    assert_eq!(
        fet.instance_param("delvto"),
        Some(0.0),
        "and is taken at its nominal value"
    );
    assert_eq!(fet.instance_param("mulu0"), Some(1.0));

    // The same draw as a default on the `.subckt` line.
    let fet = resolve(&mm, &Instance::subckt("dev_p_mis").w(1e-6).l(5e-7));
    assert!(
        fet.statistical,
        "a draw in a header default reaches the MOSFET line"
    );

    // Bound in an outer wrapper and passed in by the call.
    let fet = resolve(&mm, &Instance::subckt("dev_p_call").w(1e-6).l(5e-7));
    assert_eq!(fet.path, ["dev_p_call", "dev_p"]);
    assert_eq!(fet.calls, ["x0"]);
    assert!(
        fet.statistical,
        "a draw passed through a call reaches the MOSFET line"
    );

    // With the switch off, the same shapes stay deterministic.
    let typical = load_m("typical");
    for name in ["dev_p", "dev_p_mis", "dev_p_call"] {
        let fet = resolve(&typical, &Instance::subckt(name).w(1e-6).l(5e-7));
        assert!(!fet.statistical, "{name}: mc_switch is 0");
    }
}

#[test]
fn an_implicit_call_multiplier_reports_a_draw_in_the_final_mosfet_multiplier() {
    let lib = Library::load(fixture("multiplier.lib")).unwrap();
    let outer = Instance::subckt("outer");
    let varying_leaf = Instance::subckt("leaf").with("vary", 1.0);
    for (instance, nominal, statistical) in [
        (outer.clone().with("enable", 0.0), 2.0, false),
        (outer.clone(), 2.0, true),
        (outer.m(0.0), 0.0, false),
        (varying_leaf.clone(), 1.0, true),
        (varying_leaf.clone().m(1.0), 1.0, false),
        (varying_leaf.m(0.0), 0.0, false),
    ] {
        let fet = resolve(&lib, &instance);
        assert_eq!(fet.instance_param("m"), Some(nominal), "{instance:?}");
        assert_eq!(fet.statistical, statistical, "{instance:?}");
    }
}

#[test]
fn an_explicit_outer_multiplier_hides_a_nested_implicit_draw() {
    // Same wrapper with a nominal gain of 1: ngspice-47 prints m=1 under
    // an explicit outer `m=1`, and a drawn m without one.
    let lib = Library::load(fixture("multiplier_unity.lib")).unwrap();
    let outer = Instance::subckt("outer");
    for (instance, statistical) in [(outer.clone(), true), (outer.m(1.0), false)] {
        let fet = resolve(&lib, &instance);
        assert_eq!(fet.instance_param("m"), Some(1.0), "{instance:?}");
        assert_eq!(fet.statistical, statistical, "{instance:?}");
    }
}

#[test]
fn inherited_multiplier_binds_a_declared_m() {
    let outer = Instance::subckt("outer_declared");
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        let lib = Library::load(fixture("multiplier_unity.lib"))
            .unwrap()
            .with_bin_rule(rule);
        for (instance, nominal, statistical) in [
            (outer.clone(), 1.0, true),
            (outer.clone().m(1.0), 1.0, rule == BinRule::Hspice),
            (outer.clone().m(3.0), 3.0, rule == BinRule::Hspice),
        ] {
            let fet = resolve(&lib, &instance);
            assert_eq!(
                fet.instance_param("m"),
                Some(nominal),
                "{rule:?} {instance:?}"
            );
            assert_eq!(fet.w, nominal * 1e-6, "{rule:?} {instance:?}");
            assert_eq!(fet.statistical, statistical, "{rule:?} {instance:?}");
        }
    }
}

#[test]
fn an_inner_zero_masks_an_outer_draw_only_in_hspice_mode() {
    for rule in [BinRule::Ngspice, BinRule::Hspice] {
        let lib = Library::load(fixture("multiplier_unity.lib"))
            .unwrap()
            .with_bin_rule(rule);
        for enable in [0.0, 1.0] {
            let fet = resolve(&lib, &Instance::subckt("outer_zero").with("enable", enable));
            assert_eq!(
                fet.instance_param("m"),
                Some(0.0),
                "{rule:?} enable={enable}"
            );
            assert_eq!(
                fet.statistical,
                enable == 1.0 && rule == BinRule::Ngspice,
                "{rule:?} enable={enable}"
            );
        }
    }
}

#[test]
fn wrappers_are_followed_and_reported() {
    let tt = load("tt");
    // dev_n_wide doubles the width through braces, so the inner sizes are
    // parameter-valued.
    let fet = resolve(&tt, &Instance::subckt("dev_n_wide").w(0.2).l(0.15).m(5.0));
    assert_eq!(fet.path, ["dev_n_wide", "dev_n"]);
    assert_eq!(fet.calls, ["xinner"]);
    assert_eq!(&*fet.mos, "mdev_n");
    assert_eq!(fet.ngspice_name("x1"), "m.x1.xinner.mdev_n");
    assert_eq!(fet.model_scope, Some(2), "dev_n declares the cards");
    assert_eq!(
        fet.ngspice_model_name("x1").as_deref(),
        Some("x1.xinner:dev_n__model.1"),
        "the calls into the scope declaring the card: xinner, not the top"
    );
    assert_eq!(fet.w, 4e-7, "0.2 µm, doubled");
    assert_eq!(&*fet.bin, "dev_n__model.1");
    assert_eq!(
        fet.instance_param("m"),
        Some(1.0),
        "dev_n_wide declares m: it is its own parameter"
    );

    // dev_n_pair declares no m: m on its line is a multiplier, but its
    // calls carry no `m` and no call gives dev_n one, so none of it
    // reaches the MOSFETs below. ngspice-47 reports 1 on this shape in
    // both modes (`tests/multiplier_oracle.rs`, `tests/fixtures/pair.sp`).
    let pair = resolve(&tt, &Instance::subckt("dev_n_pair").w(1.0).l(0.15).m(4.0));
    assert_eq!(pair.calls, ["xa"], "the first MOSFET reached");
    assert_eq!(pair.instance_param("m"), Some(1.0));
    assert_eq!(pair.ngspice_name("x1"), "m.x1.xa.mdev_n");

    // Under HSPICE compatibility the same: the call takes none of it.
    let hsa = tt.with_bin_rule(BinRule::Hspice);
    let fet = resolve(&hsa, &Instance::subckt("dev_n_wide").w(0.2).l(0.15).m(5.0));
    assert_eq!(fet.instance_param("m"), Some(1.0));
    let pair = resolve(&hsa, &Instance::subckt("dev_n_pair").w(1.0).l(0.15).m(4.0));
    assert_eq!(pair.instance_param("m"), Some(1.0));
}

#[test]
fn the_model_name_stops_at_the_scope_that_declares_the_card() {
    let series = load("series");
    // dev_n_scoped declares its card around a call into a subcircuit
    // defined inside it: the call below the declaring scope stays out.
    let scoped = resolve(&series, &Instance::subckt("dev_n_scoped"));
    assert_eq!(scoped.path, ["dev_n_scoped", "leaf"]);
    assert_eq!(scoped.calls, ["xcore"]);
    assert_eq!(scoped.model_scope, Some(1));
    assert_eq!(&*scoped.bin, "dev_n_scoped__model.0");
    assert_eq!(
        scoped.ngspice_model_name("x1").as_deref(),
        Some("x1:dev_n_scoped__model.0"),
        "xcore is below the scope that declares the card"
    );

    // No name without the declaring scope on the path. The walk enters
    // each scope through one on the path, so no library resolves to
    // this; the state is set by hand.
    let mut fet = resolve(&series, &Instance::subckt("dev_n"));
    assert_eq!(fet.model_scope, Some(1));
    fet.model_scope = None;
    assert_eq!(fet.ngspice_model_name("x1"), None);
}

#[test]
fn the_instance_name_prefixes_a_call_into_a_subcircuit_defined_inside_its_caller() {
    let series = load("series");
    // dev_n_scoped defines leaf inside itself and calls it: ngspice
    // writes the MOSFET's type letter before that call's name
    // (`tests/instance_name_oracle.rs`, ngspice-47).
    let scoped = resolve(&series, &Instance::subckt("dev_n_scoped"));
    assert_eq!(scoped.calls, ["xcore"]);
    assert_eq!(scoped.local_calls, [true]);
    assert_eq!(scoped.ngspice_name("x1"), "m.x1.m.xcore.m0");

    // A call into a subcircuit defined at the top level: no prefix, and
    // the card's name keeps its scope either way.
    let wide = resolve(&series, &Instance::subckt("dev_n_wide").w(0.5).l(0.15));
    assert_eq!(wide.calls, ["xinner"]);
    assert_eq!(wide.local_calls, [false]);
    assert_eq!(wide.ngspice_name("x2"), "m.x2.xinner.mdev_n");
    assert_eq!(
        scoped.ngspice_model_name("x1").as_deref(),
        Some("x1:dev_n_scoped__model.0")
    );
}

/// One MOSFET of a measurement deck: the line ngspice is given for the
/// top-level instance `top`, and the reader's instance for it.
struct Probe {
    top: &'static str,
    line: &'static str,
    instance: Instance,
}

fn probe(top: &'static str, line: &'static str, instance: Instance) -> Probe {
    assert!(line.starts_with(top), "{line} is not the line of {top}");
    Probe {
        top,
        line,
        instance,
    }
}

/// A deck of the mini fixtures for the pinned oracle: the lines that load
/// the library, the MOSFETs in it, and the expanded model names besides
/// the reader's that ngspice must refuse.
struct Measurement {
    name: &'static str,
    setup: Vec<String>,
    probes: Vec<Probe>,
    refused: &'static [&'static str],
}

/// An `.include` of a mini fixture, as a deck writes it.
fn include(path: &str) -> String {
    format!(".include \"{}\"\n", fixture(path).display())
}

/// What ngspice printed for `@name[vth0]`.
fn printed_vth0(out: &str, name: &str) -> Option<f64> {
    let prefix = format!("@{name}[vth0] =");
    out.lines()
        .find_map(|line| line.strip_prefix(&prefix))?
        .trim()
        .parse()
        .ok()
}

/// Whether ngspice refused `name` as a model.
fn refused(out: &str, name: &str) -> bool {
    out.lines()
        .any(|line| line == format!("Error: no such device or model name {name}"))
}

impl Measurement {
    /// The deck: the setup, the sources, the MOSFETs, then a control
    /// block that asks for the `vth0` of every expanded name, the
    /// reader's and the misspelled ones alike.
    fn text(&self, names: &[String]) -> String {
        let mut text = String::from("* capsaicin-modelcard oracle deck: expanded model names\n");
        for line in &self.setup {
            text.push_str(line);
        }
        text.push_str("vd d 0 1.2\nvg g 0 1.2\n");
        for probe in &self.probes {
            text.push_str(probe.line);
            text.push('\n');
        }
        text.push_str(".op\n.control\nrun\n");
        for name in names
            .iter()
            .map(String::as_str)
            .chain(self.refused.iter().copied())
        {
            text.push_str(&format!("print @{name}[vth0]\n"));
        }
        text.push_str("quit\n.endc\n.end\n");
        text
    }

    /// Runs the deck and checks that ngspice resolves `vth0` through each
    /// expanded name the reader gives, and refuses every name in
    /// `refused`.
    fn check(&self, lib: &Library, oracle: &common::Oracle) {
        let fets: Vec<ResolvedInstance> = self
            .probes
            .iter()
            .map(|probe| resolve(lib, &probe.instance))
            .collect();
        let names: Vec<String> = fets
            .iter()
            .zip(&self.probes)
            .map(|(fet, probe)| {
                fet.ngspice_model_name(probe.top)
                    .unwrap_or_else(|| panic!("{}: no model name", probe.top))
            })
            .collect();
        let out = common::run_deck(self.name, &self.text(&names), "", oracle).expect("ngspice run");
        for ((fet, probe), name) in fets.iter().zip(&self.probes).zip(&names) {
            let top = probe.top;
            let mine = fet.param("vth0").expect("the card has a vth0");
            let reference = printed_vth0(&out, name)
                .unwrap_or_else(|| panic!("ngspice does not resolve `{name}`:\n{out}"));
            assert!(
                common::close(mine, reference),
                "{}, {name}: mine {mine}, ngspice {reference}",
                self.name
            );
            assert!(
                !refused(&out, name),
                "{name} is a model: it is {top}'s card"
            );
        }
        for name in self.refused {
            assert!(
                refused(&out, name),
                "`{name}` is not a model; it should be refused:\n{out}"
            );
            assert_eq!(printed_vth0(&out, name), None, "`{name}` printed a value");
        }
    }
}

/// The expanded model names against the pinned oracle (#331): the
/// spelling itself, not only that two devices differ. ngspice resolves
/// `@<model>[vth0]` only through the expanded name of a MOSFET's selected
/// bin: the sibling bin is refused too. So every name the reader gives
/// must resolve to the card's `vth0`, and each misspelling must be
/// refused with `no such device or model name`.
///
/// Measured on ngspice-47 on 2026-12-21, `ngspice -b -o deck.out
/// deck.spice` on these decks: `@x1:dev_n__model.0[vth0] =
/// 3.200000e-01`, `@x3.xinner:dev_n__model.1[vth0] = 3.000000e-01` and
/// `@dev_p.0[vth0] = -4.00000e-01` resolve; `x3.xinner.dev_n__model.1`,
/// `x3:dev_n__model.1`, `x3.xinner:dev_n__model`, `x1:dev_p.0` and
/// `x5.xcore:dev_n_scoped__model.0` are refused. `showmod` cannot stand
/// in for it: it cuts a long name to `x3.xinner:dev_n__mode`, and
/// `listing e` prints each card's scope and family but not the bin a
/// MOSFET took.
///
/// Without the oracle this test prints why and passes.
#[test]
fn expanded_model_names_are_what_ngspice_resolves() {
    let Some(oracle) = common::ngspice() else {
        eprintln!("skipping: no ngspice oracle; see CAPSAICIN_NGSPICE");
        return;
    };
    // The `series` section: the corner's scale, the nMOS wrappers and
    // the cards inside them, at depths one to three.
    let local = Measurement {
        name: "model-names-local",
        setup: vec![
            ".param mc_switch = 0\n".to_owned(),
            include("corners/tt.spice"),
            include("devices/nmos.lib"),
            include("devices/series.lib"),
        ],
        probes: vec![
            probe(
                "x1",
                "x1 d g 0 0 dev_n w = 1 l = 0.15",
                Instance::subckt("dev_n").w(1.0).l(0.15),
            ),
            probe(
                "x2",
                "x2 d g 0 0 dev_n w = 0.42 l = 0.15",
                Instance::subckt("dev_n").w(0.42).l(0.15),
            ),
            probe(
                "x3",
                "x3 d g 0 0 dev_n_wide w = 0.2 l = 0.15",
                Instance::subckt("dev_n_wide").w(0.2).l(0.15),
            ),
            probe(
                "x4",
                "x4 d g 0 0 dev_n_drift_cell",
                Instance::subckt("dev_n_drift_cell"),
            ),
            probe(
                "x5",
                "x5 d g 0 0 dev_n_scoped",
                Instance::subckt("dev_n_scoped"),
            ),
        ],
        refused: &[
            "x3.xinner.dev_n__model.1",
            "x3:dev_n__model.1",
            "x3.xinner:dev_n__model",
            "x5.xcore:dev_n_scoped__model.0",
        ],
    };
    local.check(&load("series"), &oracle);
    // The gf180mcu shape: the cards at the top level, through a wrapper
    // and on an `M` line.
    let global = Measurement {
        name: "model-names-global",
        setup: vec![
            include("design.spice"),
            include("corners_m/typical.spice"),
            include("devices/pmos.lib"),
        ],
        probes: vec![
            probe("x1", "x1 d g 0 0 dev_p", Instance::subckt("dev_p")),
            probe(
                "m2",
                "m2 d g 0 0 dev_p l=5e-7 w=1e-6",
                Instance::mos("dev_p").w(1e-6).l(5e-7),
            ),
        ],
        refused: &["x1:dev_p.0"],
    };
    global.check(&load_m("typical"), &oracle);
}

#[test]
fn model_parameters_and_bin_bounds_use_the_declaring_call() {
    let path = "devices/model_scope.lib";
    let lib = Library::load(fixture(path)).unwrap();
    let measurement = Measurement {
        name: "model-parameter-scope",
        setup: vec![include(path)],
        probes: vec![
            probe(
                "x1",
                "x1 d g 0 0 global_wrapper",
                Instance::subckt("global_wrapper"),
            ),
            probe(
                "x2",
                "x2 d g 0 0 local_wrapper",
                Instance::subckt("local_wrapper"),
            ),
            probe(
                "x3",
                "x3 d g 0 0 local_wrapper vtset=0.3",
                Instance::subckt("local_wrapper").with("vtset", 0.3),
            ),
        ],
        refused: &[],
    };
    // ngspice-47: the model uses its declaring call's vtset, while the
    // width uses the value visible at the MOSFET line.
    let expected = [
        ("core", 0.4, 8e-6),
        ("inner.0", 0.6, 9e-6),
        ("inner.1", 0.2, 9e-6),
    ];
    for (probe, (bin, vth0, width)) in measurement.probes.iter().zip(expected) {
        let fet = resolve(&lib, &probe.instance);
        assert_eq!(fet.param("vth0"), Some(vth0), "{}", probe.line);
        assert_eq!(fet.bin, bin, "{}", probe.line);
        assert!(common::close(fet.w, width), "{}", probe.line);
    }
    if let Some(oracle) = common::ngspice() {
        measurement.check(&lib, &oracle);
    }
}

/// The port a terminal is wired to, the resistors on the way from it and
/// their sum at 27 °C.
fn port(terminal: &Option<SeriesResistance>) -> Option<(String, String, f64)> {
    terminal.as_ref().map(|s| {
        (
            s.port.clone(),
            s.names().collect::<Vec<_>>().join("+"),
            s.ohms_at(27.0, &|_| 0.0).unwrap(),
        )
    })
}

fn wired(port: &str, resistors: &str, ohms: f64) -> Option<(String, String, f64)> {
    Some((port.to_owned(), resistors.to_owned(), ohms))
}

#[test]
fn series_resistances_of_the_wrappers_are_resolved() {
    let tt = load("series");
    // A plain wrapper wires each terminal to the port of the same name.
    let plain = resolve(&tt, &Instance::subckt("dev_n").l(0.15));
    assert_eq!(port(&plain.series[0]), wired("d", "", 0.0));
    assert_eq!(port(&plain.series[1]), wired("g", "", 0.0));
    assert_eq!(port(&plain.series[2]), wired("s", "", 0.0));
    assert_eq!(port(&plain.series[3]), wired("b", "", 0.0));
    // Two wrappers deep: still direct.
    let wide = resolve(&tt, &Instance::subckt("dev_n_wide").l(0.15));
    assert_eq!(port(&wide.series[2]), wired("s", "", 0.0));
    assert_eq!(wide.path, ["dev_n_wide", "dev_n"]);

    // The `aF` shape: the resistors are written after the call they wrap,
    // with their value as an `r = {expression}` parameter, and capacitors
    // hang from the nodes on the way.
    let af = resolve(&tt, &Instance::subckt("dev_n_af"));
    assert_eq!(af.path, ["dev_n_af", "dev_n"]);
    assert_eq!(af.calls, ["xcore"]);
    assert_eq!(af.ngspice_name("x1"), "m.x1.xcore.mdev_n");
    assert_eq!(port(&af.series[0]), wired("d", "rd", 306.0));
    assert_eq!(port(&af.series[1]), wired("g", "rg", 384.0));
    assert_eq!(port(&af.series[2]), wired("s", "rs", 48.0));
    assert_eq!(port(&af.series[3]), wired("b", "", 0.0));
    let af = resolve(
        &tt,
        &Instance::subckt("dev_n_af")
            .with("rd_mult", 0.5)
            .with("rs_mult", 2.0),
    );
    assert_eq!(port(&af.series[0]), wired("d", "rd", 153.0));
    assert_eq!(port(&af.series[2]), wired("s", "rs", 96.0));

    // Two resistors in series on the drain of a nested wrapper, each a
    // plain number after its nodes; the resistors are named from the port.
    let af2 = resolve(&tt, &Instance::subckt("dev_n_af2"));
    assert_eq!(af2.path, ["dev_n_af2", "dev_n_wide", "dev_n"]);
    assert_eq!(af2.ngspice_name("x1"), "m.x1.xinner.xinner.mdev_n");
    assert_eq!(port(&af2.series[0]), wired("d", "rd1+rd2", 300.0));
    assert_eq!(port(&af2.series[1]), wired("g", "", 0.0));
    assert_eq!(port(&af2.series[2]), wired("s", "rs1", 50.0));
    assert_eq!(port(&af2.series[3]), wired("b", "", 0.0));

    // The call's nodes in another order than the MOSFET's terminals: each
    // terminal follows its own path to a port.
    let swapped = resolve(&tt, &Instance::subckt("dev_n_af_swapped"));
    assert_eq!(swapped.path, ["dev_n_af_swapped", "dev_n_swapped", "dev_n"]);
    assert_eq!(port(&swapped.series[0]), wired("s", "rs", 48.0));
    assert_eq!(port(&swapped.series[1]), wired("g", "rg", 384.0));
    assert_eq!(port(&swapped.series[2]), wired("d", "rd", 306.0));
    assert_eq!(port(&swapped.series[3]), wired("b", "", 0.0));

    // Not one chain of plain resistors: the terminal is not reported.
    let fork = resolve(&tt, &Instance::subckt("dev_n_fork"));
    assert_eq!(
        port(&fork.series[0]),
        None,
        "two resistors meet at the drain"
    );
    assert_eq!(port(&fork.series[2]), wired("s", "", 0.0));
    // A temperature coefficient is kept and applied from 27 °C.
    let tc = resolve(&tt, &Instance::subckt("dev_n_tc"));
    assert_eq!(port(&tc.series[0]), wired("d", "r1", 10.0));
    let close = |got: f64, expected: f64| (got - expected).abs() <= 1e-12 * expected.abs();
    assert!(close(
        tc.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(127.0, &|_| 0.0)
            .unwrap(),
        11.0
    ));
    // A multiplier is divided out.
    let m = resolve(&tt, &Instance::subckt("dev_n_m"));
    assert_eq!(port(&m.series[0]), wired("d", "r1", 5.0));
    for (terminal, expected) in [
        (&m.series[1], "g"),
        (&m.series[2], "s"),
        (&m.series[3], "b"),
    ] {
        assert_eq!(port(terminal), wired(expected, "", 0.0));
    }

    // An `M` line has no wrapper, and the gf180mcu DSS shape puts its
    // resistors in a subcircuit of their own, each followed as one step.
    let tm = load_m("typical");
    let line = resolve(&tm, &Instance::mos("dev_p").w(1e-6).l(5e-7));
    assert_eq!(line.series, [None, None, None, None]);
    let dss = resolve(&tm, &Instance::subckt("dev_p_dss").w(1e-6).l(5e-7));
    assert_eq!(port(&dss.series[0]), wired("d", "xr1.r1", 1000.0));
    assert_eq!(port(&dss.series[1]), wired("g", "", 0.0));
    assert_eq!(port(&dss.series[2]), wired("s", "xr2.r1", 1000.0));
}

/// The shape of the gf180mcu `_dss` FETs: the drain and the source reach
/// their MOSFET through a call to a resistor subcircuit, whose resistor
/// reads the circuit temperature, the call's parameters and the voltage
/// across itself. The reader follows the call as one resistor on the way.
#[test]
fn a_resistor_in_a_called_subcircuit_is_followed() {
    let tt = load("series");
    let close = |got: f64, expected: f64| {
        assert!(
            (got - expected).abs() <= 1e-12 * expected.abs(),
            "{got:e} here, {expected:e} expected"
        );
    };
    let at = |terminal: f64, port: f64| {
        move |node: &str| {
            if node == SeriesResistance::TERMINAL {
                terminal
            } else {
                port
            }
        }
    };
    let sab = resolve(&tt, &Instance::subckt("dev_n_sab").w(10.0).l(1.0));
    assert_eq!(sab.path, ["dev_n_sab"]);
    assert_eq!(sab.wrapper, ["x:xr1", "x:xr2"]);
    assert_eq!(sab.ngspice_name("x1"), "m.x1.m0");
    let drain = sab.series[0].as_ref().unwrap();
    assert_eq!(drain.port, "d");
    assert_eq!(drain.names().collect::<Vec<_>>(), ["xr1.rb"]);
    // The voltage it reads is between the port and the MOSFET's terminal.
    assert!(drain.reads_terminal());
    let Resistance::Expression { nodes, .. } = &drain.resistors[0].value else {
        panic!("the resistor follows the temperature");
    };
    assert_eq!(
        nodes.as_slice(),
        [("d".to_owned(), SeriesResistance::TERMINAL.to_owned())]
    );
    // 60 Ω per square over two squares, `1 + 0.001 (T - 25)` on them, and
    // the voltage across the resistor at its zero coefficient.
    close(drain.ohms_at(27.0, &at(1.0, 0.0)).unwrap(), 12.0 * 1.002);
    close(drain.ohms_at(27.0, &at(-7.0, 3.0)).unwrap(), 12.0 * 1.002);
    close(drain.ohms_at(125.0, &at(0.0, 0.0)).unwrap(), 12.0 * 1.1);
    let source = sab.series[2].as_ref().unwrap();
    assert_eq!(source.port, "s");
    assert_eq!(source.names().collect::<Vec<_>>(), ["xr2.rb"]);
    close(source.ohms_at(27.0, &at(0.0, 0.0)).unwrap(), 3.0 * 1.002);
    assert_eq!(port(&sab.series[1]), wired("g", "", 0.0));
    assert_eq!(port(&sab.series[3]), wired("b", "", 0.0));

    // The wrapper's multiplier reaches the MOSFET and not the call, whose
    // line carries none (`tests/multiplier_oracle.rs`): the sheet
    // resistance stays per device.
    let doubled = resolve(&tt, &Instance::subckt("dev_n_sab").w(10.0).l(1.0).m(2.0));
    assert_eq!(doubled.instance_param("m"), Some(2.0));
    close(
        doubled.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(27.0, &at(0.0, 0.0))
            .unwrap(),
        12.0 * 1.002,
    );
    // A salicide block of no length: the call's expression takes 1e-15.
    let none = resolve(
        &tt,
        &Instance::subckt("dev_n_sab")
            .w(10.0)
            .l(1.0)
            .with("d_sab", 0.0),
    );
    close(
        none.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(27.0, &at(0.0, 0.0))
            .unwrap(),
        60.0 * 1e-15 / 10.0 * 1.002,
    );
    // Behind a cell: the port read is the cell's, the terminal the MOSFET's.
    let cell = resolve(&tt, &Instance::subckt("dev_n_sab_cell"));
    assert_eq!(cell.path, ["dev_n_sab_cell", "dev_n_sab"]);
    assert_eq!(cell.calls, ["xcore"]);
    assert_eq!(cell.ngspice_name("x1"), "m.x1.xcore.m0");
    let drain = cell.series[0].as_ref().unwrap();
    assert_eq!((drain.port.as_str(), drain.reads_terminal()), ("d", true));

    // A junction on the MOSFET's side would draw its current through the
    // resistor, and a call with a multiplier of its own is not followed.
    let shunt = resolve(&tt, &Instance::subckt("dev_n_sab_shunt"));
    assert_eq!(port(&shunt.series[0]), None);
    assert_eq!(port(&shunt.series[2]), wired("s", "", 0.0));
    let multiplied = resolve(&tt, &Instance::subckt("dev_n_sab_m"));
    assert_eq!(port(&multiplied.series[0]), None);
}

/// Where replacing a call with one resistor would change the circuit.
#[test]
fn a_series_link_that_is_more_than_a_resistor_is_not_followed() {
    let tt = load("series");
    let drain = |name: &str, m: Option<f64>| {
        let mut instance = Instance::subckt(name);
        if let Some(m) = m {
            instance = instance.m(m);
        }
        port(&resolve(&tt, &instance).series[0])
    };
    // A diode on the far node loads the resistor that continues from it,
    // and on the port itself the port is shared.
    assert_eq!(drain("dev_n_link_loaded", None), None);
    let at_port = resolve(&tt, &Instance::subckt("dev_n_link_port"));
    assert_eq!(port(&at_port.series[0]), wired("d", "xl.rb", 100.0));
    // Ports of the callee on one node of the call.
    assert_eq!(drain("dev_n_link_alias", None), None);
    // A global node inside the callee is not the call's.
    assert_eq!(drain("dev_n_link_global", None), None);
    // The caller's spelling of a port reaches the resistor's voltage.
    let case = resolve(&tt, &Instance::subckt("dev_n_link_case"));
    let link = case.series[0].as_ref().unwrap();
    assert_eq!(link.port, "d");
    let Resistance::Expression { nodes, .. } = &link.resistors[0].value else {
        panic!("the resistor reads a voltage");
    };
    assert_eq!(
        nodes.as_slice(),
        [("d".to_owned(), SeriesResistance::TERMINAL.to_owned())]
    );
    // A declared `m` multiplies no device; a callee without it takes the
    // multiplier above only when a call gives it a multiplier.
    assert_eq!(
        drain("dev_n_link_declared", None),
        wired("d", "xl.rb", 100.0)
    );
    assert_eq!(
        drain("dev_n_link_declared", Some(4.0)),
        wired("d", "xl.rb", 100.0)
    );
    assert_eq!(
        drain("dev_n_link_dropped", Some(4.0)),
        wired("d", "xl.rb", 100.0)
    );
    assert_eq!(
        drain("dev_n_link_taken", Some(4.0)),
        wired("d", "xl.rb", 25.0)
    );
}

#[test]
fn series_link_parameters_follow_the_call_scope() {
    let fet = resolve(&load("series"), &Instance::subckt("dev_n_link_scope"));
    // The drain shadows a global. The source inherits a parameter through
    // another wrapper, and there is no global by that name.
    assert_eq!(port(&fet.series[0]), wired("d", "xd.rb", 50.0));
    assert_eq!(port(&fet.series[2]), wired("s", "xs.rb", 50.0));
}

#[test]
fn a_modeled_series_resistor_leaves_the_mosfet_resolved() {
    let fet = resolve(&load("series"), &Instance::subckt("dev_n_link_model"));
    assert_eq!(fet.path, ["dev_n_link_model", "dev_n"]);
    assert!(fet.series[0].is_none()); // called link, global model
    assert!(fet.series[1].is_none()); // direct resistor, local model
    assert_eq!(port(&fet.series[2]), wired("s", "xs.rb", 75.0));
}

#[test]
fn opening_a_selected_diode_inside_a_link_unloads_only_that_branch() {
    let lib = load("series");
    for (device, scope, names, ohms) in [
        ("dev_n_link_loaded", "link_far", "rout+xl.rb", 1100.0),
        ("dev_n_sab_shunt", "dev_n_sab_shunt_res", "xr1.rb", 12.0),
    ] {
        let call = Instance::subckt(device);
        assert!(lib.resolve_each(&call).unwrap()[0].series[0].is_none());
        for other in [(device, "d1"), (scope, "d2")] {
            let fets = lib.resolve_each_with_open_diodes(&call, &[other]).unwrap();
            assert!(fets[0].series[0].is_none());
        }
        let fets = lib
            .resolve_each_with_open_diodes(&call, &[(scope, "D1")])
            .unwrap();
        assert_eq!(port(&fets[0].series[0]), wired("d", names, ohms));
    }
}

/// The resistors of a wrapper that read the temperature and the voltage
/// between two ports of the instance, as the gf180mcu 10 V asymmetric pair
/// has them: the reader follows them, and their value is taken at the
/// biases and the temperature the caller knows.
#[test]
fn resistors_that_read_the_temperature_and_port_voltages_are_followed() {
    let tt = load("series");
    let at = |drain: f64| {
        move |port: &str| match port {
            "d" => drain,
            "s" => 0.0,
            other => panic!("the resistors read no port {other}"),
        }
    };
    let ohms = |wired: &Option<SeriesResistance>, celsius: f64, drain: f64| {
        assert!(wired.as_ref().is_some_and(|s| s.reads_port_voltages()));
        let ports = at(drain);
        let got = wired.as_ref().unwrap().ohms_at(celsius, &ports).unwrap();
        assert!(got.is_finite(), "{got}");
        got
    };
    let close = |got: f64, expected: f64| {
        let close = (got - expected).abs() <= 1e-12 * expected.abs();
        assert!(close, "{got:e} here, {expected:e} expected");
        close
    };

    // (drift resistor, gate resistor, source resistor) at the default size.
    let drift = resolve(&tt, &Instance::subckt("dev_n_drift"));
    assert_eq!(drift.ngspice_name("x1"), "m.x1.xcore.mdev_n");
    let [fixed, _, _, _] = &drift.series;
    let names: Vec<_> = fixed.as_ref().unwrap().names().collect();
    assert_eq!(names, ["rdrift", "rd2"], "from the port to the MOSFET");
    let [first, second] = fixed.as_ref().unwrap().resistors.as_slice() else {
        panic!("two resistors");
    };
    assert_eq!(
        first.value,
        Resistance::Fixed {
            ohms: 8.977556109725686,
            tc1: 2.9e-3,
            tc2: 1e-5,
        }
    );
    let Resistance::Expression {
        parameters,
        nodes,
        multiplier,
        ..
    } = &second.value
    else {
        panic!(
            "`rd2` reads the temperature and a port voltage: {:?}",
            second.value
        );
    };
    assert_eq!(nodes, &[("d".to_owned(), "s".to_owned())]);
    assert_eq!(*multiplier, 1.0);
    let bound: Vec<(&str, f64)> = parameters
        .iter()
        .map(|(name, binding)| match binding {
            Binding::Number(value) => (name.as_str(), *value),
            other => panic!("`{name}` follows the temperature: {other:?}"),
        })
        .collect();
    assert_eq!(
        bound,
        [
            ("drift", 1.0),
            ("dtemp", 0.0),
            ("nf", 1.0),
            ("ra", 0.05),
            ("rb", 1.12),
            ("rd", 7000.0),
            ("tr1", 5.5e-4),
            ("w", 8.0),
            ("wa", -0.02),
        ],
        "the parameters the expression reads, as the resolver bound them; `temper` and the nodes are not among them"
    );
    // 72 / 8.02 ohms and 7000 * 1.0011 / 8.02 * tanh(0.05 * (10 - 1.12)).
    assert!(close(
        ohms(&drift.series[0], 27.0, 10.0),
        373.30328375319726
    ));
    for (index, name) in [(1, "g"), (2, "s"), (3, "b")] {
        assert_eq!(port(&drift.series[index]), wired(name, "", 0.0));
        assert!(!drift.series[index].as_ref().unwrap().reads_port_voltages());
    }
    // The temperature coefficients count from 27 °C and `temper` is the
    // circuit's: at 127 °C the first is 1.39 times and the second 1.0561 / 1.0011 times.
    assert!(close(
        ohms(&drift.series[0], 127.0, 10.0),
        396.8204281690947
    ));
    assert!(close(
        ohms(&drift.series[0], -40.0, 10.0),
        358.55129574766306
    ));
    // Below the knee the second resistor sits at its floor.
    assert!(close(ohms(&drift.series[0], 27.0, 0.5), 8.987556109725686));
    // The fingers halve both, `dtemp` moves the second, and a parameter
    // of the wrapper reaches both.
    let nf = resolve(&tt, &Instance::subckt("dev_n_drift").nf(2.0));
    assert!(close(ohms(&nf.series[0], 27.0, 10.0), 372.37466861948286));
    let hot = resolve(&tt, &Instance::subckt("dev_n_drift").with("dtemp", 20.0));
    assert!(close(ohms(&hot.series[0], 27.0, 10.0), 377.30646325981814));
    let twice = resolve(&tt, &Instance::subckt("dev_n_drift").with("drift", 2.0));
    assert!(close(ohms(&twice.series[0], 27.0, 10.0), 746.6065675063945));
    // The ports the expression reads are those of the instance through a
    // call that wires them straight through.
    let cell = resolve(&tt, &Instance::subckt("dev_n_drift_cell"));
    assert_eq!(cell.path, ["dev_n_drift_cell", "dev_n_drift", "dev_n"]);
    assert_eq!(cell.ngspice_name("x1"), "m.x1.xcore.xcore.mdev_n");
    assert_eq!(cell.model_scope, Some(3));
    assert_eq!(
        cell.ngspice_model_name("x1").as_deref(),
        Some("x1.xcore.xcore:dev_n__model.0")
    );
    let [_, SeriesResistor {
        name: _,
        value: Resistance::Expression { nodes, .. },
    }] = &cell.series[0].as_ref().unwrap().resistors[..]
    else {
        panic!("the cell keeps the resistor that reads the ports");
    };
    assert_eq!(nodes, &[("d".to_owned(), "s".to_owned())]);
    assert!(close(ohms(&cell.series[0], 125.0, 10.0), 396.3324892708017));
    // Behind a source resistor the inner source port is no port of the
    // instance: the drain has no path, and the source keeps its own.
    let sourced = resolve(&tt, &Instance::subckt("dev_n_drift_source"));
    assert_eq!(
        port(&sourced.series[0]),
        None,
        "the resistor reads the voltage of a port behind a resistor"
    );
    assert_eq!(port(&sourced.series[2]), wired("s", "rs", 5.0));
    // A resistor that reads an internal node is not followed either.
    let internal = resolve(&tt, &Instance::subckt("dev_n_drift_internal"));
    assert_eq!(port(&internal.series[0]), None);
    // An expression that reads the temperature alone is followed the same way.
    let temper = resolve(&tt, &Instance::subckt("dev_n_temper"));
    assert_eq!(port(&temper.series[0]), wired("d", "r1", 10.0));
    assert!(!temper.series[0].as_ref().unwrap().reads_port_voltages());
    assert!(close(
        temper.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(127.0, &|_| 0.0)
            .unwrap(),
        11.0
    ));
}

#[test]
fn resistor_parameters_use_their_defining_scope_and_operating_temperature() {
    let fet = resolve(&load("series"), &Instance::subckt("dev_n_laws"));
    let drain = fet.series[0].as_ref().unwrap();
    let source = fet.series[2].as_ref().unwrap();
    assert_eq!(drain.ohms_at(27.0, &|_| 0.0).unwrap(), 11.0);
    for (temperature, ohms) in [(27.0, 127.0), (125.0, 225.0)] {
        assert_eq!(
            source.ohms_at(temperature, &|_| unreachable!()).unwrap(),
            ohms
        );
    }
}

#[test]
fn a_diode_shunting_the_internal_drain_breaks_the_series_path() {
    let tt = load("series");
    let call = Instance::subckt("dev_n_shunt");
    assert!(resolve(&tt, &call).series[0].is_none());
    assert!(tt.resolve_each(&call).unwrap()[0].series[0].is_none());
    for other in [("another_cell", "dload"), ("dev_n_shunt", "another_diode")] {
        let fets = tt.resolve_each_with_open_diodes(&call, &[other]).unwrap();
        assert!(fets[0].series[0].is_none());
    }
}

#[test]
fn open_diode_requires_an_unambiguous_subcircuit_definition() {
    let lib = Library::load(fixture("devices/scoped_diodes.lib")).unwrap();
    let pair = Instance::subckt("pair");
    let fets = lib.resolve_each(&pair).unwrap();
    assert_eq!(fets.len(), 2);
    assert!(fets.iter().all(|fet| fet.series[0].is_none()));

    let err = lib
        .resolve_each_with_open_diodes(&pair, &[("Branch", "Dload")])
        .expect_err("the two parents define different subcircuits named branch");
    assert!(err.message().contains("ambiguous"), "{err}");
    assert!(err.message().contains("Branch"), "{err}");
}

/// The resistor next to the MOSFET may read the voltage at the MOSFET's
/// terminal, as the drift resistor of sky130's 20 V devices does, and the
/// caller can declare the internal drain diode open. The reader
/// follows the resistor, names the node [`SeriesResistance::TERMINAL`] and
/// leaves its potential to the caller, who is asked for it under that
/// name. A parameter of the resistor that follows the circuit temperature,
/// in its own text or through a parameter it reads, is bound as the
/// expression it is defined by and evaluated at the temperature the caller
/// asks for; a parameter passed on the instance is the number it was given.
#[test]
fn the_resistor_on_the_mosfet_may_read_its_terminal() {
    let tt = load("series");
    let close = |got: f64, expected: f64| {
        let close = (got - expected).abs() <= 1e-12 * expected.abs();
        assert!(close, "{got:e} here, {expected:e} expected");
        close
    };
    // The potential of each port of the instance and of the MOSFET's drain.
    let potentials = |drain: f64, gate: f64, terminal: f64| {
        move |node: &str| match node {
            "d" => drain,
            "g" => gate,
            "s" | "b" => 0.0,
            SeriesResistance::TERMINAL => terminal,
            other => panic!("the resistor reads no port {other}"),
        }
    };
    let number = |number: f64| Binding::Number(number);
    let at_temperature = |text: &str, parameters: &[(&str, Binding)]| Binding::Temperature {
        expression: Expr::parse(text).unwrap(),
        parameters: parameters
            .iter()
            .map(|(name, binding)| ((*name).to_owned(), binding.clone()))
            .collect(),
    };
    let resolve_hv = |call: &Instance| {
        tt.resolve_each_with_open_diodes(call, &[("dev_n_hv", "dnd2")])
            .unwrap()
            .pop()
            .unwrap()
    };
    assert!(resolve(&tt, &Instance::subckt("dev_n_hv")).series[0].is_none());
    let hv = resolve_hv(&Instance::subckt("dev_n_hv"));
    assert_eq!(hv.ngspice_name("x1"), "m.x1.m1");
    for (index, name) in [(1, "g"), (2, "s"), (3, "b")] {
        assert_eq!(port(&hv.series[index]), wired(name, "", 0.0));
    }
    let drain = hv.series[0].as_ref().unwrap();
    assert_eq!(drain.port, "d");
    assert_eq!(drain.names().collect::<Vec<_>>(), ["rldd"]);
    assert!(drain.reads_terminal());
    assert!(drain.reads_port_voltages());
    let [SeriesResistor {
        value: Resistance::Expression {
            parameters, nodes, ..
        },
        ..
    }] = drain.resistors.as_slice()
    else {
        panic!("`rldd` reads the ports and the MOSFET's drain");
    };
    assert_eq!(
        nodes,
        &[
            ("g".to_owned(), "s".to_owned()),
            ("d".to_owned(), "s".to_owned()),
            (SeriesResistance::TERMINAL.to_owned(), "s".to_owned()),
        ],
        "the ports as the wrapper spells them, and the node next to the MOSFET"
    );
    let bound: Vec<(&str, &Binding)> = parameters
        .iter()
        .map(|(name, binding)| (name.as_str(), binding))
        .collect();
    assert_eq!(
        bound,
        [
            ("avsat", &number(0.9)),
            (
                "hvvsat",
                &at_temperature(
                    "hs0*hscale",
                    &[
                        ("hs0", number(2.0)),
                        (
                            "hscale",
                            at_temperature("1+ths*(temper-30)", &[("ths", number(0.005))]),
                        ),
                    ],
                ),
            ),
            (
                "rdrift",
                &at_temperature(
                    "r0*(1+tc1*(temper-30))*dev_n_hv_scale",
                    &[
                        (
                            "dev_n_hv_scale",
                            at_temperature(
                                "1+0.001*(temper-30)*dev_n_hv_base/50",
                                &[("dev_n_hv_base", number(50.0))],
                            ),
                        ),
                        ("r0", number(100.0)),
                        ("tc1", number(0.01)),
                    ],
                ),
            ),
            ("vg", &number(0.7)),
            ("vth", &number(0.7)),
            ("vth2", &number(0.1)),
            ("w", &number(3.0)),
        ],
        "`rdrift` follows `temper` in its own text and over a global parameter, `hvvsat` through `hscale`; inside the global parameter, `dev_n_hv_base` is the global one and not the wrapper's"
    );
    assert!(close(
        drain.ohms_at(27.0, &potentials(10.0, 5.0, 0.5)).unwrap(),
        666.9361015199207
    ));
    // Near the drain port the saturation term falls away.
    assert!(close(
        drain.ohms_at(27.0, &potentials(10.0, 0.0, 9.9)).unwrap(),
        18.538615616745243
    ));
    // The parameters follow the circuit temperature.
    assert!(close(
        drain.ohms_at(127.0, &potentials(10.0, 5.0, 0.5)).unwrap(),
        1119.2120390842347
    ));
    assert!(close(
        drain.ohms_at(-40.0, &potentials(10.0, 5.0, 0.5)).unwrap(),
        262.7804700213398
    ));
    // The fingers divide the resistor, as they multiply the MOSFET.
    let fingers = resolve_hv(&Instance::subckt("dev_n_hv").m(3.0));
    assert_eq!(fingers.instance_param("m"), Some(3.0));
    assert!(close(
        fingers.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(27.0, &potentials(10.0, 5.0, 0.5))
            .unwrap(),
        222.31203383997357
    ));
    // A parameter passed on the instance is the number it was given.
    let doubled = resolve_hv(&Instance::subckt("dev_n_hv").with("r0", 200.0));
    let [SeriesResistor {
        value: Resistance::Expression { parameters, .. },
        ..
    }] = doubled.series[0].as_ref().unwrap().resistors.as_slice()
    else {
        panic!("the drain keeps its resistor");
    };
    let Binding::Temperature {
        parameters: within, ..
    } = &parameters["rdrift"]
    else {
        panic!("`rdrift` follows the temperature");
    };
    assert_eq!(within["r0"], number(200.0));
    assert!(close(
        doubled.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(27.0, &potentials(10.0, 5.0, 0.5))
            .unwrap(),
        1333.8722030398415
    ));
    let flat = resolve_hv(&Instance::subckt("dev_n_hv").with("tc1", 0.0));
    assert!(close(
        flat.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(127.0, &potentials(10.0, 5.0, 0.5))
            .unwrap(),
        568.127938621439
    ));
    // Through a cell that swaps the drain and the source: the ports the
    // expression reads are the cell's, the drain is at the port `s`, and
    // the node next to the MOSFET stays. With the cell's `s` at the drain
    // bias and its `d` at ground, the resistance is the wrapper's, at
    // every temperature.
    let cell = resolve_hv(&Instance::subckt("dev_n_hv_cell"));
    assert_eq!(cell.path, ["dev_n_hv_cell", "dev_n_hv"]);
    assert_eq!(cell.ngspice_name("x1"), "m.x1.xcore.m1");
    assert_eq!(port(&cell.series[2]), wired("d", "", 0.0));
    let swapped = cell.series[0].as_ref().unwrap();
    assert_eq!(swapped.port, "s");
    assert!(swapped.reads_terminal());
    let [SeriesResistor {
        value: Resistance::Expression { nodes, .. },
        ..
    }] = swapped.resistors.as_slice()
    else {
        panic!("the cell keeps the resistor that reads the drain");
    };
    assert_eq!(
        nodes,
        &[
            ("g".to_owned(), "d".to_owned()),
            ("s".to_owned(), "d".to_owned()),
            (SeriesResistance::TERMINAL.to_owned(), "d".to_owned()),
        ]
    );
    let biased = |node: &str| match node {
        "s" => 10.0,
        "g" => 5.0,
        "d" | "b" => 0.0,
        SeriesResistance::TERMINAL => 0.5,
        other => panic!("the resistor reads no port {other}"),
    };
    assert!(close(
        swapped.ohms_at(27.0, &biased).unwrap(),
        666.9361015199207
    ));
    assert!(close(
        swapped.ohms_at(127.0, &biased).unwrap(),
        1119.2120390842347
    ));
    // Another resistor between the one that reads the node and the MOSFET:
    // the node is no terminal, and the drain has no path.
    let twice = resolve(&tt, &Instance::subckt("dev_n_hv_twice"));
    assert_eq!(port(&twice.series[0]), None);
    assert_eq!(port(&twice.series[2]), wired("s", "", 0.0));
}

/// A cell that wires the drain of the wrapper it calls to its port `s` and
/// its source to its port `d`: the resistor below still reads the wrapper's
/// `v(d, s)`, from the pair of ports at its own position whatever their
/// names, and has the resistance it has in the unswapped cell at the same
/// biases.
#[test]
fn a_resistor_keeps_its_ports_through_a_cell_that_swaps_them() {
    let tt = load("series");
    let swapped = resolve(&tt, &Instance::subckt("dev_n_drift_swapped"));
    assert_eq!(
        swapped.path,
        ["dev_n_drift_swapped", "dev_n_drift", "dev_n"]
    );
    assert_eq!(
        port(&swapped.series[0]),
        wired("s", "rdrift+rd2", 8.987556109725686),
        "the drain, at the port `s`"
    );
    assert_eq!(port(&swapped.series[1]), wired("g", "", 0.0));
    assert_eq!(port(&swapped.series[2]), wired("d", "", 0.0));
    assert_eq!(port(&swapped.series[3]), wired("b", "", 0.0));
    let Some(SeriesResistor {
        value: Resistance::Expression { nodes, .. },
        ..
    }) = swapped.series[0].as_ref().and_then(|s| s.resistors.last())
    else {
        panic!("the drain keeps the resistor that reads the ports");
    };
    assert_eq!(
        nodes,
        &[("s".to_owned(), "d".to_owned())],
        "the wrapper's `d` is the cell's port `s`"
    );
    // The potentials of the cell's ports, with the inner drain at 10 V at
    // the port `drain` and the inner source at ground.
    let biased = |drain: &'static str| {
        move |node: &str| match node {
            "d" | "s" if node == drain => 10.0,
            "d" | "s" => 0.0,
            other => panic!("the resistors read no port {other}"),
        }
    };
    let close = |got: f64, expected: f64| {
        let close = (got - expected).abs() <= 1e-12 * expected.abs();
        assert!(close, "{got:e} here, {expected:e} expected");
        close
    };
    let plain = resolve(&tt, &Instance::subckt("dev_n_drift_cell"));
    assert_eq!(plain.path, ["dev_n_drift_cell", "dev_n_drift", "dev_n"]);
    for (celsius, expected) in [(27.0, 373.30328375319726), (125.0, 396.3324892708017)] {
        let swapped_ohms = swapped.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(celsius, &biased("s"))
            .unwrap();
        let plain_ohms = plain.series[0]
            .as_ref()
            .unwrap()
            .ohms_at(celsius, &biased("d"))
            .unwrap();
        assert!(
            close(swapped_ohms, plain_ohms),
            "the swapped cell at {celsius} °C: {swapped_ohms:e} here, {plain_ohms:e} in the unswapped cell"
        );
        assert!(close(plain_ohms, expected));
    }
}

#[test]
fn every_mosfet_below_an_instance_is_resolved_in_order() {
    let tt = load("series");
    // A wrapper with one MOSFET gives the one resolution `resolve` returns.
    let single = tt.resolve_each(&Instance::subckt("dev_n_af")).unwrap();
    assert_eq!(single.len(), 1);
    assert_eq!(single[0], resolve(&tt, &Instance::subckt("dev_n_af")));

    // Two calls of the plain wrapper side by side: one resolution each,
    // in the order they are written, each named by its own call.
    let pair = tt
        .resolve_each(&Instance::subckt("dev_n_pair").l(0.15))
        .unwrap();
    assert_eq!(pair.len(), 2);
    assert_eq!(pair[0].calls, ["xa"]);
    assert_eq!(pair[0].ngspice_name("x1"), "m.x1.xa.mdev_n");
    assert_eq!(pair[1].calls, ["xb"]);
    assert_eq!(pair[1].ngspice_name("x1"), "m.x1.xb.mdev_n");
    let plain = resolve(&tt, &Instance::subckt("dev_n").l(0.15));
    for fet in &pair {
        assert_eq!(fet.path, ["dev_n_pair", "dev_n"]);
        assert_eq!(fet.series, plain.series, "each terminal at its port");
        assert!(
            fet.wrapper.is_empty(),
            "the other call is not a wrapper element"
        );
    }
    assert_eq!(pair[0].params, pair[1].params);
    assert_eq!(
        resolve(&tt, &Instance::subckt("dev_n_pair").l(0.15)),
        pair[0],
        "`resolve` is the first MOSFET reached"
    );

    // Back to back, as the per-cell files have it: the first MOSFET is
    // written drain at the source port, and the ports are bulk first, so
    // each terminal follows its call to its own port.
    let back = tt
        .resolve_each(&Instance::subckt("dev_n_back_to_back"))
        .unwrap();
    assert_eq!(back.len(), 2);
    assert_eq!(back[0].calls, ["x0"]);
    assert_eq!(back[0].ngspice_name("x1"), "m.x1.x0.mdev_n");
    assert_eq!(port(&back[0].series[0]), wired("source", "", 0.0));
    assert_eq!(port(&back[0].series[1]), wired("gate", "", 0.0));
    assert_eq!(port(&back[0].series[2]), wired("drain", "", 0.0));
    assert_eq!(port(&back[0].series[3]), wired("bulk", "", 0.0));
    assert_eq!(back[1].calls, ["x1"]);
    assert_eq!(back[1].ngspice_name("x1"), "m.x1.x1.mdev_n");
    assert_eq!(port(&back[1].series[0]), wired("drain", "", 0.0));
    assert_eq!(port(&back[1].series[1]), wired("gate", "", 0.0));
    assert_eq!(port(&back[1].series[2]), wired("source", "", 0.0));
    assert_eq!(port(&back[1].series[3]), wired("bulk", "", 0.0));
    assert_eq!(back[0].l, back[1].l);
    assert_eq!(back[0].w, back[1].w);

    // An `M` line is one MOSFET, and the errors are `resolve`'s.
    let tm = load_m("typical");
    assert_eq!(
        tm.resolve_each(&Instance::mos("dev_p").w(1e-6).l(5e-7))
            .unwrap()
            .len(),
        1
    );
    for error in [
        tt.resolve_each(&Instance::subckt("nope")).unwrap_err(),
        tt.resolve(&Instance::subckt("nope")).unwrap_err(),
    ] {
        assert_eq!(
            error.message(),
            "`nope` is neither a subcircuit nor a model family in this library"
        );
    }
}

#[test]
fn first_mosfet_lookup_stops_before_a_later_bin_error() {
    let tt = load("series");
    let instance = Instance::subckt("dev_n_bad_pair");
    let first = tt.resolve(&instance).unwrap();
    assert_eq!(first.calls, ["xfirst"]);
    let error = tt.resolve_each(&instance).unwrap_err();
    assert!(error.message().contains("no bin"), "{error}");

    let nested = Instance::subckt("dev_n_bad_nested_pair");
    let first = tt.resolve(&nested).unwrap();
    assert_eq!(first.calls, ["xpair"]);
    assert_eq!(first.mos, "mfirst");
    let error = tt.resolve_each(&nested).unwrap_err();
    assert!(error.message().contains("no bin"), "{error}");
}

fn check_nested_lookup_error(parent: &str, child: &str, expected: &str) {
    let tt = load("series");
    let instance = Instance::subckt(parent);
    assert_eq!(tt.resolve(&instance).unwrap().mos, "mfirst");
    let direct = tt.resolve_each(&Instance::subckt(child)).unwrap_err();
    assert_eq!(direct.message(), expected);
    let nested = tt.resolve_each(&instance).unwrap_err();
    assert_eq!(nested.message(), expected);
    assert_eq!(nested.location(), direct.location());
}

#[test]
fn resolve_each_reports_a_nested_missing_model() {
    check_nested_lookup_error(
        "dev_n_missing_model_pair",
        "missing_model_child",
        "`absent` is not a model family in this library",
    );
}

#[test]
fn resolve_each_reports_a_nested_missing_subcircuit() {
    check_nested_lookup_error(
        "dev_n_missing_subckt_pair",
        "missing_subckt_child",
        "call `xinner` names subcircuit `absent_subckt`, which is not defined",
    );
}

#[test]
fn nested_pair_does_not_have_independent_shared_resistance() {
    let tt = load("series");
    let instance = Instance::subckt("dev_n_shared_drain");
    let pair = tt.resolve_each(&instance).unwrap();
    assert_eq!(pair.len(), 2);
    for fet in &pair {
        assert_eq!(port(&fet.series[0]), None, "the drain resistor is shared");
        assert_eq!(port(&fet.series[1]), wired("g", "", 0.0));
        assert_eq!(port(&fet.series[2]), wired("s", "", 0.0));
        assert_eq!(port(&fet.series[3]), wired("b", "", 0.0));
    }
    assert_eq!(tt.resolve(&instance).unwrap(), pair[0]);
}

#[test]
fn shared_external_ports_end_each_terminal_path() {
    let tt = load("series");
    let pair = tt
        .resolve_each(&Instance::subckt("dev_n_leaf_pair"))
        .unwrap();
    assert_eq!(pair.len(), 2);
    assert_eq!(port(&pair[0].series[0]), wired("s", "", 0.0));
    assert_eq!(port(&pair[0].series[2]), wired("d", "", 0.0));
    assert_eq!(port(&pair[1].series[0]), wired("d", "", 0.0));
    assert_eq!(port(&pair[1].series[2]), wired("s", "", 0.0));
    for fet in &pair {
        assert_eq!(port(&fet.series[1]), wired("g", "", 0.0));
        assert_eq!(port(&fet.series[3]), wired("b", "", 0.0));
    }

    let separate = tt
        .resolve_each(&Instance::subckt("dev_n_separate_drains"))
        .unwrap();
    assert_eq!(separate.len(), 2);
    assert_eq!(port(&separate[0].series[0]), wired("d", "rfirst", 100.0));
    assert_eq!(port(&separate[1].series[0]), wired("d", "rsecond", 50.0));
    for fet in &separate {
        assert_eq!(port(&fet.series[1]), wired("g", "", 0.0));
        assert_eq!(port(&fet.series[2]), wired("s", "", 0.0));
        assert_eq!(port(&fet.series[3]), wired("b", "", 0.0));
    }
}

#[test]
fn wrapper_elements_are_local_to_each_branch() {
    let tt = load("series");
    let instance = Instance::subckt("dev_n_marked_pair");
    let pair = tt.resolve_each(&instance).unwrap();
    assert_eq!(pair.len(), 3);
    assert_eq!(pair[0].wrapper, ["c:couter", "c:cmarker"]);
    assert_eq!(pair[1].wrapper, ["c:couter"]);
    assert_eq!(pair[2].wrapper, ["c:couter", "c:cmarker"]);
    assert_eq!(tt.resolve(&instance).unwrap(), pair[0]);
}

#[test]
fn mos_devices_lists_families_and_wrappers() {
    let tt = load("tt");
    let devices = tt.mos_devices();
    let summary: Vec<(&str, &str, Vec<&str>, usize)> = devices
        .iter()
        .map(|d| (d.subckt, d.family, d.wrappers.clone(), d.bins.len()))
        .collect();
    assert_eq!(
        summary,
        [
            ("dev_n", "dev_n__model", vec![], 3),
            ("dev_n_pair", "dev_n__model", vec!["dev_n"], 3),
            ("dev_n_wide", "dev_n__model", vec!["dev_n"], 3),
        ]
    );
    let bins = &devices[0].bins;
    assert_eq!(bins[0].lmin, Some(1e-7));
    assert_eq!(bins[0].lmax, Some(1e-6));
    assert_eq!(bins[0].wmin, Some(5e-7));
    assert_eq!(bins[0].level, Some(54.0));
    assert_eq!(bins[0].centre(), Some((5.5e-7, 0.5 * (5e-7 + 1e-5))));
    assert!(bins[0].contains(5.5e-7, 6e-7));
    assert!(!bins[0].contains(5.5e-7, 3e-7));

    let tm = load_m("typical");
    let devices = tm.mos_devices();
    let summary: Vec<(&str, &str, Vec<&str>, usize)> = devices
        .iter()
        .map(|d| (d.subckt, d.family, d.wrappers.clone(), d.bins.len()))
        .collect();
    assert_eq!(
        summary,
        [
            ("", "dev_p", vec![], 2),
            ("dev_p", "dev_p", vec![], 2),
            ("dev_p_call", "dev_p", vec!["dev_p"], 2),
            ("dev_p_dss", "dev_p", vec![], 2),
            ("dev_p_mis", "dev_p", vec![], 2),
        ]
    );
    let subckt = tm.subckt("dev_p").unwrap();
    assert_eq!(subckt.name(), "dev_p");
    assert_eq!(subckt.ports().collect::<Vec<_>>(), ["d", "g", "s", "b"]);
    assert_eq!(
        subckt.params().collect::<Vec<_>>(),
        [
            ("w", Some(1e-6)),
            ("l", Some(5e-7)),
            ("nf", Some(1.0)),
            ("m", Some(1.0)),
            ("as", Some(0.0)),
            ("ad", Some(0.0)),
            ("ps", Some(0.0)),
            ("pd", Some(0.0)),
            ("spread", None),
            ("mis_vth", None),
        ]
    );
    assert_eq!(subckt.param_names().collect::<Vec<_>>().len(), 10);
    assert!(tm.subckt("nope").is_none());
}

#[test]
fn bin_rules_follow_the_two_ngspice_modes() {
    let tt = load("tt");
    assert_eq!(tt.bin_rule(), BinRule::Ngspice);
    // Two fingers of 1 µm: the total width in the default mode.
    let plain = resolve(&tt, &Instance::subckt("dev_n").w(1.0).l(0.15).nf(2.0));
    assert_eq!(&*plain.bin, "dev_n__model.0");

    // Under hsa the same instance is binned on 0.5 µm, the edge. A literal
    // size on the instance line of a subcircuit that holds its family
    // takes the bin at or above.
    let hsa = tt.with_bin_rule(BinRule::Hspice);
    let literal = resolve(&hsa, &Instance::subckt("dev_n").w(1.0).l(0.15).nf(2.0));
    assert_eq!(
        &*literal.bin, "dev_n__model.0",
        "binned on 0.5 µm, the bin at or above"
    );

    // Through a wrapper the size is parameter-valued: the last matching
    // card wins, the bin below the edge.
    let per_finger = resolve(&hsa, &Instance::subckt("dev_n_wide").w(0.25).l(0.15));
    assert_eq!(per_finger.w, 5e-7);
    assert_eq!(
        &*per_finger.bin, "dev_n__model.1",
        "binned on 0.5 µm, the last matching card"
    );

    // A family at the top level keeps the default rule under hsa: 1 µm is
    // the edge between the two dev_p bins, and the last card wins.
    let tm = load_m("typical").with_bin_rule(BinRule::Hspice);
    let top = resolve(&tm, &Instance::mos("dev_p").w(1e-6).l(1e-6));
    assert_eq!(&*top.bin, "dev_p.1");
    let top = resolve(&tm, &Instance::subckt("dev_p").w(1e-6).l(1e-6).nf(2.0));
    assert_eq!(
        &*top.bin, "dev_p.1",
        "per finger, 5e-7, inside dev_p.0: no edge"
    );
    let top = resolve(&tm, &Instance::subckt("dev_p").w(1e-6).l(1e-6).nf(1.0));
    assert_eq!(&*top.bin, "dev_p.1");
}

#[test]
fn edges_follow_the_default_rule() {
    let tt = load("tt");
    let bin = |l: f64, w: f64| -> String {
        resolve(&tt, &Instance::subckt("dev_n").l(l).w(w))
            .bin
            .to_string()
    };
    // On an edge, and up to the 1 nm tolerance outside it, the last card
    // in definition order wins.
    assert_eq!(bin(0.15, 0.5), "dev_n__model.1");
    assert_eq!(
        bin(0.15, 0.5 - 0.5 * BIN_EDGE_TOLERANCE / 1e-6),
        "dev_n__model.1"
    );
    assert_eq!(
        bin(0.15, 0.5 - 2.0 * BIN_EDGE_TOLERANCE / 1e-6),
        "dev_n__model.1"
    );
    assert_eq!(
        bin(0.15, 0.5 + 0.5 * BIN_EDGE_TOLERANCE / 1e-6),
        "dev_n__model.1"
    );
    assert_eq!(bin(1.0, 0.2), "dev_n__model.2");
    assert_eq!(
        bin(1.0 + 0.5 * BIN_EDGE_TOLERANCE / 1e-6, 0.2),
        "dev_n__model.2"
    );
    assert_eq!(
        bin(1.0 - 2.0 * BIN_EDGE_TOLERANCE / 1e-6, 0.2),
        "dev_n__model.1"
    );
}

#[test]
fn resolve_errors_say_what_and_where() {
    let tt = load("tt");
    let err = tt.resolve(&Instance::subckt("nope")).unwrap_err();
    assert_eq!(
        err.message(),
        "`nope` is neither a subcircuit nor a model family in this library"
    );
    assert!(err.location().is_none());

    let err = tt
        .resolve(&Instance::subckt("dev_n").l(0.15).w(1.0).with("bogus", 1.0))
        .unwrap_err();
    assert_eq!(
        err.message(),
        "`bogus` is not a parameter of subcircuit `dev_n`; it declares l, w, nf, ad, as, sa, sb, sd, mult"
    );
    assert_eq!(
        err.location().unwrap().to_string(),
        format!("{}:4:1", fixture("devices/nmos.lib").display())
    );

    let err = tt
        .resolve(&Instance::subckt("dev_n").l(0.15).w(50.0))
        .unwrap_err();
    assert_eq!(
        err.message(),
        "no bin of model `dev_n__model` covers l = 1.5000e-7 m, w = 5.0000e-5 m"
    );
    assert_eq!(
        err.location().unwrap().to_string(),
        format!("{}:6:1", fixture("devices/nmos.lib").display()),
        "the MOSFET line"
    );

    let tm = load_m("typical");
    let err = tm.resolve(&Instance::mos("dev_p").w(1e-6)).unwrap_err();
    assert_eq!(
        err.message(),
        "MOSFET `the MOSFET line` names no `l` or `w`"
    );
    let fet = tm
        .resolve(&Instance::mos("dev_p").w(1e-6).l(5e-7).with("nf", 2.0))
        .unwrap();
    assert_eq!(fet.instance_param("nf"), Some(2.0));
    let dss = tm
        .resolve(
            &Instance::subckt("dev_p_dss")
                .w(1e-6)
                .l(5e-7)
                .with("d_sab", 0.0),
        )
        .unwrap();
    assert_eq!(
        dss.wrapper,
        ["x:xr1", "x:xr2"],
        "a zero SAB length still leaves the resistor in the wrapper"
    );
}

#[test]
fn a_mismatched_endl_closes_the_section() {
    let lib = load("wrongend");
    assert_eq!(
        lib.global("vth_shift"),
        Some(0.11),
        "the parameter inside the section is read"
    );
    assert_eq!(lib.stats().files, 2, "root and the corner");
    let warnings = lib.warnings();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].message, "`.endl b` closes section `a`");
    assert_eq!(
        warnings[0].location.to_string(),
        format!("{}:4:1", fixture("corners/wrongend.spice").display()),
        "the `.endl` itself"
    );
}

#[test]
fn load_errors_carry_file_line_and_column() {
    let cases = [
        ("missing", "cannot find `devices/missing.lib`"),
        ("cycle", "includes itself"),
        (
            "bare",
            "`.param` needs `name = value` pairs, found bare `l`",
        ),
        ("broken", "undefined parameter `nope`"),
        ("stray", "`.endl` without a `.lib`"),
    ];
    for (corner, expected) in cases {
        let err = Library::load_section(root(), corner).unwrap_err();
        assert!(
            err.message().contains(expected),
            "{corner}: {} does not contain {expected:?}",
            err.message()
        );
        if corner != "broken" {
            let location = err
                .location()
                .unwrap_or_else(|| panic!("{corner}: no location"));
            assert!(
                location.line >= 1 && location.column >= 1,
                "{corner}: {location}"
            );
            assert!(
                location.file.ends_with(format!("corners/{corner}.spice")),
                "{corner}: {}",
                location.file.display()
            );
        }
    }
    let err = Library::load_section(root(), "stray").unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "{}:3:1: `.endl` without a `.lib`",
            fixture("corners/stray.spice").display()
        )
    );
    let err = Library::load_section(root(), "ss").unwrap_err();
    assert_eq!(
        err.message(),
        format!("{} has no `.lib ss` section", root().display())
    );
}

#[test]
fn oracle_tables_parse() {
    let shown = oracle::parse_showmod(
        "      model           dev_n__model.1\n\n     capmod                     2\n",
    );
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].label, "dev_n__model.1");
    assert_eq!(shown[0].params["capmod"], 2.0);
}

#[test]
fn error_is_a_std_error() {
    let err: Error = Library::load_section(root(), "missing").unwrap_err();
    let boxed: Box<dyn std::error::Error> = Box::new(err);
    assert!(boxed.to_string().contains("missing.lib"), "{boxed}");
    assert!(boxed.source().is_none());
}

/// A global node may have branches outside the subcircuit. A resistor from
/// a port to such a node cannot be reduced to a MOSFET series resistance,
/// even through a nested wrapper or an intermediate resistor.
#[test]
fn a_grounded_terminal_has_no_series_path() {
    let lib = Library::load(fixture("grounded_drain.lib")).unwrap();
    for name in [
        "drive",
        "drive_gnd",
        "drive_rail",
        "drive_nested",
        "drive_through_rail",
    ] {
        let call = Instance::subckt(name);
        let fet = resolve(&lib, &call);
        assert!(fet.series[0].is_none(), "{name}: {:?}", fet.series[0]);
        let fets = lib.resolve_each(&call).unwrap();
        assert_eq!(fets.len(), 1, "{name}");
        assert!(
            fets[0].series[0].is_none(),
            "{name}: {:?}",
            fets[0].series[0]
        );
    }
}

#[test]
fn a_resistor_cannot_read_a_global_as_a_port() {
    let lib = Library::load(fixture("grounded_drain.lib")).unwrap();
    for name in ["drive_reads_global", "wrapped_reads_global"] {
        let call = Instance::subckt(name);
        let fet = resolve(&lib, &call);
        let fets = lib.resolve_each(&call).unwrap();
        assert_eq!(fets.len(), 1, "{name}");
        for fet in [&fet, &fets[0]] {
            assert_eq!(fet.series[0], None, "{name}: drain reads global VDD");
            for (path, name) in fet.series[1..].iter().zip(["g", "s", "b"]) {
                assert_eq!(port(path), wired(name, "", 0.0));
            }
        }
    }
}
