//! Two independent f64 lanes on the SSE2 and AArch64 NEON baselines. The
//! target-feature conditions on this module are the safety precondition for
//! the arithmetic instructions. Loads and stores accept unaligned arrays.

use std::ops::{Add, Div, Mul, Sub};

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::{
    float64x2_t as Native, vaddq_f64 as add, vdivq_f64 as div, vld1q_f64 as load, vmulq_f64 as mul,
    vsqrtq_f64 as sqrt, vst1q_f64 as store, vsubq_f64 as sub,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128d as Native, _mm_add_pd as add, _mm_div_pd as div, _mm_loadu_pd as load,
    _mm_mul_pd as mul, _mm_sqrt_pd as sqrt, _mm_storeu_pd as store, _mm_sub_pd as sub,
};

use super::{Block, Lane, Sink, Unsupported, TERMINALS};
use crate::bsim4::body::{lengths, lower_limit, upper_limit, BodyValue, DEFAULT_MIN_VBC};
use crate::bsim4::dc::{forward_biases, Body};

#[derive(Clone, Copy, Debug)]
struct Pair(Native);

impl Pair {
    fn load(values: &[f64; 2]) -> Self {
        // SAFETY: the array holds the two f64s read by the unaligned load.
        Self(unsafe { load(values.as_ptr()) })
    }

    fn lanes(self) -> [f64; 2] {
        let mut values = [0.0; 2];
        // SAFETY: the array has room for both lanes.
        unsafe { store(values.as_mut_ptr(), self.0) };
        values
    }
}

impl From<f64> for Pair {
    fn from(value: f64) -> Self {
        Self::load(&[value; 2])
    }
}

macro_rules! binary_op {
    ($trait:ident, $op:ident) => {
        impl $trait for Pair {
            type Output = Self;
            fn $op(self, rhs: Self) -> Self {
                // SAFETY: the module requires the target feature for this instruction.
                Self(unsafe { $op(self.0, rhs.0) })
            }
        }
    };
}

binary_op!(Add, add);
binary_op!(Sub, sub);
binary_op!(Mul, mul);
binary_op!(Div, div);

impl BodyValue for Pair {
    fn sqrt(self) -> Self {
        #[cfg(test)]
        PACKED_ROOTS.with(|count| count.set(count.get() + 1));
        // SAFETY: the module requires the target feature for this instruction.
        Self(unsafe { sqrt(self.0) })
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static PACKED_ROOTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Bias-independent body parameters, packed once in device order.
#[derive(Clone, Debug)]
struct Group {
    vbc: Pair,
    upper: Pair,
    phis: Pair,
    charge_density: Pair,
    coxe: Pair,
}

impl Group {
    fn new(lanes: &[Result<Lane, Unsupported>; 2]) -> Option<Self> {
        let [Ok(left), Ok(right)] = lanes else {
            return None;
        };
        let cards = [&left.dc, &right.dc];
        let sizes = [
            &left.dc.setup.as_ref()?.sized,
            &right.dc.setup.as_ref()?.sized,
        ];
        let vbc = std::array::from_fn(|i| cards[i].vbc(sizes[i]));
        // The scalar continuation at a more distant lower bound uses hypot.
        if !vbc.iter().all(|&v| v >= DEFAULT_MIN_VBC) {
            return None;
        }
        let phis = Pair::load(&sizes.map(|s| s.phis));
        Some(Self {
            vbc: Pair::load(&vbc),
            upper: Pair::from(0.95) * phis,
            phis,
            charge_density: Pair::load(&cards.map(|dc| dc.depletion_charge_density())),
            coxe: Pair::load(&cards.map(|dc| dc.coxe())),
        })
    }

    fn bodies(&self, vbs: [f64; 2]) -> [Body<false>; 2] {
        let limited = lower_limit(Pair::load(&vbs), self.vbc);
        let effective = upper_limit(limited, self.upper);
        let [xdep, lt] = lengths(self.phis, effective, self.charge_density, self.coxe);
        let [effective, xdep, lt] = [effective, xdep, lt].map(Pair::lanes);
        std::array::from_fn(|i| Body {
            vbs_eff: effective[i].into(),
            xdep: xdep[i].into(),
            lt: lt[i].into(),
        })
    }
}

#[derive(Clone, Debug)]
pub(super) struct Groups(Vec<Option<Group>>);

impl Groups {
    pub(super) fn new(lanes: &[Result<Lane, Unsupported>]) -> Self {
        Self(lanes.as_chunks::<2>().0.iter().map(Group::new).collect())
    }

    pub(super) fn evaluate(
        &self,
        block: &Block,
        v: [&[f64]; TERMINALS],
        out: &mut impl Sink,
    ) -> usize {
        for (pair, (group, devices)) in self
            .0
            .iter()
            .zip(block.lanes.as_chunks::<2>().0)
            .enumerate()
        {
            let first = pair * 2;
            let (Some(group), [Ok(left), Ok(right)]) = (group, devices) else {
                block.scalar_lanes(first..first + 2, v, out);
                continue;
            };
            let [d, g, s, b] =
                v.map(|column| Pair::load(column[first..first + 2].try_into().unwrap()));
            let [ds, gs, bs] = [d - s, g - s, b - s].map(Pair::lanes);
            let devices = [left, right];
            let at: [_; 2] = std::array::from_fn(|i| {
                let lane = devices[i];
                lane.dc
                    .intrinsic_biases(&lane.instance, ds[i], gs[i], bs[i])
            });
            // A failed solve has no body bias. Its placeholder stays in its
            // own lane and the original refusal is written to the outputs.
            let bodies = group.bodies(at.each_ref().map(|r| {
                r.as_ref()
                    .map_or(0.0, |a| forward_biases(a.vds, a.vgs, a.vbs).2)
            }));
            for (i, (at, body)) in at.into_iter().zip(bodies).enumerate() {
                let lane = devices[i];
                out.set(
                    first + i,
                    at.and_then(|a| {
                        let point = lane.dc.evaluate_intrinsic(&lane.instance, a, Some(body))?;
                        Ok((a, point))
                    }),
                );
            }
        }
        self.0.len() * 2
    }
}
