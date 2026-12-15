//! The three evaluation forms the study compares, over one toy model core.
//!
//! - **Batched**: struct of arrays, one instance per lane, so the compiler
//!   can put a fixed-width block of instances in SIMD registers. This is
//!   the form a Verilog-A-to-batched compiler would emit.
//! - **Scalar direct**: one in-crate call per instance that is not inlined,
//!   so nothing is shared between calls. This is how a classic simulator
//!   with built-in models evaluates a device.
//! - **Scalar opaque ABI**: one call per instance through a function
//!   pointer and raw buffers read from a descriptor at run time. This is
//!   the shape of a model loaded from a compiled shared object. The ABI is
//!   a stand-in written here, not any published model interface.

use super::toy::{
    mosfet_core, resistor_core, MosfetIn, MosfetOut, MosfetParams, ResistorIn, ResistorOut,
    ResistorParams,
};
use std::ptr::{self, from_mut, from_ref};

/// One instance as a loaded model holds it: parameters, inputs and outputs
/// contiguous, in a byte layout the model chose.
#[repr(C)]
#[derive(Clone, Debug, PartialEq)]
pub struct Instance<P, I, O> {
    pub params: P,
    pub inputs: I,
    pub outputs: O,
}

/// Stand-in for the per-instance evaluation entry point of a loaded model.
pub type EvalAbi = unsafe extern "C" fn(params: *const f64, inputs: *const f64, outputs: *mut f64);

/// Stand-in for a loaded model's descriptor, read at run time.
#[repr(C)]
pub struct ModelAbi {
    pub n_params: usize,
    pub n_inputs: usize,
    pub n_outputs: usize,
    pub eval: EvalAbi,
}

unsafe fn read(p: *const f64, k: usize) -> f64 {
    unsafe { ptr::read(p.add(k)) }
}

// Resistor ------------------------------------------------------------------

/// Batched resistor data.
#[derive(Clone, Debug, PartialEq)]
pub struct ResistorSoa {
    pub g: Vec<f64>,
    pub v: Vec<f64>,
    pub i: Vec<f64>,
    pub out_g: Vec<f64>,
}

impl ResistorSoa {
    /// Columns holding the same instances as `insts`.
    pub fn from_instances(insts: &[Instance<ResistorParams, ResistorIn, ResistorOut>]) -> Self {
        let n = insts.len();
        let mut soa = Self {
            g: Vec::with_capacity(n),
            v: Vec::with_capacity(n),
            i: vec![0.0; n],
            out_g: vec![0.0; n],
        };
        for x in insts {
            soa.g.push(x.params.g);
            soa.v.push(x.inputs.v);
        }
        soa
    }

    #[cfg(test)]
    pub fn outputs(&self) -> Vec<ResistorOut> {
        self.i
            .iter()
            .zip(&self.out_g)
            .map(|(&i, &g)| ResistorOut { i, g })
            .collect()
    }
}

/// Batched evaluation: every instance of the block.
pub fn run_resistor_batched(d: &mut ResistorSoa) {
    for ((g, v), (i, out_g)) in
        d.g.iter()
            .zip(&d.v)
            .zip(d.i.iter_mut().zip(d.out_g.iter_mut()))
    {
        let o = resistor_core(&ResistorParams { g: *g }, &ResistorIn { v: *v });
        *i = o.i;
        *out_g = o.g;
    }
}

#[inline(never)]
fn resistor_eval_direct(p: &ResistorParams, i: &ResistorIn) -> ResistorOut {
    resistor_core(p, i)
}

/// One direct call per instance.
pub fn run_resistor_scalar_direct(insts: &mut [Instance<ResistorParams, ResistorIn, ResistorOut>]) {
    for x in insts {
        x.outputs = resistor_eval_direct(&x.params, &x.inputs);
    }
}

#[inline(never)]
unsafe extern "C" fn resistor_eval_abi(params: *const f64, inputs: *const f64, outputs: *mut f64) {
    // SAFETY: the caller guarantees live buffers of the descriptor's sizes.
    unsafe {
        let o = resistor_core(
            &ResistorParams { g: read(params, 0) },
            &ResistorIn { v: read(inputs, 0) },
        );
        *outputs.add(0) = o.i;
        *outputs.add(1) = o.g;
    }
}

/// The resistor's stand-in descriptor.
pub fn resistor_abi() -> ModelAbi {
    ModelAbi {
        n_params: 1,
        n_inputs: 1,
        n_outputs: 2,
        eval: resistor_eval_abi,
    }
}

/// One opaque-ABI call per instance.
pub fn run_resistor_scalar_abi(
    abi: &ModelAbi,
    insts: &mut [Instance<ResistorParams, ResistorIn, ResistorOut>],
) {
    debug_assert_eq!((abi.n_params, abi.n_inputs, abi.n_outputs), (1, 1, 2));
    for x in insts {
        // SAFETY: each buffer is a `repr(C)` struct of `f64` with the
        // asserted counts, live for the call.
        unsafe {
            (abi.eval)(
                from_ref(&x.params).cast(),
                from_ref(&x.inputs).cast(),
                from_mut(&mut x.outputs).cast(),
            );
        }
    }
}

// Toy n-MOSFET --------------------------------------------------------------

/// Batched toy n-MOSFET data.
#[derive(Clone, Debug, PartialEq)]
pub struct MosfetSoa {
    pub k: Vec<f64>,
    pub vt0: Vec<f64>,
    pub gamma: Vec<f64>,
    pub sqrt_phi: Vec<f64>,
    pub phi: Vec<f64>,
    pub lam: Vec<f64>,
    pub n_vt: Vec<f64>,
    pub vgs: Vec<f64>,
    pub vds: Vec<f64>,
    pub vbs: Vec<f64>,
    pub id: Vec<f64>,
    pub gm: Vec<f64>,
    pub gds: Vec<f64>,
    pub gmb: Vec<f64>,
}

impl MosfetSoa {
    /// Columns holding the same instances as `insts`.
    pub fn from_instances(insts: &[Instance<MosfetParams, MosfetIn, MosfetOut>]) -> Self {
        let n = insts.len();
        let mut soa = Self {
            k: Vec::with_capacity(n),
            vt0: Vec::with_capacity(n),
            gamma: Vec::with_capacity(n),
            sqrt_phi: Vec::with_capacity(n),
            phi: Vec::with_capacity(n),
            lam: Vec::with_capacity(n),
            n_vt: Vec::with_capacity(n),
            vgs: Vec::with_capacity(n),
            vds: Vec::with_capacity(n),
            vbs: Vec::with_capacity(n),
            id: vec![0.0; n],
            gm: vec![0.0; n],
            gds: vec![0.0; n],
            gmb: vec![0.0; n],
        };
        for x in insts {
            let p = &x.params;
            let i = &x.inputs;
            soa.k.push(p.k);
            soa.vt0.push(p.vt0);
            soa.gamma.push(p.gamma);
            soa.sqrt_phi.push(p.sqrt_phi);
            soa.phi.push(p.phi);
            soa.lam.push(p.lam);
            soa.n_vt.push(p.n_vt);
            soa.vgs.push(i.vgs);
            soa.vds.push(i.vds);
            soa.vbs.push(i.vbs);
        }
        soa
    }

    #[cfg(test)]
    pub fn outputs(&self) -> Vec<MosfetOut> {
        (0..self.id.len())
            .map(|j| MosfetOut {
                id: self.id[j],
                gm: self.gm[j],
                gds: self.gds[j],
                gmb: self.gmb[j],
            })
            .collect()
    }
}

/// Batched evaluation: every instance of the block, in the toy model's
/// `SMOOTH` variant.
pub fn run_mosfet_batched<const SMOOTH: bool>(d: &mut MosfetSoa) {
    let n = d.vgs.len();
    for j in 0..n {
        let p = MosfetParams {
            k: d.k[j],
            vt0: d.vt0[j],
            gamma: d.gamma[j],
            sqrt_phi: d.sqrt_phi[j],
            phi: d.phi[j],
            lam: d.lam[j],
            n_vt: d.n_vt[j],
        };
        let i = MosfetIn {
            vgs: d.vgs[j],
            vds: d.vds[j],
            vbs: d.vbs[j],
        };
        let o = mosfet_core::<SMOOTH>(&p, &i);
        d.id[j] = o.id;
        d.gm[j] = o.gm;
        d.gds[j] = o.gds;
        d.gmb[j] = o.gmb;
    }
}

#[inline(never)]
fn mosfet_eval_direct<const SMOOTH: bool>(p: &MosfetParams, i: &MosfetIn) -> MosfetOut {
    mosfet_core::<SMOOTH>(p, i)
}

/// One direct call per instance, in the toy model's `SMOOTH` variant.
pub fn run_mosfet_scalar_direct<const SMOOTH: bool>(
    insts: &mut [Instance<MosfetParams, MosfetIn, MosfetOut>],
) {
    for x in insts {
        x.outputs = mosfet_eval_direct::<SMOOTH>(&x.params, &x.inputs);
    }
}

#[inline(never)]
unsafe fn mosfet_eval_buffer<const SMOOTH: bool>(
    params: *const f64,
    inputs: *const f64,
    outputs: *mut f64,
) {
    // SAFETY: the caller guarantees live buffers of the descriptor's sizes.
    unsafe {
        let p = MosfetParams {
            k: read(params, 0),
            vt0: read(params, 1),
            gamma: read(params, 2),
            sqrt_phi: read(params, 3),
            phi: read(params, 4),
            lam: read(params, 5),
            n_vt: read(params, 6),
        };
        let i = MosfetIn {
            vgs: read(inputs, 0),
            vds: read(inputs, 1),
            vbs: read(inputs, 2),
        };
        let o = mosfet_core::<SMOOTH>(&p, &i);
        *outputs.add(0) = o.id;
        *outputs.add(1) = o.gm;
        *outputs.add(2) = o.gds;
        *outputs.add(3) = o.gmb;
    }
}

#[inline(never)]
unsafe extern "C" fn mosfet_eval_abi_smooth(
    params: *const f64,
    inputs: *const f64,
    outputs: *mut f64,
) {
    // SAFETY: delegated to the caller's guarantee.
    unsafe { mosfet_eval_buffer::<true>(params, inputs, outputs) }
}

#[inline(never)]
unsafe extern "C" fn mosfet_eval_abi_hard(
    params: *const f64,
    inputs: *const f64,
    outputs: *mut f64,
) {
    // SAFETY: delegated to the caller's guarantee.
    unsafe { mosfet_eval_buffer::<false>(params, inputs, outputs) }
}

/// The toy n-MOSFET's stand-in descriptor for one variant.
pub fn mosfet_abi(smooth: bool) -> ModelAbi {
    ModelAbi {
        n_params: 7,
        n_inputs: 3,
        n_outputs: 4,
        eval: if smooth {
            mosfet_eval_abi_smooth
        } else {
            mosfet_eval_abi_hard
        },
    }
}

/// One opaque-ABI call per instance.
pub fn run_mosfet_scalar_abi(
    abi: &ModelAbi,
    insts: &mut [Instance<MosfetParams, MosfetIn, MosfetOut>],
) {
    debug_assert_eq!((abi.n_params, abi.n_inputs, abi.n_outputs), (7, 3, 4));
    for x in insts {
        // SAFETY: each buffer is a `repr(C)` struct of `f64` with the
        // asserted counts, live for the call.
        unsafe {
            (abi.eval)(
                from_ref(&x.params).cast(),
                from_ref(&x.inputs).cast(),
                from_mut(&mut x.outputs).cast(),
            );
        }
    }
}
