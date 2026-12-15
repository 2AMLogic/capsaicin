use std::path::{Path, PathBuf};

use capsaicin_bench::deck::{self, DriverEntry, Hooks};
use capsaicin_bench::job::{self, Job, Variant};

const DECK: &str = "\
* a deck with every hook
.lib models/sky130.lib.spice tt
.temp 27
.param vdd=1.8 cl=5f
V1 vdd 0 {vdd}
X1 out in vdd vdd sky130_fd_pr__pfet_01v8 w=1 l=0.15
.tran 10p 8n
.meas tran vhigh MAX v(out) FROM=4n TO=5n
.measure tran vlow MIN v(out) FROM=4n TO=5n
.end
";

fn job(text: &str) -> Job {
    job::parse(text).unwrap()
}

fn hooks(text: &str) -> Hooks {
    deck::hooks(DECK, &job(text)).unwrap()
}

fn lines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

#[test]
fn hooks_are_found_for_every_axis_the_job_sweeps() {
    let hooks = hooks(".sweep lib=sky130.lib.spice:ss\n.sweep temp=125\n.sweep param=vdd 1.6\n.sweep param=cl 10f\n");
    assert_eq!(
        hooks.lib.map(|(path, _)| path),
        Some("models/sky130.lib.spice".to_owned())
    );
    assert_eq!(hooks.temp, Some(2));
    assert_eq!(
        hooks.params,
        vec![("vdd".to_owned(), 3), ("cl".to_owned(), 3)]
    );
    assert_eq!(hooks.measures.len(), 2);
    assert_eq!(hooks.measures[0].name, "vhigh");
    assert_eq!(
        hooks.measures[0].command,
        "meas tran vhigh MAX v(out) FROM=4n TO=5n"
    );
    assert_eq!(
        hooks.measures[1].command,
        "meas tran vlow MIN v(out) FROM=4n TO=5n"
    );
}

#[test]
fn a_job_that_sweeps_nothing_needs_only_its_measures() {
    let hooks = hooks("* empty\n");
    assert!(hooks.lib.is_none());
    assert_eq!(hooks.temp, None);
    assert!(hooks.params.is_empty());
    assert_eq!(hooks.measures.len(), 2);
}

#[test]
fn a_missing_hook_is_an_error_that_says_what_to_add() {
    let no_temp = DECK.replace(".temp 27\n", "");
    let no_measures = DECK
        .lines()
        .filter(|line| !line.starts_with(".meas"))
        .collect::<Vec<_>>()
        .join("\n");
    let errors = [
        (
            DECK,
            ".sweep lib=other.lib.spice:ss\n",
            "no .lib line names other.lib.spice",
        ),
        (no_temp.as_str(), ".sweep temp=125\n", "no .temp line"),
        (DECK, ".sweep param=vss 0\n", "no .param line defines vss"),
        (no_measures.as_str(), "* none\n", "no .meas"),
    ];
    for (deck, text, expected) in errors {
        let error = deck::hooks(deck, &job(text)).expect_err(text);
        assert!(error.contains(expected), "{text:?}: {error}");
    }
}

#[test]
fn a_deck_may_not_define_a_swept_hook_twice_or_carry_a_control_block() {
    let twice = DECK.replace(".temp 27", ".temp 27\n.temp 40");
    let error = deck::hooks(&twice, &job(".sweep temp=125\n")).unwrap_err();
    assert!(error.contains("two .temp lines"), "{error}");

    let twice = DECK.replace(".param vdd=1.8 cl=5f", ".param vdd=1.8 cl=5f\n.param vdd=2");
    let error = deck::hooks(&twice, &job(".sweep param=vdd 1.6\n")).unwrap_err();
    assert!(error.contains("vdd"), "{error}");

    let control = DECK.replace(".end\n", ".control\nquit\n.endc\n.end\n");
    let error = deck::hooks(&control, &job("* none\n")).unwrap_err();
    assert!(error.contains(".control"), "{error}");
}

fn variant(
    corner: Option<&str>,
    temp: Option<&str>,
    vdd: Option<&str>,
    seed: Option<u64>,
) -> Variant {
    Variant {
        id: 7,
        corner: corner.map(str::to_owned),
        temp: temp.map(str::to_owned),
        params: vdd
            .map(|vdd| vec![("vdd".to_owned(), vdd.to_owned())])
            .unwrap_or_default(),
        seed,
    }
}

#[test]
fn the_body_rewrites_the_hooks_drops_the_measures_and_leaves_the_rest() {
    let hooks =
        hooks(".sweep lib=sky130.lib.spice:tt,ss\n.sweep temp=-40,27\n.sweep param=vdd 1.6 1.8\n");
    let body = deck::body(
        DECK,
        &hooks,
        &variant(Some("ss"), Some("-40"), Some("1.6"), Some(42)),
        Path::new("/deck/dir"),
    );
    assert_eq!(
        lines(&body),
        vec![
            "* a deck with every hook",
            ".lib /deck/dir/models/sky130.lib.spice ss",
            ".temp -40",
            ".param vdd=1.6 cl=5f",
            "V1 vdd 0 {vdd}",
            "X1 out in vdd vdd sky130_fd_pr__pfet_01v8 w=1 l=0.15",
            ".tran 10p 8n",
            ".end",
        ]
    );
}

#[test]
fn an_absolute_library_path_is_kept_and_an_unswept_hook_keeps_its_value() {
    let absolute = DECK.replace("models/sky130.lib.spice", "/pdk/sky130.lib.spice");
    let hooks = deck::hooks(&absolute, &job(".sweep lib=sky130.lib.spice:ff\n")).unwrap();
    let body = deck::body(
        &absolute,
        &hooks,
        &variant(Some("ff"), None, None, None),
        Path::new("/deck/dir"),
    );
    assert_eq!(lines(&body)[1], ".lib /pdk/sky130.lib.spice ff");
    assert_eq!(lines(&body)[2], ".temp 27");
    assert_eq!(lines(&body)[3], ".param vdd=1.8 cl=5f");
}

#[test]
fn the_process_deck_seeds_resets_runs_and_prints_its_results() {
    let hooks = hooks("* none\n");
    let deck = deck::process_deck(DECK, &hooks, &variant(None, None, None, Some(42)));
    let lines = lines(&deck);
    let control = lines.iter().position(|line| *line == ".control").unwrap();
    assert_eq!(
        &lines[control..],
        &[
            ".control",
            "setseed 42",
            "reset",
            "run",
            "meas tran vhigh MAX v(out) FROM=4n TO=5n",
            "meas tran vlow MIN v(out) FROM=4n TO=5n",
            "echo VARIANT 7 $&vhigh $&vlow",
            "quit",
            ".endc",
            ".end",
        ]
    );
    let deck = deck::process_deck(DECK, &hooks, &variant(None, None, None, None));
    assert!(!deck.contains("setseed"));
}

#[test]
fn a_deck_without_an_end_card_gets_its_control_block_appended() {
    let hooks = hooks("* none\n");
    let no_end = DECK.trim_end_matches(".end\n");
    let deck = deck::process_deck(no_end, &hooks, &variant(None, None, None, None));
    assert!(deck.trim_end().ends_with(".endc"));
    assert_eq!(deck.matches(".control").count(), 1);
}

#[test]
fn the_driver_sources_a_new_body_and_resets_between_identical_ones() {
    let hooks = hooks("* none\n");
    let entries = vec![
        DriverEntry::Source {
            variant: variant(None, None, None, None),
            path: PathBuf::from("/work/v0.cir"),
        },
        DriverEntry::Reset {
            variant: variant(None, None, None, Some(2)),
        },
        DriverEntry::Reset {
            variant: variant(None, None, None, None),
        },
    ];
    let driver = deck::driver(&entries, &hooks);
    assert_eq!(
        lines(&driver),
        vec![
            "* capsaicin-bench: every variant of the job in one ngspice process",
            ".control",
            "source /work/v0.cir",
            "reset",
            "run",
            "meas tran vhigh MAX v(out) FROM=4n TO=5n",
            "meas tran vlow MIN v(out) FROM=4n TO=5n",
            "echo VARIANT 7 $&vhigh $&vlow",
            "setseed 2",
            "reset",
            "run",
            "meas tran vhigh MAX v(out) FROM=4n TO=5n",
            "meas tran vlow MIN v(out) FROM=4n TO=5n",
            "echo VARIANT 7 $&vhigh $&vlow",
            "reset",
            "run",
            "meas tran vhigh MAX v(out) FROM=4n TO=5n",
            "meas tran vlow MIN v(out) FROM=4n TO=5n",
            "echo VARIANT 7 $&vhigh $&vlow",
            "quit",
            ".endc",
            ".end",
        ]
    );
}

#[test]
fn a_source_entry_seeds_its_first_run() {
    let hooks = hooks("* none\n");
    let entries = vec![DriverEntry::Source {
        variant: variant(None, None, None, Some(9)),
        path: PathBuf::from("/w/v.cir"),
    }];
    let driver = deck::driver(&entries, &hooks);
    assert!(driver.contains("\nsource /w/v.cir\nsetseed 9\nreset\nrun\n"));
}
