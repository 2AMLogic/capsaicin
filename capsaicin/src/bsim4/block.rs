//! A struct-of-arrays block of BSIM4 instances.
//!
//! [`Block::new`] does, once per instance, the setup [`Dc::evaluate`] repeats
//! on every call: geometry and temperature scaling of the card, the checks
//! of the scaled parameters, the effective dimensions and the two junction
//! diodes. [`Block::evaluate`] then reads terminal voltages in the
//! `[terminal][lane]` layout of [`newton`](crate::newton) and writes every
//! quantity of the [`OperatingPoint`] in a `[field][lane]` layout.
//!
//! On x86-64 with SSE2 and AArch64 with NEON, a pair with cached setup
//! and both lower body-bias limits at or above −30 V shares packed voltage
//! subtraction, body-bias limiting and depletion-length arithmetic. The
//! terminal and substrate networks solve independently. Other pairs, an
//! unpaired lane and other targets use the scalar path. [`Block::evaluate_scalar`]
//! selects that path for the whole block.

use super::dc::{Dc, Intrinsic, LeakageConductances, OperatingPoint, Setup, Unsupported};
use super::params::Instance;

#[cfg(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_feature = "neon"),
))]
mod simd;

#[cfg(not(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_feature = "neon"),
)))]
mod simd {
    use super::{Block, Lane, Sink, Unsupported};

    #[derive(Clone, Debug)]
    pub(super) struct Groups;

    impl Groups {
        pub(super) fn new(_: &[Result<Lane, Unsupported>]) -> Self {
            Self
        }
        pub(super) fn evaluate(&self, _: &Block, _: [&[f64]; 4], _: &mut impl Sink) -> usize {
            0
        }
    }
}

#[cfg(test)]
thread_local! {
    /// Evaluations of the channel core on this thread, for the profile.
    pub(super) static CORE_CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Evaluations of a junction diode's current on this thread.
    pub(super) static DIODE_CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Terminals of an instance, in the order of the voltage layout: drain,
/// gate, source, bulk.
const TERMINALS: usize = 4;

macro_rules! fields {
    ($($variant:ident => $($member:ident).+,)*) => {
        /// A quantity of [`Outputs`], one per number of [`OperatingPoint`].
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Field {
            $(
                #[doc = concat!("`OperatingPoint::", stringify!($($member).+), "`.")]
                $variant,
            )*
        }

        impl Field {
            /// Every field, in the order of the output layout.
            pub const ALL: &'static [Field] = &[$(Field::$variant),*];

            /// This field of an operating point.
            pub fn of(self, point: &OperatingPoint) -> f64 {
                match self {
                    $(Field::$variant => point.$($member).+,)*
                }
            }
        }
    };
}

fields! {
    Vth => vth,
    Vgsteff => vgsteff,
    Vdsat => vdsat,
    Vdseff => vdseff,
    Id => id,
    Isub => isub,
    Igidl => igidl,
    Igisl => igisl,
    Ibs => ibs,
    Ibd => ibd,
    Gbs => gbs,
    Gbd => gbd,
    GidlGm => gidl.gm,
    GidlGds => gidl.gds,
    GidlGmb => gidl.gmb,
    GislGm => gisl.gm,
    GislGds => gisl.gds,
    GislGmb => gisl.gmb,
    Gm => gm,
    Gds => gds,
    Gmb => gmb,
    Abulk => abulk,
    Ueff => ueff,
    Leff => leff,
    Weff => weff,
}

/// Where an evaluation puts each lane: the [`Outputs`] of a sweep, or the
/// matrix entries of [`MosfetBlock`](super::MosfetBlock).
pub(super) trait Sink {
    /// The solved intrinsic biases and the operating point of `lane`, or
    /// why it has none.
    fn set(&mut self, lane: usize, result: Result<(Intrinsic, OperatingPoint), Unsupported>);
}

impl Sink for Outputs {
    fn set(&mut self, lane: usize, result: Result<(Intrinsic, OperatingPoint), Unsupported>) {
        Outputs::set(self, lane, result.map(|(_, point)| point));
    }
}

#[derive(Clone, Debug)]
struct Lane {
    /// The card scaled to the instance, with its setup.
    dc: Dc,
    instance: Instance,
}

/// Instances of BSIM4 devices, set up once and evaluated together. The lanes
/// may take different cards, polarities and temperatures.
#[derive(Clone, Debug)]
pub struct Block {
    lanes: Vec<Result<Lane, Unsupported>>,
    groups: simd::Groups,
}

impl Block {
    /// Sets up one lane per card and instance, in order. A lane whose card
    /// and instance [`Dc::evaluate`] refuses at every bias keeps that
    /// refusal, which every evaluation reports for it alone.
    pub fn new<'a>(devices: impl IntoIterator<Item = (&'a Dc, &'a Instance)>) -> Self {
        let lanes: Vec<_> = devices
            .into_iter()
            .map(|(card, instance)| {
                let mut dc = card.for_current(instance)?;
                // Where one of these refuses, leave the refusal to the
                // evaluation, which may meet another one first.
                if let (Ok(sized), Ok(diodes)) = (dc.size(instance), dc.diodes(instance)) {
                    dc.setup = Some(Setup { sized, diodes });
                }
                Ok(Lane {
                    dc,
                    instance: instance.clone(),
                })
            })
            .collect();
        let groups = simd::Groups::new(&lanes);
        Self { lanes, groups }
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.lanes.len()
    }

    /// Evaluates every lane at the node voltages `v`, in volts, in the
    /// `[terminal][lane]` layout with the terminals drain, gate, source and
    /// bulk: the voltage of terminal `t` of lane `i` is `v[t * lanes + i]`.
    /// No lane affects another, and a refused lane holds NaN in every field.
    ///
    /// # Panics
    ///
    /// If `v` does not hold four voltages per lane, or `out` was made for
    /// another number of lanes.
    pub fn evaluate(&self, v: &[f64], out: &mut Outputs) {
        self.check_layout(v, out);
        self.evaluate_into(self.columns(v), out);
    }

    /// The drain, gate, source and bulk columns of a `[terminal][lane]`
    /// layout.
    fn columns<'a>(&self, v: &'a [f64]) -> [&'a [f64]; TERMINALS] {
        std::array::from_fn(|t| &v[t * self.lanes()..][..self.lanes()])
    }

    /// [`Self::evaluate`] into any sink, from one column of voltages per
    /// terminal, wherever each of them is held.
    pub(super) fn evaluate_into(&self, v: [&[f64]; TERMINALS], out: &mut impl Sink) {
        let done = self.groups.evaluate(self, v, out);
        self.scalar_lanes(done..self.lanes(), v, out);
    }

    /// The scaled card and the instance of `lane`, unless setup refused it.
    pub(super) fn device(&self, lane: usize) -> Result<(&Dc, &Instance), Unsupported> {
        self.lanes[lane]
            .as_ref()
            .map(|lane| (&lane.dc, &lane.instance))
            .map_err(Clone::clone)
    }

    /// Evaluates all lanes with scalar arithmetic, with the same layouts
    /// and panics as [`Self::evaluate`].
    pub fn evaluate_scalar(&self, v: &[f64], out: &mut Outputs) {
        self.check_layout(v, out);
        self.scalar_lanes(0..self.lanes(), self.columns(v), out);
    }

    fn check_layout(&self, v: &[f64], out: &Outputs) {
        assert_eq!(v.len(), TERMINALS * self.lanes(), "four voltages per lane");
        assert_eq!(out.lanes(), self.lanes(), "outputs for this block's lanes");
    }

    fn scalar_lanes(
        &self,
        range: std::ops::Range<usize>,
        v: [&[f64]; TERMINALS],
        out: &mut impl Sink,
    ) {
        for i in range {
            let lane = &self.lanes[i];
            let [d, g, s, b] = v.map(|column| column[i]);
            let result = lane.as_ref().map_err(Clone::clone).and_then(|lane| {
                let at = lane
                    .dc
                    .intrinsic_biases(&lane.instance, d - s, g - s, b - s)?;
                let point = lane.dc.evaluate_intrinsic(&lane.instance, at, None)?;
                Ok((at, point))
            });
            out.set(i, result);
        }
    }
}

/// The results of [`Block::evaluate`], in the `[field][lane]` layout.
#[derive(Clone, Debug)]
pub struct Outputs {
    values: Vec<f64>,
    status: Vec<Result<(), Unsupported>>,
}

impl Outputs {
    /// Buffers for a block of `lanes` instances, all zero.
    pub fn new(lanes: usize) -> Self {
        Self {
            values: vec![0.0; Field::ALL.len() * lanes],
            status: vec![Ok(()); lanes],
        }
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.status.len()
    }

    /// One quantity of every lane, contiguous.
    pub fn field(&self, field: Field) -> &[f64] {
        let lanes = self.lanes();
        &self.values[field as usize * lanes..][..lanes]
    }

    /// Whether `lane` was evaluated, and if not why.
    pub fn status(&self, lane: usize) -> Result<(), Unsupported> {
        self.status[lane].clone()
    }

    /// The operating point of `lane`, gathered from the fields.
    pub fn point(&self, lane: usize) -> Result<OperatingPoint, Unsupported> {
        self.status(lane)?;
        let get = |field| self.field(field)[lane];
        let conductances = |[gm, gds, gmb]: [Field; 3]| LeakageConductances {
            gm: get(gm),
            gds: get(gds),
            gmb: get(gmb),
        };
        Ok(OperatingPoint {
            vth: get(Field::Vth),
            vgsteff: get(Field::Vgsteff),
            vdsat: get(Field::Vdsat),
            vdseff: get(Field::Vdseff),
            id: get(Field::Id),
            isub: get(Field::Isub),
            igidl: get(Field::Igidl),
            igisl: get(Field::Igisl),
            ibs: get(Field::Ibs),
            ibd: get(Field::Ibd),
            gbs: get(Field::Gbs),
            gbd: get(Field::Gbd),
            gidl: conductances([Field::GidlGm, Field::GidlGds, Field::GidlGmb]),
            gisl: conductances([Field::GislGm, Field::GislGds, Field::GislGmb]),
            gm: get(Field::Gm),
            gds: get(Field::Gds),
            gmb: get(Field::Gmb),
            abulk: get(Field::Abulk),
            ueff: get(Field::Ueff),
            leff: get(Field::Leff),
            weff: get(Field::Weff),
        })
    }

    fn set(&mut self, lane: usize, result: Result<OperatingPoint, Unsupported>) {
        let lanes = self.lanes();
        for &field in Field::ALL {
            self.values[field as usize * lanes + lane] =
                result.as_ref().map_or(f64::NAN, |point| field.of(point));
        }
        self.status[lane] = result.map(|_| ());
    }
}

#[cfg(test)]
mod profile;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bsim4::{Params, Polarity};

    fn card(polarity: Polarity, temp: f64, extra: &[(&str, f64)]) -> Dc {
        let mut p = Params::with_polarity(polarity);
        for &(name, value) in [("toxe", 4.0e-9), ("u0", 0.04), ("beta0", 20.0)]
            .iter()
            .chain(extra)
        {
            assert!(p.set(name, value), "{name}");
        }
        Dc::new(p, polarity, temp)
    }

    fn instance(w: f64, l: f64) -> Instance {
        Instance {
            w,
            l,
            temp: 27.0,
            nrs: 1.0,
            nrd: 1.0,
            ..Instance::default()
        }
    }

    /// Plain, diffusion-resistance, substrate-network and leakage cards of
    /// both polarities, and a lane that setup refuses.
    fn devices() -> Vec<(Dc, Instance)> {
        let leakage = [("agidl", 1.0e-8), ("bgidl", 1.0e9), ("cgidl", 0.3)];
        let mut devices = Vec::new();
        for extra in [
            &[][..],
            &[("rsh", 5.0)],
            &[("rbodymod", 1.0)],
            &[("rdsmod", 1.0), ("rsw", 100.0), ("rdw", 100.0)],
            &leakage,
            &[("vbm", -100.0)], // the scalar continuation of the body limiter
        ] {
            for (polarity, temp) in [
                (Polarity::Nmos, 27.0),
                (Polarity::Pmos, 27.0),
                (Polarity::Nmos, -40.0),
                (Polarity::Pmos, 125.0),
            ] {
                for (w, l) in [(1.0e-6, 0.15e-6), (10.0e-6, 1.0e-6)] {
                    let mut inst = instance(w, l);
                    inst.temp = temp;
                    devices.push((card(polarity, temp, extra), inst));
                }
            }
        }
        // The refused setup shares a pair with a valid lane. The final
        // valid lane goes through the scalar tail.
        devices.insert(1, (card(Polarity::Nmos, 27.0, &[]), instance(1.0e-6, -1.0)));
        devices
    }

    #[test]
    fn every_lane_equals_the_single_device_evaluation_bit_for_bit() {
        let devices = devices();
        let block = Block::new(devices.iter().map(|(dc, inst)| (dc, inst)));
        let lanes = block.lanes();
        let mut out = Outputs::new(lanes);
        let mut scalar = Outputs::new(lanes);
        let (mut evaluated, mut refused) = (0, 0);
        for step in 0..40 {
            // A different bias in every lane, with the source off ground
            // and both drain directions.
            let v: Vec<f64> = (0..TERMINALS * lanes)
                .map(|k| {
                    let (terminal, lane) = (k / lanes, k % lanes);
                    let sign = devices[lane].0.sign();
                    let phase = (step * 7 + lane * 3 + terminal * 11) % 13;
                    let base = [0.2, 0.3, 0.2, 0.0][terminal];
                    base + sign * (phase as f64 - 3.0) * [0.18, 0.18, 0.01, 0.02][terminal]
                })
                .collect();
            block.evaluate(&v, &mut out);
            block.evaluate_scalar(&v, &mut scalar);
            for (i, (dc, inst)) in devices.iter().enumerate() {
                let [d, g, s, b] = std::array::from_fn(|t| v[t * lanes + i]);
                let single = dc.evaluate(inst, d - s, g - s, b - s);
                for result in [&out, &scalar] {
                    assert_lane(result, i, &single);
                }
                if single.is_ok() {
                    evaluated += 1;
                } else {
                    refused += 1;
                }
            }
        }
        // The comparison must not be one of refusals.
        assert!(
            evaluated > 30 * lanes && refused >= 40,
            "{evaluated} {refused}"
        );
    }

    fn assert_lane(out: &Outputs, i: usize, want: &Result<OperatingPoint, Unsupported>) {
        assert_eq!(
            out.status(i),
            want.as_ref().map(|_| ()).map_err(Clone::clone)
        );
        for &field in Field::ALL {
            let value = out.field(field)[i];
            match want {
                Ok(point) => assert_eq!(
                    value.to_bits(),
                    field.of(point).to_bits(),
                    "lane {i} {field:?}"
                ),
                Err(_) => assert!(value.is_nan(), "lane {i} {field:?}"),
            }
        }
    }

    #[test]
    fn empty_single_pair_and_tail_preserve_signed_zero() {
        let n = card(Polarity::Nmos, 27.0, &[]);
        let inst = instance(1e-6, 1e-6);
        for lanes in 0..=3 {
            let block = Block::new(std::iter::repeat_n((&n, &inst), lanes));
            let mut v = vec![0.0; TERMINALS * lanes];
            let mut out = Outputs::new(lanes);
            // Opposite signs for the drain zeros in the same SIMD group.
            for (i, vd) in v[..lanes].iter_mut().enumerate() {
                *vd = if i % 2 == 0 { -0.0 } else { 0.0 };
            }
            for evaluate in [Block::evaluate_scalar, Block::evaluate] {
                evaluate(&block, &v, &mut out);
                for (i, &vd) in v[..lanes].iter().enumerate() {
                    let want = n.evaluate(&inst, vd, 0.0, 0.0);
                    assert_eq!(want.as_ref().unwrap().id.to_bits(), vd.to_bits());
                    assert_lane(&out, i, &want);
                }
            }
        }
    }

    #[cfg(any(
        all(target_arch = "x86_64", target_feature = "sse2"),
        all(target_arch = "aarch64", target_feature = "neon"),
    ))]
    #[test]
    fn normal_evaluation_uses_packed_channel_roots() {
        let n = card(Polarity::Nmos, 27.0, &[]);
        let inst = instance(1e-6, 1e-6);
        let block = Block::new([(&n, &inst); 2]);
        let v = [1.2, 0.2, 1.0, 0.8, 0.0, 0.1, 0.0, -0.3];
        let mut out = Outputs::new(2);
        simd::PACKED_ROOTS.set(0);
        block.evaluate_scalar(&v, &mut out);
        assert_eq!(simd::PACKED_ROOTS.get(), 0);
        block.evaluate(&v, &mut out);
        assert!(simd::PACKED_ROOTS.get() > 0);
        assert!(out.status(0).is_ok() && out.status(1).is_ok());
    }

    #[test]
    fn field_order_is_the_output_layout() {
        for (index, &field) in Field::ALL.iter().enumerate() {
            assert_eq!(field as usize, index);
        }
    }
}
