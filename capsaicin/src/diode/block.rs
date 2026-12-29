//! The diodes of a circuit as one [`Block`].

use crate::newton::{Block, Charges, Limiter, Linearized};

use super::model::{DiodeError, Instance, Model};
use super::scaled::Scaled;

/// The anode, the cathode, and the node between the series resistance and
/// the junction.
const ANODE: usize = 0;
const CATHODE: usize = 1;
const INTERNAL: usize = 2;

/// Diode instances evaluated together. The block has three terminals: the
/// anode, the cathode and, after the two ports, the internal node between
/// the series resistance and the junction. A lane with no series resistance
/// shorts its internal node to its anode, so lanes with and without it share
/// a block; [`connections`](Self::connections) names the nodes to connect.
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
    limiters: [Limiter; 1],
    has_charge: bool,
}

/// The instances' scaled parameters.
#[derive(Debug, Clone, PartialEq)]
struct Lanes {
    scaled: Vec<Scaled>,
    /// The series conductance, zero where the lane is shorted.
    series: Vec<f64>,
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
        let limiters = [Limiter::Breakdown {
            positive: INTERNAL,
            negative: CATHODE,
            vt: column(|s| s.vt),
            vcrit: column(|s| s.vcrit),
            voltage: column(|s| s.breakdown),
            breakdown_vt: column(|s| s.vt_breakdown),
            breakdown_vcrit: column(|s| s.vcrit_breakdown),
        }];
        Ok(Self {
            has_charge: scaled.iter().any(Scaled::has_charge),
            limiters,
            lanes: Lanes {
                series: scaled
                    .iter()
                    .map(|s| if s.rs > 0.0 { 1.0 / s.rs } else { 0.0 })
                    .collect(),
                scaled,
            },
        })
    }

    /// The node names to connect lane `lane` to, between `anode` and
    /// `cathode`: the third is `internal`, a node nothing else connects to,
    /// when the lane has series resistance and `anode` otherwise.
    ///
    /// # Panics
    ///
    /// When the block has no lane `lane`.
    pub fn connections<'a>(
        &self,
        lane: usize,
        anode: &'a str,
        cathode: &'a str,
        internal: &'a str,
    ) -> [&'a str; 3] {
        let internal = if self.lanes.series[lane] > 0.0 {
            internal
        } else {
            anode
        };
        [anode, cathode, internal]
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
        3
    }

    fn ports(&self) -> usize {
        2
    }

    fn shorts(&self, lane: usize) -> &[(usize, usize)] {
        if self.lanes.series[lane] > 0.0 {
            &[]
        } else {
            &[(INTERNAL, ANODE)]
        }
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        out.clear();
        for (lane, (scaled, &series)) in
            self.lanes.scaled.iter().zip(&self.lanes.series).enumerate()
        {
            let anode = v[ANODE * lanes + lane];
            let cathode = v[CATHODE * lanes + lane];
            let internal = v[INTERNAL * lanes + lane];
            let junction = internal - cathode;
            let (current, conductance) = scaled.current(junction);
            let current = current + gmin * junction;
            let through = series * (anode - internal);
            out.set_current(ANODE, lane, through);
            out.set_current(CATHODE, lane, -current);
            out.set_current(INTERNAL, lane, current - through);
            branch(out, lane, ANODE, INTERNAL, series);
            branch(out, lane, INTERNAL, CATHODE, conductance + gmin);
        }
    }

    fn has_charge(&self) -> bool {
        self.has_charge
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        let lanes = out.lanes();
        out.clear();
        for (lane, scaled) in self.lanes.scaled.iter().enumerate() {
            let junction = v[INTERNAL * lanes + lane] - v[CATHODE * lanes + lane];
            let (q, c) = scaled.charge(junction);
            out.set_charge(INTERNAL, lane, q);
            out.set_charge(CATHODE, lane, -q);
            out.set_capacitance(INTERNAL, INTERNAL, lane, c);
            out.set_capacitance(INTERNAL, CATHODE, lane, -c);
            out.set_capacitance(CATHODE, INTERNAL, lane, -c);
            out.set_capacitance(CATHODE, CATHODE, lane, c);
        }
    }
}
