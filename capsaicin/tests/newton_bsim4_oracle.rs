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
use capsaicin::newton::{Block, Charges, OperatingPoint, Options};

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

/// The capacitances of the block are the derivatives of its charges, and
/// the charges of an instance sum to zero. `tests/circuit_oracle.rs` holds
/// what they do in a circuit to the oracle.
#[test]
fn the_charges_of_the_block_are_conserved_and_differentiate_to_its_capacitances() {
    for (polarity, sign) in [(Polarity::Nmos, 1.0), (Polarity::Pmos, -1.0)] {
        let card = charge_card(polarity, &[]);
        let instance = Instance::default();
        let block = MosfetBlock::new([(&card, &instance)]).unwrap();
        let terminals = block.terminals();
        let at = |v: &[f64]| {
            let mut out = Charges::new(terminals, 1);
            block.evaluate_charge(v, &mut out);
            assert!(out.is_finite(0));
            out
        };
        // Drain, gate, source, bulk and the internal drain and source, which
        // this card shorts to the ports, away from every kink of the model.
        let v = [0.7, 0.9, 0.1, -0.2, 0.7, 0.1].map(|v| sign * v);
        let here = at(&v);
        let total: f64 = (0..terminals).map(|t| here.charge(t, 0)).sum();
        assert!(total.abs() < 1e-25, "{total}");
        assert!(here.charge(1, 0).abs() > 1e-17);
        for column in 0..terminals {
            let step = 1e-6;
            let (mut above, mut below) = (v, v);
            above[column] += step;
            below[column] -= step;
            let (above, below) = (at(&above), at(&below));
            for row in 0..terminals {
                let slope = (above.charge(row, 0) - below.charge(row, 0)) / (2.0 * step);
                let capacitance = here.capacitance(row, column, 0);
                assert!(
                    (slope - capacitance).abs() < 1e-20,
                    "{polarity:?} {row} {column}: {capacitance} against {slope}"
                );
            }
        }
    }
}

/// A charge model the block does not have is reported as charges that are
/// not numbers, so that an analysis that needs them fails.
#[test]
fn an_ac_analysis_refuses_a_charge_model_the_block_lacks() {
    for extra in [("capmod", 0.0), ("rgatemod", 1.0)] {
        let card = charge_card(Polarity::Nmos, &[extra]);
        let block = MosfetBlock::new([(&card, &Instance::default())]).unwrap();
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("vdd", "d", "0", 1.0)
            .nonlinear("m1", block.connections(0, ["d", "d", "0", "0"], "m1"));
        let assembly = circuit.assemble().unwrap();
        let mut op = OperatingPoint::new(&assembly, &Options::default());
        op.block(&block, &[0]).unwrap();
        op.solve().unwrap();
        let mut ac = AcAnalysis::around(&op).unwrap();
        assert!(ac.sweep(&[1e3]).is_err(), "{extra:?}");
    }
}

fn charge_card(polarity: Polarity, extra: &[(&str, f64)]) -> Dc {
    let mut params = Params::with_polarity(polarity);
    for &(name, value) in [("toxe", 4.0e-9), ("u0", 0.04), ("cjs", 1.0e-3)]
        .iter()
        .chain(extra)
    {
        assert!(params.set(name, value), "{name}");
    }
    Dc::new(params, polarity, 27.0)
}

#[test]
fn an_ac_analysis_takes_the_charges_of_the_block() {
    let (assembly, block, instances) = build(&decks_dir().join("amplifiers.sp"));
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&block, &instances).unwrap();
    op.solve().unwrap();
    let mut ac = AcAnalysis::around(&op).unwrap();
    assert!(ac.sweep(&[1e3]).is_ok());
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
