//! Philox4x64-10, a counter-based pseudorandom number generator.
//!
//! Written from the published description in J. K. Salmon, M. A. Moraes,
//! R. O. Dror and D. E. Shaw, "Parallel Random Numbers: As Easy as 1, 2, 3",
//! Proceedings of SC11, 2011, section 4.3. The known-answer vectors in the
//! tests come from an independent implementation of the same algorithm
//! (numpy 2.5.5, `np.random.Philox`).

/// Multiplier of the S-box fed by counter words 0 and 3.
const M0: u64 = 0xD2E7470EE14C6C93;
/// Multiplier of the S-box fed by counter words 2 and 1.
const M1: u64 = 0xCA5A826395121157;
/// Weyl sequence increment of key word 0.
const W0: u64 = 0x9E3779B97F4A7C15;
/// Weyl sequence increment of key word 1.
const W1: u64 = 0xBB67AE8584CAA73B;

/// Number of rounds, the `10` in Philox4x64-10.
pub const ROUNDS: u32 = 10;

/// A keyed bijection on 256-bit counters: the key selects one of 2^128
/// permutations, and each counter maps to four 64-bit words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Philox {
    key: [u64; 2],
}

impl Philox {
    /// The generator keyed by `key`.
    pub const fn new(key: [u64; 2]) -> Self {
        Self { key }
    }

    /// The four 64-bit output words of `counter`.
    ///
    /// For a fixed key, distinct counters give distinct outputs.
    pub fn block(&self, counter: [u64; 4]) -> [u64; 4] {
        let [mut k0, mut k1] = self.key;
        let mut c = counter;
        for round in 0..ROUNDS {
            if round > 0 {
                k0 = k0.wrapping_add(W0);
                k1 = k1.wrapping_add(W1);
            }
            c = sbox(c, k0, k1);
        }
        c
    }
}

/// One round: a generalized Feistel function on each pair of words, with the
/// two pairs' right inputs swapped by the permutation box.
fn sbox(c: [u64; 4], k0: u64, k1: u64) -> [u64; 4] {
    let p0 = M0 as u128 * c[0] as u128;
    let p1 = M1 as u128 * c[2] as u128;
    [
        (p1 >> 64) as u64 ^ c[1] ^ k0,
        p1 as u64,
        (p0 >> 64) as u64 ^ c[3] ^ k1,
        p0 as u64,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each vector was produced with numpy 2.5.5 by
    //   np.random.Philox(key=key, counter=ctr - 1).random_raw(4)
    // because numpy advances the counter before emitting a block. The
    // counters below are the ones this function takes.
    const CASES: [([u64; 2], [u64; 4], [u64; 4]); 7] = [
        (
            [0, 0],
            [0, 0, 0, 0],
            [
                0x16554d9eca36314c,
                0xdb20fe9d672d0fdc,
                0xd7e772cee186176b,
                0x7e68b68aec7ba23b,
            ],
        ),
        (
            [0, 0],
            [1, 0, 0, 0],
            [
                0x2f4ba6408e4d89b,
                0x3dd62b0b9ca8c5b2,
                0x1c8667a55d902e79,
                0x907d7a052fd5b4dc,
            ],
        ),
        (
            [1, 2],
            [3, 4, 5, 6],
            [
                0x8fe589c1e3af7c9f,
                0x038145b0ab66e2b8,
                0x470dc167ada021e5,
                0xc747dda6a6db44d2,
            ],
        ),
        (
            [0x9E3779B97F4A7C15, 0xBB67AE8584CAA73B],
            [1, 0, 0, 0],
            [
                0xfa033c62a6049001,
                0x03beb58330ab297,
                0xd45d9d1ed2e72102,
                0xba38a9f383a1e7e2,
            ],
        ),
        (
            [0xDEADBEEF, 0xCAFEBABE],
            [0, 1, 2, 3],
            [
                0xc8992ad26eedeed0,
                0x869408be242411ca,
                0x17692fea971e1aeb,
                0xdca2bc9bb536ad8e,
            ],
        ),
        (
            [7, 0],
            [0, 0, 0, u64::MAX],
            [
                0x49bf9f2d8f83e035,
                0xe01e780cfd898bbf,
                0xe714d2f5d19dd393,
                0x3b406383a2903e25,
            ],
        ),
        (
            [u64::MAX; 2],
            [u64::MAX, 0, u64::MAX, 0],
            [
                0x3ca08e1aa00b3bc4,
                0x1a32fda2bb8d8ab8,
                0x8451c32cadb998f9,
                0x77912ac50668494e,
            ],
        ),
    ];

    #[test]
    fn known_answer_vectors() {
        for (key, ctr, expected) in CASES {
            assert_eq!(
                Philox::new(key).block(ctr),
                expected,
                "key {key:?} counter {ctr:?}"
            );
        }
    }

    #[test]
    fn distinct_counters_give_distinct_blocks() {
        let philox = Philox::new([0x1234_5678_9abc_def0, 0x0fed_cba9_8765_4321]);
        let mut seen = std::collections::HashSet::new();
        for k in 0..(1u64 << 16) {
            assert!(seen.insert(philox.block([k, 7, 0, 0])), "duplicate at {k}");
        }
        assert_eq!(seen.len(), 1 << 16);
    }

    #[test]
    fn key_changes_every_output_word() {
        let counter = [1, 2, 3, 4];
        let a = Philox::new([0, 0]).block(counter);
        let b = Philox::new([1, 0]).block(counter);
        let c = Philox::new([0, 1]).block(counter);
        for i in 0..4 {
            assert_ne!(a[i], b[i]);
            assert_ne!(a[i], c[i]);
        }
    }
}
