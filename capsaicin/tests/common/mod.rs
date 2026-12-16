//! The device blocks the tests of the Newton iteration drive it with.
//!
//! None of them is a production model. Each is small enough to write its
//! current and its conductances down by hand, which is what the hand-solved
//! circuits beside these tests compare against, and the diode follows the
//! equation the oracle documents for its own diode (ngspice-47 manual,
//! eq. 7.1) so that the same circuit can be run through the oracle.
//!
//! Every block also records the voltages it was evaluated at, so a test can
//! see where the iteration expanded the device, which is what limiting
//! changes.

#![allow(dead_code)]

use std::cell::RefCell;

use capsaicin::newton::limiting::{critical_voltage, junction, thermal_voltage};
use capsaicin::newton::{Block, Limiter, Linearized};

/// The temperature the oracle runs at: 27 °C.
pub const KELVIN: f64 = 300.15;

/// A two-terminal resistor whose current into terminal 0 is
/// `a v + b v^3`, with `v` the voltage of terminal 0 over terminal 1, plus
/// `gmin v` when `with_gmin` is set.
#[derive(Debug, Clone)]
pub struct Polynomial {
    pub linear: f64,
    pub cubic: f64,
    /// Whether `gmin` is placed across the resistor.
    pub with_gmin: bool,
    pub evaluated: RefCell<Vec<f64>>,
}

impl Polynomial {
    pub fn new(linear: f64, cubic: f64) -> Self {
        Self {
            linear,
            cubic,
            with_gmin: false,
            evaluated: RefCell::new(Vec::new()),
        }
    }

    /// The same resistor with `gmin` across it.
    pub fn with_gmin(mut self) -> Self {
        self.with_gmin = true;
        self
    }
}

impl Block for Polynomial {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        let gmin = if self.with_gmin { gmin } else { 0.0 };
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            let current = self.linear * voltage + self.cubic * voltage.powi(3) + gmin * voltage;
            let conductance = self.linear + 3.0 * self.cubic * voltage * voltage + gmin;
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            out.set_conductance(0, 0, lane, conductance);
            out.set_conductance(0, 1, lane, -conductance);
            out.set_conductance(1, 0, lane, -conductance);
            out.set_conductance(1, 1, lane, conductance);
            self.evaluated.borrow_mut().push(voltage);
        }
    }
}

/// A junction diode, terminal 0 the anode and terminal 1 the cathode. The
/// DC current of the oracle's diode without series resistance, breakdown,
/// high injection or recombination: `I_s (exp(v / (n v_t)) - 1) + v GMIN`
/// for `v >= -3 n v_t`, and `-I_s (1 + (3 n v_t / (e v))^3) + v GMIN` below
/// it. The `e` makes the reverse branch continuous with the forward one in
/// value and slope at `v = -3 n v_t`, where `exp(-3) = e^-3`. One saturation current and emission coefficient per instance.
#[derive(Debug, Clone)]
pub struct Diode {
    pub saturation: Vec<f64>,
    pub emission: Vec<f64>,
    pub kelvin: f64,
    /// `n k T / q` per instance, so that evaluating allocates nothing.
    vt: Vec<f64>,
    /// Whether the junction is limited; without it the iteration expands
    /// wherever the linearised circuit proposes.
    pub limiting: bool,
    limiters: Vec<Limiter>,
    pub evaluated: RefCell<Vec<f64>>,
}

impl Diode {
    pub fn new(saturation: Vec<f64>, emission: Vec<f64>, kelvin: f64, limiting: bool) -> Self {
        let vt: Vec<f64> = emission
            .iter()
            .map(|n| n * thermal_voltage(kelvin))
            .collect();
        let limiters = if limiting {
            vec![Limiter::junction(
                0,
                1,
                vt.clone(),
                vt.iter()
                    .zip(&saturation)
                    .map(|(&vt, &is)| critical_voltage(vt, is))
                    .collect(),
            )]
        } else {
            Vec::new()
        };
        Self {
            saturation,
            emission,
            kelvin,
            vt,
            limiting,
            limiters,
            evaluated: RefCell::new(Vec::new()),
        }
    }
}

impl Block for Diode {
    fn terminals(&self) -> usize {
        2
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let voltage = v[lane] - v[lanes + lane];
            let (current, conductance) =
                junction_current(voltage, self.vt[lane], self.saturation[lane], gmin);
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            out.set_conductance(0, 0, lane, conductance);
            out.set_conductance(0, 1, lane, -conductance);
            out.set_conductance(1, 0, lane, -conductance);
            out.set_conductance(1, 1, lane, conductance);
            self.evaluated.borrow_mut().push(voltage);
        }
    }
}

/// The current into a junction and its slope at `voltage`: the equation
/// of the oracle's diode that [`Diode`] follows, at `vt = n k T / q`.
pub fn junction_current(voltage: f64, vt: f64, saturation: f64, gmin: f64) -> (f64, f64) {
    let exponent = (voltage / vt).exp();
    let (current, conductance) = if voltage >= -3.0 * vt {
        (saturation * (exponent - 1.0), saturation * exponent / vt)
    } else {
        let ratio = 3.0 * vt / (std::f64::consts::E * voltage);
        (
            -saturation * (1.0 + ratio.powi(3)),
            3.0 * saturation * ratio.powi(3) / voltage,
        )
    };
    (current + gmin * voltage, conductance + gmin)
}

/// A square-law FET with the terminals drain, gate, source: no current
/// below `vth`, `beta (v_ov v_ds - v_ds^2 / 2)` in the linear region for
/// `0 <= v_ds < v_ov`, `beta v_ov^2 / 2` in saturation, and no gate
/// current. One `beta` and one `vth` per instance.
#[derive(Debug, Clone)]
pub struct SquareLawFet {
    pub beta: Vec<f64>,
    pub vth: Vec<f64>,
    pub limiting: bool,
    limiters: Vec<Limiter>,
    /// Every `(v_gs, v_ds)` the block was evaluated at, per lane.
    pub evaluated: RefCell<Vec<(f64, f64)>>,
}

impl SquareLawFet {
    pub fn new(beta: Vec<f64>, vth: Vec<f64>, limiting: bool) -> Self {
        let limiters = if limiting {
            vec![
                Limiter::fet(1, 2, vth.clone()),
                Limiter::fet(0, 2, vec![0.0; vth.len()]),
            ]
        } else {
            Vec::new()
        };
        Self {
            beta,
            vth,
            limiting,
            limiters,
            evaluated: RefCell::new(Vec::new()),
        }
    }
}

impl Block for SquareLawFet {
    fn terminals(&self) -> usize {
        3
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let vgs = v[lanes + lane] - v[2 * lanes + lane];
            let vds = v[lane] - v[2 * lanes + lane];
            let overdrive = vgs - self.vth[lane];
            let beta = self.beta[lane];
            let (drain, gm, gds) = if overdrive <= 0.0 || vds < 0.0 {
                (0.0, 0.0, 0.0)
            } else if vds < overdrive {
                (
                    beta * (overdrive * vds - vds * vds / 2.0),
                    beta * vds,
                    beta * (overdrive - vds),
                )
            } else {
                (beta * overdrive * overdrive / 2.0, beta * overdrive, 0.0)
            };
            let source = -drain;
            out.set_current(0, lane, drain);
            out.set_current(1, lane, 0.0);
            out.set_current(2, lane, source);
            for (into, value) in [(0, 1.0), (1, 0.0), (2, -1.0)] {
                let scale = value;
                out.set_conductance(into, 0, lane, scale * gds);
                out.set_conductance(into, 1, lane, scale * gm);
                out.set_conductance(into, 2, lane, scale * -(gm + gds));
            }
            self.evaluated.borrow_mut().push((vgs, vds));
        }
    }
}

/// A square-law FET with its bulk, the terminals drain, gate, source, bulk.
/// The channel is [`SquareLawFet`]'s, from the drain to the source. The
/// bulk carries a junction to the drain and one to the source, each of the
/// oracle's diode equation, as a four-terminal MOSFET's bulk does: the two
/// share the bulk as their positive terminal. One `beta`, `vth` and
/// emission coefficient per instance, and one saturation current per
/// junction per instance.
#[derive(Debug, Clone)]
pub struct SquareLawFetWithBulk {
    pub beta: Vec<f64>,
    pub vth: Vec<f64>,
    /// The saturation current of the bulk-drain junction of each instance.
    pub drain_saturation: Vec<f64>,
    /// The saturation current of the bulk-source junction of each instance.
    pub source_saturation: Vec<f64>,
    pub emission: Vec<f64>,
    pub kelvin: f64,
    /// Whether the voltages are limited.
    pub limiting: bool,
    /// Whether the bulk-source junction is listed before the bulk-drain one.
    pub source_first: bool,
    vt: Vec<f64>,
    limiters: Vec<Limiter>,
    /// Every `(v_gs, v_ds, v_bd, v_bs)` the block was evaluated at, per lane.
    pub evaluated: RefCell<Vec<(f64, f64, f64, f64)>>,
}

impl SquareLawFetWithBulk {
    pub fn new(
        beta: Vec<f64>,
        vth: Vec<f64>,
        drain_saturation: Vec<f64>,
        source_saturation: Vec<f64>,
        emission: Vec<f64>,
        kelvin: f64,
        limiting: bool,
    ) -> Self {
        let vt: Vec<f64> = emission
            .iter()
            .map(|n| n * thermal_voltage(kelvin))
            .collect();
        let limiters = if limiting {
            let count = vt.len();
            let drain = Limiter::junction(
                3,
                0,
                vt.clone(),
                vt.iter()
                    .zip(&drain_saturation)
                    .map(|(&vt, &is)| critical_voltage(vt, is))
                    .collect(),
            );
            let source = Limiter::junction(
                3,
                2,
                vt.clone(),
                vt.iter()
                    .zip(&source_saturation)
                    .map(|(&vt, &is)| critical_voltage(vt, is))
                    .collect(),
            );
            vec![
                Limiter::fet(1, 2, vth.clone()),
                Limiter::fet(0, 2, vec![0.0; count]),
                drain,
                source,
            ]
        } else {
            Vec::new()
        };
        Self {
            beta,
            vth,
            drain_saturation,
            source_saturation,
            emission,
            kelvin,
            limiting,
            source_first: false,
            vt,
            limiters,
            evaluated: RefCell::new(Vec::new()),
        }
    }

    /// Lists the bulk-source junction before the bulk-drain one. The two are
    /// limited together, so the expansion points are the same either way.
    pub fn source_first(mut self) -> Self {
        if self.limiting {
            self.limiters.swap(2, 3);
        }
        self.source_first = true;
        self
    }
}

impl Block for SquareLawFetWithBulk {
    fn terminals(&self) -> usize {
        4
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let vgs = v[lanes + lane] - v[2 * lanes + lane];
            let vds = v[lane] - v[2 * lanes + lane];
            let vbd = v[3 * lanes + lane] - v[lane];
            let vbs = v[3 * lanes + lane] - v[2 * lanes + lane];
            self.evaluated.borrow_mut().push((vgs, vds, vbd, vbs));
            let overdrive = vgs - self.vth[lane];
            let beta = self.beta[lane];
            let (drain, gm, gds) = if overdrive <= 0.0 || vds < 0.0 {
                (0.0, 0.0, 0.0)
            } else if vds < overdrive {
                (
                    beta * (overdrive * vds - vds * vds / 2.0),
                    beta * vds,
                    beta * (overdrive - vds),
                )
            } else {
                (beta * overdrive * overdrive / 2.0, beta * overdrive, 0.0)
            };
            let vt = self.vt[lane];
            let (to_drain, g_bd) = junction_current(vbd, vt, self.drain_saturation[lane], gmin);
            let (to_source, g_bs) = junction_current(vbs, vt, self.source_saturation[lane], gmin);
            out.set_current(0, lane, drain - to_drain);
            out.set_current(1, lane, 0.0);
            out.set_current(2, lane, -drain - to_source);
            out.set_current(3, lane, to_drain + to_source);
            for (into, values) in [
                (0, [gds + g_bd, gm, -(gm + gds), -g_bd]),
                (1, [0.0; 4]),
                (2, [-gds, -gm, gm + gds + g_bs, -g_bs]),
                (3, [-g_bd, 0.0, -g_bs, g_bd + g_bs]),
            ] {
                for (with_respect_to, value) in values.into_iter().enumerate() {
                    out.set_conductance(into, with_respect_to, lane, value);
                }
            }
        }
    }
}

/// One half of a behavioural inverter, the terminals out, supply, input:
/// a conductance `k f(v_in)` between out and supply, or `k g(v_in)` with
/// `g = 1 - f`, for a pull-up or a pull-down, with
/// `f(v) = (1 - tanh((v - c) / w)) / 2`. The current into out is
/// `(k f + gmin) (v_out - v_supply)`. The input carries no current.
#[derive(Debug, Clone, Copy)]
pub struct InverterHalf {
    pub pull_up: bool,
    pub k: f64,
    pub center: f64,
    pub width: f64,
}

impl Block for InverterHalf {
    fn terminals(&self) -> usize {
        3
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        for lane in 0..lanes {
            let vout = v[lane];
            let vsupply = v[lanes + lane];
            let vin = v[2 * lanes + lane];
            let x = ((vin - self.center) / self.width).tanh();
            let (control, control_slope) = if self.pull_up {
                (0.5 * (1.0 - x), -0.5 * (1.0 - x * x) / self.width)
            } else {
                (0.5 * (1.0 + x), 0.5 * (1.0 - x * x) / self.width)
            };
            let across = vout - vsupply;
            let admittance = self.k * control + gmin;
            let current = admittance * across;
            let d_out = admittance;
            let d_supply = -admittance;
            let d_input = self.k * across * control_slope;
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            out.set_current(2, lane, 0.0);
            out.set_conductance(0, 0, lane, d_out);
            out.set_conductance(0, 1, lane, d_supply);
            out.set_conductance(0, 2, lane, d_input);
            out.set_conductance(1, 0, lane, -d_out);
            out.set_conductance(1, 1, lane, -d_supply);
            out.set_conductance(1, 2, lane, -d_input);
        }
    }
}

/// The bound [`fet`] puts on one step, for a test that checks the loop
/// keeps to it.
pub fn fet_bound(vold: f64, reference: f64, crossing: bool) -> f64 {
    let overdrive = (vold - reference).abs();
    if crossing {
        overdrive + 2.0
    } else {
        2.0 * overdrive + 2.0
    }
}

/// The junction expansion voltage a step is limited to.
pub fn junction_step(vnew: f64, vold: f64, vt: f64, vcrit: f64) -> f64 {
    junction(vnew, vold, vt, vcrit)
}
