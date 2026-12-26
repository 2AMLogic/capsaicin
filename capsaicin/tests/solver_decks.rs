//! The deck reader of the solver benchmark, on the decks under
//! `corpus/decks/generic/`.
//!
//! `docs/solver.md` measures the DC operating-point matrix of every deck
//! there that assembles, with its dimension and its entry count, and names
//! each deck it leaves out with the stage that refused it. These tests hold
//! the document to the reader: a deck that starts to assemble, or stops,
//! fails here until the table or the list of exclusions is updated. One
//! deck's system is written out by hand from the stamp table in
//! `docs/mna.md`, as in `mna_hand_solved.rs`.
//!
//! The reader lives beside its bench in `benches/solver/deck.rs`, outside
//! the library, and the bench has no test harness of its own. This target
//! includes the module with a path attribute, so its tests stay under
//! `cargo test`.

#[path = "../benches/solver/deck.rs"]
mod deck;

use capsaicin::solver::left_looking::LeftLooking;
use capsaicin::solver::{Residual, SparseLu};
use std::path::{Path, PathBuf};

fn generic() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/decks/generic")
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(generic().join(format!("{name}.spice"))).expect("read deck")
}

fn close(actual: f64, expected: f64, what: &str) {
    let tol = |x: f64, y: f64| (x - y).abs() <= 1e-12 * x.abs().max(y.abs()).max(1.0);
    assert!(
        tol(actual, expected),
        "{what}: got {actual}, want {expected}"
    );
}

#[test]
fn every_deck_that_assembles_is_one_the_document_measures() {
    let (matrices, _) = deck::load_decks(&generic());
    let measured: Vec<_> = matrices
        .iter()
        .map(|m| (m.name.as_str(), m.pattern.n, m.pattern.nnz()))
        .collect();
    assert_eq!(
        measured,
        [
            ("lc-ladder-ac", 61, 180),
            ("opamp-macro-tran", 7, 17),
            ("rc-divider-op", 4, 9),
            ("rc-ladder-1000-tran-long", 1002, 3003),
            ("rc-ladder-40-tran", 42, 123),
            ("rc-ladder-ac", 22, 63),
            ("rc-step-tran", 3, 6),
            ("rlc-resonance-ac", 5, 12),
            ("rlc-ringdown-tran", 2, 4),
        ]
    );
}

#[test]
fn every_deck_left_out_is_refused_at_the_stage_the_document_names() {
    let (_, excluded) = deck::load_decks(&generic());
    let stage = |name: &str| {
        excluded
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.reason.split(':').next().unwrap_or_default().to_owned())
    };
    assert_eq!(
        stage("noise-rc-ac").as_deref(),
        Some("parser"),
        "the `.noise` card"
    );
    assert_eq!(
        excluded.len(),
        13,
        "the document names one deck and counts the rest"
    );
    let devices = excluded
        .iter()
        .filter(|e| e.reason.contains("outside the linear subset"))
        .count();
    assert_eq!(devices, 12, "the document's count of d/q/m/s decks");
    for e in &excluded {
        assert!(e.reason.starts_with("parser:"), "{}: {}", e.name, e.reason);
    }
}

#[test]
fn rc_divider_op_assembles_to_the_system_written_by_hand() {
    // V1 in 0 5; R1 in mid 10k; R2 mid out 10k; C1 out 0 1n.
    // Unknowns: v(in) = 0, v(mid) = 1, v(out) = 2, i(v1) = 3.
    let assembly = deck::assemble(&text_of("rc-divider-op")).unwrap();
    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    assert_eq!(m.dimension(), 4);
    assert_eq!(m.pattern().nonzeros(), 9);

    let g = 1.0 / 10e3;
    let entries = [
        (0, 0, g),
        (0, 1, -g),
        (0, 3, 1.0),
        (1, 0, -g),
        (1, 1, 2.0 * g),
        (1, 2, -g),
        (2, 1, -g),
        (2, 2, g),
        (3, 0, 1.0),
    ];
    for row in 0..4 {
        for col in 0..4 {
            let listed = entries.iter().find(|(r, c, _)| *r == row && *c == col);
            assert_eq!(
                m.pattern().slot(row as u32, col as u32).is_some(),
                listed.is_some(),
                "entry A[{row}][{col}]"
            );
            if let Some((_, _, value)) = listed {
                close(m.get(row, col), *value, &format!("A[{row}][{col}]"));
            }
        }
    }
    // C1 is an open circuit at DC: its only slot, A[2][2], is R2's.
    assert_eq!(m.rhs_values(), [0.0, 0.0, 0.0, 5.0]);

    // The reader hands the solvers that system, in their form.
    let read = deck::read_deck(&generic().join("rc-divider-op.spice")).unwrap();
    assert_eq!(read.name, "rc-divider-op");
    assert_eq!(read.pattern.col_ptr, m.pattern().column_ptr());
    assert_eq!(read.pattern.row_idx, m.pattern().rows());
    assert_eq!(read.values, m.values());

    // No current flows, so every node sits at the source voltage.
    let symbolic = LeftLooking::analyze(&read.pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &read.values).unwrap();
    let mut x = vec![0.0; 4];
    LeftLooking::solve(&mut numeric, m.rhs_values(), &mut x);
    for (k, want) in [5.0, 5.0, 5.0, 0.0].into_iter().enumerate() {
        close(x[k], want, &format!("x[{k}]"));
    }
    let residual = Residual::new(&read.pattern, &read.values, &x, m.rhs_values());
    assert!(residual.relative < 1e-14, "{}", residual.relative);
}

#[test]
fn the_reader_refuses_the_inductor_from_a_node_to_itself() {
    // `L1 n1 n1 1u`: the branch unknown of L1 has a zero row and a zero
    // column, so the DC matrix has no acceptable pivot at that column. A
    // zero row is a defect in the circuit, not a case for the solver, so the
    // reader refuses the deck. `lc-ladder-ac` carried such an inductor and
    // was refused with this message until #420 removed it; no deck of the
    // corpus holds one now, so the deck is written here.
    let path = std::env::temp_dir().join(format!(
        "capsaicin-solver-decks-self-connected-{}.spice",
        std::process::id()
    ));
    std::fs::write(
        &path,
        "V1 in 0 AC 1\nRs in n1 50\nL1 n1 n1 1u\nRl n1 0 50\n.ac lin 1 100k 30meg\n",
    )
    .unwrap();
    let err = deck::read_deck(&path).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(err, "factorization: singular at column 1");
}

#[test]
fn implicit_waveform_bias_and_written_zero_are_distinct() {
    let assembly = deck::assemble(
        "bias\nV1 a 0 PULSE(2 3)\nV2 b 0 DC 0 PULSE(2 3)\nI1 0 a PULSE(1m 2m)\n.op\n",
    )
    .unwrap();
    assert_eq!(assembly.voltage_sources.dc, [2.0, 0.0]);
    assert_eq!(assembly.current_sources.dc, [1e-3]);
}
