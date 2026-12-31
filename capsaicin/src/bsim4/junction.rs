//! The source-body and drain-body junction diodes: chapter 10.1 of the
//! BSIM4.5.0 manual (11.1 of the 4.6.4 manual), their saturation currents at
//! temperature (12.5), the trap-assisted tunnelling of (10.1.11) and
//! (10.1.12) with (12.5.9) to (12.5.17), and the effective area and
//! perimeter of chapter 11. Where the manual leaves a choice open, what
//! ngspice-47 does is measured and recorded in `docs/bsim4.md`, "The source
//! and drain junction diodes".
//!
//! Their depletion charge and capacitance are chapter 10.2, with the
//! temperature laws of 12.6, on the same area and perimeter; the clamps the
//! manual does not give are recorded in `docs/bsim4.md`, "The source and
//! drain junction capacitances".

use super::dc::{silicon_bandgap, Dc, Unsupported, KELVIN, THERMAL_VOLTAGE_PER_KELVIN};
use super::params::{given, Instance, Release};

/// The saturation current of a junction with no area and no perimeter on the
/// oracle's 4.5.0 path, in amperes per device, whatever the card's densities.
/// The 4.6 path gives such a junction none.
const ZERO_AREA_JUNCTION_CURRENT: f64 = 1.0e-14;
/// The conductance across each junction at the oracle's default `gmin`, in
/// siemens.
pub(super) const JUNCTION_GMIN: f64 = 1.0e-12;
/// The smallest `VTSS - V` of the tunnelling exponent, in volts.
const TUNNEL_VOLTAGE_FLOOR: f64 = 1.0e-3;
/// The argument beyond which the oracle continues the tunnelling exponential
/// by its tangent, and below the negative of which it holds it.
const EXPONENT_LIMIT: f64 = 34.0;

/// One tunnelling component: `current (exp(-V vtss / (nvt (vtss - V))) - 1)`
/// flows out of the junction.
#[derive(Clone, Copy, Debug)]
struct Tunnel {
    current: f64,
    voltage: f64,
    /// `NJTS(T) Vt(Tnom)`, in volts.
    nvt: f64,
}

/// The linear continuation of the diode characteristic beyond a limiting
/// current: its knee, and the current and conductance there.
#[derive(Clone, Copy, Debug)]
struct Line {
    voltage: f64,
    current: f64,
    conductance: f64,
}

impl Line {
    fn at(&self, v: f64) -> (f64, f64) {
        (
            self.current + self.conductance * (v - self.voltage),
            self.conductance,
        )
    }
}

/// One junction of one device at one temperature.
#[derive(Clone, Copy, Debug)]
pub(super) struct Diode {
    saturation: f64,
    nvt: f64,
    /// `XJBV` and `BV`; `XJBV = 0` is no breakdown.
    xjbv: f64,
    bv: f64,
    forward: Option<Line>,
    reverse: Option<Line>,
    tunnels: [Tunnel; 3],
}

impl Diode {
    /// The saturation current and the thermal voltage times the emission
    /// coefficient, which set where a Newton step on the junction is limited.
    pub(super) fn exponential_scales(&self) -> (f64, f64) {
        (self.saturation, self.nvt)
    }

    /// The exponential characteristic without its limits, (10.1.1), (10.1.4)
    /// and (10.1.5) as the oracle sums them: the constant breakdown term is
    /// held at `exp(-34)`, so that it does not cancel at zero bias once
    /// `BV / (NJ Vt)` passes 34.
    fn exponential(&self, v: f64) -> (f64, f64) {
        let forward = (v / self.nvt).exp();
        let (breakdown, constant) = if self.xjbv > 0.0 {
            (
                self.xjbv * (-(self.bv + v) / self.nvt).exp(),
                self.xjbv * (-self.bv / self.nvt).max(-EXPONENT_LIMIT).exp(),
            )
        } else {
            (0.0, 0.0)
        };
        (
            self.saturation * (forward + constant - 1.0 - breakdown),
            self.saturation / self.nvt * (forward + breakdown),
        )
    }

    /// The current from the body into the terminal and its conductance, at
    /// the voltage `v` of the body side against the terminal, forward
    /// positive for both polarities.
    pub(super) fn current(&self, v: f64) -> (f64, f64) {
        #[cfg(test)]
        super::block::DIODE_CALLS.with(|calls| calls.set(calls.get() + 1));
        let (mut current, mut conductance) = if self.saturation > 0.0 {
            match (self.forward, self.reverse) {
                (Some(line), _) if v > line.voltage => line.at(v),
                (_, Some(line)) if v < line.voltage => line.at(v),
                _ => self.exponential(v),
            }
        } else {
            (0.0, 0.0)
        };
        for tunnel in self.tunnels {
            if tunnel.current == 0.0 {
                continue;
            }
            let room = tunnel.voltage - v;
            let held = room.max(TUNNEL_VOLTAGE_FLOOR);
            let argument = -v * tunnel.voltage / (tunnel.nvt * held);
            let slope = if room > TUNNEL_VOLTAGE_FLOOR {
                -tunnel.voltage * tunnel.voltage / (tunnel.nvt * held * held)
            } else {
                -tunnel.voltage / (tunnel.nvt * held)
            };
            let (value, derivative) = if argument > EXPONENT_LIMIT {
                let limit = EXPONENT_LIMIT.exp();
                (limit * (1.0 + argument - EXPONENT_LIMIT), limit)
            } else if argument < -EXPONENT_LIMIT {
                ((-EXPONENT_LIMIT).exp(), 0.0)
            } else {
                (argument.exp(), argument.exp())
            };
            current -= tunnel.current * (value - 1.0);
            conductance -= tunnel.current * derivative * slope;
        }
        (current + JUNCTION_GMIN * v, conductance + JUNCTION_GMIN)
    }

    /// The forward knee, where the exponential characteristic carries
    /// `limit`, and the line beyond it.
    fn forward_line(&self, limit: f64) -> Line {
        // Without the breakdown terms the knee is explicit; with them the
        // current there is no smaller, so it bounds the bracket.
        let mut high = self.nvt * (limit / self.saturation).ln_1p();
        if self.xjbv > 0.0 {
            let mut low = 0.0;
            while self.exponential(high).0 < limit && high.is_finite() {
                low = high;
                high = 2.0 * high + self.nvt;
            }
            for _ in 0..200 {
                let middle = low + 0.5 * (high - low);
                if !(low < middle && middle < high) {
                    break;
                }
                if self.exponential(middle).0 > limit {
                    high = middle;
                } else {
                    low = middle;
                }
            }
        }
        let (current, conductance) = self.exponential(high);
        Line {
            voltage: high,
            current,
            conductance,
        }
    }

    /// The reverse knee of `diomod = 2`, where the breakdown term carries
    /// the reverse limiting current, and the line beyond it. A limit below
    /// the saturation current takes ten times that current.
    fn reverse_line(&self, limit: f64) -> Result<Line, Unsupported> {
        let limit = if limit < self.saturation {
            10.0 * self.saturation
        } else {
            limit
        };
        let excess = limit / self.saturation - 1.0;
        if excess <= 0.0 {
            return Err(Unsupported(
                "a reverse limiting current equal to the junction saturation current",
            ));
        }
        let voltage = -self.bv - self.nvt * (excess / self.xjbv).ln();
        Ok(Line {
            voltage,
            current: -limit,
            conductance: self.saturation * self.xjbv * (-(self.bv + voltage) / self.nvt).exp()
                / self.nvt,
        })
    }
}

/// The largest grading coefficient the oracle keeps.
const GRADING_LIMIT: f64 = 0.99;
/// The smallest built-in potential a card can write, in volts.
const CARD_POTENTIAL_FLOOR: f64 = 0.1;
/// The smallest built-in potential temperature can leave, in volts.
const POTENTIAL_FLOOR: f64 = 0.01;

/// The depletion charge and capacitance of one junction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JunctionCharge {
    /// The charge on the body side of the junction, in coulombs, zero at
    /// zero bias and positive in forward bias on either polarity.
    pub charge: f64,
    /// Its derivative in the junction voltage, in farads: the oracle's
    /// `capbs` or `capbd`.
    pub capacitance: f64,
}

/// One component of a junction capacitance at one temperature: the zero-bias
/// capacitance of the whole area or length, the grading coefficient and the
/// built-in potential.
#[derive(Clone, Copy, Debug)]
struct Depletion {
    zero_bias: f64,
    grading: f64,
    potential: f64,
}

impl Depletion {
    /// (10.2.2) and (10.2.3) and the integral of each, at the voltage `v`,
    /// forward positive. In reverse bias a component without a positive
    /// zero-bias capacitance contributes nothing; from zero bias forward it
    /// is summed as it stands, negative ones too, as the oracle does.
    fn at(&self, v: f64) -> JunctionCharge {
        let Self {
            zero_bias,
            grading,
            potential,
        } = *self;
        if v < 0.0 && zero_bias <= 0.0 {
            JunctionCharge::default()
        } else if v < 0.0 {
            let log = (-v / potential).ln_1p();
            let rest = 1.0 - grading;
            JunctionCharge {
                charge: -zero_bias * potential / rest * (rest * log).exp_m1(),
                capacitance: zero_bias * (-grading * log).exp(),
            }
        } else {
            let slope = grading / potential;
            JunctionCharge {
                charge: zero_bias * v * (1.0 + 0.5 * slope * v),
                capacitance: zero_bias * (1.0 + slope * v),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Source,
    Drain,
}

impl Dc {
    /// The effective area and isolation perimeter of one junction: what the
    /// instance writes, else the layout of chapter 11 for `geomod = 0`. The
    /// perimeter is the one the sidewall densities multiply, after `permod`.
    /// `None` is a dimension this core cannot derive.
    fn junction_geometry(
        &self,
        inst: &Instance,
        side: Side,
        weffcj: f64,
    ) -> (Option<f64>, Option<f64>) {
        let p = &self.params;
        let (area, perimeter) = match side {
            Side::Source => (given(inst.as_), given(inst.ps)),
            Side::Drain => (given(inst.ad), given(inst.pd)),
        };
        let fingers = inst.nf;
        let dmci = given(p.dmci).unwrap_or(p.dmcg);
        let contact = p.dmcg - p.dmcgt;
        let derived = if p.geomod == 0 && fingers.fract() == 0.0 {
            // End diffusions, and those shared by two fingers.
            let (ends, inner) = if fingers % 2.0 == 1.0 {
                (1.0, 0.5 * (fingers - 1.0))
            } else if side == Side::Source {
                (2.0, 0.5 * fingers - 1.0)
            } else {
                (0.0, 0.5 * fingers)
            };
            let width = weffcj;
            Some((
                (ends * (contact + dmci) + inner * 2.0 * contact) * width,
                ends * (2.0 * (contact + dmci) + width) + inner * 4.0 * contact,
            ))
        } else {
            None
        };
        // With every layout distance zero an area is zero in any layout.
        let flat = contact == 0.0 && dmci == 0.0;
        let area = area
            .or(derived.map(|(area, _)| area))
            .or(flat.then_some(0.0));
        let gate_width = weffcj * fingers;
        let isolation = match perimeter {
            Some(length) => {
                let length = if p.permod == 1 {
                    length - gate_width
                } else {
                    length
                };
                Some(match p.release {
                    Release::Bsim45 => length,
                    Release::Bsim46 => length.max(0.0),
                })
            }
            None => derived.map(|(_, perimeter)| perimeter),
        };
        (area, isolation)
    }

    /// The depletion charge and capacitance of the source and the drain
    /// junction of one device, in that order, at the terminal biases
    /// [`Dc::evaluate`] takes, multiplied by `m`. Each junction is at the
    /// voltage the resistances and the substrate network leave it.
    ///
    /// Refuses, beside what `evaluate` refuses, an area or perimeter that
    /// only an underived layout decides where a capacitance uses it, and
    /// non-finite capacitance parameters.
    pub fn junction_charges(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<[JunctionCharge; 2], Unsupported> {
        let dc = self.for_current(inst)?;
        let at = dc.intrinsic_biases(inst, vds, vgs, vbs)?;
        dc.scaled_junction_charges(inst, at.junctions)
    }

    /// [`Dc::junction_charges`] on a prepared card, at the source and drain
    /// junction voltages of the equivalent n-channel device.
    pub(super) fn scaled_junction_charges(
        &self,
        inst: &Instance,
        junctions: [f64; 2],
    ) -> Result<[JunctionCharge; 2], Unsupported> {
        let charge = |side, v: f64| {
            let mut total = JunctionCharge::default();
            for part in self.depletions(inst, side)? {
                let one = part.at(v);
                total.charge += inst.m * one.charge;
                total.capacitance += inst.m * one.capacitance;
            }
            Ok::<_, Unsupported>(total)
        };
        Ok([
            charge(Side::Source, junctions[0])?,
            charge(Side::Drain, junctions[1])?,
        ])
    }

    /// Only negative components that survive the geometry and temperature
    /// adjustments enter on just one side of zero bias.
    pub(super) fn junction_steps(&self, inst: &Instance) -> Result<[bool; 2], Unsupported> {
        let jumps = |side| {
            self.depletions(inst, side)
                .map(|parts| parts.iter().any(|part| part.zero_bias < 0.0))
        };
        Ok([jumps(Side::Source)?, jumps(Side::Drain)?])
    }

    /// The bottom, isolation-sidewall and gate-edge capacitances of one
    /// junction at the operating temperature.
    fn depletions(&self, inst: &Instance, side: Side) -> Result<[Depletion; 3], Unsupported> {
        let p = &self.params;
        let weffcj = self.dimensions(inst)?.weffcj;
        let (area, perimeter) = self.junction_geometry(inst, side, weffcj);
        let sizes = [area, perimeter, Some(weffcj * inst.nf)];
        let delta = self.temp_k - (p.tnom + KELVIN);
        let temperature = [[p.tcj, p.tpb], [p.tcjsw, p.tpbsw], [p.tcjswg, p.tpbswg]];
        let written = p.junction_capacitances(side == Side::Drain);
        let mut parts = [Depletion {
            zero_bias: 0.0,
            grading: 0.0,
            potential: 1.0,
        }; 3];
        for (i, part) in parts.iter_mut().enumerate() {
            let [capacitance, grading, potential] = written[i];
            let [tc, tp] = temperature[i];
            // The temperature factor is floored, not the product: a negative
            // card value stays negative.
            let density = capacitance * (1.0 + tc * delta).max(0.0);
            let grading = grading.min(GRADING_LIMIT);
            let potential = (potential.max(CARD_POTENTIAL_FLOOR) - tp * delta).max(POTENTIAL_FLOOR);
            if !(density.is_finite() && grading.is_finite() && potential.is_finite()) {
                return Err(Unsupported("a non-finite junction capacitance parameter"));
            }
            if density == 0.0 {
                continue;
            }
            let Some(size) = sizes[i] else {
                return Err(Unsupported(
                    "a junction area or perimeter that only the layout of this geomod or finger count decides",
                ));
            };
            let zero_bias = density * size;
            // The 4.6 path drops a negative isolation sidewall at every
            // bias.
            if i == 1 && p.release == Release::Bsim46 && zero_bias < 0.0 {
                continue;
            }
            *part = Depletion {
                zero_bias,
                grading,
                potential,
            };
        }
        Ok(parts)
    }

    /// The source and drain junction diodes of one device, in that order.
    pub(super) fn diodes(&self, inst: &Instance) -> Result<[Diode; 2], Unsupported> {
        if let Some(setup) = &self.setup {
            return Ok(setup.diodes);
        }
        Ok([
            self.diode(inst, Side::Source)?,
            self.diode(inst, Side::Drain)?,
        ])
    }

    fn diode(&self, inst: &Instance, side: Side) -> Result<Diode, Unsupported> {
        let p = &self.params;
        let drain = side == Side::Drain;
        // A drain parameter the card omits takes the source's.
        let pick = |source: f64, sink: f64| {
            if drain {
                given(sink).unwrap_or(source)
            } else {
                source
            }
        };
        let later = p.release == Release::Bsim46;
        let weffcj = self.dimensions(inst)?.weffcj;
        let (area, perimeter) = self.junction_geometry(inst, side, weffcj);
        let gate_width = weffcj * inst.nf;
        let unknown = Unsupported(
            "a junction area or perimeter that only the layout of this geomod or finger count decides",
        );

        let densities = if drain {
            p.drain_current_densities()
        } else {
            [p.jss, p.jsws, p.jswgs]
        };
        let tunnel_densities = [
            pick(p.jtss, p.jtsd),
            pick(p.jtssws, p.jtsswd),
            pick(p.jtsswgs, p.jtsswgd),
        ];
        let used = |i: usize| densities[i] > 0.0 || tunnel_densities[i] != 0.0;
        if (area.is_none() && used(0)) || (perimeter.is_none() && used(1)) {
            return Err(unknown);
        }
        let zero_geometry =
            area.is_some_and(|a| a == 0.0) && perimeter.is_some_and(|length| length <= 0.0);
        // Where no density uses an unknown dimension it can still decide
        // between the two saturation currents of an empty junction.
        if !zero_geometry
            && area.is_none_or(|a| a == 0.0)
            && perimeter.is_none_or(|length| length <= 0.0)
        {
            return Err(unknown);
        }
        let area = area.unwrap_or(0.0);
        let perimeter = perimeter.unwrap_or(0.0);

        let vt = self.vt();
        let tnom = p.tnom + KELVIN;
        let vtnom = THERMAL_VOLTAGE_PER_KELVIN * tnom;
        let emission = if drain {
            p.drain_emission_coefficient()
        } else {
            p.njs
        };
        let xti = if drain {
            p.drain_temperature_exponent()
        } else {
            p.xtis
        };
        let saturation = if zero_geometry {
            if later {
                0.0
            } else {
                ZERO_AREA_JUNCTION_CURRENT
            }
        } else {
            let nominal = area * densities[0].max(0.0)
                + perimeter * densities[1].max(0.0)
                + gate_width * densities[2].max(0.0);
            let log_scale = (silicon_bandgap(tnom) / vtnom - silicon_bandgap(self.temp_k) / vt
                + xti * (self.temp_k / tnom).ln())
                / emission;
            (nominal * log_scale.exp()).max(0.0)
        };

        // Trap-assisted tunnelling. The 4.5.0 path reads no drain-side
        // emission coefficient of it; the 4.6 path does, and `jtweff`.
        let ratio = self.temp_k / tnom - 1.0;
        let width_factor = if later && p.jtweff > 0.0 {
            1.0 + (p.jtweff / weffcj).sqrt()
        } else {
            1.0
        };
        let emissions = [
            [p.njts, p.njtsd, p.tnjts, p.tnjtsd],
            [p.njtssw, p.njtsswd, p.tnjtssw, p.tnjtsswd],
            [p.njtsswg, p.njtsswgd, p.tnjtsswg, p.tnjtsswgd],
        ];
        let exponents = [
            pick(p.xtss, p.xtsd),
            pick(p.xtssws, p.xtsswd),
            pick(p.xtsswgs, p.xtsswgd),
        ];
        let voltages = [
            pick(p.vtss, p.vtsd),
            pick(p.vtssws, p.vtsswd),
            pick(p.vtsswgs, p.vtsswgd),
        ];
        let sizes = [area, perimeter, gate_width * width_factor];
        let mut tunnels = [Tunnel {
            current: 0.0,
            voltage: 0.0,
            nvt: 0.0,
        }; 3];
        for (i, tunnel) in tunnels.iter_mut().enumerate() {
            if tunnel_densities[i] == 0.0 || sizes[i] == 0.0 {
                continue;
            }
            let [n, nd, tn, tnd] = emissions[i];
            let (n, tn) = if drain && later {
                (given(nd).unwrap_or(n), given(tnd).unwrap_or(tn))
            } else {
                (n, tn)
            };
            let nvt = n * (1.0 + tn * ratio) * vtnom;
            let current = tunnel_densities[i]
                * sizes[i]
                * (silicon_bandgap(tnom) / vt * exponents[i] * ratio).exp();
            if !(nvt > 0.0 && voltages[i] >= 0.0 && current.is_finite()) {
                return Err(Unsupported(
                    "a trap-assisted tunnelling emission coefficient or voltage without a current",
                ));
            }
            *tunnel = Tunnel {
                current,
                voltage: voltages[i],
                nvt,
            };
        }

        let mut diode = Diode {
            saturation,
            nvt: emission * vt,
            xjbv: 0.0,
            bv: 0.0,
            forward: None,
            reverse: None,
            tunnels,
        };
        if saturation == 0.0 {
            return Ok(diode);
        }
        if !(diode.nvt > 0.0 && saturation.is_finite()) {
            return Err(Unsupported(
                "a junction saturation current or emission coefficient without a current",
            ));
        }
        // The 4.5.0 path resets breakdown and limiting values it cannot use;
        // the 4.6 path keeps them.
        if p.diomod != 1 {
            let bv = pick(p.bvs, p.bvd);
            diode.bv = if bv > 0.0 || later { bv } else { 10.0 };
            let x = pick(p.xjbvs, p.xjbvd);
            diode.xjbv = if later {
                x.max(0.0)
            } else if x < 0.0 || (x == 0.0 && p.diomod == 2) {
                1.0
            } else {
                x
            };
            if !(diode.bv.is_finite() && diode.xjbv.is_finite()) {
                return Err(Unsupported("a non-finite junction breakdown parameter"));
            }
        }
        if p.diomod == 0 {
            return Ok(diode);
        }
        let limit = |value: f64| match value {
            v if v > 0.0 => Ok(v),
            _ if !later => Ok(0.1),
            0.0 => Ok(0.0),
            _ => Err(Unsupported("a negative junction limiting current")),
        };
        diode.forward = Some(diode.forward_line(limit(pick(p.ijthsfwd, p.ijthdfwd))?));
        if p.diomod == 2 && diode.xjbv > 0.0 {
            diode.reverse = Some(diode.reverse_line(limit(pick(p.ijthsrev, p.ijthdrev))?)?);
        }
        Ok(diode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bsim4::{Params, Polarity};

    fn diodes(extra: &[(&str, f64)], celsius: f64) -> [Diode; 2] {
        let mut p = Params::with_polarity(Polarity::Nmos);
        for (name, value) in [("jss", 1.0e-2), ("jtss", 1.0e-3), ("toxe", 4.0e-9)]
            .iter()
            .chain(extra)
        {
            assert!(p.set(name, *value), "{name}");
        }
        let inst = Instance {
            w: 1.0e-5,
            l: 1.0e-6,
            as_: 1.0e-10,
            ad: 1.0e-10,
            ps: 3.0e-5,
            pd: 3.0e-5,
            temp: celsius,
            ..Instance::default()
        };
        Dc::new(p, Polarity::Nmos, celsius).diodes(&inst).unwrap()
    }

    #[test]
    fn conductances_are_the_derivatives_of_the_currents() {
        for diomod in [0.0, 1.0, 2.0] {
            for celsius in [-40.0, 27.0, 125.0] {
                let [diode, _] = diodes(&[("diomod", diomod), ("jtssws", 1.0e-9)], celsius);
                for v in [-11.5, -10.2, -5.0, -0.3, 0.0, 0.2, 0.55, 0.9] {
                    let h = 1.0e-7;
                    let slope = (diode.current(v + h).0 - diode.current(v - h).0) / (2.0 * h);
                    let got = diode.current(v).1;
                    assert!(
                        (got - slope).abs()
                            <= 1.0e-4 * slope.abs() + 1.0e-9 * got.abs().max(1.0e-6),
                        "diomod {diomod} at {celsius} C, {v} V: {got} against {slope}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_limited_characteristics_are_continuous() {
        let [diode, _] = diodes(&[("diomod", 2.0), ("jtss", 0.0)], 27.0);
        for line in [diode.forward, diode.reverse] {
            let line = line.unwrap();
            let below = diode.current(line.voltage - 1.0e-12).0;
            let above = diode.current(line.voltage + 1.0e-12).0;
            assert!((below - above).abs() <= 1.0e-9 * above.abs());
            assert!((above.abs() - 0.1).abs() <= 1.0e-6, "{above}");
        }
    }

    #[test]
    fn the_junction_capacitance_is_the_derivative_of_the_charge() {
        for grading in [-0.5, 0.0, 0.33, 0.99] {
            let part = Depletion {
                zero_bias: 2.0e-15,
                grading,
                potential: 0.8,
            };
            assert_eq!(part.at(0.0).charge, 0.0);
            assert_eq!(part.at(0.0).capacitance, part.zero_bias);
            for v in [-20.0, -1.0, -1.0e-3, 0.0, 1.0e-3, 0.4, 2.0] {
                let h = 1.0e-6;
                let slope = (part.at(v + h).charge - part.at(v - h).charge) / (2.0 * h);
                let got = part.at(v).capacitance;
                assert!(
                    (got - slope).abs() <= 1.0e-6 * got.abs(),
                    "mj {grading} at {v} V: {got} against {slope}"
                );
            }
        }
    }

    #[test]
    fn an_underived_area_is_refused_only_where_a_capacitance_uses_it() {
        let mut p = Params::with_polarity(Polarity::Nmos);
        assert!(p.set("toxe", 4.0e-9));
        p.geomod = 1;
        p.dmcg = 1.0e-7;
        let inst = Instance {
            w: 1.0e-5,
            l: 1.0e-6,
            ..Instance::default()
        };
        let dc = Dc::new(p.clone(), Polarity::Nmos, 27.0);
        assert!(dc.depletions(&inst, Side::Source).is_err());
        (p.cjs, p.cjsws) = (0.0, 0.0);
        let dc = Dc::new(p, Polarity::Nmos, 27.0);
        assert!(dc.depletions(&inst, Side::Source).is_ok());
    }
}
