//! A struct-of-arrays block of BSIM4 instances.
//!
//! [`Block::new`] does, once per instance, the setup [`Dc::evaluate`] repeats
//! on every call: geometry and temperature scaling of the card, the checks
//! of the scaled parameters, the effective dimensions and the two junction
//! diodes. [`Block::evaluate`] then reads terminal voltages in the
//! `[terminal][lane]` layout of [`newton`](crate::newton) and writes every
//! quantity of the [`OperatingPoint`] in a `[field][lane]` layout.
//!
//! The lanes run one after another through the scalar equations of
//! [`dc`](super::dc), so a lane equals [`Dc::evaluate`] bit for bit and is
//! held to the oracle wherever that is. There is no SIMD path: the profile
//! that has to come first is `docs/profile/bsim4-eval.md`.

use super::dc::{Dc, LeakageConductances, OperatingPoint, Setup, Unsupported};
use super::params::Instance;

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
}

impl Block {
    /// Sets up one lane per card and instance, in order. A lane whose card
    /// and instance [`Dc::evaluate`] refuses at every bias keeps that
    /// refusal, which every evaluation reports for it alone.
    pub fn new<'a>(devices: impl IntoIterator<Item = (&'a Dc, &'a Instance)>) -> Self {
        let lanes = devices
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
        Self { lanes }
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
        let lanes = self.lanes();
        assert_eq!(v.len(), TERMINALS * lanes, "four voltages per lane");
        assert_eq!(out.lanes(), lanes, "outputs for this block's lanes");
        for (i, lane) in self.lanes.iter().enumerate() {
            let [d, g, s, b] = std::array::from_fn(|t| v[t * lanes + i]);
            let result = lane
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|lane| lane.dc.evaluate_scaled(&lane.instance, d - s, g - s, b - s));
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

    fn card(polarity: Polarity, extra: &[(&str, f64)]) -> Dc {
        let mut p = Params::with_polarity(polarity);
        for &(name, value) in [("toxe", 4.0e-9), ("u0", 0.04), ("beta0", 20.0)]
            .iter()
            .chain(extra)
        {
            assert!(p.set(name, value), "{name}");
        }
        Dc::new(p, polarity, 27.0)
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
        for polarity in [Polarity::Nmos, Polarity::Pmos] {
            for extra in [
                &[][..],
                &[("rsh", 5.0)],
                &[("rbodymod", 1.0)],
                &[("rdsmod", 1.0), ("rsw", 100.0), ("rdw", 100.0)],
                &leakage,
            ] {
                devices.push((card(polarity, extra), instance(1.0e-6, 0.15e-6)));
                devices.push((card(polarity, extra), instance(10.0e-6, 1.0e-6)));
            }
        }
        devices.push((card(Polarity::Nmos, &[]), instance(1.0e-6, -1.0)));
        devices
    }

    #[test]
    fn every_lane_equals_the_single_device_evaluation_bit_for_bit() {
        let devices = devices();
        let block = Block::new(devices.iter().map(|(dc, inst)| (dc, inst)));
        let lanes = block.lanes();
        let mut out = Outputs::new(lanes);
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
            for (i, (dc, inst)) in devices.iter().enumerate() {
                let [d, g, s, b] = std::array::from_fn(|t| v[t * lanes + i]);
                let single = dc.evaluate(inst, d - s, g - s, b - s);
                match (&single, out.point(i)) {
                    (Ok(want), Ok(got)) => {
                        evaluated += 1;
                        for &field in Field::ALL {
                            assert_eq!(
                                field.of(&got).to_bits(),
                                field.of(want).to_bits(),
                                "step {step} lane {i} {field:?}"
                            );
                        }
                    }
                    (Err(want), Err(got)) => {
                        refused += 1;
                        assert_eq!(&got, want, "step {step} lane {i}");
                        assert!(Field::ALL.iter().all(|&f| out.field(f)[i].is_nan()));
                    }
                    (_, got) => panic!("step {step} lane {i}: {single:?} against {got:?}"),
                }
            }
        }
        // The comparison must not be one of refusals.
        assert!(
            evaluated > 30 * lanes && refused >= 40,
            "{evaluated} {refused}"
        );
    }

    #[test]
    fn field_order_is_the_output_layout() {
        for (index, &field) in Field::ALL.iter().enumerate() {
            assert_eq!(field as usize, index);
        }
    }
}
