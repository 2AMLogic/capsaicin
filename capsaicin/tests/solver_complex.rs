//! The in-house solver on complex values: hand-computed systems, the cases
//! that exercise the pivot rule, and random sparse systems against a dense
//! complex elimination.

use capsaicin::mna::Complex;
use capsaicin::solver::left_looking::{ComplexLeftLooking, LeftLooking};
use capsaicin::solver::{FactorizeError, Pattern, SparseLu};

/// The relative residual `‖b − A x‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞)` the random
/// systems are held to.
const RESIDUAL_BOUND: f64 = 1e-13;

/// The pattern and values of the dense positions of `entries`.
fn system(n: usize, entries: &[(u32, u32, Complex)]) -> (Pattern, Vec<Complex>) {
    let positions: Vec<(u32, u32, f64)> = entries.iter().map(|&(r, c, _)| (r, c, 0.0)).collect();
    let (pattern, _) = Pattern::from_triplets(n, &positions);
    let mut values = vec![Complex::ZERO; pattern.nnz()];
    for &(row, col, value) in entries {
        let start = pattern.col_ptr[col as usize] as usize;
        let end = pattern.col_ptr[col as usize + 1] as usize;
        let slot = start
            + pattern.row_idx[start..end]
                .iter()
                .position(|&r| r == row)
                .unwrap();
        values[slot] += value;
    }
    (pattern, values)
}

fn c(re: f64, im: f64) -> Complex {
    Complex::new(re, im)
}

fn solve(pattern: &Pattern, values: &[Complex], rhs: &[Complex]) -> Vec<Complex> {
    let symbolic = ComplexLeftLooking::analyze(pattern).unwrap();
    let mut numeric = ComplexLeftLooking::factor(&symbolic, values).unwrap();
    let mut x = vec![Complex::ZERO; rhs.len()];
    ComplexLeftLooking::solve(&mut numeric, rhs, &mut x);
    // The refactorization of the same values gives the same solution.
    ComplexLeftLooking::refactor(&symbolic, &mut numeric, values).unwrap();
    let mut again = vec![Complex::ZERO; rhs.len()];
    ComplexLeftLooking::solve(&mut numeric, rhs, &mut again);
    assert_eq!(x, again);
    x
}

fn assert_close(actual: &[Complex], expected: &[Complex]) {
    for (k, (&a, &e)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (a - e).magnitude() <= 1e-14 * e.magnitude().max(1.0),
            "x[{k}] = {a:?}, expected {e:?}"
        );
    }
}

#[test]
fn hand_computed_two_by_two() {
    // [[1+j, 1], [1, 1-j]], of determinant 1, with x = [1, j]:
    // (1+j) + j = 1+2j, and 1 + (1-j) j = 2+j.
    let (pattern, values) = system(
        2,
        &[
            (0, 0, c(1.0, 1.0)),
            (0, 1, c(1.0, 0.0)),
            (1, 0, c(1.0, 0.0)),
            (1, 1, c(1.0, -1.0)),
        ],
    );
    let x = solve(&pattern, &values, &[c(1.0, 2.0), c(2.0, 1.0)]);
    assert_close(&x, &[c(1.0, 0.0), c(0.0, 1.0)]);
}

#[test]
fn purely_imaginary_diagonal() {
    // [[2j, 1], [0, -4j]] x = [2j·(1+j) + 3, -4j·3] has x = [1+j, 3].
    let (pattern, values) = system(
        2,
        &[
            (0, 0, c(0.0, 2.0)),
            (0, 1, c(1.0, 0.0)),
            (1, 1, c(0.0, -4.0)),
        ],
    );
    let x = solve(&pattern, &values, &[c(1.0, 2.0), c(0.0, -12.0)]);
    assert_close(&x, &[c(1.0, 1.0), c(3.0, 0.0)]);

    // A coupled block whose diagonal is imaginary throughout keeps it: the
    // modulus, not the real part, is what the pivot rule compares.
    let (pattern, values) = system(
        2,
        &[
            (0, 0, c(0.0, 1.0)),
            (0, 1, c(1.0, 0.0)),
            (1, 0, c(1.0, 0.0)),
            (1, 1, c(0.0, 1.0)),
        ],
    );
    // x = [1, 2]: [j + 2, 1 + 2j].
    let x = solve(&pattern, &values, &[c(2.0, 1.0), c(1.0, 2.0)]);
    assert_close(&x, &[c(1.0, 0.0), c(2.0, 0.0)]);
    let symbolic = ComplexLeftLooking::analyze(&pattern).unwrap();
    let numeric = ComplexLeftLooking::factor(&symbolic, &values).unwrap();
    assert!(!numeric.quality().needs_refactor());
}

#[test]
fn row_exchange() {
    // The diagonal is zero in value, so the pivot is the other row.
    let (pattern, values) = system(
        2,
        &[
            (0, 0, Complex::ZERO),
            (0, 1, c(0.0, 2.0)),
            (1, 0, c(3.0, 0.0)),
            (1, 1, Complex::ZERO),
        ],
    );
    let x = solve(&pattern, &values, &[c(0.0, 2.0), c(3.0, 3.0)]);
    assert_close(&x, &[c(1.0, 1.0), c(1.0, 0.0)]);
}

#[test]
fn singular_is_reported() {
    // The second row is j times the first, exactly.
    let (pattern, values) = system(
        2,
        &[
            (0, 0, c(1.0, 0.0)),
            (0, 1, c(0.0, 1.0)),
            (1, 0, c(0.0, 1.0)),
            (1, 1, c(-1.0, 0.0)),
        ],
    );
    let symbolic = ComplexLeftLooking::analyze(&pattern).unwrap();
    assert_eq!(
        ComplexLeftLooking::factor(&symbolic, &values).err(),
        Some(FactorizeError::Singular { column: 1 })
    );
    let regular = [values[0], values[1], values[2], c(2.0, 0.0)];
    let mut numeric = ComplexLeftLooking::factor(&symbolic, &regular).unwrap();
    assert_eq!(
        ComplexLeftLooking::refactor(&symbolic, &mut numeric, &values),
        Err(FactorizeError::Singular { column: 1 })
    );
}

#[test]
fn symbolic_analysis_is_the_one_of_the_real_solver() {
    let (pattern, _) = random(40, 7);
    assert_eq!(
        ComplexLeftLooking::analyze(&pattern).unwrap(),
        LeftLooking::analyze(&pattern).unwrap()
    );
}

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn uniform(state: &mut u64) -> f64 {
    (xorshift(state) >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// A sparse matrix with a nonzero diagonal and about three further entries a
/// column, each of a magnitude spanning six decades.
fn random(n: usize, seed: u64) -> (Pattern, Vec<Complex>) {
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ (seed + 1);
    let value = |state: &mut u64| {
        let scale = 10f64.powi((xorshift(state) % 7) as i32 - 3);
        c(uniform(state) * scale, uniform(state) * scale)
    };
    let mut entries = Vec::new();
    for col in 0..n as u32 {
        entries.push((col, col, value(&mut state)));
        for _ in 0..3 {
            let row = (xorshift(&mut state) % n as u64) as u32;
            entries.push((row, col, value(&mut state)));
        }
    }
    system(n, &entries)
}

/// Gaussian elimination with partial pivoting on the dense matrix.
fn dense_solve(pattern: &Pattern, values: &[Complex], rhs: &[Complex]) -> Vec<Complex> {
    let n = pattern.n;
    let mut a = vec![vec![Complex::ZERO; n + 1]; n];
    for col in 0..n {
        for t in pattern.col_ptr[col] as usize..pattern.col_ptr[col + 1] as usize {
            a[pattern.row_idx[t] as usize][col] = values[t];
        }
    }
    for (row, &b) in a.iter_mut().zip(rhs) {
        row[n] = b;
    }
    for k in 0..n {
        let pivot = (k..n)
            .max_by(|&i, &j| a[i][k].magnitude().total_cmp(&a[j][k].magnitude()))
            .unwrap();
        a.swap(k, pivot);
        let (upper, lower) = a.split_at_mut(k + 1);
        for row in lower {
            let factor = row[k] / upper[k][k];
            for (entry, &above) in row[k..].iter_mut().zip(&upper[k][k..]) {
                *entry -= factor * above;
            }
        }
    }
    let mut x = vec![Complex::ZERO; n];
    for k in (0..n).rev() {
        let mut sum = a[k][n];
        for j in k + 1..n {
            sum -= a[k][j] * x[j];
        }
        x[k] = sum / a[k][k];
    }
    x
}

fn relative_residual(pattern: &Pattern, values: &[Complex], x: &[Complex], b: &[Complex]) -> f64 {
    let mut residual = b.to_vec();
    let mut row_sum = vec![0.0; pattern.n];
    for (col, &xc) in x.iter().enumerate() {
        for t in pattern.col_ptr[col] as usize..pattern.col_ptr[col + 1] as usize {
            let row = pattern.row_idx[t] as usize;
            residual[row] -= values[t] * xc;
            row_sum[row] += values[t].magnitude();
        }
    }
    let max = |v: &[Complex]| v.iter().fold(0.0, |m, z| f64::max(m, z.magnitude()));
    let a_norm = row_sum.into_iter().fold(0.0, f64::max);
    max(&residual) / (a_norm * max(x) + max(b))
}

#[test]
fn random_sparse_systems_agree_with_dense_elimination() {
    for seed in 0..200 {
        let n = 2 + seed as usize % 59;
        let (pattern, values) = random(n, seed);
        let mut state = seed + 11;
        let rhs: Vec<Complex> = (0..n)
            .map(|_| c(uniform(&mut state), uniform(&mut state)))
            .collect();
        let x = solve(&pattern, &values, &rhs);
        let dense = dense_solve(&pattern, &values, &rhs);
        let sparse_residual = relative_residual(&pattern, &values, &x, &rhs);
        let dense_residual = relative_residual(&pattern, &values, &dense, &rhs);
        assert!(
            sparse_residual < RESIDUAL_BOUND && dense_residual < RESIDUAL_BOUND,
            "seed {seed}: residual {sparse_residual:e}, dense {dense_residual:e}"
        );
        let norm = dense.iter().fold(0.0, |m, z| f64::max(m, z.magnitude()));
        for (a, d) in x.iter().zip(&dense) {
            // The difference of two solutions with small residuals is bounded
            // by the condition number, which these matrices keep below 1e7.
            assert!((*a - *d).magnitude() <= 1e-6 * norm, "seed {seed}");
        }
    }
}
