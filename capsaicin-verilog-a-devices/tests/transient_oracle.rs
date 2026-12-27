//! The transient current of the generated capacitor agrees with the
//! oracle.
//!
//! The deck in `tests/transient_decks` drives ngspice's built-in capacitor
//! of 1 pF, in parallel with the 1 GOhm that stands for the fixture's
//! `leak = 1n`, with a piecewise-linear voltage source, and the matching
//! `.expected` file holds what the pinned oracle (`tools/oracle/ngspice`,
//! ngspice-47) printed at its own time points: the time, the voltage of
//! `p` and the current of the source, with 15 digits, written by
//! `tests/transient_decks/update_expected.sh`. The test binds the smoke
//! capacitor as the deck's header says and runs it through
//! `ChargeHistory` over exactly those voltages at those times, under each
//! rule. The committed trace must include every PWL corner and reach the
//! deck's transient stop time.
//!
//! The conventions the deck reconciles:
//!
//! - **Current sign.** `i(v1)` is the current into the source's `p`
//!   terminal: a capacitor charging from the source gives a negative
//!   `i(v1)`, the negative of the current into the block's terminal `p`.
//!   The test compares `-i(v1)` with the block's current into `p`.
//! - **Time alignment.** The oracle prints its internal time points, and
//!   the block is driven with the oracle's own voltage at each of them:
//!   nothing is interpolated, and the only quantities compared are computed
//!   from the same `(time, voltage)` pairs. The oracle restarts at order
//!   one at every corner of the waveform, its breakpoints, and the path
//!   here calls `restart` after the point at each corner of the deck's
//!   `PWL`.
//! - **Charge.** The oracle exposes no charge of its built-in capacitor
//!   through `@c1[...]` (zero-length vectors, 2026-12-27), so the charge is
//!   held to the analytic `c v` in `tests/charge.rs`, and this test to the
//!   current.
//!
//! The committed tolerance is in the expected file's header, `reltol`
//! 1e-9 and `abstol` 1e-15 A. On the ramps the three rules are exact for
//! a charge that is linear in time, so the difference is rounding, and on
//! the plateaus it is the oracle's own: its solved node voltage differs
//! from the printed one in the twelfth digit, which the leak turns into a
//! current 5e-12 away. The largest margin measured (2026-12-27) is 6.4e-3
//! of the tolerance, under Gear-2, and 5.3e-4 under the other two.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin::newton::Block;
use capsaicin::transient::{ChargeHistory, Rule, Trial};
use capsaicin_verilog_a_devices::generated::smoke_capacitor::SmokeCapacitorInstance;
use capsaicin_verilog_a_devices::Argument;

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/transient_decks")
}

fn decks() -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(decks_dir())
        .expect("tests/transient_decks exists")
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

/// One point of the expected file: the time, the voltage of `p` and the
/// current of the source.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    time: f64,
    voltage: f64,
    current: f64,
}

/// The expected file of the deck: the tolerance, the names of the columns
/// and the points.
struct Expected {
    reltol: f64,
    abstol: f64,
    columns: Vec<String>,
    points: Vec<Point>,
}

fn expected(deck_path: &Path, deck: &Deck) -> Expected {
    let path = deck_path.with_extension("expected");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    let version = lines.next().unwrap();
    assert!(version.starts_with("# ngspice-"), "{}", path.display());
    let tolerance = lines
        .by_ref()
        .find(|l| l.starts_with("# tolerance:"))
        .unwrap_or_else(|| panic!("{}: no `# tolerance:` line", path.display()));
    let value = |name: &str| -> f64 {
        tolerance
            .split_whitespace()
            .find_map(|field| field.strip_prefix(&format!("{name}=")))
            .unwrap_or_else(|| panic!("{}: no {name} in {tolerance:?}", path.display()))
            .parse()
            .unwrap()
    };
    let columns = lines
        .by_ref()
        .find(|l| l.starts_with("# columns:"))
        .unwrap_or_else(|| panic!("{}: no `# columns:` line", path.display()));
    let columns: Vec<String> = columns
        .strip_prefix("# columns:")
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let points: Vec<Point> = text
        .lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .map(|l| {
            let fields: Vec<f64> = l
                .split_whitespace()
                .map(|field| field.parse().expect("a float"))
                .collect();
            assert_eq!(fields.len(), columns.len(), "{l:?}");
            Point {
                time: fields[0],
                voltage: fields[1],
                current: fields[2],
            }
        })
        .collect();
    let Some(first) = points.first() else {
        panic!("{}: no time points", path.display());
    };
    assert_eq!(first.time, 0.0, "{}: start time", path.display());
    assert!(
        points.windows(2).all(|w| w[0].time < w[1].time),
        "{}: times must increase",
        path.display()
    );
    let end = points.last().unwrap().time;
    assert!(
        same_time(end, deck.stop_time),
        "{}: last time {end:e} differs from the .tran stop time {:e}",
        path.display(),
        deck.stop_time
    );
    for &corner in &deck.breakpoints {
        assert!(
            points.iter().any(|point| same_time(point.time, corner)),
            "{}: missing PWL corner at {corner:e}",
            path.display()
        );
    }
    Expected {
        reltol: value("reltol"),
        abstol: value("abstol"),
        columns,
        points,
    }
}

/// The oracle prints its times to 15 digits, a rounding away from the deck's.
fn same_time(time: f64, deck_time: f64) -> bool {
    (time - deck_time).abs() <= 1e-9 * deck_time.abs().max(1.0e-30)
}

/// A number with a SPICE scale suffix, as the deck writes it.
fn spice_number(text: &str) -> f64 {
    let digits: String = text
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    let suffix = text[digits.len()..].trim();
    let scale = match suffix.chars().next() {
        None => 1.0,
        Some('t') => 1.0e12,
        Some('k') => 1.0e3,
        Some('m') => 1.0e-3,
        Some('u') => 1.0e-6,
        Some('n') => 1.0e-9,
        Some('p') => 1.0e-12,
        Some('f') => 1.0e-15,
        Some(other) => panic!("{text:?}: no scale suffix {other}"),
    };
    digits.parse::<f64>().unwrap() * scale
}

/// The header of the deck: the instances it binds, `c`, `leak` and the
/// temperature, from its `* smoke_capacitor:` line, the `PWL` breakpoints,
/// and the stop time of its `.tran` analysis.
struct Deck {
    instances: Vec<SmokeCapacitorInstance>,
    breakpoints: Vec<f64>,
    stop_time: f64,
}

fn deck(path: &Path) -> Deck {
    let text = fs::read_to_string(path).unwrap();
    let line = text
        .lines()
        .find_map(|l| l.strip_prefix("* smoke_capacitor:"))
        .unwrap_or_else(|| panic!("{}: no `* smoke_capacitor:` line", path.display()));
    let mut instances = Vec::new();
    for instance in line.split(',') {
        let fields: Vec<&str> = instance.split_whitespace().collect();
        let number = |name: &str| {
            fields
                .iter()
                .find_map(|field| field.strip_prefix(name))
                .map(spice_number)
                .unwrap_or_else(|| panic!("{}: no {name} in {instance:?}", path.display()))
        };
        let at = fields
            .iter()
            .position(|field| *field == "at")
            .unwrap_or_else(|| panic!("{}: no 'at' in {instance:?}", path.display()));
        let kelvin = fields[at + 1].parse().unwrap();
        assert_eq!(fields[at + 2], "K");
        instances.push(
            SmokeCapacitorInstance::bind(
                kelvin,
                &[
                    ("c", Argument::from(number("c="))),
                    ("leak", Argument::from(number("leak="))),
                ],
            )
            .unwrap(),
        );
    }
    let pwl = text
        .lines()
        .find_map(|l| {
            let start = l.find("PWL(")?;
            let end = l[start..].find(')')? + start;
            Some(l[start + 4..end].to_owned())
        })
        .unwrap_or_else(|| panic!("{}: no PWL source", path.display()));
    let fields: Vec<&str> = pwl.split_whitespace().collect();
    assert!(
        fields.len().is_multiple_of(2) && fields.len() >= 4,
        "{pwl:?}"
    );
    let breakpoints: Vec<f64> = fields.chunks(2).map(|pair| spice_number(pair[0])).collect();
    assert!(
        breakpoints.windows(2).all(|w| w[0] < w[1]),
        "{breakpoints:?}"
    );
    let stop_time = text
        .lines()
        .find_map(|line| {
            let mut fields = line.split_whitespace();
            if fields.next()?.eq_ignore_ascii_case(".tran") {
                fields.nth(1)
            } else {
                None
            }
        })
        .map(spice_number)
        .unwrap_or_else(|| panic!("{}: no .tran stop time", path.display()));
    assert!(
        stop_time.is_finite() && stop_time > 0.0,
        "{}",
        path.display()
    );
    Deck {
        instances,
        breakpoints,
        stop_time,
    }
}

#[test]
fn every_deck_has_an_expected_file_that_lists_what_it_observes() {
    let decks = decks();
    assert_eq!(
        decks.len(),
        1,
        "the one deck of this module's documentation"
    );
    for deck_path in &decks {
        let text = fs::read_to_string(deck_path).unwrap();
        let observe = text
            .lines()
            .find_map(|l| l.strip_prefix("* observe:"))
            .unwrap_or_else(|| panic!("{}: no `* observe:` line", deck_path.display()));
        let expected = expected(deck_path, &deck(deck_path));
        assert_eq!(
            expected.columns[1..],
            observe.split_whitespace().collect::<Vec<_>>()
        );
        assert_eq!(expected.columns[0], "time");
    }
}

/// The largest fraction of the tolerance any point reaches, under `rule`.
fn margin(deck_path: &Path, rule: Rule) -> f64 {
    let deck = deck(deck_path);
    let expected = expected(deck_path, &deck);
    let block =
        capsaicin_verilog_a_devices::generated::smoke_capacitor::SmokeCapacitor::from_instances(
            &deck.instances,
        )
        .unwrap();
    assert!(block.has_charge());
    let lanes = deck.instances.len();
    assert_eq!(lanes, 1, "the deck binds one instance");
    let mut history = ChargeHistory::new(block.terminals(), lanes, rule);
    let mut trial = Trial::new(block.terminals(), lanes);
    let mut worst = 0.0_f64;
    for point in &expected.points {
        let v = [point.voltage, 0.0];
        history.linearize(&block, point.time, &v, 0.0, &mut trial);
        assert!(trial.is_finite(0), "{rule:?} at {}", point.time);
        let ours = trial.current(0, 0);
        let oracle = -point.current;
        let bound = expected.reltol * oracle.abs() + expected.abstol;
        worst = worst.max((ours - oracle).abs() / bound);
        history.accept(&trial);
        // The oracle restarts at order one at a breakpoint, from the
        // point it landed on.
        if deck
            .breakpoints
            .iter()
            .any(|&corner| same_time(point.time, corner))
        {
            history.restart();
        }
    }
    worst
}

#[test]
fn the_transient_current_matches_the_oracle_under_every_rule() {
    for deck in decks() {
        for rule in [Rule::BackwardEuler, Rule::Trapezoidal, Rule::Gear2] {
            let margin = margin(&deck, rule);
            assert!(
                margin <= 1.0,
                "{} under {rule:?}: the current is {margin:.3} of the tolerance away",
                deck.display()
            );
            // The oracle's own error is far below its criterion here: a
            // tenth of the tolerance would be a real disagreement.
            assert!(
                margin <= 0.1,
                "{} under {rule:?}: {margin:.3}",
                deck.display()
            );
        }
    }
}

/// The current is the fixture's: `c` times the slope of the voltage on
/// every ramp and `leak v` always, within the oracle's own solution of
/// the node voltage, and `i(v1)` is its negative. Tolerance: the oracle's
/// current against the closed form within 1e-8 relative of the 1 mA of
/// the ramps.
#[test]
fn the_oracle_current_is_the_fixture_equation() {
    for deck_path in decks() {
        let expected = expected(&deck_path, &deck(&deck_path));
        let slope = 1.0 / 1.0e-9;
        for point in &expected.points {
            let oracle = -point.current;
            let t = point.time;
            // At a corner the oracle prints the current of the side the
            // step came from; its time is the corner's to a rounding.
            let below = |corner: f64| t < corner || same_time(t, corner);
            let ramp = if below(1.0e-9) || (below(3.0e-9) && !below(2.0e-9)) || !below(4.0e-9) {
                0.0
            } else if below(2.0e-9) {
                slope
            } else {
                -slope
            };
            let closed_form = 1.0e-12 * ramp + 1.0e-9 * point.voltage;
            let bound = 1.0e-8 * 1.0e-3 + 1.0e-9 * 1.0e-9;
            assert!(
                (oracle - closed_form).abs() <= bound,
                "{t:e}: {oracle:e} against {closed_form:e}"
            );
        }
    }
}

/// Re-derives the expected file from a live ngspice and checks that the
/// committed one still matches. Enabled with `CAPSAICIN_NGSPICE=/path/to/ngspice`;
/// the pinned oracle is `tools/oracle/ngspice` at the repository root.
#[test]
#[ignore = "needs ngspice; run with CAPSAICIN_NGSPICE set"]
fn committed_expected_files_match_a_live_ngspice() {
    let ngspice = PathBuf::from(
        std::env::var_os("CAPSAICIN_NGSPICE").expect("set CAPSAICIN_NGSPICE to a ngspice"),
    );
    let ngspice = if ngspice.is_relative() && ngspice.components().count() > 1 {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(ngspice)
    } else {
        ngspice
    };
    let work = std::env::temp_dir().join(format!(
        "capsaicin-va-transient-decks-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for entry in fs::read_dir(decks_dir()).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap();
        let name = name.to_string_lossy();
        if name.ends_with(".sp") || name.ends_with(".sh") {
            fs::copy(&path, work.join(name.as_ref())).unwrap();
        }
    }
    let script = work.join("update_expected.sh");
    let status = std::process::Command::new("bash")
        .arg(&script)
        .env("NGSPICE", &ngspice)
        .current_dir(&work)
        .status()
        .expect("run update_expected.sh");
    assert!(status.success(), "update_expected.sh failed");
    for deck in decks() {
        let name = deck.file_name().unwrap().to_string_lossy().into_owned();
        let name = name.replace(".sp", ".expected");
        let live = fs::read_to_string(work.join(&name)).unwrap();
        let committed = fs::read_to_string(deck.with_extension("expected")).unwrap();
        assert_eq!(live, committed, "{name}");
    }
    let _ = fs::remove_dir_all(&work);
}
