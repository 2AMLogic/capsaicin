//! The guarantee of `docs/monte-carlo.md`: the draws of sample `k` do not
//! depend on the thread count, the partition of samples or the order in
//! which samples are generated.

use std::thread;

use capsaicin::monte_carlo::{Sampler, Seed};

const SEED: Seed = Seed([0x0dd0_0dd0_0dd0_0dd0, 0xfeed_feed_feed_feed]);
const SAMPLES: u64 = 4096;
const STREAMS: u64 = 64;

/// Everything the run draws for one `(sample, stream)`, with the floating
/// point values held as bit patterns so that equality is exact.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Draw {
    words: [u64; 4],
    uniform: u64,
    normal: u64,
}

const ZERO: Draw = Draw {
    words: [0; 4],
    uniform: 0,
    normal: 0,
};

fn draw(sampler: &Sampler, k: u64, s: u64) -> Draw {
    let sample = sampler.sample(k);
    Draw {
        words: sample.words(s),
        uniform: sample.uniform(s).to_bits(),
        normal: sample.normal(s).to_bits(),
    }
}

fn index(k: u64, s: u64) -> usize {
    (k * STREAMS + s) as usize
}

fn empty_run() -> Vec<Draw> {
    vec![ZERO; (SAMPLES * STREAMS) as usize]
}

/// The run generated sample by sample on one thread.
fn reference() -> Vec<Draw> {
    let sampler = Sampler::new(SEED);
    let mut out = empty_run();
    for k in 0..SAMPLES {
        for s in 0..STREAMS {
            out[index(k, s)] = draw(&sampler, k, s);
        }
    }
    out
}

/// One thread per group: each thread draws the samples it was given, in the
/// order it was given them, and the results are scattered into place.
fn by_scatter(groups: Vec<Vec<u64>>) -> Vec<Draw> {
    let mut out = empty_run();
    thread::scope(|scope| {
        let handles: Vec<_> = groups
            .into_iter()
            .map(|mine| {
                scope.spawn(move || {
                    let sampler = Sampler::new(SEED);
                    let mut draws = Vec::with_capacity(mine.len() * STREAMS as usize);
                    for k in mine {
                        for s in 0..STREAMS {
                            draws.push((index(k, s), draw(&sampler, k, s)));
                        }
                    }
                    draws
                })
            })
            .collect();
        for handle in handles {
            for (i, d) in handle.join().unwrap() {
                out[i] = d;
            }
        }
    });
    out
}

/// Each thread owns one contiguous block of the output.
fn by_chunks(threads: u64) -> Vec<Draw> {
    let block = (SAMPLES / threads * STREAMS) as usize;
    let mut out = empty_run();
    thread::scope(|scope| {
        for (t, chunk) in out.chunks_mut(block).enumerate() {
            let first = (t * block) as u64 / STREAMS;
            scope.spawn(move || {
                let sampler = Sampler::new(SEED);
                for (i, d) in chunk.iter_mut().enumerate() {
                    *d = draw(&sampler, first + i as u64 / STREAMS, i as u64 % STREAMS);
                }
            });
        }
    });
    out
}

/// A deterministic pseudo-random permutation of the sample indices.
fn shuffled() -> Vec<u64> {
    let mut ks: Vec<u64> = (0..SAMPLES).collect();
    let mut state = 0x2545_f491_4f6c_dd1du64;
    for i in (1..ks.len()).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ks.swap(i, (state >> 33) as usize % (i + 1));
    }
    ks
}

#[test]
fn draws_are_identical_for_any_thread_count_partition_and_order() {
    let want = reference();
    assert!(want.iter().any(|d| *d != ZERO));

    let mut runs = vec![(String::from("one thread"), want.clone())];
    runs.push((
        String::from("reverse order"),
        by_scatter(vec![(0..SAMPLES).rev().collect()]),
    ));
    runs.push((
        String::from("one sample per thread"),
        by_scatter((0..SAMPLES).map(|k| vec![k]).collect()),
    ));
    let ks = shuffled();
    for threads in [2u64, 3, 4, 8, 16, 64, 333] {
        let groups: Vec<Vec<u64>> = ks
            .chunks((SAMPLES / threads) as usize)
            .map(<[u64]>::to_vec)
            .collect();
        runs.push((
            format!("{threads} threads, shuffled blocks"),
            by_scatter(groups),
        ));
        let groups: Vec<Vec<u64>> = (0..threads)
            .map(|t| (t..SAMPLES).step_by(threads as usize).collect())
            .collect();
        runs.push((
            format!("{threads} threads, interleaved"),
            by_scatter(groups),
        ));
        if SAMPLES.is_multiple_of(threads) {
            runs.push((
                format!("{threads} threads, contiguous blocks"),
                by_chunks(threads),
            ));
        }
    }
    for (name, got) in &runs {
        assert_eq!(got, &want, "{name}");
    }
}

#[test]
fn a_reduction_in_sample_order_is_independent_of_the_partition() {
    let per_stream = |groups: Vec<Vec<u64>>| -> Vec<f64> {
        let run = by_scatter(groups);
        (0..STREAMS)
            .map(|s| {
                (0..SAMPLES)
                    .map(|k| f64::from_bits(run[index(k, s)].normal))
                    .sum::<f64>()
            })
            .collect()
    };
    let one = per_stream(vec![(0..SAMPLES).collect()]);
    let halves = per_stream(vec![
        (0..SAMPLES / 2).collect(),
        (SAMPLES / 2..SAMPLES).collect(),
    ]);
    let shuffled = per_stream(vec![shuffled()]);
    assert_eq!(one, halves);
    assert_eq!(one, shuffled);
}
