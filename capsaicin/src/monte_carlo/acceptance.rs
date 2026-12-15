//! Two-sample agreement checks of the Monte Carlo acceptance test
//! (`docs/monte-carlo.md`, "Acceptance test against ngspice").
//!
//! capsaicin and the oracle draw their samples from different random
//! sequences, so sample `k` of one is meaningless beside sample `k` of the
//! other. What can be compared is the distribution of a figure of merit:
//! its mean, its spread and its shape, each estimated from a sample of
//! [`SAMPLES`] runs on each side. Each check fails with probability about
//! 1e-4 when both sides do sample the same distribution.

/// Samples per side of the default test.
pub const SAMPLES: usize = 10_000;
/// Two-sided standard-normal quantile at a per-check significance of 1e-4:
/// the limit of the unscaled mean and spread statistics.
pub const NORMAL_LIMIT: f64 = 3.891;
/// Quantile of the Kolmogorov distribution at the same significance: the
/// limit of the unscaled shape statistic.
pub const KOLMOGOROV_LIMIT: f64 = 2.225;

/// The three statistics of one comparison, each scaled so that a value
/// above 1 fails its check.
///
/// The mean and spread statistics assume a figure of merit close to a
/// normal number, which the acceptance decks are chosen to give.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    /// Welch's t statistic of the difference of means, divided by [`NORMAL_LIMIT`].
    pub mean: f64,
    /// The log ratio of the unbiased variances, divided by its standard
    /// error and by [`NORMAL_LIMIT`].
    pub spread: f64,
    /// The two-sample Kolmogorov-Smirnov distance, divided by the square
    /// root of `(n_a + n_b) / (n_a n_b)` and by [`KOLMOGOROV_LIMIT`].
    pub shape: f64,
}

impl Report {
    /// Whether all three checks pass.
    pub fn passes(&self) -> bool {
        self.mean <= 1.0 && self.spread <= 1.0 && self.shape <= 1.0
    }
}

/// Compare two samples of one figure of merit.
///
/// # Panics
///
/// Panics if either side has fewer than two samples, holds a value that is
/// not finite, or does not vary: a figure of merit that is the same in
/// every run means the statistical configuration is off, and no
/// distribution can be compared.
pub fn compare(a: &[f64], b: &[f64]) -> Report {
    assert!(
        a.len() > 1 && b.len() > 1,
        "each side needs at least two samples"
    );
    assert!(
        a.iter().chain(b).all(|x| x.is_finite()),
        "every sample must be finite"
    );
    let (ma, va) = moments(a);
    let (mb, vb) = moments(b);
    assert!(va > 0.0 && vb > 0.0, "each side must vary");
    let mean = (ma - mb).abs() / (va / a.len() as f64 + vb / b.len() as f64).sqrt() / NORMAL_LIMIT;
    let spread = (va / vb).ln().abs()
        / (2.0 / (a.len() - 1) as f64 + 2.0 / (b.len() - 1) as f64).sqrt()
        / NORMAL_LIMIT;
    let shape = ks_distance(a, b)
        / ((a.len() + b.len()) as f64 / (a.len() * b.len()) as f64).sqrt()
        / KOLMOGOROV_LIMIT;
    Report {
        mean,
        spread,
        shape,
    }
}

/// The mean and the unbiased variance of `xs`.
fn moments(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let m = xs.iter().sum::<f64>() / n;
    let v = xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0);
    (m, v)
}

/// The two-sample Kolmogorov-Smirnov distance: the largest gap between the
/// two empirical cumulative distribution functions.
fn ks_distance(a: &[f64], b: &[f64]) -> f64 {
    let mut xs = a.to_vec();
    let mut ys = b.to_vec();
    xs.sort_by(f64::total_cmp);
    ys.sort_by(f64::total_cmp);
    let (na, nb) = (xs.len() as f64, ys.len() as f64);
    let (mut i, mut j) = (0usize, 0usize);
    let mut d = 0.0f64;
    while i < xs.len() && j < ys.len() {
        let next = xs[i].min(ys[j]);
        while xs.get(i) == Some(&next) {
            i += 1;
        }
        while ys.get(j) == Some(&next) {
            j += 1;
        }
        d = d.max((i as f64 / na - j as f64 / nb).abs());
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monte_carlo::{Sampler, Seed};

    fn normals(stream: u64, range: std::ops::Range<u64>) -> Vec<f64> {
        let sampler = Sampler::new(Seed([42, 43]));
        range.map(|k| sampler.sample(k).normal(stream)).collect()
    }

    #[test]
    fn thresholds_give_the_documented_detection_limits() {
        let n = SAMPLES as f64;
        let mean_shift = NORMAL_LIMIT * (2.0 / n).sqrt();
        let log_ratio = NORMAL_LIMIT * (4.0 / (n - 1.0)).sqrt();
        let (sigma_low, sigma_high) = ((-log_ratio / 2.0).exp(), (log_ratio / 2.0).exp());
        let shape = KOLMOGOROV_LIMIT * (2.0 / n).sqrt();
        assert!((mean_shift - 0.0550).abs() < 0.0001, "{mean_shift}");
        assert!((sigma_low - 0.9618).abs() < 0.001, "{sigma_low}");
        assert!((sigma_high - 1.0397).abs() < 0.001, "{sigma_high}");
        assert!((shape - 0.0315).abs() < 0.0001, "{shape}");
    }

    #[test]
    fn identical_samples_agree_completely() {
        let xs = normals(0, 0..2000);
        assert_eq!(
            compare(&xs, &xs),
            Report {
                mean: 0.0,
                spread: 0.0,
                shape: 0.0
            }
        );
        assert!(compare(&xs, &xs).passes());
    }

    #[test]
    fn a_figure_of_merit_that_does_not_vary_is_rejected() {
        let flat = vec![1.0; 100];
        assert!(std::panic::catch_unwind(|| compare(&flat, &flat)).is_err());
        assert!(std::panic::catch_unwind(|| compare(&flat, &normals(0, 0..100))).is_err());
    }

    #[test]
    fn two_draws_from_one_distribution_agree() {
        let a = normals(0, 0..SAMPLES as u64);
        let b = normals(1, 0..SAMPLES as u64);
        let report = compare(&a, &b);
        assert!(report.passes(), "{report:?}");
    }

    #[test]
    fn a_shifted_mean_fails_the_mean_and_shape_checks() {
        let a = normals(0, 0..SAMPLES as u64);
        let b: Vec<f64> = normals(1, 0..SAMPLES as u64)
            .iter()
            .map(|x| x + 0.5)
            .collect();
        let report = compare(&a, &b);
        assert!(report.mean > 1.0, "{report:?}");
        assert!(report.spread < 1.0, "{report:?}");
        assert!(report.shape > 1.0, "{report:?}");
        assert!(!report.passes());
    }

    #[test]
    fn a_wider_spread_fails_the_spread_check() {
        let a = normals(0, 0..SAMPLES as u64);
        let b: Vec<f64> = normals(1, 0..SAMPLES as u64)
            .iter()
            .map(|x| x * 1.1)
            .collect();
        let report = compare(&a, &b);
        assert!(report.mean < 1.0, "{report:?}");
        assert!(report.spread > 1.0, "{report:?}");
        assert!(report.shape < 1.0, "{report:?}");
        assert!(!report.passes());
    }

    #[test]
    fn a_different_shape_with_equal_moments_fails_the_shape_check() {
        let sampler = Sampler::new(Seed([7, 8]));
        let sqrt3 = 3f64.sqrt();
        let a = normals(0, 0..SAMPLES as u64);
        let b: Vec<f64> = (0..SAMPLES as u64)
            .map(|k| (2.0 * sampler.sample(k).uniform(5) - 1.0) * sqrt3)
            .collect();
        let report = compare(&a, &b);
        assert!(report.mean < 1.0, "{report:?}");
        assert!(report.spread < 1.0, "{report:?}");
        assert!(report.shape > 1.0, "{report:?}");
        assert!(!report.passes());
    }

    #[test]
    fn ks_distance_matches_a_hand_computation() {
        let a = [1.0, 2.0, 3.0, 4.0];
        let b = [3.0, 4.0, 5.0, 6.0];
        assert_eq!(ks_distance(&a, &b), 0.5);
        assert_eq!(ks_distance(&a, &a), 0.0);
        assert_eq!(ks_distance(&[1.0, 1.0, 1.0], &[2.0]), 1.0);
    }

    #[test]
    #[ignore = "calibration that prints the null rejection rates; run with --ignored --nocapture"]
    fn null_rejection_rates() {
        let pairs = 4_000;
        let n = 1000u64;
        let mut rejected = [0u32; 3];
        for p in 0..pairs {
            let offset = p as u64 * n;
            let a = normals(0, offset..offset + n);
            let b = normals(1, offset..offset + n);
            let r = compare(&a, &b);
            rejected[0] += (r.mean * NORMAL_LIMIT > 1.960) as u32;
            rejected[1] += (r.spread * NORMAL_LIMIT > 1.960) as u32;
            rejected[2] += (r.shape * KOLMOGOROV_LIMIT > 1.358) as u32;
        }
        let names = ["mean", "spread", "shape"];
        for (name, count) in names.iter().zip(rejected) {
            let pct = 100.0 * count as f64 / pairs as f64;
            println!("{name}: {pct:.2}% of pairs rejected at the 5% level");
            assert!((3.0..7.0).contains(&pct), "{name}: {pct:.2}%");
        }

        let pairs = 100_000;
        let mut rejected = [0u32; 3];
        let mut any = 0;
        for p in 0..pairs {
            let offset = p as u64 * n;
            let r = compare(
                &normals(0, offset..offset + n),
                &normals(1, offset..offset + n),
            );
            let fails = [r.mean > 1.0, r.spread > 1.0, r.shape > 1.0];
            for (slot, fail) in rejected.iter_mut().zip(fails) {
                *slot += fail as u32;
            }
            any += fails.iter().any(|f| *f) as u32;
        }
        for (name, count) in names.iter().zip(rejected) {
            println!("{name}: {count} in {pairs} pairs fail at the 1e-4 thresholds");
            assert!(count <= 50, "{name}: {count}");
        }
        println!("any check: {any} in {pairs} pairs fail");
    }
}
