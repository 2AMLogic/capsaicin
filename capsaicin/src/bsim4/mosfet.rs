//! BSIM4 devices in the Newton iteration: the batched evaluator
//! ([`Block`]) as a [`newton::Block`](crate::newton::Block).

use super::block::{Block, Sink};
use super::dc::{Dc, Intrinsic, OperatingPoint, SubstrateNetwork, Unsupported};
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
/// The intrinsic body and the body sides of the two junctions.
const BODY: usize = 6;
const SOURCE_BODY: usize = 7;
const DRAIN_BODY: usize = 8;
const TERMINALS: usize = 9;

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
/// The block starts with six terminals: the drain, gate, source and bulk ports and,
/// after them, the nodes between the drain and source resistances and the
/// channel. A lane with no resistance at a side (an `rdsmod = 0` card with
/// no `rsh` squares there) shorts that node to its port;
/// [`connections`](Self::connections) names the nodes to connect. The
/// block adds three terminals if any lane has a substrate network: the
/// intrinsic body and the source and drain junction bodies, in that order.
/// Lanes without the network short all three to the bulk port.
///
/// The currents are those of [`OperatingPoint`]: the channel, impact
/// ionisation, gate-induced leakage and junction currents. The gate carries
/// none. The circuit solves the substrate resistances along with those
/// currents and their derivatives at the internal nodes.
///
/// The charges are the intrinsic ones of [`Dc::terminal_charges`], those of
/// [`Dc::overlap_charges`] and those of [`Dc::junction_charges`], at the
/// intrinsic bias. Each junction charge spans its own body node and the
/// corresponding channel node. A lane whose charge model is not covered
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
    /// The common layout, and the terminals each lane shorts to its ports.
    body_nodes: [usize; 3],
    shorts: Vec<Vec<(usize, usize)>>,
    substrate: Vec<Option<SubstrateNetwork>>,
    /// Which junctions of each lane have a capacitance step at zero bias.
    junction_steps: Vec<[bool; 2]>,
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
            .map(|(card, instance)| (card.clone().with_circuit_nodes(), instance))
            .collect();
        let devices = Block::new(devices.iter().map(|(card, instance)| (card, *instance)));
        let lanes = devices.lanes();
        let mut substrate = Vec::with_capacity(lanes);
        let mut junction_steps = Vec::with_capacity(lanes);
        let mut shorts = Vec::with_capacity(lanes);
        let (mut vth, mut sign) = (Vec::new(), Vec::new());
        // The thermal and critical voltages of the source and drain junctions.
        let mut junctions = [(Vec::new(), Vec::new()), (Vec::new(), Vec::new())];
        for lane in 0..lanes {
            let at = |reason| SetupError { lane, reason };
            let (dc, instance) = devices.device(lane).map_err(at)?;
            substrate.push(dc.substrate_network(instance).map_err(at)?);
            // A card refused for charge alone can still run in DC.
            junction_steps.push(dc.junction_steps(instance).unwrap_or_default());
            let [drain, source] = dc.resistive_terminals(instance);
            let mut tied = Vec::new();
            if !drain {
                tied.push((INNER_DRAIN, DRAIN));
            }
            if !source {
                tied.push((INNER_SOURCE, SOURCE));
            }
            shorts.push(tied);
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
        let body_nodes = if substrate.iter().any(Option::is_some) {
            for (network, tied) in substrate.iter().zip(&mut shorts) {
                if network.is_none() {
                    tied.extend([(BODY, BULK), (SOURCE_BODY, BULK), (DRAIN_BODY, BULK)]);
                }
            }
            [BODY, SOURCE_BODY, DRAIN_BODY]
        } else {
            [BULK; 3]
        };
        let [source, drain] = junctions;
        let junction = |positive, negative, (vt, vcrit)| Limiter::PolarJunction {
            positive,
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
            junction(body_nodes[1], INNER_SOURCE, source),
            junction(body_nodes[2], INNER_DRAIN, drain),
        ];
        Ok(Self {
            devices,
            body_nodes,
            shorts,
            substrate,
            junction_steps,
            limiters,
        })
    }

    /// The number of instances.
    pub fn lanes(&self) -> usize {
        self.devices.lanes()
    }

    /// The node names to connect lane `lane` to, one per terminal of the
    /// block, for the ports `[drain, gate, source, bulk]` of the instance
    /// `name`. Internal nodes use the suffixes `#drain`, `#source`, `#body`,
    /// `#source_body` and `#drain_body`, or the port where the lane has no
    /// resistance.
    ///
    /// # Panics
    ///
    /// When the block has no lane `lane`.
    pub fn connections(&self, lane: usize, ports: [&str; 4], name: &str) -> Vec<String> {
        let mut nodes: Vec<String> = ports.iter().map(|&node| node.to_owned()).collect();
        let sides = ["drain", "source", "body", "source_body", "drain_body"];
        for side in &sides[..self.terminal_count() - ports.len()] {
            nodes.push(format!("{name}#{side}"));
        }
        for &(node, port) in &self.shorts[lane] {
            nodes[node] = ports[port].to_owned();
        }
        nodes
    }

    fn terminal_count(&self) -> usize {
        if self.body_nodes[0] == BULK {
            BODY
        } else {
            TERMINALS
        }
    }

    fn voltages(&self, v: &[f64], lanes: usize, lane: usize) -> [f64; TERMINALS] {
        let mut at = [0.0; TERMINALS];
        for t in 0..self.terminal_count() {
            at[t] = v[t * lanes + lane];
        }
        at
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
        let [body, source_body, drain_body] = self.body_nodes;
        let source = v[INNER_SOURCE];
        let at = dc.intrinsic_biases(
            instance,
            v[INNER_DRAIN] - source,
            v[GATE] - source,
            v[body] - source,
        )?;
        let intrinsic = dc.charges_n(instance, at.vds, at.vgs, at.vbs)?;
        let overlap = dc.overlap_n(instance, at.vds, at.vgs, at.vbs)?;
        let junctions = dc.scaled_junction_charges(
            instance,
            [
                dc.sign() * (v[source_body] - v[INNER_SOURCE]),
                dc.sign() * (v[drain_body] - v[INNER_DRAIN]),
            ],
        )?;

        // The order of `TerminalCharges`: drain, gate, source, body.
        let nodes = [INNER_DRAIN, GATE, INNER_SOURCE, body];
        let mut charge = [0.0; TERMINALS];
        let mut capacitance = [[0.0; TERMINALS]; TERMINALS];
        for part in [intrinsic, overlap] {
            for (i, &row) in nodes.iter().enumerate() {
                charge[row] += part.charge[i];
                for (j, &column) in nodes.iter().enumerate() {
                    capacitance[row][column] += part.capacitance[i][j];
                }
            }
        }
        for ((node, body), junction) in [(INNER_SOURCE, source_body), (INNER_DRAIN, drain_body)]
            .into_iter()
            .zip(junctions)
        {
            let q = dc.sign() * junction.charge;
            charge[body] += q;
            charge[node] -= q;
            for (row, column, sign) in [
                (body, body, 1.0),
                (body, node, -1.0),
                (node, body, -1.0),
                (node, node, 1.0),
            ] {
                capacitance[row][column] += sign * junction.capacitance;
            }
        }
        let terminals = self.terminal_count();
        for (row, (q, slopes)) in charge
            .into_iter()
            .zip(capacitance)
            .take(terminals)
            .enumerate()
        {
            out.set_charge(row, lane, q);
            for (column, slope) in slopes.into_iter().take(terminals).enumerate() {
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
        let v = self.block.voltages(self.v, lanes, lane);
        let out = &mut *self.out;
        let sign = dc.sign();
        let [body, source_body, drain_body] = self.block.body_nodes;
        // The terminal that operates as the drain, where impact ionisation
        // happens.
        let operating_drain = if at.vds < 0.0 {
            INNER_SOURCE
        } else {
            INNER_DRAIN
        };
        let channel = |[gm, gds, gmb]: [f64; 3]| [(GATE, gm), (INNER_DRAIN, gds), (body, gmb)];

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
                [operating_drain, body],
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
                [terminal, body],
                sign * current,
                INNER_SOURCE,
                channel([g.gm, g.gds, g.gmb]),
            );
        }
        // The junction currents include the oracle's default gmin; the rest
        // of the requested one is added here.
        let extra = instance.m * (self.gmin - JUNCTION_GMIN);
        let junctions = [(INNER_SOURCE, source_body), (INNER_DRAIN, drain_body)];
        let mut diodes = [(point.ibs, point.gbs), (point.ibd, point.gbd)];
        if let Some(network) = self.block.substrate[lane] {
            for (a, b, conductance) in [
                (body, BULK, network.direct),
                (source_body, BULK, network.source.0),
                (source_body, body, network.source.1),
                (drain_body, BULK, network.drain.0),
                (drain_body, body, network.drain.1),
            ] {
                let g = instance.m * conductance;
                flow(out, lane, [a, b], g * (v[a] - v[b]), b, [(a, g)]);
            }
            for (i, diode) in dc.diodes(instance)?.into_iter().enumerate() {
                let (node, junction_body) = junctions[i];
                let bias = sign * (v[junction_body] - v[node]);
                let (current, g) = diode.current(bias);
                diodes[i] = (instance.m * current, instance.m * g);
            }
        }
        for ((terminal, junction_body), (current, g)) in junctions.into_iter().zip(diodes) {
            flow(
                out,
                lane,
                [junction_body, terminal],
                sign * current + extra * (v[junction_body] - v[terminal]),
                terminal,
                [(junction_body, g + extra)],
            );
        }

        let shorts = &self.block.shorts[lane];
        let drain = !shorts.contains(&(INNER_DRAIN, DRAIN));
        let source = !shorts.contains(&(INNER_SOURCE, SOURCE));
        if !(drain || source) {
            return Ok(());
        }
        let inputs = [v[GATE], v[body], v[INNER_SOURCE], v[INNER_DRAIN]];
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
            let columns = [GATE, body, INNER_SOURCE, INNER_DRAIN];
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
            for terminal in 0..self.block.terminal_count() {
                self.out.set_current(terminal, lane, f64::NAN);
            }
        }
    }
}

impl newton::Block for MosfetBlock {
    fn terminals(&self) -> usize {
        self.terminal_count()
    }

    fn ports(&self) -> usize {
        4
    }

    fn shorts(&self, lane: usize) -> &[(usize, usize)] {
        &self.shorts[lane]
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
            column(self.body_nodes[0]),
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

    fn capacitance_may_jump(&self) -> bool {
        true
    }

    /// The flat-band and threshold voltages, of the order of a volt.
    fn charge_voltage_scale(&self) -> f64 {
        1.0
    }

    /// The intrinsic charge swaps drain and source at zero channel bias.
    /// Negative junction components enter only on the forward side of zero.
    fn capacitance_crossing(&self, before: &[f64], after: &[f64]) -> bool {
        let lanes = self.lanes();
        self.junction_steps.iter().enumerate().any(|(lane, steps)| {
            let sign = self.devices.device(lane).unwrap().0.sign();
            let reverse = |v: &[f64], body, node| {
                sign * (v[body * lanes + lane] - v[node * lanes + lane]) < 0.0
            };
            if reverse(before, INNER_DRAIN, INNER_SOURCE)
                != reverse(after, INNER_DRAIN, INNER_SOURCE)
            {
                return true;
            }
            [INNER_SOURCE, INNER_DRAIN]
                .into_iter()
                .enumerate()
                .any(|(side, node)| {
                    let body = self.body_nodes[side + 1];
                    steps[side] && reverse(before, body, node) != reverse(after, body, node)
                })
        })
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        out.clear();
        let lanes = out.lanes();
        for lane in 0..lanes {
            let at = self.voltages(v, lanes, lane);
            if self.stamp_charge(lane, at, out).is_err() {
                for terminal in 0..self.terminal_count() {
                    out.set_charge(terminal, lane, f64::NAN);
                    out.set_capacitance(terminal, terminal, lane, f64::NAN);
                }
            }
        }
    }
}
