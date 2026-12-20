//! Hand-solved circuits.
//!
//! Every system here was written out by hand from the stamp table in
//! `docs/mna.md` before the code was run: the expected entries, the number of
//! nonzeros and, where the circuit is solved, the solution. Nothing in this
//! file is derived from the implementation.

use capsaicin::mna::{stamp, Ac, Assembly, Circuit, Complex, Matrix, Scalar};

/// A complex number from its parts, for the expected-entry tables.
fn c(re: f64, im: f64) -> Complex {
    Complex::new(re, im)
}

fn close<T: Scalar>(actual: T, expected: T, what: &str) {
    let (a, b) = (re(actual), re(expected));
    let (ai, bi) = (im(actual), im(expected));
    let tol = |x: f64, y: f64| (x - y).abs() <= 1e-12 * x.abs().max(y.abs()).max(1.0);
    assert!(
        tol(a, b) && tol(ai, bi),
        "{what}: got ({a}, {ai}), want ({b}, {bi})"
    );
}

fn re<T: Scalar>(x: T) -> f64 {
    x.real()
}

fn im<T: Scalar>(x: T) -> f64 {
    x.imag()
}

/// Asserts that `m` holds exactly `entries` in its matrix and `rhs` in its
/// right-hand side: every listed entry matches and the pattern has no other
/// nonzero position.
fn assert_system<T: Scalar>(
    m: &Matrix<T>,
    nonzeros: usize,
    entries: &[(usize, usize, T)],
    rhs: &[(usize, T)],
) {
    let n = m.dimension();
    assert_eq!(m.pattern().nonzeros(), nonzeros, "pattern size");
    for (row, col, value) in entries {
        close(m.get(*row, *col), *value, &format!("A[{row}][{col}]"));
    }
    for row in 0..n {
        for col in 0..n {
            let listed = entries.iter().any(|(r, c, _)| r == &row && c == &col);
            let present = m.pattern().slot(row as u32, col as u32).is_some();
            assert_eq!(
                listed, present,
                "entry A[{row}][{col}]: listed in the expected table = {listed}, present in the pattern = {present}"
            );
        }
    }
    for unknown in 0..n {
        let expected = rhs
            .iter()
            .find(|(k, _)| k == &unknown)
            .map_or(T::ZERO, |(_, v)| *v);
        close(m.rhs(unknown), expected, &format!("b[{unknown}]"));
    }
}

/// Solves the system with dense Gaussian elimination and partial pivoting.
/// The solver itself is another issue; this is only here to check the
/// assembled systems against hand-computed solutions.
fn solve<T: Scalar>(m: &Matrix<T>, magnitude: fn(T) -> f64, div: fn(T, T) -> T) -> Vec<T> {
    let n = m.dimension();
    let mut a = m.to_dense();
    let mut b: Vec<T> = (0..n).map(|k| m.rhs(k)).collect();
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&x, &y| magnitude(a[x][col]).total_cmp(&magnitude(a[y][col])))
            .unwrap();
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in col + 1..n {
            let factor = div(a[row][col], a[col][col]);
            for k in col..n {
                a[row][k] = a[row][k] - a[col][k] * factor;
            }
            b[row] = b[row] - b[col] * factor;
        }
    }
    let mut x = vec![T::ZERO; n];
    for row in (0..n).rev() {
        let mut sum = b[row];
        for k in row + 1..n {
            sum -= a[row][k] * x[k];
        }
        x[row] = div(sum, a[row][row]);
    }
    x
}

fn abs(x: f64) -> f64 {
    x.abs()
}

fn fdiv(x: f64, y: f64) -> f64 {
    x / y
}

fn cdiv(x: Complex, y: Complex) -> Complex {
    x * y.recip()
}

#[test]
fn voltage_divider_with_a_current_source() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "out", 1e3)
        .resistor("r2", "out", "0", 1e3)
        .current_source("i1", "0", "out", 1e-3);
    let assembly = circuit.assemble().unwrap();

    // Unknowns: 0 v(in), 1 v(out), 2 i(v1).
    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    assert_system(
        &m,
        6,
        &[
            (0, 0, 1e-3),
            (0, 1, -1e-3),
            (0, 2, 1.0),
            (1, 0, -1e-3),
            (1, 1, 2e-3),
            (2, 0, 1.0),
        ],
        &[(1, 1e-3), (2, 5.0)],
    );

    // KCL at out: (5 - v)/1k - v/1k + 1mA = 0, so v = 3 V; i(v1) = -(5 - 3)/1k.
    let x = solve(&m, abs, fdiv);
    for (got, want, what) in [
        (x[0], 5.0, "v(in)"),
        (x[1], 3.0, "v(out)"),
        (x[2], -2e-3, "i(v1)"),
    ] {
        close(got, want, what);
    }
}

#[test]
fn rc_low_pass_dc_open_and_ac_admittance() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.0, Ac::new(1.0, 0.0))
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-6);
    let assembly = circuit.assemble().unwrap();

    // Unknowns: 0 v(in), 1 v(out), 2 i(v1). The capacitor keeps its slot in
    // the pattern and writes zero into it at DC.
    let mut dc = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut dc);
    assert_system(
        &dc,
        6,
        &[
            (0, 0, 1e-3),
            (0, 1, -1e-3),
            (0, 2, 1.0),
            (1, 0, -1e-3),
            (1, 1, 1e-3),
            (2, 0, 1.0),
        ],
        &[],
    );
    let x = solve(&dc, abs, fdiv);
    close(x[1], 0.0, "v(out) at DC");

    // The same pattern carries complex values. At omega = 1 krad/s the
    // capacitor is j * 1e-3 S, so v(out)/v(in) = 1 / (1 + j) = (1 - j)/2.
    let mut ac = assembly.matrix::<Complex>();
    assert_eq!(ac.pattern(), dc.pattern());
    assembly.stamp_ac(1e3, &mut ac);
    assert_system(
        &ac,
        6,
        &[
            (0, 0, c(1e-3, 0.0)),
            (0, 1, c(-1e-3, 0.0)),
            (0, 2, c(1.0, 0.0)),
            (1, 0, c(-1e-3, 0.0)),
            (1, 1, c(1e-3, 1e-3)),
            (2, 0, c(1.0, 0.0)),
        ],
        &[(2, c(1.0, 0.0))],
    );
    let x = solve(&ac, Complex::magnitude, cdiv);
    close(x[0], c(1.0, 0.0), "v(in)");
    close(x[1], c(0.5, -0.5), "v(out)");
}

#[test]
fn coupled_inductors_are_shorts_at_dc_and_impedances_at_ac() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 10.0, Ac::new(1.0, 0.0))
        .inductor("l1", "in", "a", 1e-3)
        .inductor("l2", "0", "b", 2e-3)
        .coupling("k1", "l1", "l2", 0.5)
        .resistor("r1", "a", "0", 1.0)
        .resistor("r2", "b", "0", 2.0);
    let assembly = circuit.assemble().unwrap();

    // Unknowns: 0 v(in), 1 v(a), 2 v(b), 3 i(v1), 4 i(l1), 5 i(l2).
    assert_eq!(assembly.dimension(), 6);
    assert_eq!(assembly.node_count(), 3);
    assert_eq!(assembly.branch_count(), 3);

    // M = k sqrt(L1 L2) = 0.5 sqrt(2) mH.
    let mutual = 0.5 * (1e-3 * 2e-3f64).sqrt();

    let mut dc = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut dc);
    assert_system(
        &dc,
        14,
        &[
            (0, 3, 1.0),
            (0, 4, 1.0),
            (1, 1, 1.0),
            (1, 4, -1.0),
            (2, 2, 0.5),
            (2, 5, -1.0),
            (3, 0, 1.0),
            (4, 0, 1.0),
            (4, 1, -1.0),
            (4, 4, 0.0),
            (4, 5, 0.0),
            (5, 2, -1.0),
            (5, 4, 0.0),
            (5, 5, 0.0),
        ],
        &[(3, 10.0)],
    );
    // Both inductors are short circuits: a = 10 V, b = 0 V. The current
    // 10 A flows from in through l1 to a and down r1, so i(l1) = 10 A and
    // i(l2) = 0; v1 delivers it, and a source that delivers power has a
    // negative current: i(v1) = -10 A.
    let x = solve(&dc, abs, fdiv);
    for (got, want, what) in [
        (x[0], 10.0, "v(in)"),
        (x[1], 10.0, "v(a)"),
        (x[2], 0.0, "v(b)"),
        (x[3], -10.0, "i(v1)"),
        (x[4], 10.0, "i(l1)"),
        (x[5], 0.0, "i(l2)"),
    ] {
        close(got, want, what);
    }

    let mut ac = assembly.matrix::<Complex>();
    assembly.stamp_ac(1e6, &mut ac);
    assert_system(
        &ac,
        14,
        &[
            (0, 3, c(1.0, 0.0)),
            (0, 4, c(1.0, 0.0)),
            (1, 1, c(1.0, 0.0)),
            (1, 4, c(-1.0, 0.0)),
            (2, 2, c(0.5, 0.0)),
            (2, 5, c(-1.0, 0.0)),
            (3, 0, c(1.0, 0.0)),
            (4, 0, c(1.0, 0.0)),
            (4, 1, c(-1.0, 0.0)),
            (4, 4, c(0.0, -1e3)),
            (4, 5, c(0.0, -1e6 * mutual)),
            (5, 2, c(-1.0, 0.0)),
            (5, 4, c(0.0, -1e6 * mutual)),
            (5, 5, c(0.0, -2e3)),
        ],
        &[(3, c(1.0, 0.0))],
    );
}

#[test]
fn controlled_sources() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 2.0)
        .resistor("r1", "in", "s", 1e3)
        .voltage_source("vs", "s", "0", 0.0)
        .ccvs("h1", "h", "0", "vs", 10.0)
        .cccs("f1", "f", "0", "vs", 5.0)
        .vcvs("e1", "e", "0", "in", "0", 3.0)
        .vccs("g1", "g", "0", "in", "0", 2e-3)
        .resistor("rh", "h", "0", 5.0)
        .resistor("rf", "f", "0", 2.0)
        .resistor("re", "e", "0", 1.0)
        .resistor("rg", "g", "0", 10.0);
    let assembly = circuit.assemble().unwrap();

    // Unknowns: 0 v(in), 1 v(s), 2 v(h), 3 v(f), 4 v(e), 5 v(g),
    // 6 i(v1), 7 i(vs), 8 i(h1), 9 i(e1). The current sources and the
    // controlled current sources add no branch.
    assert_eq!(assembly.dimension(), 10);
    assert_eq!(assembly.branch_count(), 4);
    assert_eq!(assembly.unknown_name(0), "v(in)");
    assert_eq!(assembly.unknown_name(7), "i(vs)");
    assert_eq!(assembly.node_unknown("0"), None);
    assert_eq!(assembly.node_unknown("g"), Some(5));
    assert_eq!(assembly.branch_unknown("h1"), Some(8));

    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    assert_system(
        &m,
        20,
        &[
            (0, 0, 1e-3),
            (0, 1, -1e-3),
            (0, 6, 1.0),
            (1, 0, -1e-3),
            (1, 1, 1e-3),
            (1, 7, 1.0),
            (2, 2, 0.2),
            (2, 8, 1.0),
            (3, 3, 0.5),
            (3, 7, 5.0),
            (4, 4, 1.0),
            (4, 9, 1.0),
            (5, 0, 2e-3),
            (5, 5, 0.1),
            (6, 0, 1.0),
            (7, 1, 1.0),
            (8, 2, 1.0),
            (8, 7, -10.0),
            (9, 0, -3.0),
            (9, 4, 1.0),
        ],
        &[(6, 2.0)],
    );

    // i(vs) = (2 - 0)/1k = 2 mA. Then v(h) = 10 * 2 mA = 20 mV;
    // f1 drives 5 * 2 mA = 10 mA out of node f, so v(f) = -10 mA * 2 = -20 mV;
    // v(e) = 3 * 2 = 6 V; g1 draws 2 mA/V * 2 V = 4 mA out of g, so
    // v(g) = -4 mA * 10 = -40 mV.
    let x = solve(&m, abs, fdiv);
    for (got, want, what) in [
        (x[0], 2.0, "v(in)"),
        (x[1], 0.0, "v(s)"),
        (x[2], 0.02, "v(h)"),
        (x[3], -0.02, "v(f)"),
        (x[4], 6.0, "v(e)"),
        (x[5], -0.04, "v(g)"),
        (x[6], -2e-3, "i(v1)"),
        (x[7], 2e-3, "i(vs)"),
        (x[8], -4e-3, "i(h1)"),
        (x[9], -6.0, "i(e1)"),
    ] {
        close(got, want, what);
    }
}

#[test]
fn a_current_source_with_an_ac_spec_only_excites_the_ac_system() {
    let mut circuit = Circuit::new();
    circuit
        .current_source_ac("i1", "0", "out", 3.0, Ac::new(2.0, 90.0))
        .resistor("r1", "out", "0", 1e3);
    let assembly = circuit.assemble().unwrap();

    // One unknown, v(out); no branch.
    assert_eq!(assembly.dimension(), 1);
    let mut dc = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut dc);
    assert_system(&dc, 1, &[(0, 0, 1e-3)], &[(0, 3.0)]);
    let mut ac = assembly.matrix::<Complex>();
    assembly.stamp_ac(1e3, &mut ac);
    assert_system(&ac, 1, &[(0, 0, c(1e-3, 0.0))], &[(0, c(0.0, 2.0))]);
}

#[test]
fn a_dc_only_voltage_source_is_a_zero_volt_short_in_the_ac_system() {
    // 5 V DC bias, no AC spec, loaded by 1 kohm. Unknowns: 0 v(in), 1 i(v1).
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    assert_eq!(assembly.dimension(), 2);

    let mut dc = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut dc);
    assert_system(
        &dc,
        3,
        &[(0, 0, 1e-3), (0, 1, 1.0), (1, 0, 1.0)],
        &[(1, 5.0)],
    );

    // At AC the source is v(in) = 0: the branch row and the incidence
    // entries stay, the right-hand side is zero.
    let mut ac = assembly.matrix::<Complex>();
    assembly.stamp_ac(1e3, &mut ac);
    assert_system(
        &ac,
        3,
        &[
            (0, 0, c(1e-3, 0.0)),
            (0, 1, c(1.0, 0.0)),
            (1, 0, c(1.0, 0.0)),
        ],
        &[],
    );
    let x = solve(&ac, Complex::magnitude, cdiv);
    close(x[0], c(0.0, 0.0), "v(in)");
    close(x[1], c(0.0, 0.0), "i(v1)");
}

#[test]
fn a_resistor_with_both_ends_on_ground_writes_nothing() {
    let mut circuit = Circuit::new();
    circuit
        .resistor("r1", "0", "0", 1e3)
        .capacitor("c1", "0", "0", 1e-6);
    let assembly = circuit.assemble().unwrap();
    assert_eq!(assembly.dimension(), 0);
    assert_eq!(assembly.pattern().nonzeros(), 0);
    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    assert_system(&m, 0, &[], &[]);
}

#[test]
fn batched_stamps_write_many_instances_in_one_call() {
    // Four resistors and three inductors, written from arrays of values the
    // way a struct-of-arrays device block would.
    let mut circuit = Circuit::new();
    circuit
        .resistor("r1", "in", "out", 1.0)
        .resistor("r2", "out", "0", 2.0)
        .resistor("r3", "in", "0", 4.0)
        .resistor("r4", "out", "0", 8.0)
        .inductor("l1", "in", "0", 1.0)
        .inductor("l2", "out", "0", 2.0)
        .inductor("l3", "in", "out", 3.0);
    let assembly = circuit.assemble().unwrap();

    // Unknowns: 0 v(in), 1 v(out), 2 i(l1), 3 i(l2), 4 i(l3).
    let admittances = [10.0, 20.0, 30.0, 40.0];
    let impedances = [1.0, 2.0, 3.0];
    let history = [7.0, 8.0, 9.0];

    let mut batched = assembly.matrix::<f64>();
    stamp::admittances(&assembly.resistors.slots, &admittances, &mut batched);
    stamp::inductors(
        &assembly.inductors.slots,
        &impedances,
        &history,
        &mut batched,
    );

    let mut one_by_one = assembly.matrix::<f64>();
    for (slots, y) in assembly.resistors.slots.iter().zip(admittances) {
        slots.stamp(y, &mut one_by_one);
    }
    for ((slots, z), h) in assembly.inductors.slots.iter().zip(impedances).zip(history) {
        slots.stamp(z, h, &mut one_by_one);
    }

    // r1 (in, out): A[0,0] += 10, A[0,1] -= 10, A[1,0] -= 10, A[1,1] += 10.
    // r2, r4 (out, 0): A[1,1] += 20 + 40. r3 (in, 0): A[0,0] += 30.
    // l1 (in, 0): A[0,2] += 1, A[2,0] += 1, A[2,2] -= 1, b[2] = 7.
    // l2 (out, 0): A[1,3] += 1, A[3,1] += 1, A[3,3] -= 2, b[3] = 8.
    // l3 (in, out): A[0,4] += 1, A[1,4] -= 1, A[4,0] += 1, A[4,1] -= 1,
    //               A[4,4] -= 3, b[4] = 9.
    let expected: &[(usize, usize, f64)] = &[
        (0, 0, 40.0),
        (0, 1, -10.0),
        (0, 2, 1.0),
        (0, 4, 1.0),
        (1, 0, -10.0),
        (1, 1, 70.0),
        (1, 3, 1.0),
        (1, 4, -1.0),
        (2, 0, 1.0),
        (2, 2, -1.0),
        (3, 1, 1.0),
        (3, 3, -2.0),
        (4, 0, 1.0),
        (4, 1, -1.0),
        (4, 4, -3.0),
    ];
    assert_system(&batched, 15, expected, &[(2, 7.0), (3, 8.0), (4, 9.0)]);
    assert_system(&one_by_one, 15, expected, &[(2, 7.0), (3, 8.0), (4, 9.0)]);
}

#[test]
fn passive_circuits_have_a_structurally_symmetric_pattern() {
    let mut passive = Circuit::new();
    passive
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-9)
        .inductor("l1", "out", "mid", 1e-3)
        .coupling("k1", "l1", "l1", 1.0);
    assert!(
        passive.assemble().is_err(),
        "an inductor cannot couple to itself"
    );

    let mut passive = Circuit::new();
    passive
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-9)
        .inductor("l1", "out", "mid", 1e-3)
        .inductor("l2", "mid", "0", 1e-3)
        .coupling("k1", "l1", "l2", 0.9);
    let assembly = passive.assemble().unwrap();
    assert!(assembly.pattern().is_structurally_symmetric());

    let mut controlled = Circuit::new();
    controlled
        .voltage_source("v1", "in", "0", 1.0)
        .vccs("g1", "out", "0", "in", "0", 1e-3)
        .resistor("r1", "out", "0", 1e3);
    let assembly = controlled.assemble().unwrap();
    assert!(!assembly.pattern().is_structurally_symmetric());
}

#[test]
fn clear_then_restamp_reproduces_the_system() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "out", 1e3)
        .resistor("r2", "out", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    m.add(0, 123.0);
    m.clear();
    assembly.stamp_dc(&mut m);
    assert_system(
        &m,
        6,
        &[
            (0, 0, 1e-3),
            (0, 1, -1e-3),
            (0, 2, 1.0),
            (1, 0, -1e-3),
            (1, 1, 2e-3),
            (2, 0, 1.0),
        ],
        &[(2, 1.0)],
    );
}

/// A 3 V source from `x` to the ground, and two current-controlled
/// sources from `x` to the ground sensing its current, of gains `1e16`
/// and `-1e16`: all three write the entry `A[x][i(v)]`.
fn overlapping_incidence() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v", "x", "0", 3.0)
        .cccs("f2", "x", "0", "v", 1e16)
        .cccs("f3", "x", "0", "v", -1e16);
    circuit
}

/// The linear stamps written kind by kind in the order `stamp_dc` writes
/// them: the passives, the independent sources, then the controlled
/// sources.
fn stamped_in_the_dc_order<T: Scalar>(assembly: &Assembly, m: &mut Matrix<T>) {
    assembly.resistors.stamp_dc(m);
    assembly.capacitors.stamp_dc(m);
    assembly.inductors.stamp_dc(m);
    assembly.voltage_sources.stamp_dc(m);
    assembly.current_sources.stamp_dc(m);
    assembly.vcvss.stamp(m);
    assembly.vccss.stamp(m);
    assembly.ccvss.stamp(m);
    assembly.cccss.stamp(m);
}

/// The same stamps in the other order: the controlled sources before the
/// independent sources, each scaled.
fn stamped_controlled_first(assembly: &Assembly, source_scale: f64, m: &mut Matrix<f64>) {
    assembly.resistors.stamp_dc(m);
    assembly.capacitors.stamp_dc(m);
    assembly.inductors.stamp_dc(m);
    assembly.vcvss.stamp(m);
    assembly.vccss.stamp(m);
    assembly.ccvss.stamp(m);
    assembly.cccss.stamp(m);
    for (slots, &dc) in assembly
        .voltage_sources
        .slots
        .iter()
        .zip(&assembly.voltage_sources.dc)
    {
        slots.stamp(source_scale * dc, m);
    }
    for (slots, &dc) in assembly
        .current_sources
        .slots
        .iter()
        .zip(&assembly.current_sources.dc)
    {
        slots.stamp(source_scale * dc, m);
    }
}

/// Every linear element kind, with at least one instance on the ground
/// node. `v`, `f2` and `f3` are [`overlapping_incidence`], loaded by `rx`.
fn every_linear_kind() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "a", "0", 2e3)
        .capacitor("c1", "a", "0", 1e-6)
        .inductor("l1", "a", "b", 1e-3)
        .resistor("r3", "b", "0", 4e3)
        .inductor("l2", "0", "c", 2e-3)
        .coupling("k1", "l1", "l2", 0.5)
        .current_source("i1", "0", "c", 1e-3)
        .vcvs("e1", "e", "0", "a", "0", 3.0)
        .resistor("re", "e", "0", 1.0)
        .vccs("g1", "g", "0", "a", "0", 2e-3)
        .resistor("rg", "g", "0", 10.0)
        .ccvs("h1", "h", "0", "v1", 10.0)
        .resistor("rh", "h", "0", 5.0)
        .cccs("f1", "f", "0", "v1", 5.0)
        .resistor("rf", "f", "0", 2.0)
        .voltage_source("v", "x", "0", 3.0)
        .cccs("f2", "x", "0", "v", 1e16)
        .cccs("f3", "x", "0", "v", -1e16)
        .resistor("rx", "x", "0", 1e3);
    circuit
}

/// Holds a distinct nonzero value in every entry and every right-hand-side
/// unknown of `m`: `initial` of the slot, and of `1_000 +` the unknown.
fn occupy<T: Scalar>(assembly: &Assembly, m: &mut Matrix<T>, initial: impl Fn(usize) -> T) {
    for (_, _, slot) in assembly.pattern().entries() {
        m.add(slot, initial(slot as usize));
    }
    for unknown in 0..m.dimension() {
        m.add_rhs(unknown as u32, initial(1_000 + unknown));
    }
}

#[test]
fn an_incidence_written_before_opposite_gains_is_absorbed() {
    let assembly = overlapping_incidence().assemble().unwrap();

    // Unknowns: 0 v(x), 1 i(v); the two entries, in slot order, are
    // A[1][0] and A[0][1]. By the stamp table v writes A[0][1] += 1,
    // A[1][0] += 1 and b[1] += 3, f2 writes A[0][1] += 1e16 and f3
    // A[0][1] -= 1e16. stamp_dc writes the source first. An ulp at 1e16
    // is 2, so 1 + 1e16 rounds to 1e16, and the gains then leave zero.
    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    assert_system(&m, 2, &[(0, 1, 0.0), (1, 0, 1.0)], &[(1, 3.0)]);
    assert_eq!(m.get(0, 1), 0.0);

    // The gains first cancel to zero, and the incidence written after
    // them stays: the same three stamps in the other order.
    let mut other = assembly.matrix::<f64>();
    stamped_controlled_first(&assembly, 1.0, &mut other);
    assert_eq!(other.get(0, 1), 1.0);
    assert_eq!(other.get(1, 0), 1.0);
    assert_eq!(other.rhs(1), 3.0);

    // Over an occupied matrix the value the entry held comes back, but the
    // incidence written before the gains is absorbed with it: 4 + 1 + 1e16
    // falls halfway between its representable neighbours 1e16 + 4 and
    // 1e16 + 6 and rounds to the one with the even significand, and the
    // gains then leave 4 where 5 was meant.
    let mut m = assembly.matrix::<f64>();
    m.values_mut().copy_from_slice(&[-8.0, 4.0]);
    m.rhs_values_mut().copy_from_slice(&[0.25, 0.5]);
    assembly.stamp_dc(&mut m);
    assert_system(&m, 2, &[(0, 1, 4.0), (1, 0, -7.0)], &[(0, 0.25), (1, 3.5)]);
    let mut other = assembly.matrix::<f64>();
    other.values_mut().copy_from_slice(&[-8.0, 4.0]);
    stamped_controlled_first(&assembly, 1.0, &mut other);
    assert_eq!(other.get(0, 1), 5.0);

    // Only the real part takes the gains: (4 + j1) + 1 + 1e16 - 1e16 is
    // 4 + j1.
    let mut m = assembly.matrix::<Complex>();
    m.values_mut().copy_from_slice(&[c(-8.0, 2.0), c(4.0, 1.0)]);
    m.rhs_values_mut()
        .copy_from_slice(&[c(0.25, -0.5), c(0.5, -0.25)]);
    assembly.stamp_dc(&mut m);
    assert_system(
        &m,
        2,
        &[(0, 1, c(4.0, 1.0)), (1, 0, c(-7.0, 2.0))],
        &[(0, c(0.25, -0.5)), (1, c(3.5, -0.25))],
    );
}

#[test]
fn stamp_dc_adds_every_kind_to_an_occupied_matrix_in_a_fixed_order() {
    let assembly = every_linear_kind().assemble().unwrap();
    let x = assembly.node_unknown("x").unwrap() as usize;
    let i_v = assembly.branch_unknown("v").unwrap() as usize;
    let supply = assembly.node_unknown("in").unwrap() as usize;
    let slot =
        |row: usize, col: usize| assembly.pattern().slot(row as u32, col as u32).unwrap() as usize;
    // A coupling writes nothing at DC, so its entries keep what they hold.
    let coupling = assembly.couplings.slots[0];

    let real = |k: usize| 1.0 + 0.0625 * k as f64;
    let mut m = assembly.matrix::<f64>();
    let mut expected = assembly.matrix::<f64>();
    occupy(&assembly, &mut m, real);
    occupy(&assembly, &mut expected, real);
    assembly.stamp_dc(&mut m);
    stamped_in_the_dc_order(&assembly, &mut expected);
    assert_eq!(m.values(), expected.values());
    assert_eq!(m.rhs_values(), expected.rhs_values());
    assert_eq!(m.values()[coupling.ab as usize], real(coupling.ab as usize));
    close(
        m.get(supply, supply),
        real(slot(supply, supply)) + 1e-3,
        "A[in][in]",
    );
    close(m.rhs(i_v), real(1_000 + i_v) + 3.0, "b[i(v)]");
    // The other order keeps the incidence in the overlapping entry, so the
    // comparison tells the two orders apart.
    let mut other = assembly.matrix::<f64>();
    occupy(&assembly, &mut other, real);
    stamped_controlled_first(&assembly, 1.0, &mut other);
    assert_ne!(other.get(x, i_v), m.get(x, i_v));

    let imaginary = |k: usize| -0.5 - 0.03125 * k as f64;
    let initial = |k: usize| c(real(k), imaginary(k));
    let mut m = assembly.matrix::<Complex>();
    let mut expected = assembly.matrix::<Complex>();
    occupy(&assembly, &mut m, initial);
    occupy(&assembly, &mut expected, initial);
    assembly.stamp_dc(&mut m);
    stamped_in_the_dc_order(&assembly, &mut expected);
    assert_eq!(m.values(), expected.values());
    assert_eq!(m.rhs_values(), expected.rhs_values());
    assert_eq!(
        m.rhs(i_v),
        c(real(1_000 + i_v) + 3.0, imaginary(1_000 + i_v))
    );
}
