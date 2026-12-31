use super::btf::BlockTriangular;
#[cfg(feature = "faer")]
use super::faer_lu::FaerLu;
use super::left_looking::{LeftLooking, PIVOT_THRESHOLD};
use super::{AnalyzeError, FactorizeError, Pattern, Residual, SparseLu};
use crate::mna::{Matrix, Pattern as MnaPattern};
use crate::newton::{DenseLu, LinearSolver};
use std::sync::Arc;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A random matrix with every diagonal entry present, off-diagonal entries
/// in every column, and magnitudes spread over fourteen decades, so that a
/// solver has to pivot.
fn random_matrix(rng: &mut Rng, n: usize, extra: usize) -> Vec<(u32, u32, f64)> {
    let mut entries = Vec::new();
    for c in 0..n as u32 {
        let value = |rng: &mut Rng| {
            let mag = 10f64.powf(-7.0 + 14.0 * rng.unit());
            if rng.unit() < 0.5 {
                -mag
            } else {
                mag
            }
        };
        entries.push((c, c, value(rng)));
        for _ in 0..extra {
            entries.push((rng.next() as u32 % n as u32, c, value(rng)));
        }
    }
    entries
}

fn to_dense(n: usize, entries: &[(u32, u32, f64)]) -> Vec<f64> {
    let mut a = vec![0.0; n * n];
    for &(r, c, v) in entries {
        a[r as usize * n + c as usize] += v;
    }
    a
}

/// Solves `A x = b` for a row-major `n × n` matrix `a` with Newton's
/// [`DenseLu`], the reference the sparse solvers are tested against;
/// `None` when `a` is singular. `b` has `n` entries.
///
/// The matrix is assembled over a full MNA pattern rather than through
/// [`Pattern::from_triplets`], so a fault in the triplet accumulation
/// cannot reach the reference the sparse path is compared with.
fn lu_solve(a: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let pattern = Arc::new(MnaPattern::from_entries(
        n,
        (0..n as u32).flat_map(|row| (0..n as u32).map(move |col| (row, col))),
    ));
    let mut matrix = Matrix::<f64>::zeros(Arc::clone(&pattern));
    for row in 0..n {
        for col in 0..n {
            let slot = pattern.slot(row as u32, col as u32).unwrap();
            matrix.values_mut()[slot as usize] = a[row * n + col];
        }
    }
    let mut x = vec![0.0; n];
    DenseLu::new(n).solve(&matrix, b, &mut x).ok()?;
    Some(x)
}

#[test]
fn dense_reference_solves_a_pivoted_system() {
    let a = [0.0, 1.0, 1.0, 0.0];
    let x = lu_solve(&a, &[3.0, 7.0]).unwrap();
    assert_eq!(x, vec![7.0, 3.0]);
}

#[test]
fn dense_reference_returns_none_for_a_singular_matrix() {
    assert_eq!(lu_solve(&[1.0, 2.0, 2.0, 4.0], &[1.0, 1.0]), None);
}

fn check_matches_dense<S: SparseLu<Value = f64>>(name: &str) {
    let sizes = [1, 2, 3, 5, 8, 13, 21, 34, 55];
    for (i, &n) in sizes.iter().enumerate() {
        for seed in 0..3 {
            let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ ((i as u64 + 1) * 1000 + seed));
            let entries = random_matrix(&mut rng, n, 2 + seed as usize);
            let (pattern, values) = Pattern::from_triplets(n, &entries);
            let rhs: Vec<f64> = (0..n).map(|_| rng.unit() * 2.0 - 1.0).collect();
            let expected = lu_solve(&to_dense(n, &entries), &rhs).unwrap();
            let symbolic = S::analyze(&pattern).unwrap();
            let mut numeric = S::factor(&symbolic, &values).unwrap();
            let mut x = vec![0.0; n];
            S::solve(&mut numeric, &rhs, &mut x);
            let err = x
                .iter()
                .zip(&expected)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            let scale = expected.iter().fold(0.0f64, |m, v| f64::max(m, v.abs()));
            assert!(
                err <= 1e-9 * scale.max(1.0),
                "{name}: n = {n}, seed = {seed}: error {err}, scale {scale}"
            );
            let residual = Residual::new(&pattern, &values, &x, &rhs);
            assert!(residual.relative < 1e-12, "{name}: residual {residual:?}");
        }
    }
}

fn check_batch_matches_scalar<S: SparseLu<Value = f64>>(name: &str) {
    let n = 40;
    let mut rng = Rng(0x1234_5678_9abc_def0);
    let entries = random_matrix(&mut rng, n, 4);
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let sets: Vec<Vec<f64>> = (0..7)
        .map(|_| {
            values
                .iter()
                .map(|v| v * (0.5 + rng.unit()))
                .collect::<Vec<f64>>()
        })
        .collect();
    let rhss: Vec<Vec<f64>> = (0..7)
        .map(|_| (0..n).map(|_| rng.unit() * 2.0 - 1.0).collect())
        .collect();
    let symbolic = S::analyze(&pattern).unwrap();

    let mut numerics = S::factor_batch(&symbolic, sets.iter().map(|v| v.as_slice())).unwrap();
    let mut batch = vec![Vec::new(); 7];
    S::solve_batch(&mut numerics, rhss.iter().map(|r| r.as_slice()), &mut batch);
    for (i, ((values, rhs), x)) in sets.iter().zip(&rhss).zip(&batch).enumerate() {
        let mut numeric = S::factor(&symbolic, values).unwrap();
        let mut scalar = vec![0.0; n];
        S::solve(&mut numeric, rhs, &mut scalar);
        assert_eq!(x.len(), n);
        assert!(
            *x == scalar,
            "{name}: batch {i} differs from the scalar solve"
        );
    }

    S::refactor_batch(
        &symbolic,
        &mut numerics,
        sets.iter().rev().map(|v| v.as_slice()),
    )
    .unwrap();
    for (i, ((values, rhs), numeric)) in sets.iter().rev().zip(&rhss).zip(&mut numerics).enumerate()
    {
        let mut x = vec![0.0; n];
        S::solve(numeric, rhs, &mut x);
        let fresh = Residual::new(&pattern, values, &x, rhs);
        assert!(
            fresh.relative < 1e-12,
            "{name}: batch {i}: residual {fresh:?}"
        );
    }
    assert_eq!(
        S::refactor_batch(
            &symbolic,
            &mut numerics,
            sets[..6].iter().map(|v| v.as_slice())
        ),
        Err(FactorizeError::BatchLength {
            expected: 7,
            got: 6
        })
    );
    let too_many: Vec<&[f64]> = sets
        .iter()
        .map(|v| v.as_slice())
        .chain(sets.iter().map(|v| v.as_slice()))
        .collect();
    assert_eq!(
        S::refactor_batch(&symbolic, &mut numerics, too_many),
        Err(FactorizeError::BatchLength {
            expected: 7,
            got: 14
        })
    );
}

fn check_singular_is_rejected<S: SparseLu<Value = f64>>(name: &str) {
    let n = 4;
    let entries = vec![(0, 0, 1.0), (1, 0, 1.0), (0, 1, 1.0), (2, 1, 1.0)];
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let result = match S::analyze(&pattern) {
        Err(e) => Err(FactorizeError::Singular { column: e.index }),
        Ok(s) => S::factor(&s, &values),
    };
    assert_eq!(
        result.err(),
        Some(FactorizeError::Singular { column: 2 }),
        "{name}: a structurally singular matrix was factored"
    );
}

#[test]
fn left_looking_numerically_singular_is_rejected() {
    let entries = vec![(0, 0, 1.0), (0, 1, 1.0), (1, 0, 1.0), (1, 1, 1.0)];
    let (pattern, values) = Pattern::from_triplets(2, &entries);
    assert_eq!(
        LeftLooking::factor(&LeftLooking::analyze(&pattern).unwrap(), &values).err(),
        Some(FactorizeError::Singular { column: 1 })
    );
}

/// The matrix whose LU with partial pivoting grows by the Fibonacci
/// numbers: `1` on the diagonal and in the top right corner, `-1` below.
fn growth_matrix(n: usize) -> Vec<(u32, u32, f64)> {
    let mut entries = Vec::new();
    for i in 0..n as u32 {
        entries.push((i, i, 1.0));
        for r in i + 1..n as u32 {
            entries.push((r, i, -1.0));
        }
    }
    entries.push((0, n as u32 - 1, 1.0));
    entries
}

/// A tridiagonal matrix whose diagonal runs from `1e-10` to `1e10`, with
/// unit off-diagonals: a condition number near `1e20`.
fn ill_conditioned_matrix(n: usize) -> Vec<(u32, u32, f64)> {
    let mut entries = Vec::new();
    for i in 0..n as u32 {
        let diag = 10f64.powf(-10.0 + 20.0 * i as f64 / (n - 1) as f64);
        entries.push((i, i, diag));
        if i > 0 {
            entries.push((i, i - 1, 1.0));
            entries.push((i - 1, i, 1.0));
        }
    }
    entries
}

#[test]
fn left_looking_matches_dense_lu() {
    check_matches_dense::<LeftLooking>("left-looking");
}

#[cfg(feature = "faer")]
#[test]
fn faer_matches_dense_lu() {
    check_matches_dense::<FaerLu>("faer");
}

#[test]
fn left_looking_batch_matches_scalar() {
    check_batch_matches_scalar::<LeftLooking>("left-looking");
}

#[cfg(feature = "faer")]
#[test]
fn faer_batch_matches_scalar() {
    check_batch_matches_scalar::<FaerLu>("faer");
}

#[test]
fn left_looking_singular_is_rejected() {
    check_singular_is_rejected::<LeftLooking>("left-looking");
}

#[cfg(feature = "faer")]
#[test]
fn faer_singular_is_rejected() {
    check_singular_is_rejected::<FaerLu>("faer");
}

/// The entries of a lower bidiagonal 4 x 4 matrix.
fn small_matrix() -> Vec<(u32, u32, f64)> {
    vec![
        (0, 0, 2.0),
        (1, 1, 3.0),
        (2, 2, 5.0),
        (3, 3, 7.0),
        (1, 0, 1.0),
        (2, 1, 1.0),
        (3, 2, 1.0),
    ]
}

fn small_symbolic<S: SparseLu<Value = f64>>() -> (S::Symbolic, Vec<f64>) {
    let (pattern, values) = Pattern::from_triplets(4, &small_matrix());
    (S::analyze(&pattern).unwrap(), values)
}

/// The message of the panic that `f` raises.
fn panic_message(f: impl FnOnce()) -> String {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(()) => panic!("no panic"),
        Err(payload) => payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap(),
    }
}

fn check_solve_rejects_wrong_lengths<S: SparseLu<Value = f64>>(name: &str) {
    let (symbolic, values) = small_symbolic::<S>();
    let mut numeric = S::factor(&symbolic, &values).unwrap();
    for (rhs, out, what) in [
        (3, 4, "right-hand side"),
        (5, 4, "right-hand side"),
        (4, 3, "output"),
        (4, 5, "output"),
    ] {
        let message =
            panic_message(|| S::solve(&mut numeric, &vec![1.0; rhs], &mut vec![0.0; out]));
        assert!(
            message.contains(&format!("{what} length differs from the dimension")),
            "{name}: rhs {rhs}, out {out}: {message}"
        );
    }
}

fn check_batch_rejects_wrong_counts<S: SparseLu<Value = f64>>(name: &str) {
    let (symbolic, values) = small_symbolic::<S>();
    for (rhs, out, what) in [
        (2, 3, "right-hand sides"),
        (4, 3, "right-hand sides"),
        (3, 2, "output vectors"),
        (3, 4, "output vectors"),
    ] {
        let mut numerics =
            S::factor_batch(&symbolic, std::iter::repeat_n(values.as_slice(), 3)).unwrap();
        let rhss = vec![vec![1.0; 4]; rhs];
        let mut outs = vec![vec![9.0; 4]; out];
        let message = panic_message(|| {
            S::solve_batch(&mut numerics, rhss.iter().map(|r| r.as_slice()), &mut outs)
        });
        assert!(
            message.contains(&format!("{what} for numeric factors")),
            "{name}: {rhs} right-hand sides, {out} outputs: {message}"
        );
        assert!(
            outs.iter().all(|o| o == &[9.0; 4]),
            "{name}: {rhs} right-hand sides, {out} outputs: an output was written"
        );
    }
}

fn check_batch_rejects_wrong_rhs_length<S: SparseLu<Value = f64>>(name: &str) {
    let (symbolic, values) = small_symbolic::<S>();
    let mut numerics =
        S::factor_batch(&symbolic, std::iter::repeat_n(values.as_slice(), 3)).unwrap();
    let good = [1.0; 4];
    for len in [3, 5] {
        let bad = vec![1.0; len];
        let mut outs = vec![Vec::new(); 3];
        let message = panic_message(|| {
            S::solve_batch(&mut numerics, [&good[..], &bad[..], &good[..]], &mut outs)
        });
        assert!(
            message.contains("right-hand side length differs from the dimension"),
            "{name}: a right-hand side of {len} entries: {message}"
        );
    }
}

#[test]
fn left_looking_solve_rejects_wrong_lengths() {
    check_solve_rejects_wrong_lengths::<LeftLooking>("left-looking");
}

#[cfg(feature = "faer")]
#[test]
fn faer_solve_rejects_wrong_lengths() {
    check_solve_rejects_wrong_lengths::<FaerLu>("faer");
}

#[test]
fn left_looking_solve_batch_rejects_wrong_counts() {
    check_batch_rejects_wrong_counts::<LeftLooking>("left-looking");
}

#[cfg(feature = "faer")]
#[test]
fn faer_solve_batch_rejects_wrong_counts() {
    check_batch_rejects_wrong_counts::<FaerLu>("faer");
}

#[test]
fn left_looking_solve_batch_rejects_wrong_rhs_length() {
    check_batch_rejects_wrong_rhs_length::<LeftLooking>("left-looking");
}

#[cfg(feature = "faer")]
#[test]
fn faer_solve_batch_rejects_wrong_rhs_length() {
    check_batch_rejects_wrong_rhs_length::<FaerLu>("faer");
}

#[test]
fn refactor_with_the_same_values_reproduces_the_factor() {
    let n = 60;
    let mut rng = Rng(0xdead_beef_cafe_f00d);
    let entries = random_matrix(&mut rng, n, 3);
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let rhs: Vec<f64> = (0..n).map(|_| rng.unit() * 2.0 - 1.0).collect();
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let mut first = vec![0.0; n];
    LeftLooking::solve(&mut numeric, &rhs, &mut first);
    let before = numeric.clone();
    LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
    let mut second = vec![0.0; n];
    LeftLooking::solve(&mut numeric, &rhs, &mut second);
    assert!(
        before.factor_values() == numeric.factor_values(),
        "the refactorization changed the factor values"
    );
    assert_eq!(before.factor_nnz(), numeric.factor_nnz());
    assert_eq!(before.quality(), numeric.quality());
    assert_eq!(first, second);
}

#[test]
fn refactor_with_new_values_stays_exact() {
    let n = 80;
    let mut rng = Rng(0x0123_4567_89ab_cdef);
    let entries = random_matrix(&mut rng, n, 3);
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let nnz = numeric.factor_nnz();
    for _ in 0..5 {
        let changed: Vec<f64> = values.iter().map(|v| v * (0.5 + rng.unit())).collect();
        let rhs: Vec<f64> = (0..n).map(|_| rng.unit() * 2.0 - 1.0).collect();
        LeftLooking::refactor(&symbolic, &mut numeric, &changed).unwrap();
        let mut x = vec![0.0; n];
        LeftLooking::solve(&mut numeric, &rhs, &mut x);
        let residual = Residual::new(&pattern, &changed, &x, &rhs);
        assert!(residual.relative < 1e-12, "residual {residual:?}");
        assert_eq!(
            numeric.factor_nnz(),
            nnz,
            "a refactorization changed the pattern"
        );
    }
}

#[test]
fn growth_and_residual_are_reported_on_the_growth_matrix() {
    let n = 16;
    let entries = growth_matrix(n);
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let rhs = vec![1.0; n];
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let mut x = vec![0.0; n];
    LeftLooking::solve(&mut numeric, &rhs, &mut x);
    let quality = numeric.quality();
    assert!(
        quality.pivot_growth() > 1.0,
        "growth {}",
        quality.pivot_growth()
    );
    assert!(quality.min_pivot_ratio >= PIVOT_THRESHOLD);
    assert!(!quality.needs_refactor());
    let residual = Residual::new(&pattern, &values, &x, &rhs);
    assert!(residual.relative < 1e-14, "residual {residual:?}");
    let expected = lu_solve(&to_dense(n, &entries), &rhs).unwrap();
    let err = x
        .iter()
        .zip(&expected)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    assert!(err < 1e-9, "error {err}");
}

#[test]
fn pivot_growth_is_invariant_under_scaling_the_matrix() {
    let n = 16;
    let growth = |scale: f64| {
        let entries: Vec<(u32, u32, f64)> = growth_matrix(n)
            .into_iter()
            .map(|(r, c, v)| (r, c, v * scale))
            .collect();
        let (pattern, values) = Pattern::from_triplets(n, &entries);
        let symbolic = LeftLooking::analyze(&pattern).unwrap();
        let numeric = LeftLooking::factor(&symbolic, &values).unwrap();
        numeric.quality().pivot_growth()
    };
    let unit = growth(1.0);
    let small = growth(1e-7);
    assert!(
        (small - unit).abs() <= 1e-9 * unit,
        "growth {small} at scale 1e-7 differs from {unit} at scale 1"
    );
}

#[test]
fn ill_conditioned_matrix_has_small_residual_and_reported_growth() {
    let n = 41;
    let entries = ill_conditioned_matrix(n);
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let rhs: Vec<f64> = (0..n)
        .map(|i| {
            entries
                .iter()
                .filter(|e| e.0 as usize == i)
                .map(|e| e.2)
                .sum()
        })
        .collect();
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let mut x = vec![0.0; n];
    LeftLooking::solve(&mut numeric, &rhs, &mut x);
    let quality = numeric.quality();
    assert!(
        quality.max_abs_a > 1e9 && quality.max_abs_a <= 1e10,
        "max_abs_a {}",
        quality.max_abs_a
    );
    assert!(
        quality.pivot_growth() >= 1.0 && quality.pivot_growth().is_finite(),
        "growth {}",
        quality.pivot_growth()
    );
    let residual = Residual::new(&pattern, &values, &x, &rhs);
    assert!(residual.relative < 1e-12, "residual {residual:?}");
    let err = x.iter().map(|v| (v - 1.0).abs()).fold(0.0f64, f64::max);
    assert!(
        err <= 1e-6 * cond_inf(&to_dense(n, &entries)),
        "error {err}"
    );
}

/// A lower bound on the infinity-norm condition number: `‖A‖∞` times the
/// largest row sum of the columns of `A⁻¹` that the dense solver computes.
fn cond_inf(a: &[f64]) -> f64 {
    let n = (a.len() as f64).sqrt() as usize;
    let a_inf = (0..n)
        .map(|r| {
            a[r * n..r * n + n]
                .iter()
                .fold(0.0f64, |m, v| f64::max(m, v.abs()))
        })
        .fold(0.0, f64::max);
    let mut inv_col = vec![0.0; n];
    for c in 0..n {
        let mut e = vec![0.0; n];
        e[c] = 1.0;
        let y = lu_solve(a, &e).unwrap();
        for r in 0..n {
            inv_col[r] = f64::max(inv_col[r], y[r].abs());
        }
    }
    a_inf * inv_col.iter().fold(0.0, |m, v| f64::max(m, *v))
}

#[test]
fn small_pivots_after_a_refactor_are_reported() {
    let n = 60;
    let mut rng = Rng(0x5555_aaaa_5555_aaaa);
    let entries = random_matrix(&mut rng, n, 3);
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    assert!(!numeric.quality().needs_refactor());
    let mut changed = values.clone();
    for k in 0..n {
        let (r, c) = (symbolic.row_perm()[k], symbolic.col_perm()[k]);
        let t = (pattern.col_ptr[c as usize]..pattern.col_ptr[c as usize + 1])
            .find(|&t| pattern.row_idx[t as usize] == r)
            .unwrap();
        changed[t as usize] = 1e-30;
    }
    LeftLooking::refactor(&symbolic, &mut numeric, &changed).unwrap();
    let quality = numeric.quality();
    assert!(
        quality.needs_refactor(),
        "pivots of 1e-30 against entries up to {} were not reported: {quality:?}",
        quality.max_abs_a
    );
    let rhs = vec![1.0; n];
    let mut fresh = LeftLooking::factor(&symbolic, &changed).unwrap();
    assert!(!fresh.quality().needs_refactor());
    let mut x = vec![0.0; n];
    LeftLooking::solve(&mut fresh, &rhs, &mut x);
    let residual = Residual::new(&pattern, &changed, &x, &rhs);
    assert!(residual.relative < 1e-12, "residual {residual:?}");
}

#[test]
fn left_looking_reports_the_empty_pattern_dimension() {
    let (pattern, _) = Pattern::from_triplets(0, &[]);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    assert_eq!(symbolic.n(), pattern.n);
}

#[test]
fn block_triangular_form_splits_the_blocks() {
    let entries = vec![
        (0, 0, 2.0),
        (1, 1, 3.0),
        (2, 2, 5.0),
        (3, 3, 7.0),
        (1, 0, 1.0),
        (2, 0, 1.0),
        (3, 2, 1.0),
        (3, 1, 1.0),
    ];
    let (pattern, values) = Pattern::from_triplets(4, &entries);
    let btf = BlockTriangular::compute(&pattern).unwrap();
    assert_eq!(btf.block_count(), 4);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    assert_ne!(symbolic.row_perm(), [0, 1, 2, 3]);
    assert_eq!(symbolic.n(), pattern.n);
    assert_eq!(symbolic.block_count(), 4);
    assert_eq!(symbolic.largest_block(), 1);
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let rhs = vec![1.0, 2.0, 3.0, 4.0];
    let mut x = vec![0.0; 4];
    LeftLooking::solve(&mut numeric, &rhs, &mut x);
    let expected = lu_solve(&to_dense(4, &entries), &rhs).unwrap();
    assert_eq!(x, expected);
}

#[test]
fn structurally_singular_pattern_names_the_column() {
    let entries = vec![(0, 0, 1.0), (1, 0, 1.0), (0, 1, 1.0), (0, 2, 1.0)];
    let (pattern, _) = Pattern::from_triplets(3, &entries);
    assert!(
        LeftLooking::analyze(&pattern) == Err(AnalyzeError { index: 2 }),
        "wrong column named"
    );
}

#[test]
fn pattern_validation_rejects_duplicates_and_bad_points() {
    assert_eq!(
        Pattern::new(2, vec![0, 1, 2], vec![0, 1]),
        Ok(Pattern {
            n: 2,
            col_ptr: vec![0, 1, 2],
            row_idx: vec![0, 1]
        })
    );
    assert_eq!(
        Pattern::new(2, vec![0, 2, 2], vec![0, 0]),
        Err(super::PatternError::DuplicateEntry { row: 0, col: 0 })
    );
    assert_eq!(
        Pattern::new(2, vec![0, 1], vec![0]),
        Err(super::PatternError::ColPtrLength {
            expected: 3,
            got: 2
        })
    );
    assert_eq!(
        Pattern::new(2, vec![0, 1, 2], vec![0, 2]),
        Err(super::PatternError::RowOutOfRange { row: 2, n: 2 })
    );
    assert_eq!(
        Pattern::new(2, vec![0, 1, 3], vec![0, 1]),
        Err(super::PatternError::EntryCount {
            expected: 3,
            got: 2
        })
    );
    assert_eq!(
        Pattern::new(2, vec![1, 1, 2], vec![0, 1]),
        Err(super::PatternError::ColPtrStart(1))
    );
    assert_eq!(
        Pattern::new(2, vec![0, 2, 1], vec![0, 1]),
        Err(super::PatternError::ColPtrNotMonotone)
    );
    assert_eq!(Pattern::new(1, vec![0, 1], vec![0]).unwrap().nnz(), 1);
    let (pattern, values) =
        Pattern::from_triplets(2, &[(1, 1, 1.0), (0, 0, 2.0), (1, 1, 3.0), (1, 0, 4.0)]);
    assert_eq!(pattern.row_idx, vec![0, 1, 1]);
    assert_eq!(pattern.col_ptr, vec![0, 2, 3]);
    assert_eq!(values, vec![2.0, 4.0, 4.0]);
    assert_eq!(
        Pattern::new(pattern.n, pattern.col_ptr.clone(), pattern.row_idx.clone()),
        Ok(pattern.clone()),
        "from_triplets built a pattern Pattern::new rejects"
    );
}

#[test]
#[should_panic(expected = "entry (2, 0) is outside a 2 x 2 matrix")]
fn from_triplets_rejects_a_row_out_of_range() {
    Pattern::from_triplets(2, &[(0, 0, 1.0), (2, 0, 1.0)]);
}

#[test]
#[should_panic(expected = "entry (0, 2) is outside a 2 x 2 matrix")]
fn from_triplets_rejects_a_column_equal_to_n() {
    Pattern::from_triplets(2, &[(0, 0, 1.0), (0, 2, 1.0)]);
}

#[test]
#[should_panic(expected = "entry (0, 5) is outside a 2 x 2 matrix")]
fn from_triplets_rejects_a_column_beyond_n() {
    Pattern::from_triplets(2, &[(0, 0, 1.0), (0, 5, 1.0)]);
}

/// A singular matrix that `faer` factors without an error: its solution is
/// NaN, and the residual of that solution must fail every tolerance, in the
/// scalar check and in the worst residual of a batch.
#[test]
fn non_finite_solution_fails_the_residual_check() {
    let (pattern, values) =
        Pattern::from_triplets(2, &[(0, 0, 1.0), (0, 1, 1.0), (1, 0, 1.0), (1, 1, 1.0)]);
    let rhs = [2.0, 2.0];

    let residual = Residual::new(&pattern, &values, &[f64::NAN, f64::NAN], &rhs);
    assert!(
        residual.relative == f64::INFINITY,
        "NaN solution accepted: {residual:?}"
    );
    assert!(
        residual.norm_inf == f64::INFINITY,
        "NaN solution accepted: {residual:?}"
    );

    #[cfg(feature = "faer")]
    {
        // `faer` 0.24.4 factors this matrix and returns a NaN solution (see
        // `docs/solver.md`); the residual of that solution must not pass.
        let symbolic = FaerLu::analyze(&pattern).unwrap();
        let mut numeric = FaerLu::factor(&symbolic, &values).unwrap();
        let mut x = [0.0; 2];
        FaerLu::solve(&mut numeric, &rhs, &mut x);
        assert!(
            x.iter().any(|v| !v.is_finite()),
            "faer solved exactly: {x:?}"
        );
        let residual = Residual::new(&pattern, &values, &x, &rhs);
        assert!(residual.relative == f64::INFINITY, "x {x:?}: {residual:?}");

        let mut numerics = FaerLu::factor_batch(&symbolic, [&values[..], &values[..]]).unwrap();
        let mut outs = vec![Vec::new(); 2];
        FaerLu::solve_batch(&mut numerics, [&rhs[..], &rhs[..]], &mut outs);
        let worst = Residual::worst_relative(
            outs.iter()
                .map(|out| Residual::new(&pattern, &values, out, &rhs)),
        );
        assert!(worst == f64::INFINITY, "batch worst {worst}");
    }

    let good = Residual::new(&pattern, &values, &[1.0, 1.0], &rhs);
    assert_eq!(good.relative, 0.0);
    let nan = Residual {
        norm_inf: f64::NAN,
        relative: f64::NAN,
    };
    assert_eq!(Residual::worst_relative([good, nan, good]), f64::INFINITY);
}

/// The relative residual does not depend on the scale of `A` and `b`. At
/// `s = 1e308` the denominator `15s/8` and a first row sum `s * (1 + 1)` are
/// near or past `f64::MAX`; an unscaled evaluation turned a wrong solution
/// into a relative residual of zero.
#[test]
fn relative_residual_is_scale_invariant_near_overflow() {
    let expected = 1.0 / 15.0;
    for s in [1.0, 1e150, 1e308] {
        // `A = [s]`, `b = [7s/8]`, `x = [1]`: `(s/8) / (15s/8) = 1/15`.
        let (pattern, values) = Pattern::from_triplets(1, &[(0, 0, s)]);
        let residual = Residual::new(&pattern, &values, &[1.0], &[0.875 * s]);
        assert!(
            (residual.relative - expected).abs() < 1e-12,
            "scalar s={s}: {residual:?}"
        );
        assert!(
            (Residual::worst_relative([residual]) - expected).abs() < 1e-12,
            "scalar batch s={s}"
        );
        assert!(
            (residual.norm_inf / s - 0.125).abs() < 1e-12,
            "scalar norm s={s}: {residual:?}"
        );

        // `A = s * [[1, 1], [0, 1/2]]`, `x = [1/4, 1/4]`, `b = s * [7/16, 1/8]`:
        // the first row sum overflows at `s = 1e308`, the denominator does not.
        let (pattern, values) = Pattern::from_triplets(2, &[(0, 0, s), (0, 1, s), (1, 1, 0.5 * s)]);
        let rhs = [s * (7.0 / 16.0), s * 0.125];
        let residual = Residual::new(&pattern, &values, &[0.25, 0.25], &rhs);
        assert!(
            (residual.relative - expected).abs() < 1e-12,
            "2x2 s={s}: {residual:?}"
        );
        let worst = Residual::worst_relative([residual, residual]);
        assert!((worst - expected).abs() < 1e-12, "2x2 batch s={s}: {worst}");
    }
}

#[test]
fn residual_keeps_small_contributions_at_extreme_scales() {
    for large in [1.0, 1e308] {
        let (pattern, values) = Pattern::from_triplets(2, &[(0, 0, large), (1, 1, 1.0)]);
        let rhs = [0.0, 1e-20];
        let exact = Residual::new(&pattern, &values, &rhs, &rhs);
        let wrong = Residual::new(&pattern, &values, &[0.0, 0.0], &rhs);
        assert_eq!(exact.relative, 0.0);
        assert_eq!(wrong.norm_inf, 1e-20);
        assert_eq!(wrong.relative, 1.0);
        assert_eq!(Residual::worst_relative([exact, wrong]), 1.0);
    }

    let (pattern, values) = Pattern::from_triplets(1, &[(0, 0, 1e308)]);
    let subnormal = f64::from_bits(1);
    let exact = Residual::new(&pattern, &values, &[0.0], &[0.0]);
    let wrong = Residual::new(&pattern, &values, &[subnormal], &[0.0]);
    assert_eq!(wrong.norm_inf, 1e308 * subnormal);
    assert_eq!(wrong.relative, 1.0);
    assert_eq!(Residual::worst_relative([exact, wrong]), 1.0);
}

#[test]
fn residual_retains_small_terms_through_large_product_cancellation() {
    let (pattern, values) =
        Pattern::from_triplets(3, &[(0, 0, f64::MAX), (0, 1, 1e-20), (0, 2, -f64::MAX)]);
    let residual = Residual::new(&pattern, &values, &[2.0, 1.0, 2.0], &[0.0; 3]);
    assert_eq!(residual.norm_inf, 1e-20);

    let (pattern, values) = Pattern::from_triplets(1, &[(0, 0, f64::MIN_POSITIVE)]);
    let residual = Residual::new(&pattern, &values, &[f64::MIN_POSITIVE], &[0.0]);
    assert_eq!(residual.norm_inf, 0.0);
    assert_eq!(residual.relative, 1.0);
}

/// `[[1, 1e8], [0, 1]]` is reducible: two 1x1 blocks with `1e8` above them.
/// With the identity ordering `U = A`, so the growth is 1 on both paths.
#[test]
fn pivot_growth_counts_entries_above_the_diagonal_blocks() {
    let (pattern, values) = Pattern::from_triplets(2, &[(0, 0, 1.0), (0, 1, 1e8), (1, 1, 1.0)]);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    assert_eq!(symbolic.block_count(), 2);
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    for path in ["factor", "refactor"] {
        if path == "refactor" {
            LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
        }
        let quality = numeric.quality();
        assert_eq!(quality.max_abs_a, 1e8, "{path}");
        assert_eq!(quality.max_abs_u, 1e8, "{path}");
        assert_eq!(quality.pivot_growth(), 1.0, "{path}");
    }
}

/// A two-row diagonal block whose rows couple to a third column. The
/// pivot row is `[1, 2, -8]` and the next is `[1, 1, 8]`, so eliminating gives
/// `U` entries of magnitude 16, not the raw 8.
#[test]
fn pivot_growth_measures_eliminated_off_diagonal_entries() {
    let entries = |s: f64| {
        [
            (0, 0, 1.0),
            (0, 1, 1.0),
            (0, 2, 8.0 * s),
            (1, 0, 1.0),
            (1, 1, 2.0),
            (1, 2, -8.0 * s),
            (2, 2, 1.0),
        ]
    };
    let (pattern, values) = Pattern::from_triplets(3, &entries(1.0));
    let (_, doubled) = Pattern::from_triplets(3, &entries(2.0));
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let quality = numeric.quality();
    assert_eq!(quality.max_abs_u, 16.0, "factor");
    assert_eq!(quality.pivot_growth(), 2.0, "factor");
    LeftLooking::refactor(&symbolic, &mut numeric, &doubled).unwrap();
    let quality = numeric.quality();
    assert_eq!(quality.max_abs_u, 32.0, "refactor");
    assert_eq!(quality.pivot_growth(), 2.0, "refactor");
}

/// The growth matrix scaled by `1e-7`: its `U` entries shrink with the
/// scale while its `L` multipliers, being ratios, do not. A
/// refactorization must leave them out of `max_abs_u` as the first
/// factorization does.
#[test]
fn refactor_keeps_the_l_multipliers_out_of_the_pivot_growth() {
    let n = 16;
    let entries: Vec<(u32, u32, f64)> = growth_matrix(n)
        .into_iter()
        .map(|(r, c, v)| (r, c, v * 1e-7))
        .collect();
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    let factored = numeric.quality();
    LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
    assert_eq!(numeric.quality(), factored, "refactor");
}

/// `diag(3, 4, 0)` with the zero present in the pattern: three 1x1 blocks in
/// the identity order, so the zero pivot is column 2 of the permuted matrix,
/// not column 0 of its own block, on both paths.
#[test]
fn singular_column_is_the_permuted_matrix_column() {
    let (pattern, singular) = Pattern::from_triplets(3, &[(0, 0, 3.0), (1, 1, 4.0), (2, 2, 0.0)]);
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    assert_eq!(symbolic.block_count(), 3);
    assert_eq!(symbolic.col_perm(), [0, 1, 2]);

    assert_eq!(
        LeftLooking::factor(&symbolic, &singular).err(),
        Some(FactorizeError::Singular { column: 2 }),
        "factor"
    );
    let mut numeric = LeftLooking::factor(&symbolic, &[3.0, 4.0, 5.0]).unwrap();
    assert_eq!(
        LeftLooking::refactor(&symbolic, &mut numeric, &singular),
        Err(FactorizeError::Singular { column: 2 }),
        "refactor"
    );
}

#[test]
fn original_column_undoes_the_order_within_a_block() {
    // One connected block with a zero column at the end of the chain.
    // The zero entries are structural, as for a device switched off.
    let (pattern, values) = Pattern::from_triplets(
        3,
        &[
            (0, 0, 0.0),
            (1, 0, 0.0),
            (0, 1, 0.0),
            (1, 1, 1.0),
            (2, 1, 0.0),
            (1, 2, 0.0),
            (2, 2, 1.0),
        ],
    );
    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    assert_eq!(symbolic.block_count(), 1);
    let Err(FactorizeError::Singular { column }) = LeftLooking::factor(&symbolic, &values) else {
        panic!("expected a singular factorization");
    };
    assert_eq!(LeftLooking::original_column(&symbolic, column), 0);
    assert_ne!(symbolic.col_perm()[column], 0);
}
