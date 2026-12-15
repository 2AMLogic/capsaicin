//! Counter-based Monte Carlo sampling, as specified in
//! `docs/monte-carlo.md`.
//!
//! Sample `k` of a run is a pure function of the run's [`Seed`] and `k`:
//! every statistical draw is addressed by `(seed, sample, stream)` and
//! nothing else, so samples can be generated in any order on any number of
//! threads with bit-identical results.

pub mod acceptance;

mod philox;

use core::f64::consts::TAU;
use philox::Philox;

/// 128-bit seed of a Monte Carlo run. It keys the generator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seed(pub [u64; 2]);

/// A seeded run. Creating one is cheap; it holds no mutable state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sampler {
    philox: Philox,
}

/// All statistical draws of one sample.
#[derive(Clone, Copy, Debug)]
pub struct Sample<'a> {
    philox: &'a Philox,
    index: u64,
}

impl Sampler {
    /// The run with the given `seed`.
    pub const fn new(seed: Seed) -> Self {
        Self {
            philox: Philox::new(seed.0),
        }
    }

    /// Sample `k`. Calling this for the same `k` twice gives equal draws.
    pub const fn sample(&self, k: u64) -> Sample<'_> {
        Sample {
            philox: &self.philox,
            index: k,
        }
    }
}

impl Sample<'_> {
    /// The index of this sample within its run.
    pub const fn index(&self) -> u64 {
        self.index
    }

    /// The four 64-bit words addressed by `stream`.
    pub fn words(&self, stream: u64) -> [u64; 4] {
        self.philox.block([self.index, stream, 0, 0])
    }

    /// A uniform number in `[0, 1)` with 53-bit resolution, from word 0.
    pub fn uniform(&self, stream: u64) -> f64 {
        uniform01(self.words(stream)[0])
    }

    /// A standard normal number from words 0 and 1, by the Box-Muller
    /// transform.
    pub fn normal(&self, stream: u64) -> f64 {
        normal(self.words(stream))
    }
}

fn uniform01(word: u64) -> f64 {
    (word >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

fn normal(words: [u64; 4]) -> f64 {
    // The forced low bit keeps u1 inside (0, 1), so the logarithm is finite.
    let u1 = ((words[0] >> 11) | 1) as f64 * 2.0f64.powi(-53);
    let u2 = (words[1] >> 11) as f64 * 2.0f64.powi(-53);
    (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: Seed = Seed([0x5eed_5eed_5eed_5eed, 0x1234_5678_9abc_def0]);

    fn normals(stream: u64, n: u64) -> Vec<f64> {
        let sampler = Sampler::new(SEED);
        (0..n).map(|k| sampler.sample(k).normal(stream)).collect()
    }

    fn mean(xs: &[f64]) -> f64 {
        xs.iter().sum::<f64>() / xs.len() as f64
    }

    fn std(xs: &[f64]) -> f64 {
        let m = mean(xs);
        (xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (xs.len() - 1) as f64).sqrt()
    }

    fn correlation(xs: &[f64], ys: &[f64]) -> f64 {
        let (mx, my) = (mean(xs), mean(ys));
        let sxy: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
        sxy / (std(xs) * std(ys) * (xs.len() - 1) as f64)
    }

    #[test]
    fn a_draw_depends_only_on_seed_sample_and_stream() {
        let sampler = Sampler::new(SEED);
        for k in [0u64, 1, 1000, u64::MAX] {
            for s in [0u64, 1, 999] {
                assert_eq!(
                    sampler.sample(k).words(s),
                    Sampler::new(SEED).sample(k).words(s)
                );
                assert_eq!(sampler.sample(k).uniform(s), sampler.sample(k).uniform(s));
                assert_eq!(sampler.sample(k).normal(s), sampler.sample(k).normal(s));
            }
        }
        let other = sampler.sample(7).words(3);
        assert_eq!(Sampler::new(SEED).sample(7).words(3), other);
        assert_ne!(Sampler::new(Seed([0, 0])).sample(7).words(3), other);
        assert_ne!(sampler.sample(7).words(4), other);
        assert_ne!(sampler.sample(8).words(3), other);
    }

    #[test]
    fn sample_reports_its_index() {
        let sampler = Sampler::new(SEED);
        assert_eq!(sampler.sample(41).index(), 41);
    }

    #[test]
    fn counter_layout_is_sample_then_stream() {
        let sampler = Sampler::new(SEED);
        let philox = Philox::new(SEED.0);
        assert_eq!(sampler.sample(5).words(9), philox.block([5, 9, 0, 0]));
    }

    #[test]
    fn uniforms_fill_the_unit_interval_on_its_53_bit_grid() {
        let sampler = Sampler::new(SEED);
        let n = 200_000u64;
        let mut sum = 0.0;
        for k in 0..n {
            let u = sampler.sample(k).uniform(0);
            assert!((0.0..1.0).contains(&u), "{u}");
            assert_eq!(u * 2f64.powi(53), (u * 2f64.powi(53)).round());
            sum += u;
        }
        let m = sum / n as f64;
        assert!((m - 0.5).abs() < 0.005, "mean {m}");
    }

    #[test]
    fn uniform_word_zero_and_normal_words_agree_with_the_block() {
        let sampler = Sampler::new(SEED);
        let sample = sampler.sample(3);
        let words = sample.words(11);
        assert_eq!(sample.uniform(11), (words[0] >> 11) as f64 * 2f64.powi(-53));
        let u1 = ((words[0] >> 11) | 1) as f64 * 2f64.powi(-53);
        let u2 = (words[1] >> 11) as f64 * 2f64.powi(-53);
        assert_eq!(
            sample.normal(11),
            (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
        );
    }

    #[test]
    fn normals_have_standard_normal_moments() {
        let n = 200_000u64;
        let xs = normals(0, n);
        let m = mean(&xs);
        let s = std(&xs);
        let skew = xs.iter().map(|x| (x - m).powi(3)).sum::<f64>() / n as f64 / s.powi(3);
        let kurt = xs.iter().map(|x| (x - m).powi(4)).sum::<f64>() / n as f64 / s.powi(4);
        assert!(m.abs() < 0.01, "mean {m}");
        assert!((s - 1.0).abs() < 0.01, "std {s}");
        assert!(skew.abs() < 0.025, "skewness {skew}");
        assert!((kurt - 3.0).abs() < 0.06, "kurtosis {kurt}");
        let max = xs.iter().fold(0.0f64, |a, x| a.max(x.abs()));
        assert!(
            max <= (2.0 * 53.0 * core::f64::consts::LN_2).sqrt(),
            "max {max}"
        );
    }

    #[test]
    fn normals_are_standard_in_every_stream() {
        let n = 20_000u64;
        for stream in [0u64, 1, 2, 1000, u64::MAX] {
            let xs = normals(stream, n);
            assert!(mean(&xs).abs() < 0.03, "stream {stream}");
            assert!((std(&xs) - 1.0).abs() < 0.03, "stream {stream}");
        }
    }

    #[test]
    fn streams_are_unrelated() {
        let n = 100_000u64;
        let a = normals(0, n);
        for other in [1u64, 2, 500] {
            let r = correlation(&a, &normals(other, n));
            assert!(r.abs() < 0.02, "stream {other}: correlation {r}");
        }
        let sampler = Sampler::new(SEED);
        let u: Vec<f64> = (0..n).map(|k| sampler.sample(k).uniform(7)).collect();
        let z: Vec<f64> = (0..n).map(|k| sampler.sample(k).normal(8)).collect();
        let r = correlation(&u, &z);
        assert!(r.abs() < 0.02, "uniform against normal: correlation {r}");
    }
}
