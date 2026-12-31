//! BSIM4 devices in the Newton iteration: the batched evaluator
//! ([`Block`]) as a [`newton::Block`](crate::newton::Block).

use super::block::{Block, Sink};
use super::dc::{Dc, Intrinsic, OperatingPoint, Unsupported};
use super::junction::JUNCTION_GMIN;
use super::params::Instance;
use crate::newton::limiting::critical_voltage;
use crate::newton::{self, Charges, Limiter, Linearized};

/// The ports, in the order of an instance line.
const DRAIN: usize = 0;
const GATE: usize = 1;
const SOURCE: usize = 2;
const BULK: usize = 3;
/// The internal nodes behind the drain and source resistances.
const INNER_DRAIN: usize = 4;
const INNER_SOURCE: usize = 5;
const TERMINALS: usize = 6;

/// Why a lane of a [`MosfetBlock`] cannot be set up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupError {
    /// The position of the device in the block.
    pub lane: usize,
    /// What the DC core refuses.
    pub reason: Unsupported,
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MOSFET lane {}: {}", self.lane, self.reason)
    }
}

impl std::error::Error for SetupError {}

/// BSIM4 instances evaluated together in the circuit analyses.
///
/// The block has six terminals: the drain, gate, source and bulk ports and,
/// after them, the nodes between the drain and source resistances and the
/// channel. A lane with no resistance at a side (an `rdsmod = 0` card with
/// no `rsh` squares there) shorts that node to its port;
/// [`connections`](Self::connections) names the nodes to connect. The
/// substrate network of `rbodymod` is solved inside the evaluator.
///
/// The currents are those of [`OperatingPoint`]: the channel, impact
/// ionisation, gate-induced leakage and junction currents. The gate carries
/// none. The conductances are their derivatives at the intrinsic bias, so
/// with a substrate network they approximate those at the ports, which
/// affects the path of the iteration and not its solution.
///
/// The charges are the intrinsic ones of [`Dc::terminal_charges`], those of
/// [`Dc::overlap_charges`] and those of [`Dc::junction_charges`], at the
/// intrinsic bias. With a substrate network the junction charges are taken
/// between the channel nodes and the bulk port: the network's resistances
/// are not in series with them. A lane whose charge model is not covered
/// (`capmod` other than 2 or a gate
/// resistance network) reports NaN charges, so that an AC or transient
/// analysis of a circuit that holds it fails instead of answering without
/// them. The non-quasi-static selectors are not card parameters here: the
/// charges are quasi-static.
///
/// A bias the evaluator refuses gives NaN currents, which the iteration
/// reports as not finite.
///
/// ```
/// use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Params, Polarity};
/// use capsaicin::mna::Circuit;
/// use capsaicin::newton::{OperatingPoint, Options};
///
/// let mut card = Params::with_polarity(Polarity::Nmos);
/// card.set("toxe", 4.0e-9);
/// let card = Dc::new(card, Polarity::Nmos, 27.0);
/// let block = MosfetBlock::new([(&card, &Instance::default())])?;
///
/// let mut circuit = Circuit::new();
/// circuit
///     .voltage_source("vdd", "vdd", "0", 1.8)
///     .resistor("r1", "vdd", "d", 10e3)
///     .nonlinear("m1", block.connections(0, ["d", "vdd", "0", "0"], "m1"));
/// let assembly = circuit.assemble()?;
/// let mut op = OperatingPoint::new(&assembly, &Options::default());
/// op.block(&block, &[0])?;
/// op.solve()?;
/// let drain = op.node_voltage("d").unwrap();
/// assert!(drain > 0.0 && drain < 1.8);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct MosfetBlock {
    devices: Block,
    /// Whether each lane has a resistance at its drain and at its source.
    resistive: Vec<[bool; 2]>,
    limiters: Vec<Limiter>,
}

impl MosfetBlock {
    /// A block of one lane per card and instance, in order. Each card is
    /// taken as [`Block::new`] takes it, at the temperature it carries; a
    /// card that needs the record of the oracle's parameter check carries
    /// it ([`Dc::with_checked_size`]).
    ///
    /// # Errors
    ///
    /// [`SetupError`] for the first lane the DC core refuses at every bias.
    pub fn new<'a>(
        devices: impl IntoIterator<Item = (&'a Dc, &'a Instance)>,
    ) -> Result<Self, SetupError> {
        let devices: Vec<(Dc, &Instance)> = devices
            .into_iter()
            .map(|(card, instance)| (card.clone().with_resistances_outside(), instance))
            .collect();
        let devices = Block::new(devices.iter().map(|(card, instance)| (card, *instance)));
        let lanes = devices.lanes();
        let mut resistive = Vec::with_capacity(lanes);
        let (mut vth, mut sign) = (Vec::new(), Vec::new());
        // The thermal and critical voltages of the source and drain junctions.
        let mut junctions = [(Vec::new(), Vec::new()), (Vec::new(), Vec::new())];
        for lane in 0..lanes {
            let at = |reason| SetupError { lane, reason };
            let (dc, instance) = devices.device(lane).map_err(at)?;
            resistive.push(dc.resistive_terminals(instance));
            sign.push(dc.sign());
            // A card refused at zero bias limits about zero.
            let threshold = dc
                .evaluate_scaled(instance, 0.0, 0.0, 0.0)
                .map_or(0.0, |point| point.vth);
            vth.push(dc.sign() * threshold);
            let diodes = dc.diodes(instance).map_err(at)?;
            for ((vt, vcrit), diode) in junctions.iter_mut().zip(diodes) {
                let (saturation, nvt) = diode.exponential_scales();
                let saturation = instance.m * saturation;
                vt.push(nvt);
                vcrit.push(if saturation > 0.0 {
                    critical_voltage(nvt, saturation)
                } else {
                    f64::INFINITY
                });
            }
        }
        let [source, drain] = junctions;
        let junction = |negative, (vt, vcrit)| Limiter::PolarJunction {
            positive: BULK,
            negative,
            sign: sign.clone(),
            vt,
            vcrit,
        };
        // The control voltages come before the junctions, which read the
        // internal drain that the second limiter rewrites.
        let limiters = vec![
            Limiter::fet(GATE, INNER_SOURCE, vth),
            Limiter::fet(INNER_DRAIN, INNER_SOURCE, vec![0.0; lanes]),
            junction(INNER_SOURCE, source),
            junction(INNER_DRAIN, drain),
        ];
        Ok(Self {
            devices,
            resistive,
            limiters,
        })
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.devices.lanes()
    }

    /// The node names to connect lane `lane` to, one per terminal of the
    /// block, for the ports `[drain, gate, source, bulk]` of the instance
    /// `name`. An internal node is `<name>#drain` or `<name>#source`, which
    /// nothing else connects to, or the port where the lane has no
    /// resistance.
    ///
    /// # Panics
    ///
    /// When the block has no lane `lane`.
    pub fn connections(&self, lane: usize, ports: [&str; 4], name: &str) -> Vec<String> {
        let [drain, source] = self.resistive[lane];
        let inner = |resistive: bool, port: &str, side: &str| {
            if resistive {
                format!("{name}#{side}")
            } else {
                port.to_owned()
            }
        };
        let mut nodes: Vec<String> = ports.iter().map(|&node| node.to_owned()).collect();
        nodes.push(inner(drain, ports[DRAIN], "drain"));
        nodes.push(inner(source, ports[SOURCE], "source"));
        nodes
    }
}

impl MosfetBlock {
    /// Writes the charges and capacitances of `lane` at the terminal
    /// voltages `v`: the intrinsic charges of chapter 7, the gate overlap and
    /// fringing charges and the two junction depletion charges, all at the
    /// intrinsic bias.
    fn stamp_charge(
        &self,
        lane: usize,
        v: [f64; TERMINALS],
        out: &mut Charges,
    ) -> Result<(), Unsupported> {
        let (dc, instance) = self.devices.device(lane)?;
        if dc.params.capmod != 2 {
            return Err(Unsupported("a capacitance model other than capmod = 2"));
        }
        // Its equations are not here, and it changes the waveforms.
        if dc.params.rgatemod != 0 {
            return Err(Unsupported("the charges behind a gate resistance network"));
        }
        let source = v[INNER_SOURCE];
        let at = dc.intrinsic_biases(
            instance,
            v[INNER_DRAIN] - source,
            v[GATE] - source,
            v[BULK] - source,
        )?;
        let intrinsic = dc.charges_n(instance, at.vds, at.vgs, at.vbs)?;
        let overlap = dc.overlap_n(instance, at.vds, at.vgs, at.vbs)?;
        let junctions = dc.scaled_junction_charges(instance, at.junctions)?;

        // The order of `TerminalCharges`: drain, gate, source, body.
        const NODES: [usize; 4] = [INNER_DRAIN, GATE, INNER_SOURCE, BULK];
        let mut charge = [0.0; TERMINALS];
        let mut capacitance = [[0.0; TERMINALS]; TERMINALS];
        for part in [intrinsic, overlap] {
            for (i, &row) in NODES.iter().enumerate() {
                charge[row] += part.charge[i];
                for (j, &column) in NODES.iter().enumerate() {
                    capacitance[row][column] += part.capacitance[i][j];
                }
            }
        }
        for (node, junction) in [INNER_SOURCE, INNER_DRAIN].into_iter().zip(junctions) {
            let q = dc.sign() * junction.charge;
            charge[BULK] += q;
            charge[node] -= q;
            for (row, column, sign) in [
                (BULK, BULK, 1.0),
                (BULK, node, -1.0),
                (node, BULK, -1.0),
                (node, node, 1.0),
            ] {
                capacitance[row][column] += sign * junction.capacitance;
            }
        }
        for (row, (q, slopes)) in charge.into_iter().zip(capacitance).enumerate() {
            out.set_charge(row, lane, q);
            for (column, slope) in slopes.into_iter().enumerate() {
                out.set_capacitance(row, column, lane, slope);
            }
        }
        Ok(())
    }
}

/// Adds `current` from terminal `from` through the device to terminal `to`,
/// with its derivatives in the voltages of the terminals of `slopes`, each
/// against the terminal `reference`.
fn flow<const N: usize>(
    out: &mut Linearized,
    lane: usize,
    [from, to]: [usize; 2],
    current: f64,
    reference: usize,
    slopes: [(usize, f64); N],
) {
    for (row, sign) in [(from, 1.0), (to, -1.0)] {
        out.set_current(row, lane, out.current(row, lane) + sign * current);
        let mut add = |column, slope: f64| {
            let sum = out.conductance(row, column, lane) + sign * slope;
            out.set_conductance(row, column, lane, sum);
        };
        for (column, slope) in slopes {
            add(column, slope);
            add(reference, -slope);
        }
    }
}

/// Writes each lane of an evaluation into the linearised block.
struct Stamp<'a> {
    block: &'a MosfetBlock,
    v: &'a [f64],
    gmin: f64,
    out: &'a mut Linearized,
}

impl Stamp<'_> {
    fn stamp(
        &mut self,
        lane: usize,
        at: Intrinsic,
        point: &OperatingPoint,
    ) -> Result<(), Unsupported> {
        let (dc, instance) = self.block.devices.device(lane)?;
        let lanes = self.out.lanes();
        let v: [f64; TERMINALS] = std::array::from_fn(|t| self.v[t * lanes + lane]);
        let out = &mut *self.out;
        let sign = dc.sign();
        // The terminal that operates as the drain, where impact ionisation
        // happens.
        let operating_drain = if at.vds < 0.0 {
            INNER_SOURCE
        } else {
            INNER_DRAIN
        };
        // In the gate, the internal drain and the bulk.
        let channel = |[gm, gds, gmb]: [f64; 3]| [(GATE, gm), (INNER_DRAIN, gds), (BULK, gmb)];

        flow(
            out,
            lane,
            [INNER_DRAIN, INNER_SOURCE],
            point.id,
            INNER_SOURCE,
            channel([point.gm, point.gds, point.gmb]),
        );
        if point.isub != 0.0 {
            let [by_vds, by_vgs, by_vbs] = dc.scaled_substrate_conductances(instance, at)?;
            flow(
                out,
                lane,
                [operating_drain, BULK],
                sign * point.isub,
                INNER_SOURCE,
                channel([by_vgs, by_vds, by_vbs]),
            );
        }
        for (terminal, current, g) in [
            (INNER_DRAIN, point.igidl, point.gidl),
            (INNER_SOURCE, point.igisl, point.gisl),
        ] {
            flow(
                out,
                lane,
                [terminal, BULK],
                sign * current,
                INNER_SOURCE,
                channel([g.gm, g.gds, g.gmb]),
            );
        }
        // The junction currents include the oracle's default gmin; the rest
        // of the requested one is added here.
        let extra = instance.m * (self.gmin - JUNCTION_GMIN);
        for (terminal, current, g) in [
            (INNER_SOURCE, point.ibs, point.gbs),
            (INNER_DRAIN, point.ibd, point.gbd),
        ] {
            flow(
                out,
                lane,
                [BULK, terminal],
                sign * current + extra * (v[BULK] - v[terminal]),
                terminal,
                [(BULK, g + extra)],
            );
        }

        let [drain, source] = self.block.resistive[lane];
        if !(drain || source) {
            return Ok(());
        }
        // The intrinsic body, which the substrate network may move from the
        // bulk port.
        let body = v[INNER_SOURCE] + sign * at.vbs;
        let inputs = [v[GATE], body, v[INNER_SOURCE], v[INNER_DRAIN]];
        let resistances = |[gate, body, source, drain]: [f64; 4]| {
            dc.scaled_series_resistances(instance, gate, body, [source, drain])
        };
        let here = resistances(inputs)?;
        // Only the external resistances of `rdsmod = 1` depend on the bias.
        let mut stepped = [here; 4];
        const STEP: f64 = 1.0e-6;
        if dc.params.rdsmod == 1 {
            for (k, sample) in stepped.iter_mut().enumerate() {
                let mut moved = inputs;
                moved[k] += STEP;
                *sample = resistances(moved)?;
            }
        }
        for (side, present, port, inner) in [
            (0, source, SOURCE, INNER_SOURCE),
            (1, drain, DRAIN, INNER_DRAIN),
        ] {
            if !present {
                continue;
            }
            let conductance = 1.0 / here[side];
            let across = v[port] - v[inner];
            let columns = [GATE, BULK, INNER_SOURCE, INNER_DRAIN];
            let mut slopes = [(port, conductance); 6];
            slopes[1] = (inner, -conductance);
            for (k, &column) in columns.iter().enumerate() {
                let slope = across * (1.0 / stepped[k][side] - conductance) / STEP;
                slopes[2 + k] = (column, slope);
            }
            // Every slope is in a voltage of its own, not against a
            // reference: each column is added alone.
            let current = conductance * across;
            for (row, direction) in [(port, 1.0), (inner, -1.0)] {
                out.set_current(row, lane, out.current(row, lane) + direction * current);
                for (column, slope) in slopes {
                    let sum = out.conductance(row, column, lane) + direction * slope;
                    out.set_conductance(row, column, lane, sum);
                }
            }
        }
        Ok(())
    }
}

impl Sink for Stamp<'_> {
    fn set(&mut self, lane: usize, result: Result<(Intrinsic, OperatingPoint), Unsupported>) {
        if result
            .and_then(|(at, point)| self.stamp(lane, at, &point))
            .is_err()
        {
            for terminal in 0..TERMINALS {
                self.out.set_current(terminal, lane, f64::NAN);
            }
        }
    }
}

impl newton::Block for MosfetBlock {
    fn terminals(&self) -> usize {
        TERMINALS
    }

    fn ports(&self) -> usize {
        4
    }

    fn shorts(&self, lane: usize) -> &[(usize, usize)] {
        match self.resistive[lane] {
            [true, true] => &[],
            [false, true] => &[(INNER_DRAIN, DRAIN)],
            [true, false] => &[(INNER_SOURCE, SOURCE)],
            [false, false] => &[(INNER_DRAIN, DRAIN), (INNER_SOURCE, SOURCE)],
        }
    }

    fn limiters(&self) -> &[Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        out.clear();
        let column = |terminal: usize| &v[terminal * lanes..][..lanes];
        let columns = [
            column(INNER_DRAIN),
            column(GATE),
            column(INNER_SOURCE),
            column(BULK),
        ];
        let mut stamp = Stamp {
            block: self,
            v,
            gmin,
            out,
        };
        self.devices.evaluate_into(columns, &mut stamp);
    }

    fn has_charge(&self) -> bool {
        true
    }

    /// The junction capacitance of a card with a negative component jumps at
    /// zero bias (`docs/bsim4.md`), as sky130's does.
    fn capacitance_may_jump(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        out.clear();
        let lanes = out.lanes();
        for lane in 0..lanes {
            let at: [f64; TERMINALS] = std::array::from_fn(|t| v[t * lanes + lane]);
            if self.stamp_charge(lane, at, out).is_err() {
                for terminal in 0..TERMINALS {
                    out.set_charge(terminal, lane, f64::NAN);
                    out.set_capacitance(terminal, terminal, lane, f64::NAN);
                }
            }
        }
    }
}
