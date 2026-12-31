//! Operating points of BSIM4 circuits agree with the oracle: the batched
//! evaluator as [`MosfetBlock`], driven by the Newton iteration.
//!
//! Each deck in `tests/newton_bsim4_decks` holds resistors, voltage
//! sources and MOSFETs on their own `.model` cards. This test reads the
//! circuit from the deck, so the deck is its only description, puts every
//! MOSFET of it in one block, and compares what the deck observes with
//! what ngspice-47 printed for it. The committed tolerance and the policy
//! are those of `tests/newton_oracle.rs` (`tests/oracle_check`): the
//! oracle's default convergence criterion, and no more than a tenth of it.
//!
//! The device quantities themselves, on the PDK cards too, are held by
//! `tests/bsim4_oracle.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use capsaicin::ac::AcAnalysis;
use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Params, Polarity};
use capsaicin::mna::{Assembly, Circuit};
use capsaicin::newton::{OperatingPoint, Options};

mod oracle_check;
use oracle_check::{check_expected_file, check_operating_point};

mod rederive;
use rederive::rederive;

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/newton_bsim4_decks")
}

fn decks() -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(decks_dir())
        .expect("tests/newton_bsim4_decks exists")
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

fn number(text: &str) -> f64 {
    text.parse()
        .unwrap_or_else(|e| panic!("{text:?} is not a plain number: {e}"))
}

fn assignment(field: &str) -> (&str, f64) {
    let (name, value) = field.split_once('=').expect("name=value");
    (name, number(value))
}

/// The assembly of a deck and the block of its MOSFETs, with the circuit
/// instance of each lane.
fn build(deck: &Path) -> (Assembly, MosfetBlock, Vec<usize>) {
    let text = fs::read_to_string(deck).unwrap();
    let lines: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| !l.starts_with('*'))
        .map(|l| l.split_whitespace().collect())
        .collect();
    let cards: Vec<(&str, Dc)> = lines
        .iter()
        .filter(|f| f[0] == ".model")
        .map(|f| {
            let polarity = match f[2] {
                "nmos" => Polarity::Nmos,
                "pmos" => Polarity::Pmos,
                other => panic!("model type {other}"),
            };
            let mut params = Params::with_polarity(polarity);
            for field in &f[3..] {
                let (name, value) = assignment(field);
                if name != "level" {
                    assert!(params.set(name, value), "{name}");
                }
            }
            (f[1], Dc::new(params, polarity, 27.0))
        })
        .collect();

    let mut circuit = Circuit::new();
    let mut mosfets = Vec::new();
    for f in &lines {
        match f[0].as_bytes()[0] {
            b'v' => {
                circuit.voltage_source(f[0], f[1], f[2], number(f[3]));
            }
            b'r' => {
                circuit.resistor(f[0], f[1], f[2], number(f[3]));
            }
            b'm' => {
                let card = &cards.iter().find(|(name, _)| *name == f[5]).unwrap().1;
                let mut instance = Instance::default();
                for field in &f[6..] {
                    let (name, value) = assignment(field);
                    assert!(instance.set(name, value), "{name}");
                }
                mosfets.push((f[0], [f[1], f[2], f[3], f[4]], card, instance));
            }
            b'.' => {}
            _ => panic!("{}: unread line {f:?}", deck.display()),
        }
    }
    let block = MosfetBlock::new(mosfets.iter().map(|(_, _, card, inst)| (*card, inst))).unwrap();
    for (lane, &(name, ports, ..)) in mosfets.iter().enumerate() {
        circuit.nonlinear(name, block.connections(lane, ports, name));
    }
    let assembly = circuit.assemble().unwrap();
    let instances = mosfets
        .iter()
        .map(|(name, ..)| assembly.nonlinear.find(name).unwrap())
        .collect();
    (assembly, block, instances)
}

#[test]
fn every_deck_has_an_expected_file_that_lists_what_it_observes() {
    let decks = decks();
    assert!(decks.len() >= 6);
    for deck in &decks {
        check_expected_file(deck);
    }
}

#[test]
fn operating_points_match_the_oracle() {
    compare_decks(&Options::default());
}

#[test]
fn operating_points_solved_to_tight_tolerances_match_the_oracle() {
    compare_decks(&Options {
        reltol: 1e-9,
        abstol: 1e-14,
        vntol: 1e-12,
        ..Options::default()
    });
}

fn compare_decks(options: &Options) {
    for deck in decks() {
        let (assembly, block, instances) = build(&deck);
        let mut op = OperatingPoint::new(&assembly, options);
        op.block(&block, &instances).unwrap();
        let path = op
            .solve()
            .unwrap_or_else(|e| panic!("{}: {e}", deck.display()));
        println!("{}: {path:?}", deck.display());
        check_operating_point(&deck, &op);
    }
}

/// The block has no charges, and says so by failing the analysis that would
/// need them.
#[test]
fn an_ac_analysis_refuses_the_block() {
    let (assembly, block, instances) = build(&decks_dir().join("amplifiers.sp"));
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&block, &instances).unwrap();
    op.solve().unwrap();
    let mut ac = AcAnalysis::around(&op).unwrap();
    assert!(ac.sweep(&[1e3]).is_err());
}

/// Re-derives the expected values from a live ngspice and checks that the
/// committed files still match. Enabled with `CAPSAICIN_NGSPICE=/path/to/ngspice`;
/// the pinned oracle is `tools/oracle/ngspice`.
#[test]
#[ignore = "needs ngspice; run with CAPSAICIN_NGSPICE set"]
fn committed_expected_files_match_a_live_ngspice() {
    let work = rederive(&decks_dir(), "capsaicin-newton-bsim4-decks");
    for deck in decks() {
        let live = work.join(deck.file_name().unwrap());
        assert_eq!(
            fs::read_to_string(live.with_extension("expected")).unwrap(),
            fs::read_to_string(deck.with_extension("expected")).unwrap(),
            "{}",
            deck.display()
        );
    }
    let _ = fs::remove_dir_all(&work);
}
