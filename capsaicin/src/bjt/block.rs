//! The bipolar transistors of a circuit as one [`Block`].

use crate::diode::Environment;
use crate::newton::{Block, Charges, DelayedGain, Limiter, Linearized};

use super::equations::junction;
use super::model::{BjtError, Instance, Model, Polarity};
use super::scaled::{sign, Scaled};

const C: usize = 0;
const B: usize = 1;
const E: usize = 2;
const S: usize = 3;
/// The internal collector, base and emitter, behind their resistances.
const CI: usize = 4;
const BI: usize = 5;
const EI: usize = 6;

/// Transistor instances evaluated together. The block has seven terminals:
/// the collector, base, emitter and substrate, and after these ports the
/// internal collector, base and emitter. A lane without one of the
/// resistances `rc`, `rb` or `re` shorts that internal node to its port;
/// [`connections`](Self::connections) names the nodes to connect.
///
/// The lanes of a block share a polarity and a `subs`, because a
/// [`Limiter`] takes one pair of terminals for every lane. A circuit with
/// both `npn` and `pnp` devices takes two blocks.
///
/// ```
/// use capsaicin::bjt::{BjtBlock, Environment, Instance, Model, Polarity};
/// use capsaicin::mna::Circuit;
/// use capsaicin::newton::{OperatingPoint, Options};
///
/// let model = Model::new(Polarity::Npn, [("is", 1e-16), ("rc", 10.0)])?;
/// let block = BjtBlock::new(&[(&model, &Instance::default())], Environment::default())?;
///
/// let mut circuit = Circuit::new();
/// circuit
///     .voltage_source("vcc", "vcc", "0", 5.0)
///     .resistor("rl", "vcc", "c", 1e3)
///     .resistor("rb", "vcc", "b", 500e3)
///     .nonlinear(
///         "q1",
///         block.connections(0, ["c", "b", "0", "0"], ["q1#c", "q1#b", "q1#e"]),
///     );
/// let assembly = circuit.assemble()?;
/// let mut op = OperatingPoint::new(&assembly, &Options::default());
/// op.block(&block, &[0])?;
/// op.solve()?;
/// let c = op.node_voltage("c").unwrap();
/// assert!((3.5..4.5).contains(&c));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct BjtBlock {
    scaled: Vec<Scaled>,
    /// `1` for `npn`, `-1` for `pnp`.
    sign: f64,
    /// The internal node the substrate junction goes to.
    substrate_node: usize,
    /// `1` when the substrate is that junction's anode in node voltages,
    /// `-1` when it is the cathode.
    substrate_sign: f64,
    limiters: Vec<Limiter>,
    has_charge: bool,
    has_delay: bool,
}

impl BjtBlock {
    /// A block of one lane per entry of `instances`, each a card and an
    /// instance line, in `environment`.
    ///
    /// # Errors
    ///
    /// [`BjtError::Mixed`] when the cards differ in polarity or `subs`, and
    /// [`BjtError::Lane`] for the first instance whose parameters are not
    /// usable at its temperature.
    pub fn new(
        instances: &[(&Model, &Instance)],
        environment: Environment,
    ) -> Result<Self, BjtError> {
        let shape = |model: &Model| (model.polarity(), model.vertical());
        let (polarity, vertical) = instances
            .first()
            .map_or((Polarity::Npn, true), |(model, _)| shape(model));
        if instances
            .iter()
            .any(|(model, _)| shape(model) != (polarity, vertical))
        {
            return Err(BjtError::Mixed);
        }
        let scaled = instances
            .iter()
            .enumerate()
            .map(|(lane, (model, instance))| {
                Scaled::new(
                    model,
                    instance,
                    environment.temperature,
                    environment.nominal,
                )
                .map_err(|error| BjtError::Lane {
                    lane,
                    error: Box::new(error),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let sign = sign(polarity);
        let substrate_node = if vertical { CI } else { BI };
        let substrate_sign = if vertical { sign } else { -sign };
        let column = |f: fn(&Scaled) -> f64| scaled.iter().map(f).collect::<Vec<_>>();
        // A junction between `p` and `n` of an `npn`, turned for a `pnp`.
        let turned = |s: f64, p: usize, n: usize| if s > 0.0 { (p, n) } else { (n, p) };
        let limiter = |(p, n): (usize, usize), vt: Vec<f64>, vcrit: Vec<f64>| {
            Limiter::junction(p, n, vt, vcrit)
        };
        // In this order no limiter rewrites a terminal an earlier one reads,
        // and those that share their positive terminal are adjacent.
        let limiters = vec![
            limiter(
                turned(sign, BI, EI),
                column(|s| s.vf),
                column(|s| s.vcrit_be),
            ),
            limiter(
                turned(sign, BI, CI),
                column(|s| s.vr),
                column(|s| s.vcrit_bc),
            ),
            limiter(
                turned(substrate_sign, S, substrate_node),
                column(|s| s.vs),
                column(|s| s.vcrit_substrate),
            ),
        ];
        Ok(Self {
            has_charge: scaled.iter().any(Scaled::has_charge),
            has_delay: scaled.iter().any(|s| s.delay > 0.0),
            sign,
            substrate_node,
            substrate_sign,
            limiters,
            scaled,
        })
    }

    /// The node names to connect lane `lane` to: the `ports` collector,
    /// base, emitter and substrate, and for each of the collector, base and
    /// emitter the name of `internal` when the lane has that resistance and
    /// the port otherwise. Nothing else may connect to an internal node. A
    /// transistor written with three terminals has its substrate at ground.
    ///
    /// # Panics
    ///
    /// When the block has no lane `lane`.
    pub fn connections<'a>(
        &self,
        lane: usize,
        ports: [&'a str; 4],
        internal: [&'a str; 3],
    ) -> [&'a str; 7] {
        let s = &self.scaled[lane];
        let [c, b, e, substrate] = ports;
        let pick = |r: f64, inner: &'a str, port: &'a str| if r > 0.0 { inner } else { port };
        [
            c,
            b,
            e,
            substrate,
            pick(s.rc, internal[0], c),
            pick(s.rb, internal[1], b),
            pick(s.re, internal[2], e),
        ]
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.scaled.len()
    }
}

/// Adds `g` to the slope of the current into `row` with respect to the
/// voltage of `p` over `n`.
fn slope(out: &mut Linearized, lane: usize, row: usize, p: usize, n: usize, g: f64) {
    for (col, sign) in [(p, 1.0), (n, -1.0)] {
        let sum = out.conductance(row, col, lane) + sign * g;
        out.set_conductance(row, col, lane, sum);
    }
}

/// Adds `current` to the current into `terminal`.
fn add(out: &mut Linearized, lane: usize, terminal: usize, current: f64) {
    let sum = out.current(terminal, lane) + current;
    out.set_current(terminal, lane, sum);
}

impl Block for BjtBlock {
    fn terminals(&self) -> usize {
        7
    }

    fn ports(&self) -> usize {
        4
    }

    fn shorts(&self, lane: usize) -> &[(usize, usize)] {
        const SHORTS: [&[(usize, usize)]; 8] = [
            &[],
            &[(CI, C)],
            &[(BI, B)],
            &[(CI, C), (BI, B)],
            &[(EI, E)],
            &[(CI, C), (EI, E)],
            &[(BI, B), (EI, E)],
            &[(CI, C), (BI, B), (EI, E)],
        ];
        let s = &self.scaled[lane];
        SHORTS
            [usize::from(s.rc == 0.0) + 2 * usize::from(s.rb == 0.0) + 4 * usize::from(s.re == 0.0)]
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        out.clear();
        let p = self.sign;
        for (lane, s) in self.scaled.iter().enumerate() {
            let at = |terminal: usize| v[terminal * lanes + lane];
            let vbe = p * (at(BI) - at(EI));
            let vbc = p * (at(BI) - at(CI));
            let (ic, ib, gx) = s.currents(vbe, vbc, gmin);
            let substrate_gmin = gmin * s.m;

            // The transistor between its internal nodes.
            for (row, value, be, bc) in [
                (CI, ic.value, ic.be, ic.bc),
                (BI, ib.value, ib.be, ib.bc),
                (EI, -ic.value - ib.value, -ic.be - ib.be, -ic.bc - ib.bc),
            ] {
                add(out, lane, row, p * value);
                slope(out, lane, row, BI, EI, be);
                slope(out, lane, row, BI, CI, bc);
            }

            // The substrate junction.
            let (n, q) = (self.substrate_node, self.substrate_sign);
            let (i, g) = junction(q * (at(S) - at(n)), s.iss, s.vs);
            let (i, g) = (i + substrate_gmin * q * (at(S) - at(n)), g + substrate_gmin);
            for (row, sign) in [(S, 1.0), (n, -1.0)] {
                add(out, lane, row, sign * q * i);
                slope(out, lane, row, S, n, sign * g);
            }

            // The emitter and collector resistances.
            for (r, port, inner) in [(s.rc, C, CI), (s.re, E, EI)] {
                if r > 0.0 {
                    let g = 1.0 / r;
                    let i = g * (at(port) - at(inner));
                    for (row, sign) in [(port, 1.0), (inner, -1.0)] {
                        add(out, lane, row, sign * i);
                        slope(out, lane, row, port, inner, sign * g);
                    }
                }
            }

            // The base resistance, whose value follows the bias.
            if s.rb > 0.0 {
                let drop = at(B) - at(BI);
                for (row, sign) in [(B, 1.0), (BI, -1.0)] {
                    add(out, lane, row, sign * gx.value * drop);
                    slope(out, lane, row, B, BI, sign * gx.value);
                    slope(out, lane, row, BI, EI, sign * drop * p * gx.be);
                    slope(out, lane, row, BI, CI, sign * drop * p * gx.bc);
                }
            }
        }
    }

    fn delayed_gain(&self, lane: usize, out: &Linearized) -> Option<DelayedGain> {
        let delay = self.scaled[lane].delay;
        (delay > 0.0).then(|| DelayedGain {
            output: [CI, EI],
            input: [BI, EI],
            // At fixed Vbc the emitter column isolates the transport slope.
            gain: -out.conductance(CI, EI, lane),
            delay,
        })
    }

    fn transient_states(&self) -> usize {
        if self.has_delay {
            2
        } else {
            0
        }
    }

    fn update_transient(
        &self,
        v: &[f64],
        previous: Option<(f64, &[f64])>,
        state: &mut [f64],
        out: &mut Linearized,
    ) {
        // Without a delayed lane there is no state buffer to write.
        if !self.has_delay {
            return;
        }
        let lanes = out.lanes();
        let (current, velocity) = state.split_at_mut(lanes);
        for (lane, s) in self.scaled.iter().enumerate() {
            if s.delay == 0.0 {
                current[lane] = 0.0;
                velocity[lane] = 0.0;
                continue;
            }
            let at = |terminal: usize| v[terminal * lanes + lane];
            let transport =
                s.transport(self.sign * (at(BI) - at(EI)), self.sign * (at(BI) - at(CI)));
            let (forward, slope_be) = transport.forward;
            let qb = transport.qb;
            let input = forward / qb.value;
            let Some((step, last)) = previous else {
                current[lane] = input;
                velocity[lane] = 0.0;
                continue;
            };

            // See docs/bjt.md#excess-phase for the ngspice-47 probe.
            // Backward differences for y + tau y' + tau² y''/3 = input.
            // Carry y and tau y' across accepted points. Normalizing both
            // times first keeps the coefficients finite even for a tiny tau.
            let scale = step.max(s.delay);
            let h = step / scale;
            let tau = s.delay / scale;
            let den = tau * tau + 3.0 * h * (h + tau);
            let follow = 3.0 * h * h / den;
            let memory = tau * (tau + 3.0 * h) / den;
            let drift = h * tau / den;
            let change = input - last[lane];
            let coast = drift * last[lanes + lane];
            current[lane] = last[lane] + follow * change + coast;
            velocity[lane] = 3.0 * drift * change + tau * tau / den * last[lanes + lane];

            // DC already stamped the undelayed forward transport. Replace
            // that component, including its base-charge derivatives.
            let correction = coast - memory * change;
            let be = -memory * (slope_be - input * qb.be) / qb.value;
            let bc = memory * input * qb.bc / qb.value;
            for (row, sign) in [(CI, 1.0), (EI, -1.0)] {
                add(out, lane, row, sign * self.sign * correction);
                slope(out, lane, row, BI, EI, sign * be);
                slope(out, lane, row, BI, CI, sign * bc);
            }
        }
    }

    fn has_charge(&self) -> bool {
        self.has_charge
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let lanes = out.lanes();
        out.clear();
        let p = self.sign;
        for (lane, s) in self.scaled.iter().enumerate() {
            let at = |terminal: usize| v[terminal * lanes + lane];
            let vbe = p * (at(BI) - at(EI));
            let vbc = p * (at(BI) - at(CI));
            // Adds the charge `q` on `plus` against `minus`, with its slopes
            // against the voltages between the node pairs of `slopes`.
            let mut branch = |plus: usize, minus: usize, q: f64, slopes: &[(usize, usize, f64)]| {
                for (row, sign) in [(plus, 1.0), (minus, -1.0)] {
                    out.set_charge(row, lane, out.charge(row, lane) + sign * q);
                    for &(a, b, c) in slopes {
                        for (col, side) in [(a, 1.0), (b, -1.0)] {
                            let sum = out.capacitance(row, col, lane) + sign * side * c;
                            out.set_capacitance(row, col, lane, sum);
                        }
                    }
                }
            };
            let be = s.charge_be(vbe, vbc);
            branch(BI, EI, p * be.value, &[(BI, EI, be.be), (BI, CI, be.bc)]);
            let (q, c) = s.charge_bc(vbc);
            branch(BI, CI, p * q, &[(BI, CI, c)]);
            let (q, c) = s.bx.evaluate(p * (at(B) - at(CI)));
            branch(B, CI, p * q, &[(B, CI, c)]);
            let (n, sigma) = (self.substrate_node, self.substrate_sign);
            let (q, c) = s.substrate.evaluate(sigma * (at(S) - at(n)));
            branch(S, n, sigma * q, &[(S, n, c)]);
        }
    }
}
