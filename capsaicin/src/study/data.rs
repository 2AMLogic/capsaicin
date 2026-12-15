//! Deterministic instance data for the study.
//!
//! Every buffer is drawn from one 64-bit linear congruential generator, so
//! a seed and a count reproduce it exactly.

use super::modes::Instance;
use super::toy::{
    MosfetIn, MosfetOut, MosfetParams, Resistor, ResistorIn, ResistorOut, ResistorParams, ToyMosfet,
};

/// One step of a 64-bit linear congruential generator, as a value in `[0, 1)`.
pub fn lcg(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    ((*state >> 11) as f64) / (1u64 << 53) as f64
}

fn between(state: &mut u64, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * lcg(state)
}

/// `n` resistor instances: `r` from 1 ohm to 100 kohm, `v` from -1.2 V to 1.2 V.
pub fn resistor_aos(n: usize, seed: u64) -> Vec<Instance<ResistorParams, ResistorIn, ResistorOut>> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            let r = between(&mut state, 1.0, 1e5);
            let v = between(&mut state, -1.2, 1.2);
            Instance {
                params: Resistor { r }.prepare(),
                inputs: ResistorIn { v },
                outputs: ResistorOut::default(),
            }
        })
        .collect()
}

/// `n` toy n-MOSFET instances. Model parameters and geometry are drawn per
/// instance; the biases are `vgs` in [-0.2, 1.2] V, `vds` in [1 mV, 1.2] V
/// and `vbs` in [-0.9, 0] V.
pub fn mosfet_aos(n: usize, seed: u64) -> Vec<Instance<MosfetParams, MosfetIn, MosfetOut>> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            let model = ToyMosfet {
                vt0: between(&mut state, 0.3, 0.5),
                kp: 150e-6,
                gamma: between(&mut state, 0.3, 0.7),
                phi: 0.7,
                lam: between(&mut state, 0.02, 0.2),
                w: between(&mut state, 0.15e-6, 10e-6),
                l: between(&mut state, 0.13e-6, 2e-6),
                n: between(&mut state, 1.2, 1.6),
            };
            Instance {
                params: model.prepare(),
                inputs: MosfetIn {
                    vgs: between(&mut state, -0.2, 1.2),
                    vds: between(&mut state, 0.001, 1.2),
                    vbs: between(&mut state, -0.9, 0.0),
                },
                outputs: MosfetOut::default(),
            }
        })
        .collect()
}
