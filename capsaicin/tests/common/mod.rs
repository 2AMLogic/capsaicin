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
            let vt = self.vt[lane];
            let saturation = self.saturation[lane];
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
            let current = current + gmin * voltage;
            let conductance = conductance + gmin;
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
