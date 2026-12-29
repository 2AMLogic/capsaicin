//! The diodes of a circuit as one [`Block`].

use crate::newton::limiting::critical_voltage;
use crate::newton::{Block, Charges, Limiter, Linearized};

use super::model::{DiodeError, Instance, Model};
use super::scaled::Scaled;

/// The anode, the cathode, the node between the series resistance and the
/// junction, and the node between the sidewall resistance and the sidewall
/// junction.
const ANODE: usize = 0;
const CATHODE: usize = 1;
const INTERNAL: usize = 2;
const SIDEWALL: usize = 3;

/// Diode instances evaluated together. The block has three terminals: the
/// anode, the cathode and, after the two ports, the internal node between
/// the series resistance and the junction. A lane with no series resistance
/// shorts its internal node to its anode, so lanes with and without it share
/// a block; [`connections`](Self::connections) names the nodes to connect.
///
/// A block in which some lane has a sidewall resistance (`rsw`, with `ns`)
/// has a fourth terminal, the node between that resistance and the sidewall
/// junction. Every other lane shorts it to its anode.
///
/// ```
/// use capsaicin::diode::{DiodeBlock, Environment, Instance, Model};
/// use capsaicin::mna::Circuit;
/// use capsaicin::newton::{OperatingPoint, Options};
///
/// let model = Model::new([("is", 1e-14), ("rs", 10.0)])?;
/// let block = DiodeBlock::new(&[(&model, &Instance::default())], Environment::default())?;
///
/// let mut circuit = Circuit::new();
/// circuit
///     .voltage_source("v1", "in", "0", 5.0)
///     .resistor("r1", "in", "a", 1e3)
///     .nonlinear("d1", block.connections(0, "a", "0", "d1#internal"));
/// let assembly = circuit.assemble()?;
/// let mut op = OperatingPoint::new(&assembly, &Options::default());
/// op.block(&block, &[0])?;
/// op.solve()?;
/// let v = op.node_voltage("a").unwrap();
/// assert!((0.6..0.8).contains(&v));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct DiodeBlock {
    lanes: Lanes,
    limiters: Vec<Limiter>,
    has_charge: bool,
}

/// The instances' scaled parameters.
#[derive(Debug, Clone, PartialEq)]
struct Lanes {
    scaled: Vec<Scaled>,
    /// The series conductance, zero where the lane is shorted.
    series: Vec<f64>,
    /// The sidewall's series conductance, zero where the sidewall shares
    /// the bottom junction.
    side_series: Vec<f64>,
}

/// The circuit's temperature and nominal temperature, in degrees Celsius:
/// the deck's `.temp` and `.options tnom`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Environment {
    /// The temperature instances without `temp` run at.
    pub temperature: f64,
    /// The temperature the parameters of a card without `tnom` were
    /// measured at.
    pub nominal: f64,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            temperature: 27.0,
            nominal: 27.0,
        }
    }
}

impl DiodeBlock {
    /// A block of one lane per entry of `instances`, each a card and an
    /// instance line, in `environment`.
    ///
    /// # Errors
    ///
    /// [`DiodeError::Lane`] for the first instance whose parameters are not
    /// usable at its temperature.
    pub fn new(
        instances: &[(&Model, &Instance)],
        environment: Environment,
    ) -> Result<Self, DiodeError> {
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
                .map_err(|error| DiodeError::Lane {
                    lane,
                    error: Box::new(error),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let column = |f: fn(&Scaled) -> f64| scaled.iter().map(f).collect();
        let mut limiters = vec![Limiter::Breakdown {
            positive: INTERNAL,
            negative: CATHODE,
            vt: column(|s| s.vt),
            vcrit: column(|s| s.vcrit),
            voltage: column(|s| s.breakdown),
            breakdown_vt: column(|s| s.vt_breakdown),
            breakdown_vcrit: column(|s| s.vcrit_breakdown),
        }];
        if scaled.iter().any(|s| s.rsw > 0.0) {
            // An infinite critical voltage never limits: a lane without a
            // sidewall node must not have its anode moved.
            let vcrit = column(|s| {
                if s.rsw > 0.0 && s.is_side > 0.0 {
                    critical_voltage(s.vt_side, s.is_side)
                } else {
                    f64::INFINITY
                }
            });
            limiters.push(Limiter::junction(
                SIDEWALL,
                CATHODE,
                column(|s| s.vt_side),
                vcrit,
            ));
        }
        Ok(Self {
            has_charge: scaled.iter().any(Scaled::has_charge),
            limiters,
            lanes: Lanes {
                series: scaled
                    .iter()
                    .map(|s| if s.rs > 0.0 { 1.0 / s.rs } else { 0.0 })
                    .collect(),
                side_series: scaled
                    .iter()
                    .map(|s| if s.rsw > 0.0 { 1.0 / s.rsw } else { 0.0 })
                    .collect(),
                scaled,
            },
        })
    }

    /// The node names to connect lane `lane` to, between `anode` and
    /// `cathode`, one per terminal of the block. The third is `internal`, a
    /// node nothing else connects to, when the lane has series resistance
    /// and `anode` otherwise. A block with a fourth terminal gets
    /// `<internal>#sidewall` for a lane with sidewall resistance and `anode`
    /// otherwise.
    ///
    /// # Panics
    ///
    /// When the block has no lane `lane`.
    pub fn connections(
        &self,
        lane: usize,
        anode: &str,
        cathode: &str,
        internal: &str,
    ) -> Vec<String> {
        let mut nodes = vec![anode.to_owned(), cathode.to_owned()];
        nodes.push(if self.lanes.series[lane] > 0.0 {
            internal.to_owned()
        } else {
            anode.to_owned()
        });
        if self.terminals() > SIDEWALL {
            nodes.push(if self.lanes.side_series[lane] > 0.0 {
                format!("{internal}#sidewall")
            } else {
                anode.to_owned()
            });
        }
        nodes
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.lanes.scaled.len()
    }
}

/// Writes the two-terminal stamp of a conductance `g` between `p` and `n`.
fn branch(out: &mut Linearized, lane: usize, p: usize, n: usize, g: f64) {
    for (row, col, sign) in [(p, p, 1.0), (p, n, -1.0), (n, p, -1.0), (n, n, 1.0)] {
        let sum = out.conductance(row, col, lane) + sign * g;
        out.set_conductance(row, col, lane, sum);
    }
}

impl Block for DiodeBlock {
    fn terminals(&self) -> usize {
        // The sidewall's limiter is there with the sidewall's node.
        2 + self.limiters.len()
    }

    fn ports(&self) -> usize {
        2
    }

    fn shorts(&self, lane: usize) -> &[(usize, usize)] {
        let series = self.lanes.series[lane] > 0.0;
        let side = self.terminals() <= SIDEWALL || self.lanes.side_series[lane] > 0.0;
        match (series, side) {
            (true, true) => &[],
            (false, true) => &[(INTERNAL, ANODE)],
            (true, false) => &[(SIDEWALL, ANODE)],
            (false, false) => &[(INTERNAL, ANODE), (SIDEWALL, ANODE)],
        }
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        let four = self.terminals() > SIDEWALL;
        out.clear();
        for (lane, scaled) in self.lanes.scaled.iter().enumerate() {
            let (series, side_series) = (self.lanes.series[lane], self.lanes.side_series[lane]);
            let anode = v[ANODE * lanes + lane];
            let cathode = v[CATHODE * lanes + lane];
            let internal = v[INTERNAL * lanes + lane];
            let junction = internal - cathode;
            let (mut current, mut conductance) = scaled.bottom_current(junction);
            // A sidewall with its own resistance is a second junction, with
            // its own gmin; otherwise it is in parallel with the bottom.
            let mut side = (0.0, 0.0);
            if side_series > 0.0 {
                let voltage = v[SIDEWALL * lanes + lane] - cathode;
                let (i, g) = scaled.side_current(voltage);
                side = (i + gmin * voltage, g + gmin);
            } else {
                let (i, g) = scaled.side_current(junction);
                current += i;
                conductance += g;
            }
            let current = current + gmin * junction;
            let through = series * (anode - internal);
            out.set_current(ANODE, lane, through);
            out.set_current(CATHODE, lane, -current - side.0);
            out.set_current(INTERNAL, lane, current - through);
            branch(out, lane, ANODE, INTERNAL, series);
            branch(out, lane, INTERNAL, CATHODE, conductance + gmin);
            if four && side_series > 0.0 {
                let through = side_series * (anode - v[SIDEWALL * lanes + lane]);
                // The anode's current so far is the series resistance's.
                let sum = out.current(ANODE, lane) + through;
                out.set_current(ANODE, lane, sum);
                out.set_current(SIDEWALL, lane, side.0 - through);
                branch(out, lane, ANODE, SIDEWALL, side_series);
                branch(out, lane, SIDEWALL, CATHODE, side.1);
            }
        }
    }

    fn has_charge(&self) -> bool {
        self.has_charge
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let lanes = out.lanes();
        out.clear();
        for (lane, scaled) in self.lanes.scaled.iter().enumerate() {
            let cathode = v[CATHODE * lanes + lane];
            let (q, c) = scaled.charge(v[INTERNAL * lanes + lane] - cathode);
            let (side_q, side_c) = if self.lanes.side_series[lane] > 0.0 {
                scaled.side.evaluate(v[SIDEWALL * lanes + lane] - cathode)
            } else {
                (0.0, 0.0)
            };
            out.set_charge(INTERNAL, lane, q);
            out.set_charge(CATHODE, lane, -q - side_q);
            out.set_capacitance(INTERNAL, INTERNAL, lane, c);
            out.set_capacitance(INTERNAL, CATHODE, lane, -c);
            out.set_capacitance(CATHODE, INTERNAL, lane, -c);
            out.set_capacitance(CATHODE, CATHODE, lane, c + side_c);
            if self.lanes.side_series[lane] > 0.0 {
                out.set_charge(SIDEWALL, lane, side_q);
                out.set_capacitance(SIDEWALL, SIDEWALL, lane, side_c);
                out.set_capacitance(SIDEWALL, CATHODE, lane, -side_c);
                out.set_capacitance(CATHODE, SIDEWALL, lane, -side_c);
            }
        }
    }
}
