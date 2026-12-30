//! The wrappers of sky130's 16 V and 20 V devices. The 16 V pair has a drift
//! resistor between the drain port and `d1`, and behind `d1` the MOSFET
//! with the external resistances of its `rdsmod = 1` card and its substrate
//! network; its wrapper's two diodes have zero area and add nothing.
//!
//! The 20 V devices have a drift resistor between the drain
//! port and a node `d1`, whose value the n-channel devices make a function of the voltages at the ports and at `d1`, parasitic diodes from
//! the drain port, `d1` and the source port to the body port, and behind
//! `d1` the MOSFET with its diffusion resistances and substrate network.
//!
//! The diode cards are those of the pinned libraries, and the instance areas
//! and perimeters those ngspice-47 reports for the wrappers (`show`).

use super::*;
use capsaicin::newton::Linearized;

/// The drift resistor and the diodes of one wrapper.
pub(super) struct Drift {
    resistance: SeriesResistance,
    temp: f64,
    /// Each diode's node on the wrapper's side; its other end is the body
    /// port.
    diodes: Vec<(usize, diode::DiodeBlock)>,
}

/// One diode card. `base` holds `cj` and `cjsw` before the multipliers of
/// the corner, `area` and `perimeter`, in the order of the corners
/// `[tt, fs, sf]`; `leak` and `wafer` carry those of `tt`. The products are
/// written as the library writes them, since six digits of them are not
/// enough where large entries of the port matrix cancel.
struct Card {
    base: [f64; 2],
    area_multiplier: [f64; 3],
    perimeter_multiplier: [f64; 3],
    params: &'static [(&'static str, f64)],
    area: f64,
    pj: f64,
}

/// `sky130_fd_pr__model__parasitic__diode_ps2dn__{a,p}junction_mult`.
const DRAIN_AREA: [f64; 3] = [0.98580, 1.2464, 0.710];
const DRAIN_PERIMETER: [f64; 3] = [1.0116, 1.3319, 0.70406];
/// `sky130_fd_pr__nfet_20v0__cjdnwpsubjunction_mult`.
const DRAIN_WELL: f64 = 0.70510;

macro_rules! card {
    ($($name:ident = $value:expr),* $(,)?) => {
        &[("level", 3.0), ("tref", 30.0), ("fc", 0.5), ("fcs", 0.5), ("tlev", 0.0), ("tlevc", 1.0),
          ("ibv", 0.00106), ("gap1", 0.000473), ("gap2", 1110.0),
          $((stringify!($name), $value)),*]
    };
}

/// The diode between the drain (port or `d1`) and the body of `nfet_20v0`.
const NFET_DRAIN: Card = Card {
    base: [7.8544e-17 * DRAIN_WELL, 8.1664e-16 * DRAIN_WELL],
    area_multiplier: DRAIN_AREA,
    perimeter_multiplier: DRAIN_PERIMETER,
    params: card![
        mj = 0.49 * 1.6541,
        mjsw = 0.20024 * 1.6541,
        vj = 0.5348 * 1.4206,
        php = 0.5348 * 1.4206,
        cta = 0.0016157,
        ctp = 0.0008,
        tpb = 0.0025003,
        tphp = 0.001675,
        rs = 900.0,
        js = 6.1049e-17,
        jsw = 8.1115e-16,
        n = 1.0791,
        bv = 40.0,
        eg = 1.17,
        xti = 1.0,
    ],
    area: 73.625,
    pj: 22.875,
};

/// The same pins of `nfet_20v0_nvt`.
const NATIVE_DRAIN: Card = Card {
    base: [1.6920e-16 * DRAIN_WELL, 8.1380e-16 * DRAIN_WELL],
    area_multiplier: DRAIN_AREA,
    perimeter_multiplier: DRAIN_PERIMETER,
    params: card![
        mj = 0.56056 * 1.6541,
        mjsw = 0.18742 * 1.6541,
        vj = 0.21294 * 1.4206,
        php = 0.21294 * 1.4206,
        cta = 0.0031223,
        ctp = 0.0014703,
        tpb = 0.0016859,
        tphp = 0.0016859,
        rs = 900.0,
        js = 6.1049e-17,
        jsw = 8.1115e-16,
        n = 1.0791,
        bv = 40.0,
        eg = 1.17,
        xti = 1.0,
    ],
    area: 62.9,
    pj: 37.7,
};

/// The diode between the drain (port or `d1`) and the body of `pfet_20v0`,
/// whose `cj` and `cjsw` carry `diode_pw2dn__cj_mult` of 1.199716.
const PFET_DRAIN: Card = Card {
    base: [
        3.8945e-16 * 0.75058 * 1.199716,
        3.743e-16 * 0.75058 * 1.199716,
    ],
    // `sky130_fd_pr__model__parasitic__diode_pw2dn__{a,p}junction_mult`.
    area_multiplier: [0.982, 1.280, 0.69],
    perimeter_multiplier: [0.96304, 1.022, 0.87913],
    params: card![
        mj = 0.63982 * 0.83390 * 0.38681,
        mjsw = 0.80357 * 0.83390,
        vj = 0.58758 * 1.0204,
        php = 0.25 * 1.0204,
        cta = 0.0016157,
        ctp = 0.0008,
        tpb = 0.0010003,
        tphp = 0.000675 * 1.25,
        rs = 900.0,
        js = 1.4693e-17 * 150.0,
        jsw = 7.41e-18 * 150.0,
        n = 1.0791,
        bv = 31.0,
        eg = 0.65,
        xti = 3.0,
    ],
    area: 73.625,
    pj: 22.875,
};

macro_rules! source_card {
    ($vj:expr, $pj:expr) => {
        Card {
            base: [1.3459e-15, 3.6001e-17],
            // `sky130_fd_pr__nfet_01v8__{a,p}junction_mult`.
            area_multiplier: [0.99543, 1.2169, 0.7739],
            perimeter_multiplier: [1.0204, 1.2474, 0.79336],
            params: card![
                mj = 0.44,
                mjsw = 0.0009,
                vj = $vj,
                php = 0.2,
                cta = 0.000792,
                ctp = 1e-05,
                tpb = 0.0012287,
                tphp = 0.0,
                rs = 981.0,
                js = 2.75e-15,
                jsw = 6e-16,
                n = 1.2928,
                bv = 11.7,
                eg = 1.05,
                xti = 2.0,
            ],
            area: 8.7,
            pj: $pj,
        }
    };
}

const NFET_SOURCE: Card = source_card!(0.729 * 2.7281, 31.17);
const NATIVE_SOURCE: Card = source_card!(0.729, 30.58);

impl Card {
    fn block(&self, corner: &str, temp: f64) -> diode::DiodeBlock {
        let at = match corner {
            "tt" | "leak" | "wafer" => 0,
            "fs" => 1,
            "sf" => 2,
            other => panic!("no diode card at corner {other}"),
        };
        let model = diode::Model::new(self.params.iter().copied().chain([
            ("cj", self.base[0] * self.area_multiplier[at]),
            ("cjsw", self.base[1] * self.perimeter_multiplier[at]),
        ]))
        .unwrap();
        let instance = diode::Instance::new([("area", self.area), ("pj", self.pj)]).unwrap();
        let environment = diode::Environment {
            temperature: temp,
            ..diode::Environment::default()
        };
        diode::DiodeBlock::new(&[(&model, &instance)], environment).unwrap()
    }
}

impl Drift {
    pub(super) fn new(cell: &str, corner: &str, temp: f64, resistance: SeriesResistance) -> Self {
        if cell.ends_with("fet_g5v0d16v0") {
            return Drift {
                resistance,
                temp,
                diodes: Vec::new(),
            };
        }
        let (drain, source) = match cell {
            "sky130_fd_pr__nfet_20v0" => (&NFET_DRAIN, Some(&NFET_SOURCE)),
            "sky130_fd_pr__nfet_20v0_nvt" => (&NATIVE_DRAIN, Some(&NATIVE_SOURCE)),
            "sky130_fd_pr__pfet_20v0" => (&PFET_DRAIN, None),
            other => panic!("no drift wrapper for {other}"),
        };
        let mut diodes = vec![
            (D, drain.block(corner, temp)),
            (D1, drain.block(corner, temp)),
        ];
        diodes.extend(source.map(|card| (S, card.block(corner, temp))));
        Drift {
            resistance,
            temp,
            diodes,
        }
    }

    /// The current through the drift resistor, from the drain port to `d1`.
    fn current(&self, v: &[f64; NODES]) -> f64 {
        let ohms = self
            .resistance
            .ohms_at(self.temp, &|name| match name {
                "d" => v[D],
                "g" => v[G],
                "s" => v[S],
                "b" => v[B],
                SeriesResistance::TERMINAL => v[D1],
                other => panic!("the drift resistor reads {other}"),
            })
            .unwrap();
        (v[D] - v[D1]) / ohms
    }
}

/// The current from anode to cathode, the conductance and the capacitance a
/// diode shows with `across` between its pins, behind its series resistance.
fn diode_at(block: &diode::DiodeBlock, across: f64) -> (f64, f64, f64) {
    // Terminals: anode, cathode and the node behind the series resistance,
    // which every card here has.
    let mut internal = across;
    let mut out = Linearized::new(3, 1);
    for _ in 0..500 {
        block.evaluate(&[across, 0.0, internal], 1e-12, &mut out);
        let step = out.current(2, 0) / out.conductance(2, 2, 0);
        internal -= step.clamp(-0.05, 0.05);
        if step.abs() <= 1e-14 * internal.abs().max(1.0) {
            let series = -out.conductance(0, 2, 0);
            block.evaluate(&[across, 0.0, internal], 1e-12, &mut out);
            let current = out.current(0, 0);
            // The junction's own conductance, without the series resistance.
            let junction = out.conductance(2, 2, 0) - series;
            let mut charges = Charges::new(3, 1);
            block.evaluate_charge(&[across, 0.0, internal], &mut charges);
            // Y = (g + jwc) / (1 + rs (g + jwc)), at w c rs << 1.
            let divider = 1.0 + junction / series;
            return (
                current,
                junction / divider,
                charges.capacitance(2, 2, 0) / (divider * divider),
            );
        }
    }
    panic!("the diode's internal node did not settle at {across} V");
}

impl Network {
    /// The current leaving each node at DC.
    fn leaving(
        &self,
        drift: Option<&Drift>,
        v: &[f64; NODES],
    ) -> Result<[f64; NODES], Unsupported> {
        let mut out = [0.0; NODES];
        let mut flow = |from: usize, to: usize, current: f64| {
            out[from] += current;
            out[to] -= current;
        };
        if let Some(drift) = drift {
            flow(D, D1, drift.current(v));
        }
        let (d1, di, si) = (self.node(D1), self.node(DI), self.node(SI));
        let series = self.series_at(v)?;
        for (from, to, ohms) in [(d1, di, series.0), (S, si, series.1)] {
            if ohms != 0.0 {
                flow(from, to, (v[from] - v[to]) / ohms);
            }
        }
        for (node, block) in drift.into_iter().flat_map(|d| &d.diodes) {
            let (current, _, _) = diode_at(block, self.sign * (v[B] - v[*node]));
            // The anode is the body on the n-channel cards.
            flow(*node, B, -self.sign * current);
        }
        let Some([rbpb, rbsb, rbps, rbdb, rbpd]) = self.resistors else {
            panic!("these cards have a substrate network");
        };
        for (a, b, g) in [
            (BI, B, rbpb),
            (SB, B, rbsb),
            (SB, BI, rbps),
            (DB, B, rbdb),
            (DB, BI, rbpd),
        ] {
            flow(a, b, g * (v[a] - v[b]));
        }
        let [vds, vgs, vbs] = [di, G, BI].map(|n| v[n] - v[si]);
        let op = self.intrinsic.evaluate(&self.inst, vds, vgs, vbs)?;
        let forward = self.sign * vds >= 0.0;
        flow(di, si, op.id);
        flow(if forward { di } else { si }, BI, self.sign * op.isub);
        flow(di, BI, self.sign * op.igidl);
        flow(si, BI, self.sign * op.igisl);
        for (node, terminal) in [(SB, si), (DB, di)] {
            let side = usize::from(node == DB);
            let across = v[node] - v[terminal];
            let point = self.intrinsic.evaluate(
                &self.inst,
                vds,
                vgs,
                if side == 0 { across } else { across + vds },
            )?;
            let current = if side == 0 { point.ibs } else { point.ibd };
            flow(node, terminal, self.sign * current);
        }
        Ok(out)
    }

    /// Solve every internal node at DC by Newton's method on the currents
    /// leaving them, starting at the oracle's intrinsic voltages `start`.
    pub(super) fn settle_drift(&mut self, start: [f64; 3]) -> Result<(), Unsupported> {
        let drift = self.drift.as_ref();
        let [vds, vgs, vbs] = start;
        let source = self.v[G] - vgs;
        let mut v = self.v;
        v[self.node(SI)] = source;
        v[self.node(DI)] = source + vds;
        if drift.is_some() {
            v[D1] = v[self.node(DI)];
        }
        for n in [BI, SB, DB] {
            v[n] = source + vbs;
        }
        // The gate's nodes carry no direct current.
        let free: Vec<_> = INTERNAL
            .into_iter()
            .filter(|&n| self.node(n) == n && n != GM && n != GI)
            .collect();
        let n = free.len();
        for _ in 0..100 {
            let residual = self.leaving(drift, &v)?;
            let mut a = [[0.0; NODES]; NODES];
            let mut rhs = [0.0; NODES];
            for (i, row) in a.iter_mut().enumerate() {
                row[i] = 1.0;
            }
            for (column, &k) in free.iter().enumerate() {
                const H: f64 = 1e-7;
                let mut up = v;
                let mut down = v;
                up[k] += H;
                down[k] -= H;
                let (up, down) = (self.leaving(drift, &up)?, self.leaving(drift, &down)?);
                for (row, &i) in free.iter().enumerate() {
                    a[row][column] = (up[i] - down[i]) / (2.0 * H);
                }
            }
            for (row, &i) in free.iter().enumerate() {
                rhs[row] = residual[i];
            }
            let step = solve(a, rhs);
            for (row, &i) in free.iter().enumerate() {
                v[i] -= step[row].clamp(-0.2, 0.2);
            }
            if step[..n].iter().all(|s| s.abs() < 1e-10) {
                // With the drain and the body at the source every node is
                // at zero. A junction's capacitance jumps there, so clear
                // the rounding of the solve, as the oracle has none.
                for value in &mut v {
                    if value.abs() < 1e-15 {
                        *value = 0.0;
                    }
                }
                self.v = v;
                return Ok(());
            }
        }
        panic!("the drift wrapper did not settle from the oracle's biases {start:?}");
    }

    /// Put the MOSFET's drain `vds` and its bulk and junction nodes `vbs`
    /// above the source, after a solve that leaves every node at zero: the
    /// side of the C-V jump the oracle's rounding takes at the two tuples
    /// `ROUNDED_ZERO` lists.
    pub(in super::super) fn round_zero(&mut self, vds: f64, vbs: f64) {
        assert!(
            self.v.iter().all(|&v| v == 0.0),
            "a rounded zero on a biased wrapper"
        );
        for n in [self.node(DI), D1] {
            self.v[n] = vds;
        }
        for n in [BI, SB, DB] {
            self.v[n] = vbs;
        }
    }

    /// Stamp the bias dependence of the external resistances, and the drift
    /// resistor and the diodes, linearized at `v`.
    pub(super) fn stamp_drift(&self, g: &mut Admittance, c: &mut Admittance) {
        // External resistances that read the gate or the body carry their
        // dependence into the matrix, as the drift resistor does.
        if self.external.is_some() {
            let (d1, di, si) = (self.node(D1), self.node(DI), self.node(SI));
            for (side, from, to) in [(0, d1, di), (1, S, si)] {
                let current = |v: &[f64; NODES]| {
                    let series = self.series_at(v).unwrap();
                    (v[from] - v[to]) / [series.0, series.1][side]
                };
                // The source port is its own node, apart from `si`.
                for k in [from, to, self.node(GI), self.node(BI)] {
                    const H: f64 = 1e-6;
                    let (mut up, mut down) = (self.v, self.v);
                    up[k] += H;
                    down[k] -= H;
                    let slope = (current(&up) - current(&down)) / (2.0 * H);
                    g[from][k] += slope;
                    g[to][k] -= slope;
                }
            }
        }
        let Some(drift) = &self.drift else {
            return;
        };
        for k in [D, G, S, B, D1] {
            const H: f64 = 1e-6;
            let (mut up, mut down) = (self.v, self.v);
            up[k] += H;
            down[k] -= H;
            let slope = (drift.current(&up) - drift.current(&down)) / (2.0 * H);
            g[D][k] += slope;
            g[D1][k] -= slope;
        }
        for (node, block) in &drift.diodes {
            let (_, conductance, capacitance) =
                diode_at(block, self.sign * (self.v[B] - self.v[*node]));
            between(g, *node, B, conductance);
            between(c, *node, B, capacitance);
        }
    }
}
