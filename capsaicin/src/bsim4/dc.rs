//! The BSIM4 DC core: threshold voltage, drain current and its conductances.
//!
//! Written from the equations of the BSIM4.5.0 manual (BSIM Group, UC
//! Berkeley, 2005; `docs/sources.md`, row "BSIM4.5.0 manual"). Each
//! function names the equation it implements. The equations are those of an
//! n-channel device with its source at ground. A p-channel card is that
//! device with its voltages and its `vth0` negated; the oracle prints the
//! same digits for the two cards at mirrored biases. The current is then
//! signed back into the external drain of the card's polarity. Reversing
//! `Vds` interchanges drain and source.
//!
//! Where the oracle differs from the page as printed, the code follows the
//! oracle; `docs/bsim4.md` lists each such difference with the probe that
//! settled it. A card's `l<p>`, `w<p>` and `p<p>` terms scale the parameter
//! by the effective length and the width of one finger before the equations
//! see it (`Params::scaled`). A card or instance that needs a feature the
//! oracle decks do not yet cover gets [`Unsupported`], not a number.
//!
//! The conductances follow the small-signal conventions in `docs/bsim4.md`.
//! Central differences handle ordinary slopes, and the chain rule resolves
//! weak body slopes that would lose precision in the current subtraction.

use super::params::{given, Instance, Params, Polarity, Release};
use super::tangent::Tangent;

/// Celsius to kelvin.
pub const KELVIN: f64 = 273.15;

/// The thermal-voltage coefficient, in V/K, the oracle uses everywhere:
/// `8.617087e-5`, recovered from its surface potential at two dopings and
/// from `Vdsat` at two temperatures (see `docs/bsim4.md`).
pub const THERMAL_VOLTAGE_PER_KELVIN: f64 = 8.617087e-5;

// BSIM4.5 and 4.6 electrostatic constants measured from the oxide and
// depletion capacitances and the DIBL length (see docs/bsim4.md).
const ORACLE_CHARGE: f64 = 1.60219e-19; // C
const ORACLE_EPS0: f64 = 8.85418e-12; // F/m
const ORACLE_EPS_SI: f64 = 1.03594e-10; // F/m

/// A feature of the card or the instance that the DC core is not yet held
/// to the oracle for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported(pub &'static str);

const REVERSED_OVERSHOOT_FIELD: Unsupported =
    Unsupported("a saturation field that velocity overshoot (lambda) leaves at or below zero");

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BSIM4 DC core: {} is not supported yet", self.0)
    }
}

impl std::error::Error for Unsupported {}

/// A BSIM4 model card at one temperature, ready to evaluate instances.
#[derive(Clone, Debug)]
pub struct Dc {
    pub params: Params,
    pub polarity: Polarity,
    /// The temperature of evaluation, in kelvin.
    pub temp_k: f64,
    /// Drawn width, length and finger count at which setup confirmed the
    /// oracle's check of this model. Other sizes have no such confirmation.
    /// [`Dc::with_checked_geometry`] says what it permits.
    checked_geometry: Option<[f64; 3]>,
}

/// The operating point of one instance: the drain current into the drain
/// terminal, its small-signal conductances, and the internal quantities the oracle
/// prints, for the decks.
#[derive(Clone, Debug, PartialEq)]
pub struct OperatingPoint {
    /// The threshold voltage, a magnitude as the oracle's `@m[vth]`.
    pub vth: f64,
    /// The effective gate overdrive (3.1.6a).
    pub vgsteff: f64,
    /// The saturation voltage (5.6.1) or (5.6.2a).
    pub vdsat: f64,
    /// The effective drain voltage (5.6.3).
    pub vdseff: f64,
    /// Channel current (5.8.1) into the external drain, in amperes, positive
    /// when it flows into the terminal: positive in the forward operation of
    /// an n-channel card and negative for a p-channel card; the reverse of
    /// each in reverse operation.
    pub id: f64,
    /// Impact-ionisation current (6.1.1) as a magnitude, in amperes, in both
    /// operating directions: holes out of the bulk of an n-channel card and
    /// electrons into the bulk of a p-channel card. Its carriers of the
    /// channel type reach the operating drain.
    pub isub: f64,
    /// Small-signal gate conductance, in siemens, at constant `Vds`
    /// and `Vbs`.
    pub gm: f64,
    /// Small-signal drain conductance, in siemens, at constant `Vgs`
    /// and `Vbs`.
    pub gds: f64,
    /// Small-signal body conductance, in siemens, at constant `Vgs`
    /// and `Vds`.
    pub gmb: f64,
    /// The bulk charge factor (5.1.1).
    pub abulk: f64,
    /// The effective mobility (5.2.4), in m²/(V·s).
    pub ueff: f64,
    /// The effective channel length, in metres.
    pub leff: f64,
    /// The effective channel width at this bias (1.3.2a), in metres.
    pub weff: f64,
}

/// The quantities that depend on the instance geometry and the temperature
/// but not on the bias: section 1.3 and the doping terms of 2.2 and 2.4.
struct Sized {
    leff: f64,
    weffp: f64,
    weffcj: f64,
    phis: f64,
    sqrt_phis: f64,
    /// The zero-body-bias depletion capacitance per unit area (3.1.6a).
    cdep0: f64,
    /// The zero-body-bias characteristic length (2.4.10, 5.7.10).
    lt0: f64,
    vbi: f64,
    /// `type · vth0`: the threshold of the equivalent n-channel device.
    vth0: f64,
    /// The flat-band voltage of the equivalent n-channel device: `vfb`
    /// when the card gives it, else from `vth0` (2.1.4).
    vfb: f64,
    /// The body-effect coefficients as the oracle holds them for this
    /// card: written, or the default of the one the card omits while it
    /// writes the other, or the pair (2.2.8) to (2.2.12) derive when it
    /// writes neither (`Dc::body_coefficients`).
    k1: f64,
    /// The card's `k2` and `eta0` with the shifts the stress effect gives
    /// them for this instance.
    k2: f64,
    eta0: f64,
}

/// The quantities of the threshold model that the current needs too.
struct Body<const TRACK: bool> {
    vbs_eff: Tangent<TRACK>,
    xdep: Tangent<TRACK>,
    lt: Tangent<TRACK>,
}

/// The estimated gate-induced leakage current, in amperes, above which a
/// terminal resistance is refused.
const GIDL_REFUSAL_CURRENT: f64 = 1.0e-9;
/// The largest direct leakage drop allowed by the terminal guard. Smaller
/// drops still require the displaced-observable comparison.
const GIDL_REFUSAL_DROP: f64 = 1.0e-6;
/// What the oracle adds to the square of a threshold stress factor before
/// it takes the root that every stress shift of the threshold divides by:
/// the base is even in the factor and never below `sqrt(1e-9)`
/// (`docs/bsim4.md`, the stress probes).
const STRESS_BASE_FLOOR: f64 = 1.0e-9;
/// The defaults of a card that writes one body-effect coefficient alone:
/// `k1` at 0.53 V^½ where `k2` is written, `k2` at -0.0186 V where `k1` is
/// (`Dc::body_coefficients`).
const DEFAULT_K1: f64 = 0.53;
const DEFAULT_K2: f64 = -0.0186;
/// The flat-band voltage the oracle gives a card that omits `vfb` together
/// with `vth0`, on either release line; its geometry terms do not move it.
const OMITTED_FLAT_BAND: f64 = -1.0;
/// What the oracle multiplies the body-bias coefficients `γ1` and `γ2` of
/// (2.2.10) and (2.2.11) by, and the depletion term of (2.2.12), when it
/// derives `k1` and `k2`: measured on ngspice-47 to `1e-14` over the doping,
/// the profile depth, `vbm`, `epsrox`, `toxe` and the nominal temperature,
/// and shown by no constant of the rest of the model (`docs/bsim4.md`).
const DERIVED_GAMMA: f64 = 0.99851608796026;
const DERIVED_VBX_DEPLETION: f64 = 1.00022952483786;
/// The floor the oracle gives each resistance of the substrate network, in
/// ohms; a zero or negative value takes it too.
const MIN_SUBSTRATE_RESISTANCE: f64 = 1.0e-3;
/// The saturation current of the zero-area body junctions in the oracle's
/// 4.5.0 path, in amperes per device and whatever the card's `jss` and
/// `jsd`: their current is this times `exp(V / (n Vt))` with the emission
/// coefficient `njs` or `njd` (`docs/bsim4.md`, the substrate-resistance
/// network). The DC core does not model it.
const ZERO_AREA_JUNCTION_CURRENT: f64 = 1.0e-14;
/// Junction shunt conductance in siemens with the oracle's default gmin.
const JUNCTION_GMIN: f64 = 1.0e-12;
/// Upper limit in volts for treating a body-junction drop as a small
/// perturbation of the intrinsic body bias, or of the intrinsic source or
/// drain behind a terminal resistance.
const JUNCTION_DISPLACEMENT: f64 = 1.0e-4;

/// The voltages at the internal ends of the source and drain resistances,
/// relative to the external source of the equivalent n-channel device, and
/// those resistances there, in ohms.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TerminalNodes {
    source: f64,
    drain: f64,
    /// Intrinsic body voltage relative to the solved source.
    vbs: f64,
    source_ohms: f64,
    drain_ohms: f64,
}

impl TerminalNodes {
    fn intrinsic_biases(&self, gate: f64) -> (f64, f64, f64) {
        (self.drain - self.source, gate - self.source, self.vbs)
    }

    /// Unloaded forward biases at the two side junctions, each referred to
    /// its own intrinsic terminal. The body network divides the external
    /// bulk and intrinsic body voltages at each side node.
    fn junction_biases(&self, vbulk: f64, network: Option<SubstrateNetwork>) -> [f64; 2] {
        let vds = self.drain - self.source;
        let bulk = vbulk - self.source;
        let Some(network) = network else {
            return [bulk, bulk - vds];
        };
        let node = |(to_bulk, to_body)| (to_bulk * bulk + to_body * self.vbs) / (to_bulk + to_body);
        [node(network.source), node(network.drain) - vds]
    }

    fn junction_drops(&self, [source, drain]: [f64; 2]) -> [f64; 2] {
        [self.source_ohms * source, self.drain_ohms * drain]
    }
}

/// Trial currents for the direct drops and the coupled solve. Independent
/// bounds span a rectangle. For matched shunts of the same sign, a bound
/// on |Is - Id| cuts off its single-terminal corners. Test the endpoints
/// of each remaining edge, retaining the common load even at zero Vds.
fn terminal_current_trials(bounds: [f64; 2], exact: [bool; 2], difference: f64) -> Vec<[f64; 2]> {
    let mut trials = Vec::new();
    let mut add = |pair: [f64; 2]| {
        if pair != [0.0; 2] && !trials.contains(&pair) {
            trials.push(pair);
        }
    };
    let [source, drain] = bounds;
    add(bounds);
    if difference.is_finite()
        && (source - drain).abs() <= difference
        && source.signum() == drain.signum()
        && exact == [false; 2]
    {
        // Clip each single-terminal corner to the two edges that meet it.
        let residual = |current: f64| difference.min(current.abs()).copysign(current);
        add([residual(source), 0.0]);
        add([source, source - residual(source)]);
        add([0.0, residual(drain)]);
        add([drain - residual(drain), drain]);
    } else {
        // Known shunts stay applied even when the opposite bound is zeroed.
        let base = std::array::from_fn(|i| if exact[i] { bounds[i] } else { 0.0 });
        add(base);
        add([source, base[1]]);
        add([base[0], drain]);
    }
    trials
}

#[derive(Clone, Copy)]
enum Junction {
    Source,
    Drain,
}

/// The ordinary diode selected by the effective junction geometry. Where
/// the layout is unresolved, the current bound covers both possible diodes.
#[derive(Clone, Copy, PartialEq)]
enum JunctionSaturation {
    Known(f64),
    LayoutDependent { fixed: f64, geometric: f64 },
    Unbounded,
}

impl JunctionSaturation {
    fn upper(self) -> f64 {
        match self {
            Self::Known(current) => current,
            Self::LayoutDependent { fixed, geometric } => fixed.max(geometric),
            Self::Unbounded => f64::INFINITY,
        }
    }
}

/// The geometry the stress effect of one instance depends on, shared by
/// the threshold shifts and the velocity factor: the distance sums of
/// (13.1.3) and (13.1.8) and the length and one-finger width of the stress
/// factors.
struct StressGeometry {
    inv: f64,
    inv_ref: f64,
    length: f64,
    width: f64,
}

/// The shifts the stress effect (chapter 13) gives the card's `vth0`, `k2`
/// and `eta0` for one instance, each in the unit of its parameter and
/// added to the card's value as the oracle adds it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StressShifts {
    vth0: f64,
    k2: f64,
    eta0: f64,
}

impl StressShifts {
    const NONE: Self = Self {
        vth0: 0.0,
        k2: 0.0,
        eta0: 0.0,
    };
}

/// The conductances of the substrate-resistance network between the
/// intrinsic body and the external bulk node (8.3.2), in siemens: the
/// direct resistance `rbpb`, and on each side the resistance to the bulk
/// node and the resistance to the intrinsic body, in series.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SubstrateNetwork {
    direct: f64,
    source: (f64, f64),
    drain: (f64, f64),
}

impl SubstrateNetwork {
    /// Two conductances in series.
    fn series((to_bulk, to_body): (f64, f64)) -> f64 {
        let total = to_bulk + to_body;
        if total > 0.0 {
            to_bulk * to_body / total
        } else {
            0.0
        }
    }

    /// The conductance the substrate current of one device crosses.
    fn conductance(&self) -> f64 {
        self.direct + Self::series(self.source) + Self::series(self.drain)
    }

    /// The resistance the substrate current of one device crosses, in ohms.
    fn resistance(self) -> f64 {
        1.0 / self.conductance()
    }

    /// The drop of the intrinsic body per ampere leaving a junction node.
    fn junction_response(self) -> [f64; 2] {
        let resistance = self.resistance();
        [self.source, self.drain]
            .map(|(to_bulk, to_body)| resistance * to_body / (to_bulk + to_body))
    }
}

/// The temperature of evaluation against the card's `tnom`: the ratio the
/// laws of `tempmod = 0` take, and the difference in kelvin those of
/// `tempmod = 1` take.
#[derive(Clone, Copy)]
struct Temperature {
    ratio: f64,
    delta: f64,
}

/// A card value at the temperature of evaluation, from its value after the
/// geometry scaling and its temperature coefficient, by the law the card's
/// `tempmod` selects: at `tempmod = 0` the value gains the coefficient
/// times `T/Tnom - 1`, in its own unit; at `tempmod` 1, 2 and 3 it is
/// multiplied by `1 + coefficient (T - Tnom)`. The manual writes the law
/// for three sets of values, and each is this one:
///
/// - the mobility coefficients `ua`, `ub`, `uc` and `ud`, with `ua1`,
///   `ub1`, `uc1` and `ud1`: (12.2.2) to (12.2.5) at `tempmod = 0` and
///   (12.2.7) to (12.2.10) at `tempmod = 1`; at `tempmod = 3` the four
///   take the power law of `mobility_at_temperature` instead;
/// - the saturation velocity, with `-at` because the manual subtracts:
///   (12.3.1) and (12.3.2);
/// - the series resistances, with `prt`: (12.4.1) to (12.4.6) and (12.4.7)
///   to (12.4.12).
///
/// `check` refuses every other `tempmod`, so the first branch is
/// `tempmod = 0` alone.
fn at_temperature(value: f64, coefficient: f64, tempmod: i32, t: Temperature) -> f64 {
    if tempmod == 0 {
        value + coefficient * (t.ratio - 1.0)
    } else {
        value * (1.0 + coefficient * t.delta)
    }
}

/// A mobility coefficient `ua`, `ub`, `uc` or `ud` at the temperature of
/// evaluation: `at_temperature`, except at `tempmod = 3`, the model of the
/// 4.6 line, where the value is multiplied by `(T/Tnom)^coefficient`
/// ((13.20) to (13.23) of the BSIM4.8.0 manual, as the oracle computes
/// them: `temperature_model_later*.sp`). The velocity and the resistances
/// keep the factor of `tempmod = 1` there.
fn mobility_at_temperature(value: f64, coefficient: f64, tempmod: i32, t: Temperature) -> f64 {
    if tempmod == 3 {
        value * t.ratio.powf(coefficient)
    } else {
        at_temperature(value, coefficient, tempmod, t)
    }
}

impl Params {
    /// Electrical oxide thickness (1.1). The oracle uses the difference
    /// only when exactly one of the two thicknesses is given
    /// (`threshold_oxide.sp`).
    pub fn toxe(&self) -> f64 {
        if !self.toxe_given && self.toxp_given {
            self.toxp + self.dtox
        } else {
            self.toxe
        }
    }

    /// An omitted extraction thickness takes the initial electrical
    /// thickness, before `toxp` and `dtox` set the final value.
    pub fn toxm(&self) -> f64 {
        if !self.toxm_given && self.toxm == 0.0 {
            self.toxe
        } else {
            self.toxm
        }
    }

    /// Physical oxide thickness for charge thickness (3.1.5) and current.
    pub fn toxp(&self) -> f64 {
        if self.toxp_given {
            self.toxp
        } else if self.toxe_given {
            self.toxe - self.dtox
        } else {
            self.toxe
        }
    }
}

impl Dc {
    pub fn new(params: Params, polarity: Polarity, temp_c: f64) -> Self {
        Self {
            params,
            polarity,
            temp_k: temp_c + KELVIN,
            checked_geometry: None,
        }
    }

    /// Record the geometry that model setup established receives the parameter
    /// check. At that size the core can clamp a negative `prwg`, apply the
    /// `a2` limits, and clamp an internal resistance that turns negative
    /// with temperature. Without confirmation, current calculations that
    /// need one of these adjustments return [`Unsupported`].
    pub fn with_checked_geometry(mut self, inst: &Instance) -> Self {
        self.checked_geometry = Some([inst.w, inst.l, inst.nf]);
        self
    }

    /// Thermal voltage at the temperature of evaluation.
    pub fn vt(&self) -> f64 {
        THERMAL_VOLTAGE_PER_KELVIN * self.temp_k
    }

    /// The temperature of evaluation against the card's `tnom`.
    fn temperature(&self) -> Temperature {
        let tnom = self.params.tnom + KELVIN;
        Temperature {
            ratio: self.temp_k / tnom,
            delta: self.temp_k - tnom,
        }
    }

    /// The saturation velocity before the stress factor, at the temperature
    /// of evaluation: (12.3.1) at `tempmod = 0`, (12.3.2) at `tempmod` 1,
    /// 2 and 3.
    /// The manual's default `at` is a gradient for the first law; on a
    /// `tempmod = 1` card that omits it the factor turns negative as soon
    /// as the temperature rises above `tnom`, and the oracle's parameter
    /// check is fatal there.
    fn saturation_velocity_at_temperature(&self) -> f64 {
        let p = &self.params;
        at_temperature(p.vsat, -p.at_, p.tempmod, self.temperature())
    }

    /// The mobility coefficients `ua`, `ub`, `uc` and `ud` at the
    /// temperature of evaluation: (12.2.2) to (12.2.5) at `tempmod = 0`,
    /// each gaining its coefficient times `T/Tnom - 1`; (12.2.7) to
    /// (12.2.10) at `tempmod` 1 and 2, each multiplied by
    /// `1 + x1 (T - Tnom)`; (13.20) to (13.23) of the BSIM4.8.0 manual at
    /// `tempmod = 3`, each multiplied by `(T/Tnom)^x1`
    /// (`mobility_at_temperature`).
    fn mobility_coefficients_at_temperature(&self) -> [f64; 4] {
        let p = &self.params;
        let t = self.temperature();
        [
            mobility_at_temperature(p.ua, p.ua1, p.tempmod, t),
            mobility_at_temperature(p.ub, p.ub1, p.tempmod, t),
            mobility_at_temperature(p.uc, p.uc1, p.tempmod, t),
            mobility_at_temperature(p.ud, p.ud1, p.tempmod, t),
        ]
    }

    /// The thermal voltage of the pocket-implant DITS term of the threshold
    /// (2.3.3): that of the evaluation, and at `tempmod` 2 and 3 that of
    /// the card's `tnom` ((2.21) of the BSIM4.8.0 manual: the shift has no
    /// temperature dependence there; `temperature_model_later*.sp`).
    fn pocket_dits_thermal_voltage(&self) -> f64 {
        if self.params.tempmod >= 2 {
            THERMAL_VOLTAGE_PER_KELVIN * (self.params.tnom + KELVIN)
        } else {
            self.vt()
        }
    }

    /// The gate capacitance per unit area the DC core uses (section 1.1).
    pub fn coxe(&self) -> f64 {
        let p = &self.params;
        (p.epsrox * ORACLE_EPS0) / p.toxe()
    }

    fn sign(&self) -> f64 {
        match self.polarity {
            Polarity::Nmos => 1.0,
            Polarity::Pmos => -1.0,
        }
    }

    /// The constant `C0` of the effective field of `mobmod` 2 (5.2.6): 2
    /// for an n-channel card and 2.5 for a p-channel one.
    fn universal_c0(&self) -> f64 {
        match self.polarity {
            Polarity::Nmos => 2.0,
            Polarity::Pmos => 2.5,
        }
    }

    /// What the oracle decks do not reach is refused, not approximated.
    fn check(&self, inst: &Instance) -> Result<(), Unsupported> {
        let p = &self.params;
        // The card boundary has read every integer selector as the oracle
        // does and reset the ones it has no model for (`Params::set`,
        // `Params::reset_selectors` for a value written to the field), so
        // the models 2 and 3 of either line are the ones that reach here.
        // The oracle resets `tempmod = 3`, which the 4.6 line alone has a
        // model for, to 0 with a warning on the 4.5 line; the scaling of
        // the card has applied that (`Params::temperature_model`).
        match p.tempmod {
            0..=2 => {}
            3 if p.release == Release::Bsim46 => {}
            _ => return Err(Unsupported("tempmod other than 0, 1, 2 or 3")),
        }
        // `rbodymod` is 0, 1 or 2 here: the reset of any other integer.
        if p.rbodymod != 0 && !(p.gbmin >= 0.0 && p.gbmin.is_finite()) {
            return Err(Unsupported(
                "a negative or non-finite body conductance (gbmin)",
            ));
        }
        // The classic five are the resistances of `rbodymod = 1` alone.
        if p.rbodymod == 1
            && [p.rbpb, p.rbps, p.rbpd, p.rbsb, p.rbdb]
                .iter()
                .any(|r| !r.is_finite())
        {
            return Err(Unsupported(
                "a non-finite substrate resistance (rbpb, rbps, rbpd, rbsb, rbdb)",
            ));
        }
        // A card that writes neither `k1` nor `k2` takes the pair (2.2.8)
        // to (2.2.12) derive, over `vbm`. Its denominator is the negative
        // square of the overdrive of `vbm` below the surface potential:
        // zero at `vbm = 0`, where the oracle fails the operating point,
        // and not a real number above it.
        if !p.k1_given && !p.k2_given && !(p.vbm.is_finite() && p.vbm < 0.0) {
            return Err(Unsupported(
                "vbm at or above zero on a card that omits k1 and k2",
            ));
        }
        if p.dvt1w < 0.0 {
            return Err(Unsupported("a negative dvt1w"));
        }
        if p.nsub <= 0.0 {
            return Err(Unsupported("non-positive substrate doping nsub"));
        }
        // The threshold length lt0 (2.4.10) requires positive oxide
        // thickness and gate permittivity in the supported model.
        let toxe = p.toxe();
        if !toxe.is_finite() || toxe <= 0.0 {
            return Err(Unsupported(
                "electrical oxide thickness toxe outside the positive finite range",
            ));
        }
        let toxm = p.toxm();
        if !toxm.is_finite() || toxm <= 0.0 {
            return Err(Unsupported(
                "extraction oxide thickness toxm outside the positive finite range",
            ));
        }
        if !p.epsrox.is_finite() || p.epsrox <= 0.0 {
            return Err(Unsupported(
                "gate dielectric permittivity epsrox outside the positive finite range",
            ));
        }
        if p.dsub < 0.0 {
            return Err(Unsupported(
                "negative dsub (or drout, when dsub is omitted)",
            ));
        }
        // The stress shifts are finite wherever they are held.
        self.stress_shifts(inst)?;
        Ok(())
    }

    /// What the current, beyond the threshold, is not held to the oracle for.
    fn check_current(&self, inst: &Instance) -> Result<(), Unsupported> {
        let p = &self.params;
        // `litl` and `r` use xj, Coxeff uses toxp, and Esat uses the
        // saturation velocity at the evaluation temperature.
        if !p.xj.is_finite() || p.xj <= 0.0 {
            return Err(Unsupported(
                "effective junction depth xj outside the positive finite range",
            ));
        }
        let toxp = p.toxp();
        if !toxp.is_finite() || toxp <= 0.0 {
            return Err(Unsupported(
                "physical oxide thickness toxp outside the positive finite range",
            ));
        }
        let vsat = self.saturation_velocity_at_temperature();
        if !vsat.is_finite() || vsat <= 0.0 {
            return Err(Unsupported(
                "saturation velocity vsat at the temperature of evaluation outside the positive finite range",
            ));
        }
        // On the 4.5 line the oracle's parameter check resets `mobmod` 3,
        // the high-k model of the 4.6 line, to 0 with a warning
        // (`Params::mobility_model`): an omitted `ua`, `uc` or `uc1` has the
        // defaults of `mobmod` 0, and the current takes its `mobmod` 0 path
        // (`selector_reset.sp`).
        if matches!(p.mobmod, 2 | 3) && !p.eu.is_finite() {
            return Err(Unsupported("a non-finite mobility exponent (eu)"));
        }
        // `rdsmod` is 0 or 1 and `mobmod` the model of the card's line: the
        // card boundary has applied the oracle's reset of any other value
        // to 0, and the scaling of the card for this instance the reset of
        // a value written to the field past it (`Params::reset_selectors`).
        // The external resistances the card writes negative are set to zero
        // at the temperature of evaluation
        // (`temperature_scaled_resistances`).
        if self.has_terminal_resistance(inst) && !(inst.m.is_finite() && inst.m > 0.0) {
            return Err(Unsupported(
                "a non-positive or non-finite multiplier m with terminal resistances",
            ));
        }
        if p.pdits < 0.0 {
            // The oracle stops on a negative value on a checked and an
            // unchecked card alike.
            return Err(Unsupported(
                "a negative DITS output-conductance coefficient (pdits)",
            ));
        }
        if p.pditsl < 0.0 {
            return Err(Unsupported(
                "a negative DITS channel-length coefficient (pditsl)",
            ));
        }
        if p.rdsw < 0.0 && p.paramchk != 1 {
            // The oracle's parameter check sets a negative resistance to zero
            // only on a checked card, at the geometry it checks, where the
            // current clamps it or refuses it for want of that geometry
            // (`temperature_scaled_resistances`); an unchecked card keeps it,
            // and there its printed conductances are not the slopes of its
            // own current (`docs/bsim4.md`), so it is refused.
            return Err(Unsupported("a negative source/drain resistance (rdsw)"));
        }
        let a2_clamped =
            p.paramchk == 1 && self.checked_geometry == Some([inst.w, inst.l, inst.nf]);
        if p.a2 == 0.0 && p.a1 <= 0.0 && !a2_clamped {
            // The coefficient λ of (5.6.2) is then zero at every bias: by the
            // card at `a1 = 0`, and under a negative `a1`, where the
            // smoothing leaves the root next to zero at zero. The oracle
            // fails the operating point (`aborted/a2_zero.sp`). A confirmed
            // geometry does not make the card a checked one, and neither
            // does a `paramchk` the oracle reads as an integer other than 1
            // (`aborted/a2_zero_paramchk_fraction.sp` writes 1.5, read as 2).
            // On a checked card the parameter check sets zero and a negative
            // value alike to 0.01 at the geometry it confirms
            // (`nonsaturation_coefficient`); `for_current` refuses it at any
            // other. A negative `a2`, and one above 1, are held as written
            // where the oracle solves the point: `Dc::evaluate` takes the
            // Early voltage with either sign (`nonsaturation_negative.sp`).
            return Err(Unsupported("a zero non-saturation coefficient (a2)"));
        }
        if p.pclm <= 0.0 {
            return Err(Unsupported(
                "non-positive channel-length modulation coefficient (pclm)",
            ));
        }
        if p.drout < 0.0 {
            // The oracle's parameter check is fatal on a `drout` that is
            // negative after the geometry scaling, on a checked and an
            // unchecked card alike, whether or not the card gives `dsub`
            // or `drout`. Zero passes it and takes the floor the core holds.
            return Err(Unsupported(
                "a negative DIBL output-conductance coefficient (drout)",
            ));
        }
        if p.fprout < 0.0 {
            // The oracle stops on a negative value on a checked and an
            // unchecked card alike.
            return Err(Unsupported(
                "a negative pocket-implant output-conductance coefficient (fprout)",
            ));
        }
        Ok(())
    }

    /// The stress model applies only when the instance gives `sa` and `sb`
    /// (and `sd` for several fingers); otherwise it shifts nothing.
    fn stress_active(&self, inst: &Instance) -> bool {
        inst.sa > 0.0 && inst.sb > 0.0 && (inst.nf <= 1.0 || inst.sd > 0.0)
    }

    /// The geometry of the stress effect for an instance it applies to
    /// ([`Dc::stress_active`]): the distances use the drawn length, and for
    /// several fingers the effect is the mean over the fingers, the
    /// distance of finger i growing by i (SD + L) (13.1.3, 13.1.8).
    fn stress_geometry(&self, inst: &Instance) -> Result<StressGeometry, Unsupported> {
        let p = &self.params;
        let l = inst.l;
        // Check the finger count as given: a count below one or a
        // fractional one aborts the oracle, so it is not rounded up.
        if inst.nf < 1.0 || inst.nf.fract() != 0.0 {
            return Err(Unsupported(
                "a fractional finger count with the stress effect",
            ));
        }
        let fingers = inst.nf;
        if p.saref <= 0.0 || p.sbref <= 0.0 {
            return Err(Unsupported("a non-positive stress distance or reference"));
        }
        let mean_inverse = |s: f64| -> f64 {
            (0..fingers as usize)
                .map(|i| 1.0 / (s + 0.5 * l + i as f64 * (inst.sd + l)))
                .sum::<f64>()
                / fingers
        };
        let inv = mean_inverse(inst.sa) + mean_inverse(inst.sb);
        let inv_ref = 1.0 / (p.saref + 0.5 * l) + 1.0 / (p.sbref + 0.5 * l);
        if !inv.is_finite() || !inv_ref.is_finite() || inv <= 0.0 || inv_ref <= 0.0 {
            return Err(Unsupported("a non-positive stress distance or reference"));
        }
        // (13.1.3): the oracle uses zero for a negative `wlod`. Each stress
        // factor raises the adjusted width of one
        // finger to its own exponent (wlodvth or wlodku0).
        let (length, width) = (l + p.xl, inst.w / fingers + p.xw + p.wlod.max(0.0));
        if length <= 0.0 || width <= 0.0 {
            return Err(Unsupported("a non-positive stress length or width"));
        }
        Ok(StressGeometry {
            inv,
            inv_ref,
            length,
            width,
        })
    }

    /// One stress factor (13.1.3) from its width, length and product
    /// coefficients and exponents, as the oracle forms it
    /// (`docs/bsim4.md`, the stress probes): `1 + lk / Le^llod +
    /// wk / Wf^wlod + pk / (Le^llod Wf^wlod)`, with `Le = L + XL` and `Wf`
    /// the adjusted width of one finger, both in metres. An exponent the
    /// card omits is zero and leaves its coefficient undivided; a zero or
    /// a negative exponent is carried as written.
    fn stress_factor(
        g: &StressGeometry,
        (lk, llod): (f64, f64),
        (wk, wlod): (f64, f64),
        pk: f64,
    ) -> f64 {
        let mut k = 1.0;
        if wk != 0.0 {
            k += wk / g.width.powf(wlod);
        }
        if lk != 0.0 {
            k += lk / g.length.powf(llod);
        }
        if pk != 0.0 {
            k += pk / (g.length.powf(llod) * g.width.powf(wlod));
        }
        k
    }

    /// The shifts the stress effect gives the card's threshold parameters
    /// for an instance it applies to ([`Dc::stress_active`]): of `vth0`
    /// (13.1.6), which `size` takes with the sign of that `vth0`; of `k2`
    /// (`stk2`); and of `eta0` (`steta0`). As the oracle forms them
    /// (`docs/bsim4.md`, the stress probes), each is its coefficient times
    /// `Inv − Invref` over the root of `Kstress_vth0² + 1e-9` (13.1.3)
    /// raised to 1, to `lodk2` and to `lodeta0`; an omitted `lodk2` or
    /// `lodeta0` is 1. All are zero when the effect is off. Only what the
    /// threshold needs is checked, so the velocity-only terms (`ku0`,
    /// `tku0`, `vsat`) do not reach the threshold entry points.
    fn stress_shifts(&self, inst: &Instance) -> Result<StressShifts, Unsupported> {
        if !self.stress_active(inst) {
            return Ok(StressShifts::NONE);
        }
        let p = &self.params;
        let g = self.stress_geometry(inst)?;
        let kstress_vth0 =
            Self::stress_factor(&g, (p.lkvth0, p.llodvth), (p.wkvth0, p.wlodvth), p.pkvth0);
        // The root keeps the base away from zero however small the stress
        // factor, and makes it even in the factor: the oracle shifts by as
        // much at a negative factor as at its opposite.
        let root = (kstress_vth0 * kstress_vth0 + STRESS_BASE_FLOOR).sqrt();
        let distance = g.inv - g.inv_ref;
        let shifts = StressShifts {
            vth0: p.kvth0 * distance / root,
            k2: p.stk2 * distance / root.powf(p.lodk2),
            eta0: p.steta0 * distance / root.powf(p.lodeta0),
        };
        if shifts.vth0.is_finite() && shifts.k2.is_finite() && shifts.eta0.is_finite() {
            Ok(shifts)
        } else {
            Err(Unsupported("a non-finite stress shift"))
        }
    }

    /// The factor of (13.1.5) on the saturation velocity for an instance
    /// the stress effect applies to, as the oracle forms it
    /// (`docs/bsim4.md`, the stress probes); 1 when the effect is off.
    fn stress_velocity(&self, inst: &Instance) -> Result<f64, Unsupported> {
        if !self.stress_active(inst) {
            return Ok(1.0);
        }
        let p = &self.params;
        let g = self.stress_geometry(inst)?;
        let ku0 = self.stress_ku0()?;
        let kstress_u0 = Self::stress_factor(&g, (p.lku0, p.llodku0), (p.wku0, p.wlodku0), p.pku0);
        if kstress_u0 <= 0.0 || p.vsat <= 0.0 {
            return Err(Unsupported(
                "a non-positive stress factor or saturation velocity",
            ));
        }
        // The oracle limits the velocity coefficient to [-1, 1].
        let kvsat = p.kvsat.clamp(-1.0, 1.0);
        let rho = ku0 / kstress_u0 * g.inv;
        let rho_ref = ku0 / kstress_u0 * g.inv_ref;
        let velocity = (1.0 + kvsat * rho) / (1.0 + kvsat * rho_ref);
        if !velocity.is_finite() || velocity <= 0.0 {
            return Err(Unsupported("a non-positive or non-finite stress factor"));
        }
        Ok(velocity)
    }

    /// The mobility stress coefficient `ku0` at the temperature of
    /// evaluation: the oracle divides the card's value by
    /// `1 + tku0 (T/Tnom - 1)`, temperatures in kelvin, and keeps the sign
    /// of the quotient (`docs/bsim4.md`, the stress probes).
    fn stress_ku0(&self) -> Result<f64, Unsupported> {
        let p = &self.params;
        let factor = 1.0 + p.tku0 * (self.temp_k / (p.tnom + KELVIN) - 1.0);
        if !factor.is_finite() || factor == 0.0 {
            return Err(Unsupported(
                "a zero or non-finite temperature factor of the stress effect (tku0)",
            ));
        }
        Ok(p.ku0 / factor)
    }

    /// The effective channel length, the effective width of one finger and
    /// the effective junction width (1.3.1 to 1.3.9), in metres. The drawn
    /// size is reduced by `lint` and `wint` with their length and width
    /// terms; `dlc` and `dwc` belong to the charge model. None of these
    /// takes the geometry scaling, so they are the same on the card and
    /// on its scaled copy.
    fn dimensions(&self, inst: &Instance) -> Result<(f64, f64, f64), Unsupported> {
        let p = &self.params;
        let nf = inst.nf.max(1.0);
        let le = inst.l + p.xl;
        let we = inst.w / nf + p.xw;

        // (1.3.5) to (1.3.8)
        let (l_lln, w_lwn) = (le.powf(p.lln), we.powf(p.lwn));
        let dl = p.lint + p.ll / l_lln + p.lw / w_lwn + p.lwl / (l_lln * w_lwn);
        let (l_wln, w_wwn) = (le.powf(p.wln), we.powf(p.wwn));
        let dwp = p.wint + p.wl / l_wln + p.ww / w_wwn + p.wwl / (l_wln * w_wwn);
        let leff = le - 2.0 * dl;
        if !leff.is_finite() || leff <= 0.0 {
            return Err(Unsupported("invalid effective channel length"));
        }
        let weffp = we - 2.0 * dwp;
        if !weffp.is_finite() || weffp <= 0.0 {
            return Err(Unsupported("invalid effective channel width"));
        }
        // (1.3.9): the diffusion width takes the C-V reductions, which
        // default to their DC counterparts.
        let wlc = if p.wlc_given { p.wlc } else { p.wl };
        let wwc = if p.wwc_given { p.wwc } else { p.ww };
        let wwlc = if p.wwlc_given { p.wwlc } else { p.wwl };
        // `dwc` defaults to `wint` and `dwj` to the effective `dwc`; an
        // explicit zero is kept.
        let dwc = if p.dwc_given { p.dwc } else { p.wint };
        let dwj = if p.dwj_given { p.dwj } else { dwc };
        let weffcj = we - 2.0 * (dwj + wlc / l_wln + wwc / w_wwn + wwlc / (l_wln * w_wwn));
        if !weffcj.is_finite() || weffcj <= 0.0 {
            return Err(Unsupported("invalid effective junction width"));
        }
        Ok((leff, weffp, weffcj))
    }

    /// Scale the card to the effective dimensions of one finger, then
    /// check that the resulting threshold parameters are supported.
    fn for_instance(&self, inst: &Instance) -> Result<Dc, Unsupported> {
        let (leff, weffp, _) = self.dimensions(inst)?;
        let params = self.params.scaled_for_dc(leff, weffp).ok_or(Unsupported(
            "a geometry-scaled parameter outside the finite range",
        ))?;
        let dc = Dc {
            params,
            polarity: self.polarity,
            temp_k: self.temp_k,
            checked_geometry: self.checked_geometry,
        };
        dc.check(inst)?;
        Ok(dc)
    }

    fn for_current(&self, inst: &Instance) -> Result<Dc, Unsupported> {
        let mut dc = self.for_instance(inst)?;
        // The oracle may skip the model or check another geometry of it.
        // Only setup can establish whether the scaled prwg was clamped.
        if dc.params.paramchk == 1 && dc.params.prwg < 0.0 {
            if self.checked_geometry != Some([inst.w, inst.l, inst.nf]) {
                return Err(Unsupported(
                    "negative scaled prwg without a confirmed parameter check at this geometry",
                ));
            }
            dc.params.prwg = 0.0;
        }
        // The same check limits a2 to 0.01 through 1, a negative value
        // included, at that size alone, and only `nonsaturation_coefficient`
        // clamps it. A non-positive a2 is refused by name below, wherever
        // the check is not confirmed.
        let a2_out_of_range = !(0.01..=1.0).contains(&dc.params.a2);
        if dc.params.paramchk == 1
            && a2_out_of_range
            && self.checked_geometry != Some([inst.w, inst.l, inst.nf])
        {
            return Err(Unsupported(
                "a scaled a2 outside 0.01 to 1 without a confirmed parameter check at this geometry",
            ));
        }
        // The oracle's current limit is singular if geometry cancels an
        // explicitly enabled vtl. An omitted or nonpositive base disables it.
        if self.params.vtl_given && self.params.vtl > 0.0 && dc.params.vtl == 0.0 {
            return Err(Unsupported("source-end velocity vtl scaled to zero"));
        }
        dc.check_current(inst)?;
        // The oracle floors both mobility exponents after geometry
        // scaling, even on unchecked cards (mobility_ud_46.sp).
        dc.params.eu = dc.params.eu.max(0.0);
        if dc.params.mobmod == 3 {
            let ucs = dc.params.ucs.max(0.0) * dc.temperature().ratio.powf(dc.params.ucste);
            if !ucs.is_finite() {
                return Err(Unsupported(
                    "a non-finite temperature-adjusted mobility exponent (ucs)",
                ));
            }
            dc.params.ucs = ucs;
        }
        dc.temperature_scaled_resistances(inst)?;
        Ok(dc)
    }

    /// (12.4.1) to (12.4.6) at `tempmod = 0` and (12.4.7) to (12.4.12) at
    /// `tempmod` 1, 2 and 3: each series resistance the card gives, `rdsw` and
    /// `rdswmin` of an `rdsmod = 0` card and `rsw`, `rdw`, `rswmin` and
    /// `rdwmin` of an `rdsmod = 1` card, gains `prt (T/Tnom - 1)` in its
    /// own unit or is multiplied by `1 + prt (T - Tnom)`, the same at every
    /// width. The checks of the card's own values run before this. The
    /// oracle sets an external resistance that is negative at the
    /// temperature of evaluation, written so or made so by the shift, to
    /// zero, on a checked and an unchecked card alike. An internal one,
    /// written negative or made so by the shift, it sets to zero on a
    /// checked card at one geometry of the model, the instance it sets up
    /// last, and keeps at the others. A model the deck sets up at one
    /// geometry alone is that one: where the check is confirmed at the
    /// geometry of `inst`, the clamp is the oracle's; elsewhere, and on an
    /// unchecked card, the shifted value stands, and an unchecked card
    /// with a negative `rdsw`, or a negative minimum under a nonzero
    /// `rdsw`, is refused (`docs/bsim4.md`).
    fn temperature_scaled_resistances(&mut self, inst: &Instance) -> Result<(), Unsupported> {
        let (t, tempmod, prt) = (self.temperature(), self.params.tempmod, self.params.prt);
        let shifted = |value: f64| at_temperature(value, prt, tempmod, t);
        let p = &mut self.params;
        if p.rdsmod == 1 {
            if prt != 0.0 {
                for value in [&mut p.rsw, &mut p.rdw, &mut p.rswmin, &mut p.rdwmin] {
                    *value = shifted(*value);
                }
            }
            for value in [&mut p.rsw, &mut p.rdw, &mut p.rswmin, &mut p.rdwmin] {
                *value = value.max(0.0);
            }
            return Ok(());
        }
        if prt == 0.0 && p.rdsw >= 0.0 && p.rdswmin >= 0.0 {
            return Ok(());
        }
        let rdsw = shifted(p.rdsw);
        let rdswmin = shifted(p.rdswmin);
        if (rdsw < 0.0 || rdswmin < 0.0) && p.paramchk == 1 {
            if self.checked_geometry != Some([inst.w, inst.l, inst.nf]) {
                return Err(Unsupported(
                    "a source/drain resistance that is negative without a confirmed parameter check at this geometry",
                ));
            }
            p.rdsw = rdsw.max(0.0);
            p.rdswmin = rdswmin.max(0.0);
            return Ok(());
        }
        if rdsw < 0.0 {
            return Err(Unsupported("a negative source/drain resistance (rdsw)"));
        }
        // An unchecked card keeps a negative minimum as written. Under a
        // nonzero `rdsw` the oracle's printed `gm` can depart from the slope
        // of its own current, from an onset that moves with the bias and
        // with `prwg` (`docs/bsim4.md`), so no bound on the card's values
        // separates the two and the card is refused. At `rdsw = 0` there is
        // no gated term to depart by (`resistance_negative.sp`).
        if rdsw > 0.0 && rdswmin < 0.0 {
            return Err(Unsupported(
                "a negative minimum source/drain resistance (rdswmin) under a nonzero gated resistance (rdsw)",
            ));
        }
        p.rdsw = rdsw;
        p.rdswmin = rdswmin;
        Ok(())
    }

    /// The effective channel length and width (1.3.1 to 1.3.9) and the
    /// quantities derived from the doping (2.2.7, 2.4.2), on a card
    /// already scaled to the instance.
    fn size(&self, inst: &Instance) -> Result<Sized, Unsupported> {
        let p = &self.params;
        // The cards write dopings in cm⁻³; the equations are in metres.
        let ndep = p.ndep * 1.0e6;
        let nsd = p.nsd * 1.0e6;
        let (leff, weffp, weffcj) = self.dimensions(inst)?;
        if !ndep.is_finite() || ndep <= 0.0 {
            return Err(Unsupported(
                "effective channel doping ndep outside the positive finite range",
            ));
        }
        if !nsd.is_finite() || nsd <= 0.0 {
            return Err(Unsupported(
                "effective source/drain doping nsd outside the positive finite range",
            ));
        }
        if p.lpe0 < -leff || p.lpeb < -leff {
            return Err(Unsupported(
                "an effective pocket length lpe0 or lpeb below -Leff",
            ));
        }

        // (2.2.7), (2.4.2): the surface potential and the built-in voltage
        // are both nominal-temperature quantities.
        let tnom = p.tnom + KELVIN;
        let vt_nom = THERMAL_VOLTAGE_PER_KELVIN * tnom;
        let ni = intrinsic(tnom, vt_nom);
        let phis = 0.4 + vt_nom * (ndep / ni).ln() + p.phin;
        let vbi = vt_nom * (ndep * nsd / (ni * ni)).ln();
        if !phis.is_finite() || phis <= 0.0 || !vbi.is_finite() {
            return Err(Unsupported("invalid surface potential or built-in voltage"));
        }
        let xdep0 = (2.0 * ORACLE_EPS_SI * phis / (ORACLE_CHARGE * ndep)).sqrt();
        let lt0 = (ORACLE_EPS_SI * xdep0 / self.coxe()).sqrt();

        // The stress shifts (chapter 13) move the card's `vth0`, so they
        // lower the magnitude of a p-channel threshold, and its `k2` and
        // `eta0`, which the threshold and the bulk charge factor read from
        // `Sized`. The instance's `delvto`
        // adds to the signed `vth0`. In the equivalent NMOS convention,
        // both effective voltages shift by the same amount: `+delvto` for
        // NMOS and `-delvto` for PMOS. The shifts cancel in the difference
        // used by charge thickness. Poly-gate depletion uses the shifted `vfb`.
        let stress = self.stress_shifts(inst)?;
        let delvto = self.sign() * inst.delvto;
        // A card that omits `vth0` takes it from the flat-band voltage:
        // `vfb + Φs + k1 √Φs` for the equivalent n-channel device, over the
        // `k1` the card holds, with `vfb` as written or at the -1 V the
        // oracle gives it when the card omits that too (`Dc::size`,
        // `docs/bsim4.md`).
        let (k1, k2) = self.body_coefficients(ndep, phis)?;
        let flat_band = if p.vfb_given || p.vth0_given {
            p.vfb
        } else {
            OMITTED_FLAT_BAND
        };
        let vth0_card = if p.vth0_given {
            self.sign() * p.vth0
        } else {
            flat_band + phis + k1 * phis.sqrt()
        };
        let vth0 = vth0_card + self.sign() * stress.vth0 + delvto;
        // `vfb` on the card is a value of the equivalent n-channel device
        // for either polarity: the oracle prints the same digits for a
        // `pmos` card and an `nmos` one that give the same `vfb`. An omitted
        // `vfb` follows from the `vth0` of the card, before the stress shift
        // (`docs/bsim4.md`, the stress probes) and after `delvto`.
        let vfb = if p.vfb_given || !p.vth0_given {
            flat_band + delvto
        } else {
            self.sign() * p.vth0 + delvto - phis - k1 * phis.sqrt()
        };
        Ok(Sized {
            leff,
            weffp,
            weffcj,
            phis,
            sqrt_phis: phis.sqrt(),
            cdep0: ORACLE_EPS_SI / xdep0,
            lt0,
            vbi,
            vth0,
            vfb,
            k1,
            k2: k2 + stress.k2,
            eta0: p.eta0 + stress.eta0,
        })
    }

    /// The body-effect coefficients the oracle holds for this card. A card
    /// that writes `k1` alone has `k2` at the default of -0.0186 V, with
    /// `Warning: k1 should be specified with k2.`, and one that writes `k2`
    /// alone has `k1` at 0.53 V^½: the default is not scaled by the
    /// geometry terms the card writes for it, where a written value is. A
    /// card that writes neither takes the pair (2.2.8) to (2.2.12) derive,
    /// from the doping, the profile depth and the body bias at which the
    /// depletion width reaches it:
    ///
    /// `γ1 = sqrt(2 q εsi NDEP) / Cox`, `γ2 = sqrt(2 q εsi NSUB) / Cox`,
    /// `Φs - Vbx = q NDEP XT² / (2 εsi)`,
    /// `k2 = (γ1 - γ2)(sqrt(Φs - Vbx) - sqrt(Φs)) / (2 sqrt(Φs)
    /// (sqrt(Φs - Vbm) - sqrt(Φs)) + Vbm)` and `k1 = γ2 - 2 k2
    /// sqrt(Φs - Vbm)`, as the oracle forms it (`docs/bsim4.md`).
    fn body_coefficients(&self, ndep: f64, phis: f64) -> Result<(f64, f64), Unsupported> {
        let p = &self.params;
        if p.k1_given && p.k2_given {
            return Ok((p.k1, p.k2));
        }
        if p.k1_given {
            return Ok((p.k1, DEFAULT_K2));
        }
        if p.k2_given {
            return Ok((DEFAULT_K1, p.k2));
        }
        let nsub = p.nsub * 1.0e6;
        let sqrt_phis = phis.sqrt();
        let sqrt_vbm = (phis - p.vbm).sqrt();
        let sqrt_vbx = (DERIVED_VBX_DEPLETION * ORACLE_CHARGE * ndep * p.xt * p.xt
            / (2.0 * ORACLE_EPS_SI))
            .sqrt();
        let gamma = |doping: f64| {
            DERIVED_GAMMA * (2.0 * ORACLE_CHARGE * ORACLE_EPS_SI * doping).sqrt() / self.coxe()
        };
        let gamma1 = gamma(ndep);
        let gamma2 = gamma(nsub);
        let k2 = (gamma1 - gamma2) * (sqrt_vbx - sqrt_phis)
            / (2.0 * sqrt_phis * (sqrt_vbm - sqrt_phis) + p.vbm);
        let k1 = gamma2 - 2.0 * k2 * sqrt_vbm;
        if !k1.is_finite() || !k2.is_finite() {
            return Err(Unsupported(
                "a derived k1 or k2 outside the finite range on a card that omits both",
            ));
        }
        Ok((k1, k2))
    }

    /// The threshold voltage (2.5.5) of the instance at the terminal
    /// voltages `vds`, `vgs`, `vbs` (source at ground, each in volts as
    /// applied). The result is the magnitude, positive for either polarity,
    /// as the oracle's `@m[vth]` reports it. With external or diffusion
    /// source/drain resistances, or the substrate-resistance network of a
    /// `rbodymod` 1 or 2 card, solving the internal biases also requires a
    /// supported current model.
    pub fn vth(&self, inst: &Instance, vds: f64, vgs: f64, vbs: f64) -> Result<f64, Unsupported> {
        let dc = if self.has_terminal_resistance(inst) || self.has_body_network() {
            self.for_current(inst)?
        } else {
            self.for_instance(inst)?
        };
        let (vds, vgs, vbs) = dc.intrinsic_biases(inst, vds, vgs, vbs)?;
        let (vds, _, vbs) = forward_biases(vds, vgs, vbs);
        let sized = dc.size(inst)?;
        let body = dc.body::<false>(&sized, vbs);
        let swing = dc.swing_factor::<false>(&sized, &body, vds);
        dc.vth_n(&sized, &body, vds, &swing)
            .map(|threshold| threshold.vth.value)
    }

    /// The diffusion resistance of one terminal: `rsh` times its squares,
    /// in ohms per device. The oracle has no resistance unless both are
    /// positive; neither the fingers nor the width divide it.
    fn diffusion_resistance(rsh: f64, squares: f64) -> f64 {
        if rsh > 0.0 && squares > 0.0 {
            rsh * squares
        } else {
            0.0
        }
    }

    /// Whether the oracle puts resistances between the terminals and the
    /// intrinsic device, at internal nodes it solves for: the external
    /// resistances of an `rdsmod = 1` card, or a diffusion resistance at
    /// either terminal.
    fn has_terminal_resistance(&self, inst: &Instance) -> bool {
        self.params.rdsmod == 1
            || Self::diffusion_resistance(self.params.rsh, inst.nrs) > 0.0
            || Self::diffusion_resistance(self.params.rsh, inst.nrd) > 0.0
    }

    /// Whether the card puts the substrate-resistance network between the
    /// external bulk node and the intrinsic body (8.3.2, `rbodymod` 1 or 2).
    fn has_body_network(&self) -> bool {
        self.params.rbodymod != 0
    }

    /// The conductance of one resistance of the substrate network, in
    /// siemens: the resistance floored at 1 mΩ, with `gbmin` in parallel.
    fn network_conductance(&self, resistance: f64) -> f64 {
        1.0 / resistance.max(MIN_SUBSTRATE_RESISTANCE) + self.params.gbmin
    }

    /// The substrate network of a `rbodymod = 1` card: `rbpb` from the
    /// intrinsic body to the bulk node, and on each side the resistance to
    /// the bulk node in series with the resistance to the intrinsic body,
    /// `rbsb` with `rbps` and `rbdb` with `rbpd` (8.3.2).
    fn fixed_network(&self) -> SubstrateNetwork {
        let p = &self.params;
        SubstrateNetwork {
            direct: self.network_conductance(p.rbpb),
            source: (
                self.network_conductance(p.rbsb),
                self.network_conductance(p.rbps),
            ),
            drain: (
                self.network_conductance(p.rbdb),
                self.network_conductance(p.rbpd),
            ),
        }
    }

    /// The scalable substrate network of a `rbodymod = 2` card (8.3.2),
    /// as the oracle forms it (`docs/bsim4.md`): each resistance is its
    /// prefactor times `Leff`, the effective width of one finger and the
    /// number of fingers, in micrometres and in fingers, to its own
    /// exponent. `rbpb`, `rbsb` and `rbdb` are two such paths in parallel,
    /// floored at 1 mΩ and with one `gbmin` across the pair. The network
    /// holds the five resistances when the card writes both `rbps0` and
    /// `rbpd0` and at least one prefactor of `rbsb` and at least one of `rbdb`
    /// (the other takes its default); three, with the two contacts at
    /// `gbmin`, when it writes the first two alone; and one,
    /// with the two contacts at `gbmin` and `rbps` and `rbpd` at the floor,
    /// otherwise. The classic five resistances are inert. A resistance that
    /// is negative or not finite leaves the oracle without an operating
    /// point, so it is refused.
    fn scalable_network(&self, inst: &Instance) -> Result<SubstrateNetwork, Unsupported> {
        let p = &self.params;
        let (leff, weffp, _) = self.dimensions(inst)?;
        let length = leff * 1.0e6;
        let width = weffp * 1.0e6;
        let fingers = inst.nf.max(1.0);
        let refused = || {
            Unsupported(
                "a negative or non-finite resistance of the scalable substrate network (rbodymod = 2)",
            )
        };
        let scaled = |prefactor: f64, [el, ew, en]: [f64; 3]| {
            let r = prefactor * length.powf(el) * width.powf(ew) * fingers.powf(en);
            if r.is_finite() && r >= 0.0 {
                Ok(r)
            } else {
                Err(refused())
            }
        };
        // Two paths in parallel, floored as one: at zero the oracle divides
        // zero by zero and finds no operating point.
        let pair = |first: f64, second: f64| {
            let combined = first * second / (first + second);
            if combined.is_finite() {
                Ok(self.network_conductance(combined))
            } else {
                Err(refused())
            }
        };
        let direct = pair(
            scaled(p.rbpbx0, [p.rbpbxl, p.rbpbxw, p.rbpbxnf])?,
            scaled(p.rbpby0, [p.rbpbyl, p.rbpbyw, p.rbpbynf])?,
        )?;
        if !(p.rbps0_given && p.rbpd0_given) {
            let contact = self.network_conductance(0.0);
            return Ok(SubstrateNetwork {
                direct,
                source: (p.gbmin, contact),
                drain: (p.gbmin, contact),
            });
        }
        let source = self.network_conductance(scaled(p.rbps0, [p.rbpsl, p.rbpsw, p.rbpsnf])?);
        let drain = self.network_conductance(scaled(p.rbpd0, [p.rbpdl, p.rbpdw, p.rbpdnf])?);
        if !((p.rbsbx0_given || p.rbsby0_given) && (p.rbdbx0_given || p.rbdby0_given)) {
            return Ok(SubstrateNetwork {
                direct,
                source: (p.gbmin, source),
                drain: (p.gbmin, drain),
            });
        }
        let contacts = (
            pair(
                scaled(p.rbsbx0, [p.rbsdbxl, p.rbsdbxw, p.rbsdbxnf])?,
                scaled(p.rbsby0, [p.rbsdbyl, p.rbsdbyw, p.rbsdbynf])?,
            )?,
            pair(
                scaled(p.rbdbx0, [p.rbsdbxl, p.rbsdbxw, p.rbsdbxnf])?,
                scaled(p.rbdby0, [p.rbsdbyl, p.rbsdbyw, p.rbsdbynf])?,
            )?,
        );
        Ok(SubstrateNetwork {
            direct,
            source: (contacts.0, source),
            drain: (contacts.1, drain),
        })
    }

    /// The substrate-resistance network of the card at the instance, its
    /// conductances in siemens; `None` without the network.
    fn substrate_network(&self, inst: &Instance) -> Result<Option<SubstrateNetwork>, Unsupported> {
        if !self.has_body_network() {
            return Ok(None);
        }
        if self.params.rbodymod == 2 {
            self.scalable_network(inst).map(Some)
        } else {
            Ok(Some(self.fixed_network()))
        }
    }

    /// The resistance the substrate current crosses between the intrinsic
    /// body and the external bulk node of one device, in ohms: three
    /// parallel paths, `rbpb`, `rbsb + rbps` and `rbdb + rbpd` (8.3.2), each
    /// resistance with `gbmin` in parallel and floored at 1 mΩ. On a
    /// `rbodymod = 1` card the fingers and the width do not scale it; on a
    /// `rbodymod = 2` card [`Dc::scalable_network`] forms it from the
    /// effective dimensions of the instance. `None` without the network.
    fn body_resistance(&self, inst: &Instance) -> Result<Option<f64>, Unsupported> {
        Ok(self
            .substrate_network(inst)?
            .map(SubstrateNetwork::resistance))
    }

    /// The body bias the model sees, relative to the operating source, at
    /// the biases `vds`, `vgs`, `vbs` of the equivalent n-channel device
    /// whose body bias is that of the external bulk node: with the
    /// substrate-resistance network, the substrate current of one device
    /// lifts the intrinsic body by its drop across the network. The current
    /// depends on the bias it moves, so the drop is solved for; without the
    /// network the bias is `vbs` as given.
    fn body_node(&self, inst: &Instance, vds: f64, vgs: f64, vbs: f64) -> Result<f64, Unsupported> {
        self.loaded_body_node(inst, vds, vgs, vbs, 0.0)
    }

    /// As in `body_node`, with the voltage contributed by the junction
    /// currents to the intrinsic body before substrate-current feedback.
    fn loaded_body_node(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
        junction_shift: f64,
    ) -> Result<f64, Unsupported> {
        let Some(resistance) = self.body_resistance(inst)? else {
            return Ok(vbs);
        };
        let (d, g, b) = forward_biases(vds, vgs, vbs);
        let shifted = b + junction_shift;
        let residual = |body: f64| -> Result<f64, Unsupported> {
            let core = self.core_n::<false>(inst, d, g, body, None)?;
            Ok(body - shifted - resistance * core.isub)
        };
        let settled = |body: f64, r: f64| r.abs() <= 1.0e-13 * (1.0 + body.abs());
        let (low, r_low) = (shifted, residual(shifted)?);
        if settled(low, r_low) {
            return Ok(vbs + low - b);
        }
        // The substrate current enters the body node, so the root lies at or
        // beyond the unloaded bias, where the residual is `-R Isub`. That
        // current need not fall as the body rises: with a large `alpha0` the
        // impact ionisation grows with the reverse body bias up to a peak
        // and decreases beyond it, and the residual then has a stationary
        // point on the way to a root that a Newton step from the unloaded
        // bias runs into (`body_resistance_peak.sp`). Bracket the root
        // first: probe from the drop the unloaded current would give,
        // doubling the distance until the residual changes sign.
        let toward_root = if r_low < 0.0 { 1.0 } else { -1.0 };
        let reach = 1.0e3 * (1.0 + shifted.abs());
        let mut span = r_low.abs().max(1.0e-9 * (1.0 + shifted.abs()));
        let (high, r_high) = loop {
            let high = shifted + toward_root * span;
            let r_high = residual(high)?;
            if r_high * r_low <= 0.0 {
                break (high, r_high);
            }
            if span >= reach {
                return Err(Unsupported(
                    "the substrate-resistance network without a converged intrinsic body potential",
                ));
            }
            span *= 2.0;
        };
        if settled(high, r_high) {
            return Ok(vbs + high - b);
        }
        // Regula falsi inside the bracket, halving the residual kept at the
        // end that stays when the other end moves twice in a row.
        let (mut lo, mut r_lo, mut hi, mut r_hi) = if r_low < 0.0 {
            (low, r_low, high, r_high)
        } else {
            (high, r_high, low, r_low)
        };
        // The ends of the bracket as evaluated, for a residual too steep
        // to meet the tolerance between two adjacent floating-point biases.
        let (mut at_low, mut at_high) = (r_low.abs(), r_high.abs());
        let mut side = 0;
        for _ in 0..200 {
            // Interpolate; where that gives no point strictly inside the
            // bracket, bisect, so the search stops only once the ends are
            // adjacent floating-point biases.
            let mut mid = (lo * r_hi - hi * r_lo) / (r_hi - r_lo);
            if !(lo < mid && mid < hi) {
                mid = lo + 0.5 * (hi - lo);
                if !(lo < mid && mid < hi) {
                    break;
                }
            }
            let r_mid = residual(mid)?;
            if settled(mid, r_mid) {
                return Ok(vbs + mid - b);
            }
            if r_mid < 0.0 {
                lo = mid;
                r_lo = r_mid;
                at_low = r_mid.abs();
                if side < 0 {
                    r_hi *= 0.5;
                }
                side = -1;
            } else {
                hi = mid;
                r_hi = r_mid;
                at_high = r_mid.abs();
                if side > 0 {
                    r_lo *= 0.5;
                }
                side = 1;
            }
        }
        // A residual that crosses zero between two adjacent biases, with a
        // slope of thousands, leaves the closer of the two within a
        // nanovolt of the equation: that bias is the root to the precision
        // of the arithmetic. A larger residual is a jump the model makes
        // without a root.
        if (at_low.min(at_high) <= 1.0e-9 * (1.0 + hi.abs())) && hi.next_down() <= lo {
            return Ok(vbs + if at_low < at_high { lo } else { hi } - b);
        }
        Err(Unsupported(
            "the substrate-resistance network without a converged intrinsic body potential",
        ))
    }

    /// The loop gain of the solve of [`Dc::body_node`] at the intrinsic
    /// body bias `vbs`: the resistance the substrate current crosses, times
    /// the slope of that current in the body bias, at the biases `vds`,
    /// `vgs`, `vbs` of the frame of [`forward_biases`]. A current that
    /// enters the body node moves it by its drop across the network, times
    /// `1 / (1 - gain)`: the displaced body moves the substrate current,
    /// which the solve takes back across the network.
    fn body_loop_gain(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<f64, Unsupported> {
        let Some(resistance) = self.body_resistance(inst)? else {
            return Ok(0.0);
        };
        let (d, g, b) = forward_biases(vds, vgs, vbs);
        let step = 1.0e-7 * (1.0 + b.abs());
        let current = |body: f64| {
            self.core_n::<false>(inst, d, g, body, None)
                .map(|core| core.isub)
        };
        Ok(resistance * (current(b + step)? - current(b - step)?) / (2.0 * step))
    }

    /// The lower and upper bounds on the displacement of the intrinsic
    /// body from the junction currents, in volts before amplification by
    /// [`Dc::body_loop_gain`]. The oracle puts each junction at a node of
    /// its own between the external bulk and intrinsic body: `rbsb` and
    /// `rbps` on the source side and `rbdb` and `rbpd` on the drain side. A
    /// junction is forward-biased by its node against its intrinsic
    /// terminal, and not by the intrinsic body (`docs/bsim4.md`, the
    /// substrate-resistance network). `vds` is the intrinsic drain and
    /// `vbs` the intrinsic body, both against the intrinsic source;
    /// `vbulk` is the external bulk node against it. Estimate the current at
    /// the bias before the junction pulls its node toward the terminal.
    fn junction_displacement_bounds(
        &self,
        inst: &Instance,
        vds: f64,
        vbs: f64,
        vbulk: f64,
    ) -> [f64; 2] {
        let Ok(Some(network)) = self.substrate_network(inst) else {
            return [f64::NEG_INFINITY, f64::INFINITY];
        };
        // To the external bulk node, and to the intrinsic body, on a side.
        let source = network.source;
        let drain = network.drain;
        let total = |side: (f64, f64)| side.0 + side.1;
        // The node of a side divides the bulk and body potentials.
        let node = |side: (f64, f64)| (side.0 * vbulk + side.1 * vbs) / total(side);
        let source_current = self.junction_current_bound(inst, node(source), Junction::Source);
        let drain_current = self.junction_current_bound(inst, node(drain) - vds, Junction::Drain);
        let [source_response, drain_response] = network.junction_response();
        let source_drop = source_response * source_current;
        let drain_drop = drain_response * drain_current;
        if !source_drop.is_finite() || !drain_drop.is_finite() {
            return [f64::NEG_INFINITY, f64::INFINITY];
        }
        // Each junction can pull its node toward its terminal by a different
        // amount. Opposing estimates at the unloaded nodes may not cancel
        // once the junctions conduct, so bound the two directions separately.
        [
            source_drop.min(0.0) + drain_drop.min(0.0),
            source_drop.max(0.0) + drain_drop.max(0.0),
        ]
    }

    /// Upper bound on the saturation current at the device temperature. An
    /// explicit area and perimeter determine it exactly. An omitted layout
    /// dimension can leave a choice between the fixed and geometric diode.
    fn junction_saturation(&self, inst: &Instance, side: Junction) -> JunctionSaturation {
        let p = &self.params;
        let (
            area,
            perimeter,
            [bottom, sidewall, gate_edge],
            [jt_bottom, jt_side, jt_gate],
            emission,
            xti,
        ) = match side {
            Junction::Source => (
                inst.as_,
                inst.ps,
                [p.jss, p.jsws, p.jswgs],
                [p.jtss, p.jtssws, p.jtsswgs],
                p.njs,
                p.xtis,
            ),
            Junction::Drain => (
                inst.ad,
                inst.pd,
                p.drain_current_densities(),
                [
                    given(p.jtsd).unwrap_or(p.jtss),
                    given(p.jtsswd).unwrap_or(p.jtssws),
                    given(p.jtsswgd).unwrap_or(p.jtsswgs),
                ],
                p.drain_emission_coefficient(),
                p.drain_temperature_exponent(),
            ),
        };
        let area = given(area);
        let perimeter = given(perimeter);
        let unknown_area = area.is_none() && [p.dmcg, p.dmci, p.dmdg, p.dmcgt] != [0.0; 4];
        if area.is_some_and(|area| !area.is_finite() || area < 0.0)
            || perimeter.is_some_and(|length| !length.is_finite() || length < 0.0)
            || (unknown_area && (bottom > 0.0 || gate_edge > 0.0))
            || (perimeter.is_none() && sidewall > 0.0)
        {
            return JunctionSaturation::Unbounded;
        }
        let area = area.unwrap_or(0.0);
        // On the 4.5 path with permod = 1, the oracle subtracts the
        // gate width from even a written zero isolation perimeter for
        // the tunnelling current.
        let sidewall_possible =
            perimeter != Some(0.0) || (p.release == Release::Bsim45 && p.permod == 1);
        if ((unknown_area || area != 0.0) && jt_bottom != 0.0)
            || (sidewall_possible && jt_side != 0.0)
            || jt_gate != 0.0
        {
            return JunctionSaturation::Unbounded;
        }
        let fixed = match p.release {
            Release::Bsim45 => ZERO_AREA_JUNCTION_CURRENT,
            Release::Bsim46 => 0.0,
        };
        let vt = self.vt();
        let Ok((_, _, width)) = self.dimensions(inst) else {
            return JunctionSaturation::Unbounded;
        };
        let gate_width = width * inst.nf.max(1.0);
        let isolation = perimeter.map(|length| {
            if p.permod == 1 {
                length - gate_width
            } else {
                length
            }
        });
        if area == 0.0 && isolation.is_some_and(|length| length <= 0.0) {
            // Zero effective geometry selects the release-specific current,
            // even when the model supplies a gate-edge density.
            if unknown_area && fixed != 0.0 {
                // A nonzero layout area selects the geometric diode, whose
                // active densities here are all zero.
                JunctionSaturation::LayoutDependent {
                    fixed,
                    geometric: 0.0,
                }
            } else {
                JunctionSaturation::Known(fixed)
            }
        } else {
            // With nonzero geometry the 4.5 oracle uses the signed
            // perimeter after subtracting the gate width. The sidewall
            // term can offset the bottom current. The 4.6 path clips
            // the perimeter before forming the sum.
            let isolation_length = isolation.unwrap_or(0.0);
            let isolation_length = match p.release {
                Release::Bsim45 => isolation_length,
                Release::Bsim46 => isolation_length.max(0.0),
            };
            let nominal = area * bottom.max(0.0)
                + isolation_length * sidewall.max(0.0)
                + gate_width * gate_edge.max(0.0);
            let tnom = p.tnom + KELVIN;
            let vtnom = THERMAL_VOLTAGE_PER_KELVIN * tnom;
            let log_scale = (silicon_bandgap(tnom) / vtnom - silicon_bandgap(self.temp_k) / vt
                + xti * (self.temp_k / tnom).ln())
                / emission;
            let scaled = nominal * log_scale.exp();
            if !scaled.is_finite() {
                return JunctionSaturation::Unbounded;
            }
            let scaled = scaled.max(0.0);
            // With the default layout an odd finger count leaves an outer
            // diffusion on each side. With even fingers both ends are source.
            // An outer diffusion contributes at least one junction width to
            // its perimeter when the layout lengths are nonnegative.
            let outer_perimeter = p.geomod == 0
                && inst.nf >= 1.0
                && inst.nf.fract() == 0.0
                && (inst.nf % 2.0 == 1.0 || matches!(side, Junction::Source))
                && p.dmcg >= 0.0
                && p.dmci >= 0.0
                && p.dmcgt == 0.0;
            if area == 0.0 && isolation.is_none() && !outer_perimeter && fixed != scaled {
                // An omitted perimeter can be zero on a shared diffusion.
                JunctionSaturation::LayoutDependent {
                    fixed,
                    geometric: scaled,
                }
            } else {
                JunctionSaturation::Known(scaled)
            }
        }
    }

    fn breakdown_parameters(&self, side: Junction) -> (f64, f64) {
        let p = &self.params;
        match side {
            Junction::Source => (p.bvs, p.xjbvs),
            Junction::Drain => (
                given(p.bvd).unwrap_or(p.bvs),
                given(p.xjbvd).unwrap_or(p.xjbvs),
            ),
        }
    }

    /// Bound the omitted junction current at its unloaded bias. The bottom,
    /// isolation-sidewall and gate-sidewall currents share the junction's
    /// emission coefficient (BSIM4.5 manual, chapters 10–12). The oracle's
    /// gmin shunts the junction even when its diode is absent. An infinite
    /// estimate signals a current that the guard cannot bound.
    fn junction_current_bound(&self, inst: &Instance, forward: f64, side: Junction) -> f64 {
        // At zero bias the ordinary diode, tunnelling and gmin currents
        // vanish on diomod 1. On diomod 0 and 2 the clamped breakdown
        // contribution still needs a bound, even at zero bias.
        let zero = forward == 0.0;
        let p = &self.params;
        if zero && p.diomod == 1 {
            return 0.0;
        }
        let saturation = self.junction_saturation(inst, side).upper();
        if !saturation.is_finite() {
            return f64::INFINITY;
        }
        let shunt = JUNCTION_GMIN * forward;
        let emission = match side {
            Junction::Source => p.njs,
            Junction::Drain => p.drain_emission_coefficient(),
        };
        let vt = self.vt();
        if saturation == 0.0 {
            return shunt;
        }
        // Ordinary saturation current cannot bound reverse breakdown.
        if emission <= 0.0 || (forward < 0.0 && p.diomod != 1) {
            return f64::INFINITY;
        }
        let exponent = forward / (emission * vt);
        if exponent > 40.0 {
            return f64::INFINITY;
        }
        if forward < 0.0 {
            return saturation * exponent.exp_m1() + shunt;
        }
        // The breakdown prefactor contributes at positive bias too on
        // diomod 0 and 2 (manual, chapter 10.1). Bound it by its full
        // magnitude, omitting the subtractive exponential. On diomod 0
        // ngspice-47 floors exp(-BV/NVt) at exp(-34); a 1e15 fitting
        // coefficient makes this visible even at BV = 10 V.
        let breakdown = if p.diomod == 1 {
            0.0
        } else {
            let (voltage, factor) = self.breakdown_parameters(side);
            if !matches!(p.diomod, 0 | 2)
                || !voltage.is_finite()
                || voltage <= 0.0
                || !factor.is_finite()
                || factor < 0.0
                || (p.diomod == 2 && factor == 0.0)
            {
                return f64::INFINITY;
            }
            factor * (-voltage / (emission * vt)).max(-34.0).exp()
        };
        if zero {
            return saturation * breakdown;
        }
        saturation * (exponent.exp() + breakdown) + shunt
    }

    /// Refuse junction currents whose bounded displacement leaves the range
    /// of the estimate, or whose smaller displacement appreciably changes a
    /// reported observable. Compare in the operating-source frame so that
    /// the small intrinsic gds is judged in reverse operation too.
    fn check_body_junctions(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
        vbulk: f64,
    ) -> Result<(), Unsupported> {
        if !self.has_body_network() {
            return Ok(());
        }
        let drops = self.junction_displacement_bounds(inst, vds, vbs, vbulk);
        if drops == [0.0; 2] {
            return Ok(());
        }
        let reason = Unsupported(
            "a body junction behind the substrate-resistance network, whose current is not modelled",
        );
        let gain = self.body_loop_gain(inst, vds, vgs, vbs)?;
        // The displacement estimate applies on the stable side of the fold.
        if !gain.is_finite() || gain >= 1.0 {
            return Err(reason);
        }
        let displacements = drops.map(|drop| drop / (1.0 - gain));
        let range = -JUNCTION_DISPLACEMENT..=JUNCTION_DISPLACEMENT;
        if displacements.iter().any(|drop| !range.contains(drop)) {
            return Err(reason);
        }

        let (d, g, b) = forward_biases(vds, vgs, vbs);
        let shifted = displacements.map(|drop| b - drop);
        if shifted == [b; 2] {
            return Ok(());
        }
        let nominal = self.biased(inst, d, g, b)?;
        for body in shifted {
            if body == b {
                continue;
            }
            let displaced = self.biased(inst, d, g, body)?;
            if Self::junction_moves_an_observable(vds, &nominal, &displaced) {
                return Err(reason);
            }
        }
        Ok(())
    }

    /// Allow half the docs/models.md tolerance for an omitted junction
    /// current: whether the operating point at the displaced bias differs
    /// from `nominal` in a reported observable, the displaced point as the
    /// reference and with the oracle floors. `vds` is the drain bias of the
    /// applied frame: in reverse operation the applied-terminal drain
    /// conductance also includes the response to moving the operating
    /// source, and the small intrinsic gds is judged there too.
    fn junction_moves_an_observable(
        vds: f64,
        nominal: &OperatingPoint,
        displaced: &OperatingPoint,
    ) -> bool {
        let close = |a: f64, b: f64, floor: f64| {
            a.is_finite()
                && b.is_finite()
                && ((a.abs() <= floor && b.abs() <= floor)
                    || (a - b).abs() <= 5e-4 * b.abs().max(floor))
        };
        let reverse_gds = |op: &OperatingPoint| op.gds + op.gm + op.gmb;
        [
            (nominal.vth, displaced.vth, 0.0),
            (nominal.vgsteff, displaced.vgsteff, 0.0),
            (nominal.vdsat, displaced.vdsat, 0.0),
            (nominal.vdseff, displaced.vdseff, 0.0),
            (nominal.id, displaced.id, 1e-12),
            (nominal.isub, displaced.isub, 1e-12),
            (nominal.gm, displaced.gm, 1e-14),
            (nominal.gds, displaced.gds, 1e-14),
            (nominal.gmb, displaced.gmb, 1e-14),
        ]
        .into_iter()
        .any(|(a, b, floor)| !close(a, b, floor))
            || (vds < 0.0 && !close(reverse_gds(nominal), reverse_gds(displaced), 1e-14))
    }

    /// Equal, bias-independent resistances, including the contact,
    /// minimum and diffusion terms of either resistance mode.
    fn equal_fixed_resistances(&self, nodes: &TerminalNodes) -> bool {
        let p = &self.params;
        nodes.source_ohms == nodes.drain_ohms
            && (p.rdsmod == 0 || (p.rsw == 0.0 && p.rdw == 0.0) || (p.prwg == 0.0 && p.prwb == 0.0))
    }

    /// Identical monotone shunts behind equal fixed resistances oppose the
    /// intrinsic drain-to-source voltage. With identical body-network arms
    /// each diode sees the same divider and local series resistance, so a
    /// difference of at most |Vds| drives the differential current.
    fn junction_current_difference(
        &self,
        inst: &Instance,
        span: f64,
        biases: [f64; 2],
        network: Option<SubstrateNetwork>,
    ) -> f64 {
        let p = &self.params;
        if network.is_some_and(|net| net.source != net.drain) {
            return f64::INFINITY;
        }
        let saturation = self.junction_saturation(inst, Junction::Source);
        if saturation != self.junction_saturation(inst, Junction::Drain)
            || saturation == JunctionSaturation::Unbounded
            || (matches!(saturation, JunctionSaturation::LayoutDependent { .. })
                && !(p.geomod == 0
                    && inst.nf % 2.0 == 1.0
                    && inst.as_ == inst.ad
                    && inst.ps == inst.pd))
            || p.drain_emission_coefficient() != p.njs
            || (p.diomod != 0 && p.ijthdfwd != p.ijthsfwd)
            || (p.diomod != 1
                && self.breakdown_parameters(Junction::Source)
                    != self.breakdown_parameters(Junction::Drain))
            || (p.diomod == 2 && p.ijthsrev != p.ijthdrev)
        {
            return f64::INFINITY;
        }
        if span == 0.0 {
            return 0.0;
        }

        // Allow the checked motion of the terminal and of the common
        // body. A local series resistance pulls a reverse bias toward zero
        // and reduces the slope of a forward-biased diode.
        let margin = if network.is_some() {
            2.0 * JUNCTION_DISPLACEMENT
        } else {
            JUNCTION_DISPLACEMENT
        };
        let high = (biases[0].max(biases[1]) + margin).next_up();
        let high = if network.is_some() {
            high.max(0.0)
        } else {
            high
        };
        let nvt = p.njs * self.vt();
        if nvt <= 0.0 || high / nvt > 40.0 {
            return f64::INFINITY;
        }
        let breakdown = if p.diomod == 1 {
            0.0
        } else {
            // On the forward branch the breakdown exponential decays,
            // so its slope is at most the full prefactor divided by nVt.
            // Keep independent trials if a junction could reach reverse
            // breakdown, including the drop across its local resistance.
            let at_zero = self.junction_current_bound(inst, 0.0, Junction::Source);
            let local_drop = network.map_or(0.0, |net| at_zero / (net.source.0 + net.source.1));
            if biases[0].min(biases[1]) - margin <= local_drop {
                return f64::INFINITY;
            }
            at_zero * (span / nvt)
        };
        // Maximum exponential increment across the span, evaluated
        // without subtracting two nearly equal forward currents.
        let ordinary = saturation.upper() * (high / nvt).exp() * -(-span / nvt).exp_m1();
        (ordinary + breakdown + JUNCTION_GMIN * span).next_up()
    }

    /// Refuse a body junction whose current, crossing the resistance of
    /// its terminal, would move the intrinsic source or drain by more than
    /// [`JUNCTION_DISPLACEMENT`], a current the DC core does not model,
    /// or whose smaller move appreciably changes a reported observable.
    fn check_terminal_junctions(
        &self,
        inst: &Instance,
        ports: [f64; 3],
        nodes: &TerminalNodes,
    ) -> Result<(), Unsupported> {
        let network = self.substrate_network(inst)?;
        let biases = nodes.junction_biases(ports[2], network);
        let current = |ohms, bias, side| {
            if ohms == 0.0 && network.is_none() {
                0.0
            } else {
                self.junction_current_bound(inst, bias, side)
            }
        };
        let currents = [
            current(nodes.source_ohms, biases[0], Junction::Source),
            current(nodes.drain_ohms, biases[1], Junction::Drain),
        ];
        let exact = std::array::from_fn(|i| currents[i] == JUNCTION_GMIN * biases[i]);
        let response = network.map_or([0.0; 2], SubstrateNetwork::junction_response);
        let difference = if self.equal_fixed_resistances(nodes) && exact == [false; 2] {
            self.junction_current_difference(inst, ports[0].abs(), biases, network)
        } else {
            f64::INFINITY
        };
        let trials = terminal_current_trials(currents, exact, difference);
        self.check_terminal_loads(
            inst, ports, nodes, trials, response.map(|ohms| -ohms),
            Unsupported("a body junction current across the resistance of its terminal, which is not modelled"),
        )
    }

    /// Bound the omitted gate-induced leakage at each physical terminal.
    /// Use both the applied and solved node biases, since the resistance
    /// can move either node, and the greater reverse body bias.
    fn check_terminal_leakage(
        &self,
        inst: &Instance,
        ports @ [vds, vgs, vbulk]: [f64; 3],
        nodes: &TerminalNodes,
    ) -> Result<(), Unsupported> {
        let p = &self.params;
        if p.agidl == 0.0 && p.agisl == 0.0 {
            return Ok(());
        }
        let bulk = vbulk.min(nodes.vbs + nodes.source);
        let sized = self.size(inst)?;
        let width = sized.weffcj * inst.nf.max(1.0);
        // The drain field uses Vgs after poly depletion, and the source
        // field uses Vgd after depletion. Use the smaller of the applied
        // and solved opposite-terminal potentials to bound each drop.
        let leak = |[a, b, c, e]: [f64; 4], node: f64, opposite: f64| {
            let depletion = self.poly_gate_drop(&sized, vgs - opposite);
            let field = (node - vgs + depletion - e) / (3.0 * p.toxe());
            let reverse = node - bulk;
            if a <= 0.0 || b <= 0.0 || c <= 0.0 || field <= 0.0 || reverse <= 0.0 {
                return 0.0;
            }
            // A zero body-bias coefficient disables the leakage in both
            // releases (ngspice-47 reports exactly zero), not a unit factor.
            let cube = reverse.powi(3);
            // ngspice-47 clamps the exponent at -100 (a large-BGIDL
            // probe gives the same nonzero leakage at 2.3e9 and 1e12).
            width * a * field * (-b / field).max(-100.0).exp() * cube / (c + cube)
        };
        let source_coeffs = [p.agisl, p.bgisl, p.cgisl, p.egisl];
        let drain_coeffs = [p.agidl, p.bgidl, p.cgidl, p.egidl];
        let source = leak(source_coeffs, nodes.source.max(0.0), nodes.drain.min(vds));
        let drain = leak(drain_coeffs, nodes.drain.max(vds), nodes.source.min(0.0));
        let source_reason = if p.release == Release::Bsim45 {
            Unsupported("gate-induced drain leakage (agidl) behind a terminal resistance")
        } else {
            Unsupported("gate-induced source leakage (agisl) behind a terminal resistance")
        };
        let drain_reason =
            Unsupported("gate-induced drain leakage (agidl) behind a terminal resistance");
        if !drain.is_finite()
            || drain > GIDL_REFUSAL_CURRENT
            || drain * nodes.drain_ohms > GIDL_REFUSAL_DROP
        {
            return Err(drain_reason);
        }
        if !source.is_finite()
            || source > GIDL_REFUSAL_CURRENT
            || source * nodes.source_ohms > GIDL_REFUSAL_DROP
        {
            return Err(source_reason);
        }
        // Reverse leakage extracts current from the terminal, just as a
        // reverse-biased junction does. The observable comparison checks
        // even sub-microvolt drops and the coupled response of both nodes.
        let reason = if drain * nodes.drain_ohms > source * nodes.source_ohms {
            drain_reason
        } else {
            source_reason
        };
        // Leakage flows into the intrinsic body, unlike the side junctions.
        // Its current therefore crosses the entire equivalent body resistance.
        let body_ohms = self.body_resistance(inst)?.unwrap_or(0.0);
        let difference = if self.equal_fixed_resistances(nodes)
            && source_coeffs == drain_coeffs
            && source > 0.0
            && drain > 0.0
        {
            // Across the two fields, the terminal potential and poly drop
            // each change by at most |Vds|. The slope of F exp(-B/F) is at
            // most one, and that of r³/(C+r³) is at most 1/cbrt(C).
            let low = nodes.source.min(nodes.drain) - JUNCTION_DISPLACEMENT;
            let high = nodes.source.max(nodes.drain) + JUNCTION_DISPLACEMENT;
            let oxide = 3.0 * p.toxe();
            let field = (high - vgs + self.poly_gate_drop(&sized, vgs - low) - p.egidl) / oxide;
            width * p.agidl * (2.0 / oxide + field.max(0.0) / p.cgidl.cbrt()) * vds.abs()
        } else {
            f64::INFINITY
        };
        let trials = terminal_current_trials([-source, -drain], [false; 2], difference);
        self.check_terminal_loads(inst, ports, nodes, trials, [-body_ohms; 2], reason)
    }

    /// Check the trial currents at the physical source and drain,
    /// both at their direct voltage drops and after solving the coupled nodes.
    /// The body response converts each injected current to the intrinsic
    /// body shift before substrate-current feedback.
    fn check_terminal_loads(
        &self,
        inst: &Instance,
        ports @ [_, gate, bulk]: [f64; 3],
        nodes: &TerminalNodes,
        trials: Vec<[f64; 2]>,
        body_response: [f64; 2],
        reason: Unsupported,
    ) -> Result<(), Unsupported> {
        if trials.is_empty() {
            return Ok(());
        }
        let range = -JUNCTION_DISPLACEMENT..=JUNCTION_DISPLACEMENT;
        let (d, g, b) = nodes.intrinsic_biases(gate);
        let nominal = self.biased(inst, d, g, b)?;
        let nominal_body = b + nodes.source;
        let check = |source, drain, b| {
            if self.has_body_network() && !range.contains(&(b + source - nominal_body)) {
                return Err(reason.clone());
            }
            let displaced = self.biased(inst, drain - source, gate - source, b)?;
            if Self::junction_moves_an_observable(nodes.drain - nodes.source, &nominal, &displaced)
            {
                return Err(reason.clone());
            }
            Ok(())
        };
        for currents in trials {
            let drops = nodes.junction_drops(currents);
            if drops.iter().any(|drop| !range.contains(drop)) {
                return Err(reason);
            }
            let body_shift = body_response[0] * currents[0] + body_response[1] * currents[1];
            if !range.contains(&body_shift) {
                return Err(reason);
            }
            let moved =
                |source, drain| source != nodes.source || drain != nodes.drain || body_shift != 0.0;
            let source = nodes.source + drops[0];
            let drain = nodes.drain + drops[1];
            if moved(source, drain) {
                let body = self.loaded_body_node(
                    inst,
                    drain - source,
                    gate - source,
                    bulk - source,
                    body_shift,
                )?;
                check(source, drain, body)?;
            }
            if ports[0] == 0.0 && currents[0] == currents[1] && self.equal_fixed_resistances(nodes)
            {
                // The direct common shift is the coupled solution: Vds
                // stays zero, so neither channel nor substrate current flows.
                continue;
            }
            let loaded = self.external_nodes(inst, ports, Some((nodes, currents, body_shift)))?;
            if !range.contains(&(loaded.source - nodes.source))
                || !range.contains(&(loaded.drain - nodes.drain))
            {
                return Err(reason);
            }
            if moved(loaded.source, loaded.drain) {
                check(loaded.source, loaded.drain, loaded.vbs)?;
            }
        }
        Ok(())
    }

    /// The biases of the intrinsic device: the terminal voltages of the
    /// equivalent n-channel card referred to the external source, and with
    /// terminal resistances the voltages at their internal ends, which the
    /// oracle reports; with the substrate-resistance network, the body bias
    /// at the intrinsic body node. The card is already scaled to the
    /// instance and prepared for current if either network needs a solve.
    fn intrinsic_biases(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<(f64, f64, f64), Unsupported> {
        let sign = self.sign();
        let (d, g, b) = (sign * vds, sign * vgs, sign * vbs);
        if self.has_terminal_resistance(inst) {
            let nodes = self.external_nodes(inst, [d, g, b], None)?;
            let (vds, vgs, body) = nodes.intrinsic_biases(g);
            self.check_body_junctions(inst, vds, vgs, body, b - nodes.source)?;
            self.check_terminal_leakage(inst, [d, g, b], &nodes)?;
            self.check_terminal_junctions(inst, [d, g, b], &nodes)?;
            Ok((vds, vgs, body))
        } else if self.has_body_network() {
            let body = self.body_node(inst, d, g, b)?;
            self.check_body_junctions(inst, d, g, body, b)?;
            Ok((d, g, body))
        } else {
            Ok((d, g, b))
        }
    }

    /// The voltages at the internal ends of the source and drain
    /// resistances, relative to the external source, at the terminal
    /// biases `vds`, `vgs`, `vbs` of the equivalent n-channel device, and
    /// the resistances there: the diffusion resistances, in series with
    /// the external resistances of a `rdsmod = 1` card. The oracle forms
    /// each external resistance from the gate and body voltages relative
    /// to its own internal node, and adds a fixed contact resistance where
    /// there is no diffusion one (`docs/bsim4.md`). The channel current
    /// crosses both resistances, and the impact-ionisation current the one
    /// at the operating drain. The junction current of a terminal crosses
    /// its terminal resistance too. For the guard's loaded solve, inject
    /// the estimated currents at the two nodes and re-solve both balances.
    fn external_nodes(
        &self,
        inst: &Instance,
        [vds, vgs, vbs]: [f64; 3],
        load: Option<(&TerminalNodes, [f64; 2], f64)>,
    ) -> Result<TerminalNodes, Unsupported> {
        let (currents, body_shift) =
            load.map_or(([0.0; 2], 0.0), |(_, currents, shift)| (currents, shift));
        let p = &self.params;
        let external = p.rdsmod == 1;
        let source_diffusion = Self::diffusion_resistance(p.rsh, inst.nrs);
        let drain_diffusion = Self::diffusion_resistance(p.rsh, inst.nrd);
        // The gate-edge sidewall current flows with no explicit geometry.
        if ((external || source_diffusion > 0.0) && p.jswgs != 0.0)
            || ((external || drain_diffusion > 0.0) && p.drain_current_densities()[2] != 0.0)
        {
            return Err(Unsupported(
                "a gate-edge junction current (jswgs, jswgd) behind a terminal resistance",
            ));
        }
        let width = (1.0e6 * self.size(inst)?.weffcj).powf(p.wr) * inst.nf.max(1.0);
        let flat_band = if p.ngate > 0.0 {
            THERMAL_VOLTAGE_PER_KELVIN * (p.tnom + KELVIN) * (p.ngate / p.nsd).ln()
        } else {
            0.0
        };
        // The body term sees the intrinsic body node: with the
        // substrate-resistance network it is lifted above the external bulk
        // node (`docs/bsim4.md`, the substrate-resistance network).
        let resistance = |node: f64, body: f64, nominal: f64, minimum: f64, diffusion: f64| {
            if !external {
                return diffusion;
            }
            let variable = if nominal == 0.0 {
                0.0
            } else {
                let gate =
                    smooth_positive(Tangent::<false>::from(vgs - node - flat_band), 0.01).value;
                let t = 1.0 / (1.0 + p.prwg * gate) + p.prwb * (node - body);
                nominal * smooth_positive(Tangent::<false>::from(t), 0.1).value
            };
            // The oracle substitutes 1000 S when there is no diffusion
            // conductance. The contact is per device, independent of nf.
            let contact = if diffusion > 0.0 { 0.0 } else { 1.0e-3 };
            contact + (variable + minimum) / width + diffusion
        };
        let terminal_drops = |x: [f64; 2],
                              shift: f64,
                              [source_junction, drain_junction]: [f64; 2]|
         -> Result<[f64; 2], Unsupported> {
            let (intrinsic_vds, intrinsic_vgs, external_vbs) =
                (x[1] - x[0], vgs - x[0], vbs - x[0]);
            let intrinsic_vbs =
                self.loaded_body_node(inst, intrinsic_vds, intrinsic_vgs, external_vbs, shift)?;
            let (d, g, b) = forward_biases(intrinsic_vds, intrinsic_vgs, intrinsic_vbs);
            let core = self.core_n::<false>(inst, d, g, b, None)?;
            let (at_source, at_drain) = if intrinsic_vds < 0.0 {
                (-core.id - core.isub, -core.id)
            } else {
                (core.id, core.id + core.isub)
            };
            let body = x[0] + intrinsic_vbs;
            Ok([
                resistance(x[0], body, p.rsw, p.rswmin, source_diffusion)
                    * (at_source + source_junction),
                -resistance(x[1], body, p.rdw, p.rdwmin, drain_diffusion)
                    * (at_drain - drain_junction),
            ])
        };
        let residual = |x: [f64; 2]| -> Result<[f64; 2], Unsupported> {
            let [source, drain] = terminal_drops(x, body_shift, currents)?;
            Ok([x[0] - source, x[1] - vds - drain])
        };
        let norm = |r: [f64; 2]| r[0].abs() + r[1].abs();
        let scale = 1.0 + vds.abs() + vgs.abs() + vbs.abs();
        let step = 1.0e-7 * scale;
        let tolerance = 1.0e-14 * scale;
        let mut x = load.map_or([0.0, vds], |(nodes, _, _)| [nodes.source, nodes.drain]);
        // Take the first loaded Newton step even below the stopping
        // tolerance: coupling to a much larger resistance can amplify a
        // tiny local drop. With a body shift the channel and external
        // resistances contribute to that first residual too.
        let mut added_residual = if let Some((nodes, currents, shift)) = load {
            let mut change = nodes.junction_drops(currents).map(|drop| -drop);
            if shift != 0.0 {
                let unloaded = terminal_drops(x, 0.0, [0.0; 2])?;
                let shifted = terminal_drops(x, shift, [0.0; 2])?;
                for i in 0..2 {
                    change[i] += unloaded[i] - shifted[i];
                }
            }
            Some(change)
        } else {
            None
        };
        let mut initial = residual(x);
        // Restart a resistive drain at the external source (zero intrinsic
        // Vds). With a fixed drain, move the source toward it only until the
        // field admits a Newton step. Keep the loaded solve at its own seed.
        while load.is_none() && matches!(initial, Err(REVERSED_OVERSHOOT_FIELD)) {
            let next = if external || drain_diffusion > 0.0 {
                [0.0; 2]
            } else {
                [0.5 * x[0] + 0.5 * vds, vds]
            };
            if x == next {
                break;
            }
            x = next;
            initial = residual(x);
        }
        let mut r = initial?;
        for _ in 0..50 {
            if added_residual.is_none() && norm(r) <= tolerance {
                let [source, drain] = x;
                let intrinsic_vbs = self.loaded_body_node(
                    inst,
                    drain - source,
                    vgs - source,
                    vbs - source,
                    body_shift,
                )?;
                // A body-dependent contact at a body lifted forward of the
                // source by more than a volt (the held decks lift it by at
                // most a tenth of a volt, the unheld case by volts) has a
                // second, collapsed root that the coupled Newton can reach
                // instead of the oracle's (`docs/bsim4.md`, the
                // substrate-resistance network): the point is not held, so
                // refuse it.
                if external
                    && p.prwb != 0.0
                    && (p.rsw != 0.0 || p.rdw != 0.0)
                    && self.has_body_network()
                    && intrinsic_vbs > 1.0
                {
                    return Err(Unsupported(
                        "a body-dependent external contact at a body lifted forward of the source",
                    ));
                }
                let body = source + intrinsic_vbs;
                let source_ohms = resistance(source, body, p.rsw, p.rswmin, source_diffusion);
                let drain_ohms = resistance(drain, body, p.rdw, p.rdwmin, drain_diffusion);
                return Ok(TerminalNodes {
                    source,
                    drain,
                    vbs: intrinsic_vbs,
                    source_ohms,
                    drain_ohms,
                });
            }
            let column = |node: usize| -> Result<[f64; 2], Unsupported> {
                let mut trial = x;
                trial[node] += step;
                let (sample, h) = match residual(trial) {
                    Err(REVERSED_OVERSHOOT_FIELD) => {
                        trial[node] = x[node] - step;
                        (residual(trial)?, -step)
                    }
                    result => (result?, step),
                };
                Ok([(sample[0] - r[0]) / h, (sample[1] - r[1]) / h])
            };
            let [source, drain] = [column(0)?, column(1)?];
            let j = [[source[0], drain[0]], [source[1], drain[1]]];
            let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
            if !det.is_finite() || det == 0.0 {
                return Err(Unsupported("a singular source/drain resistance"));
            }
            let [rs, rd] = added_residual.take().unwrap_or(r);
            let newton = [
                (j[1][1] * rs - j[0][1] * rd) / det,
                (j[0][0] * rd - j[1][0] * rs) / det,
            ];
            // Damped Newton: halve the step until the residual shrinks.
            let mut damping = 1.0;
            (x, r) = loop {
                let trial = [x[0] - damping * newton[0], x[1] - damping * newton[1]];
                match residual(trial) {
                    Ok(r_trial) if norm(r_trial) < norm(r) || norm(r_trial) <= tolerance => {
                        break (trial, r_trial)
                    }
                    _ if damping > 1.0e-4 => damping *= 0.5,
                    result => break (trial, result?),
                }
            };
        }
        Err(Unsupported(
            "source/drain resistances without a converged operating point",
        ))
    }

    /// The body bias seen by the model (2.5.8 to 2.5.10), the depletion
    /// width (2.4.5) and the characteristic length `lt` (2.4.4), for an
    /// n-channel device.
    fn body<const TRACK: bool>(&self, s: &Sized, vbs: f64) -> Body<TRACK> {
        let vbs = Tangent::new(vbs, 1.0);
        let p = &self.params;
        let delta1 = 0.001;
        const DEFAULT_MIN_VBC: f64 = -30.0;
        // `Vbc` is limited to -3..-30 V for a negative `k2`, the card's
        // with its stress shift, and is -30 V for a non-negative one. A
        // `vbm` below that limit takes its place, as the oracle applies
        // it (`docs/bsim4.md`).
        let vbc = if s.k2 < 0.0 {
            let t = 0.5 * s.k1 / s.k2;
            (0.9 * (s.phis - t * t)).clamp(DEFAULT_MIN_VBC, -3.0)
        } else {
            DEFAULT_MIN_VBC
        }
        .min(p.vbm);
        // Smooth the lower limit first, then the upper limit. Both steps
        // contribute at either sign of the applied body bias.
        let vbs_limited = if vbc >= DEFAULT_MIN_VBC {
            // Keep the rounding of the original form in the default range,
            // where it affects the residual of the loaded body solve.
            let lower = vbs - vbc - delta1;
            vbc + 0.5 * (lower + (lower * lower - 4.0 * delta1 * vbc).sqrt())
        } else {
            // Rationalize the square-root difference. Above the limit, start
            // from Vbs so a distant Vbc cannot round away the bias steps
            // used for the body conductance.
            let half_gap = 0.5 * vbs - 0.5 * vbc - 0.5 * delta1;
            let smoothing = -delta1 * vbc;
            let root = half_gap.hypot(Tangent::from(smoothing.sqrt()));
            if half_gap.value >= 0.0 {
                let correction = (0.5 * smoothing) / (0.5 * root + 0.5 * half_gap);
                vbs + (correction - delta1)
            } else {
                vbc + (0.5 * smoothing) / (0.5 * root - 0.5 * half_gap)
            }
        };
        let upper_limit = 0.95 * s.phis;
        let upper = upper_limit - vbs_limited - delta1;
        let vbs_eff =
            upper_limit - 0.5 * (upper + (upper * upper + 4.0 * delta1 * upper_limit).sqrt());

        self.at_effective_body_bias(s, vbs_eff)
    }

    fn at_effective_body_bias<const TRACK: bool>(
        &self,
        s: &Sized,
        vbs_eff: Tangent<TRACK>,
    ) -> Body<TRACK> {
        let p = &self.params;
        let ndep = p.ndep * 1.0e6;
        let xdep = (2.0 * ORACLE_EPS_SI * (s.phis - vbs_eff) / (ORACLE_CHARGE * ndep)).sqrt();
        let lt = (ORACLE_EPS_SI * xdep / self.coxe()).sqrt();
        Body { vbs_eff, xdep, lt }
    }

    /// The subthreshold swing factor (3.2.3) and what else the threshold
    /// and the gate overdrive need of it: the short-channel factor of the
    /// `cdsc` term and the slope the limit below 0.5 gives the sum.
    fn swing_factor<const TRACK: bool>(
        &self,
        s: &Sized,
        b: &Body<TRACK>,
        vds: f64,
    ) -> Swing<TRACK> {
        let p = &self.params;
        let coxe = self.coxe();
        let swing_length = b.lt * body_scale(p.dvt2 * b.vbs_eff);
        let factor = short_channel_factor(p.dvt1 * s.leff / swing_length);
        let cdsc = (p.cdsc + p.cdscd * vds + p.cdscb * b.vbs_eff) * factor;
        let cdep = ORACLE_EPS_SI / b.xdep;
        // Below 0.5 the oracle limits the swing factor with the function
        // that limits the body factor of `lt` (`docs/bsim4.md`).
        let raw_n = 1.0 + p.nfactor * cdep / coxe + (cdsc + p.cit) / coxe;
        let (n, limited_slope) = limited_below_half(raw_n.value);
        Swing {
            n: raw_n.chain(n, || limited_slope),
            factor,
            limited_slope,
        }
    }

    /// The threshold voltage of the equivalent n-channel device, (2.5.5)
    /// with the pocket-implant DITS term (2.3.3) and the temperature term
    /// (12.1.1).
    fn vth_n<const TRACK: bool>(
        &self,
        s: &Sized,
        b: &Body<TRACK>,
        vds: f64,
        swing: &Swing<TRACK>,
    ) -> Result<Threshold<TRACK>, Unsupported> {
        let p = &self.params;
        let toxe = p.toxe();
        let k1ox = s.k1 * toxe / p.toxm();
        let k2ox = s.k2 * toxe / p.toxm();
        let vbs_eff = b.vbs_eff;
        let phis_m_vbs = s.phis - vbs_eff;

        let lpeb = (1.0 + p.lpeb / s.leff).sqrt();
        let lpe0 = (1.0 + p.lpe0 / s.leff).sqrt();
        let mut vth = s.vth0 + (k1ox * phis_m_vbs.sqrt() - s.k1 * s.sqrt_phis) * lpeb
            - k2ox * vbs_eff
            + k1ox * (lpe0 - 1.0) * s.sqrt_phis
            + (p.k3 + p.k3b * vbs_eff) * (toxe / (s.weffp + p.w0)) * s.phis;
        // (2.4.7), (2.4.8), (2.5.3): short-channel and narrow-width effects.
        // Geometry scaling can leave a tiny positive length argument. Both
        // shifts use the finite length factor measured in threshold_length_limits.sp.
        let theta_scw = if p.dvt0w != 0.0 {
            let ltw = b.lt * body_scale(p.dvt2w * vbs_eff);
            p.dvt0w * short_channel_factor(p.dvt1w * s.weffp * s.leff / ltw)
        } else {
            Tangent::from(0.0)
        };
        let theta_sce = p.dvt0 * swing.factor;
        vth -= (theta_scw + theta_sce) * (s.vbi - s.phis);
        // (2.4.10), (2.4.11): DIBL, at the `eta0` the stress effect shifts.
        let eta = s.eta0 + p.etab * vbs_eff;
        // The oracle smooths small coefficients toward a positive floor,
        // including at zero and for negative coefficients.
        let eta = if eta.value < 1.0e-4 {
            5.0e-5 + 2.5e-9 / (1.5e-4 - eta)
        } else {
            eta
        };
        let theta_dibl =
            short_channel_factor(Tangent::<false>::from(p.dsub * s.leff / s.lt0)).value;
        let dibl_slope = -eta * theta_dibl;
        vth += dibl_slope * vds;
        // (2.3.3): the drain-induced threshold shift a pocket implant leaves
        // in a long channel, as the oracle forms it: without the square root
        // the page prints, so twice the shift printed there, and off at a
        // binned `dvtp0` at or below zero. The swing factor is that of
        // (3.2.3); its own drain dependence reaches the slope of the gate
        // overdrive, which adds it (`docs/bsim4.md`).
        let mut slope = dibl_slope.value;
        let mut pocket_log = 0.0;
        if p.dvtp0 > 0.0 {
            let exponential = (-p.dvtp1 * vds).exp();
            let pocket = p.dvtp0 * (1.0 + exponential) / s.leff;
            pocket_log = pocket.ln_1p();
            // At `tempmod` 2 and 3 the shift sits at the thermal voltage of
            // `tnom` (`pocket_dits_thermal_voltage`).
            let vt = self.pocket_dits_thermal_voltage();
            vth += swing.n * (vt * pocket_log);
            slope -=
                swing.n.value * vt * (p.dvtp0 * p.dvtp1 * exponential / s.leff) / (1.0 + pocket);
        }
        // (12.1): the temperature dependence.
        vth +=
            (p.kt1 + p.kt1l / s.leff + p.kt2 * vbs_eff) * (self.temp_k / (p.tnom + KELVIN) - 1.0);
        if !vth.value.is_finite() || !slope.is_finite() {
            return Err(Unsupported("a non-finite threshold voltage"));
        }
        Ok(Threshold {
            vth,
            dibl_factor: theta_dibl,
            drain_slope: slope,
            pocket_log,
        })
    }

    /// The poly-gate depletion of 1.2 when the card dopes the gate above
    /// `1e18 cm⁻³`, at the gate bias relative to one intrinsic terminal.
    ///
    /// (1.2.4) to (1.2.6) give `Vpoly = a (Vgvo - Vpoly)²` with `Vgvo =
    /// Vgs - Vfb - Φs` and `a = εox² / (2 q NGATE εsi Toxe²)`, for a
    /// positive `Vgvo`. The bandgap limit measured in `docs/bsim4.md`
    /// applies to this depletion before it is subtracted from the overdrive.
    fn poly_gate_drop(&self, s: &Sized, vgs: f64) -> f64 {
        let vgvo = vgs - s.vfb - s.phis;
        if self.params.ngate <= 1.0e18 || vgvo <= 0.0 {
            return 0.0;
        }

        let ngate = self.params.ngate * 1.0e6;
        let a = self.coxe().powi(2) / (2.0 * ORACLE_CHARGE * ngate * ORACLE_EPS_SI);
        let vox = 2.0 * vgvo / (1.0 + (1.0 + 4.0 * a * vgvo).sqrt());
        let depletion = a * vox * vox;

        // The smaller root of (depletion - drop)(bandgap - drop) = width · drop.
        // Rationalizing it preserves small drops near the onset of depletion.
        let bandgap = 1.12;
        let width = 0.05;
        let root = ((depletion - bandgap + width).powi(2) + 4.0 * width * bandgap).sqrt();
        2.0 * bandgap * depletion / (depletion + bandgap + width + root)
    }

    /// The gate overdrive of (3.1.6a), Vgs - Vth, less poly-gate depletion.
    fn gate_overdrive<const TRACK: bool>(
        &self,
        s: &Sized,
        vgs: f64,
        vth: Tangent<TRACK>,
    ) -> Tangent<TRACK> {
        vgs - vth - self.poly_gate_drop(s, vgs)
    }

    /// The operating point at the applied terminal voltages `vds`, `vgs`
    /// and `vbs` in volts, all relative to the external source, of a card
    /// of either polarity.
    ///
    /// The channel current is signed into the external drain and the
    /// conductances follow the oracle’s small-signal response to the applied
    /// voltages, including the `ud` and `vtl` conventions in `docs/bsim4.md`.
    /// An n-channel card conducts in forward operation at positive drain bias and a
    /// p-channel card at negative drain bias; the forward current is positive
    /// into the drain of the n-channel card and negative into that of the
    /// p-channel card, and the conductances are those of the equivalent
    /// n-channel device for both. With reverse bias, the oracle reports the
    /// current magnitude and the derivatives in voltages relative to the
    /// operating source; `docs/bsim4.md` gives the conversion.
    /// Impact-ionisation current is a magnitude in either direction of
    /// operation. Its carriers of the channel type reach the operating
    /// drain, so `isub` adds to the channel current of the equivalent
    /// n-channel device in forward operation. `isub` is returned as a
    /// magnitude: the signed external drain current of a forward p-channel
    /// card is `id - isub`, of a forward n-channel card `id + isub`.
    ///
    /// Where the exponential floor dominates the DIBL length factor
    /// (including zero `dsub`), only the threshold without a current-dependent
    /// bias solve is available.
    /// The current model requires `mobmod` 0, 1, 2 or 3, `tempmod` 0 to 3, `rdsmod`
    /// 0 or 1, finite `a1`, nonnegative `rdswmin`, `fprout`, `pdits` and `pditsl`, a
    /// positive `a2` and positive `pclm`. At `tempmod = 0` a nonzero `prt`
    /// adds `prt (T/Tnom - 1)` to each series resistance the card gives; at
    /// `tempmod = 1`, 2 or 3 it multiplies each by `1 + prt (T - Tnom)`; it
    /// changes nothing at the nominal temperature. On the 4.6 line the
    /// `ud` term follows the threshold at `mobmod` 0 to 2 and uses the
    /// high-k model's temperature-dependent exponent at 3. The CLM and
    /// SCBE length carries the card's `epsrox`, the fix of 4.6.3.
    /// Effective channel dimensions, junction width and depth, oxide
    /// thicknesses and gate permittivity must be positive. Saturation
    /// velocity must be positive at the operating temperature, as must
    /// low-field mobility after the pocket-implant and temperature
    /// adjustments. `docs/bsim4.md` lists the measured cards and their
    /// diagnostics.
    ///
    /// With external resistances (`rdsmod = 1`) or diffusion resistances
    /// (`rsh` with positive `nrs` or `nrd` squares, in ohms per device),
    /// the oracle reports the internal quantities and the conductances of
    /// the intrinsic device, behind the source and drain resistances, and
    /// `id` as the current through them; this evaluates that device at the
    /// voltages its resistances leave it. The channel current crosses both
    /// resistances and the substrate current the one at the operating
    /// drain. The junction current of a terminal crosses the resistance of
    /// that terminal too; it is not modelled, and a current that would move
    /// the intrinsic terminal appreciably is refused
    /// ([`Dc::check_terminal_junctions`]). The internal-node solve requires
    /// a positive finite `m`.
    ///
    /// With the substrate-resistance network (`rbodymod` 1 or 2, 8.3.2)
    /// the substrate current of one device lifts the intrinsic body by its
    /// drop across the network, `rbpb`, `rbsb + rbps` and `rbdb + rbpd` in
    /// parallel with `gbmin` across each resistance, and every quantity is
    /// that of the intrinsic device at the lifted body bias; the lift is
    /// solved for with the terminal resistances. On `rbodymod = 2`
    /// [`Dc::scalable_network`] forms the five resistances from the
    /// effective dimensions of the instance. A `rbodymod` the oracle has no
    /// network for is its 0, no network, as on a card; the network needs a
    /// finite resistance and a non-negative `gbmin`.
    /// Junction current crosses the body network and the resistance of its
    /// terminal. The DC core omits that current from the solve and returns
    /// `Unsupported` if it cannot bound the current, if the estimated drop
    /// exceeds `1e-4 V`, or if a smaller drop changes an observable more
    /// than half its relative tolerance.
    pub fn evaluate(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<OperatingPoint, Unsupported> {
        let dc = self.for_current(inst)?;
        let (d, g, b) = dc.intrinsic_biases(inst, vds, vgs, vbs)?;
        dc.biased(inst, d, g, b)
    }

    /// [`Dc::evaluate`] on the equivalent n-channel device at the biases
    /// `vds`, `vgs` and `vbs`, referred to the external source of the
    /// device it describes.
    fn biased(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<OperatingPoint, Unsupported> {
        let (d, g, b) = forward_biases(vds, vgs, vbs);
        let core = self.core_n::<false>(inst, d, g, b, None)?;
        let forward = frame_sign(vds) > 0.0;
        let sign = if forward { self.sign() } else { -self.sign() };
        // The conductances are taken in the applied terminal voltages, so
        // a p-channel card steps the other way in the equivalent device.
        let polarity = self.sign();

        // Central differences about this small-signal operating point. The wide
        // step suppresses roundoff in smooth regions, but the gate resistance
        // factor has a pole at `1 + prwg Vgsteff = 0` and the source/drain
        // swap sits at zero drain bias: a wide stencil there reports a jump
        // as a slope. So the narrow step, which stays on the local branch, is
        // taken whenever the two disagree beyond what its roundoff allows.
        const WIDE_STEP: f64 = 1.0e-5;
        const NARROW_STEP: f64 = 1.0e-8;
        let current_roundoff = |i: f64| 8.0 * f64::EPSILON * i.abs();
        let slope = |i0: f64, f: &dyn Fn(f64) -> Result<f64, Unsupported>| {
            // A positive field at the operating point can end inside either
            // stencil. Use the narrow difference there, one-sided if needed.
            let sample = |h| match f(h) {
                Err(REVERSED_OVERSHOOT_FIELD) => Ok(None),
                result => result.map(Some),
            };
            let (i_plus, i_minus) = match (sample(NARROW_STEP)?, sample(-NARROW_STEP)?) {
                (Some(plus), Some(minus)) => (plus, minus),
                (Some(plus), None) => return Ok((plus - i0) / NARROW_STEP),
                (None, Some(minus)) => return Ok((i0 - minus) / NARROW_STEP),
                (None, None) => return Err(REVERSED_OVERSHOOT_FIELD),
            };
            let narrow = (i_plus - i_minus) / (2.0 * NARROW_STEP);
            let (Some(up), Some(down)) = (sample(WIDE_STEP)?, sample(-WIDE_STEP)?) else {
                return Ok(narrow);
            };
            let wide = (up - down) / (2.0 * WIDE_STEP);
            let noise = current_roundoff(i0) / NARROW_STEP;
            if (wide - narrow).abs() <= 1.0e-3 * wide.abs() + noise {
                return Ok(wide);
            }
            // The narrow stencil must itself sit on one branch: its
            // one-sided slopes agree beyond the roundoff of the current.
            let fwd = (i_plus - i0) / NARROW_STEP;
            let bwd = (i0 - i_minus) / NARROW_STEP;
            if (fwd - bwd).abs() > 1.0e-3 * narrow.abs() + 4.0 * noise {
                // Where they do not, the response of the current may be a
                // part in 1e12 of it, as the body response of a device off
                // by the body effect, which the narrow stencil cannot
                // resolve. The wide stencil stands when it is uniform across
                // its own step: a branch inside it would leave its one-sided
                // slopes apart by the jump in the conductance.
                let wide_noise = current_roundoff(i0) / WIDE_STEP;
                let jump = ((up - i0) - (i0 - down)) / WIDE_STEP;
                if jump.abs() <= 1.0e-3 * wide.abs() + wide_noise {
                    return Ok(wide);
                }
                return Err(Unsupported(
                    "a conductance across a discontinuity of the current",
                ));
            }
            Ok(narrow)
        };
        let i0 = sign * core.id;
        let gm = slope(i0, &|h| {
            self.signed_biased(inst, vds, vgs + polarity * h, vbs, Some(&core))
        })?;
        let gmb = slope(i0, &|h| {
            self.signed_biased(inst, vds, vgs, vbs + polarity * h, Some(&core))
        })?;
        let gmb = if current_roundoff(i0) / WIDE_STEP > 1.0e-4 * gmb.abs() {
            // A sub-pS body response on mA currents can round away in the
            // stencil. Differentiate the same local equations at the bias.
            // The polarity of the current cancels that of the body voltage.
            let body_slope = self.core_n::<true>(inst, d, g, b, Some(&core))?.body_slope;
            if !body_slope.is_finite() {
                return Err(Unsupported("a non-finite body conductance"));
            }
            frame_sign(vds) * body_slope
        } else {
            gmb
        };
        let gds = match &core.source_limit {
            Some(limit) if d > WIDE_STEP => {
                // The stencil keeps the same operating source. For the
                // limiter Iout = (I^-6 + J^-6)^(-1/6), the partial slopes
                // are (Iout/I)^7 and (Iout/J)^7. This resolves the drain
                // response when nearby limited currents round together.
                let ids = core.id_before_velocity_limit;
                let ids_drain_slope = slope(ids, &|h| {
                    Ok(self
                        .core_n::<false>(inst, d + h, g, b, Some(&core))?
                        .id_before_velocity_limit)
                })?;
                let operating_gds = (core.id / ids).powi(7) * ids_drain_slope
                    + (core.id / limit.current).powi(7) * limit.drain_slope;
                if forward {
                    operating_gds
                } else {
                    // Moving the external drain also shifts the operating
                    // gate and body biases. gm and gmb already carry the
                    // reverse current sign in external-terminal coordinates.
                    operating_gds - (gm + gmb)
                }
            }
            _ => slope(i0, &|h| {
                self.signed_biased(inst, vds + polarity * h, vgs, vbs, Some(&core))
            })?,
        };
        Ok(OperatingPoint {
            vth: core.vth,
            vgsteff: core.vgsteff,
            vdsat: core.vdsat,
            vdseff: core.vdseff,
            id: inst.m * i0,
            isub: inst.m * core.isub,
            gm: inst.m * gm,
            gds: inst.m * gds,
            gmb: inst.m * gmb,
            abulk: core.abulk,
            ueff: core.ueff,
            leff: core.leff,
            weff: core.weff,
        })
    }

    /// The channel current into the external drain at the applied terminal
    /// voltages, with the sign convention and support limits of [`Dc::evaluate`].
    pub fn drain_current(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<f64, Unsupported> {
        let dc = self.for_current(inst)?;
        let (d, g, b) = dc.intrinsic_biases(inst, vds, vgs, vbs)?;
        Ok(inst.m * dc.signed_biased(inst, d, g, b, None)?)
    }

    /// The channel current into the drain side of the equivalent n-channel
    /// device at the biases `vds`, `vgs`, `vbs` referred to its external
    /// source: negative when the device conducts in reverse.
    fn signed_biased(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
        op: Option<&Core>,
    ) -> Result<f64, Unsupported> {
        let (d, g, b) = forward_biases(vds, vgs, vbs);
        Ok(self.sign() * frame_sign(vds) * self.core_n::<false>(inst, d, g, b, op)?.id)
    }

    /// Both the operating and reference overdrives use (3.1.6). The
    /// temperature factor scales only the card offset, before the
    /// length correction (`offset_scaling.sp`).
    fn overdrive_parameters(&self, s: &Sized) -> (f64, f64) {
        let p = &self.params;
        let m_star = 0.5 + p.minv.atan() / std::f64::consts::PI;
        let voff = p.voff * (1.0 + p.tvoff * self.temperature().delta) + p.voffl / s.leff;
        (m_star, voff)
    }

    /// The overdrive of (3.1.6) at the threshold with the body bias at
    /// zero: the numerator at `Vgs = Vth`, `n Vt ln 2`, over the
    /// denominator there, with the swing factor of (3.2.3) at zero body
    /// and drain bias, after the limit below 0.5. The `ud` term of the
    /// high-k model divides the overdrive by it
    /// (`docs/bsim4.md`, "The high-k mobility model").
    fn high_k_threshold_overdrive(&self, s: &Sized) -> f64 {
        let p = &self.params;
        let coxe = self.coxe();
        let factor = short_channel_factor(Tangent::<false>::from(p.dvt1 * s.leff / s.lt0)).value;
        let raw_n = 1.0 + p.nfactor * s.cdep0 / coxe + (p.cdsc * factor + p.cit) / coxe;
        let n = limited_below_half(raw_n).0;
        let (m_star, voff) = self.overdrive_parameters(s);
        let nvt = n * self.vt();
        // This exponential can saturate even in strong inversion at the
        // applied gate bias (m82 to m86 of mobility_ud_46.sp).
        let exp = bounded_exp(Tangent::<false>::from(voff / nvt)).value;
        nvt * std::f64::consts::LN_2 / (m_star + n * coxe / s.cdep0 * exp)
    }

    fn threshold_and_overdrive<const TRACK: bool>(
        &self,
        s: &Sized,
        b: &Body<TRACK>,
        vds: f64,
        vgs: f64,
        op: Option<&Core>,
    ) -> Result<GateOverdrive<TRACK>, Unsupported> {
        let p = &self.params;
        let coxe = self.coxe();
        let swing = self.swing_factor(s, b, vds);
        let threshold = self.vth_n(s, b, vds, &swing)?;
        // When the floor contributes at least half the denominator in
        // (2.4.11), Vth can move by 1e13 V per volt of drain bias. Even at
        // zero drain bias the oracle's conductance can differ from the
        // analytic slope beyond tolerance (refused/threshold_degenerate.sp).
        if threshold.dibl_factor * length_factor_floor() >= 0.5 {
            return Err(Unsupported(
                "current at the DIBL length-factor floor (dsub)",
            ));
        }
        let vth = threshold.vth;
        let n = swing.n;

        // (3.1.6a), (3.1.6b): the effective gate overdrive.
        let (m_star, voff) = self.overdrive_parameters(s);
        let nvt = n * self.vt();
        let overdrive = self.gate_overdrive(s, vgs, vth);
        let numerator_arg = m_star * overdrive / nvt;
        let (numerator, numerator_roundoff) =
            overdrive_numerator(numerator_arg, op.map(|op| op.numerator_roundoff));
        let denominator_arg = -((1.0 - m_star) * overdrive - voff) / nvt;
        let denominator_term = n * coxe / s.cdep0 * bounded_exp(denominator_arg);
        let denominator = m_star + denominator_term;
        let mut numerator_voltage = nvt * numerator;
        if TRACK && numerator_arg.value > 34.0 {
            // In strong inversion the factor n·Vt cancels exactly. Preserve
            // that cancellation in the derivative even when n has body slope.
            numerator_voltage.slope = m_star * overdrive.slope + numerator_roundoff * nvt.slope;
        }
        let voltage = numerator_voltage / denominator;
        let mut drain_slope = 0.0;
        if p.vtl != 0.0 && op.is_none() {
            // Differentiate at fixed gate and body bias. Poly depletion
            // then stays fixed, and Vds enters through Vth and the swing factor.
            let n_drain_relative =
                p.cdscd * swing.factor.value / coxe * swing.limited_slope / n.value;
            // The pocket shift follows the drain dependence of the swing
            // factor too.
            let vth_drain_slope =
                threshold.drain_slope + nvt.value * n_drain_relative * threshold.pocket_log;
            let numerator_drain_slope = match numerator_arg.value {
                x if x > 34.0 => -m_star * vth_drain_slope,
                x if x < -34.0 => nvt.value * n_drain_relative * numerator.value,
                x => {
                    let arg_drain = -m_star * vth_drain_slope / nvt.value - x * n_drain_relative;
                    nvt.value
                        * (n_drain_relative * numerator.value + arg_drain / (1.0 + (-x).exp()))
                }
            };
            let denominator_exp_drain = if (-700.0..=34.0).contains(&denominator_arg.value) {
                (1.0 - m_star) * vth_drain_slope / nvt.value
                    - denominator_arg.value * n_drain_relative
            } else {
                0.0
            };
            let denominator_drain_slope =
                denominator_term.value * (n_drain_relative + denominator_exp_drain);
            drain_slope = (numerator_drain_slope - voltage.value * denominator_drain_slope)
                / denominator.value;
        }
        Ok(GateOverdrive {
            vth,
            voltage,
            drain_slope,
            numerator_roundoff,
        })
    }

    /// The DC core of the equivalent n-channel device in forward operation
    /// (`vds` at or above zero). `id` is the current into the drain, `isub`
    /// the substrate current of impact ionisation, both positive.
    fn core_n<const TRACK: bool>(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
        op: Option<&Core>,
    ) -> Result<Core, Unsupported> {
        let p = &self.params;
        let s = self.size(inst)?;
        let b = self.body::<TRACK>(&s, vbs);
        let vt = self.vt();
        // Low-field mobility including temperature (12.2.1), the same at
        // both `tempmod` values, and the length-dependent pocket-implant
        // factor (5.2.7). The instance's `mulu0` scales the `u0` of the
        // card after its geometry scaling.
        let u0 = p.u0
            * inst.mulu0
            * self.temperature().ratio.powf(p.ute)
            * (1.0 - p.up * (-s.leff / p.lp).exp());
        if !u0.is_finite() || u0 <= 0.0 {
            return Err(Unsupported(
                "low-field mobility u0 at the temperature of evaluation outside the positive finite range",
            ));
        }
        let phis_m_vbs = s.phis - b.vbs_eff;

        // (12.2.2) to (12.2.5) and (12.3.1) at `tempmod = 0`, (12.2.7) to
        // (12.2.10) and (12.3.2) at `tempmod = 1`: the temperature mapping.
        let [uat, ubt, uct, udt] = self.mobility_coefficients_at_temperature();
        let vsat = self.saturation_velocity_at_temperature() * self.stress_velocity(inst)?;

        let overdrive = self.threshold_and_overdrive(&s, &b, vds, vgs, op)?;
        let vth = overdrive.vth;
        let vgsteff = overdrive.voltage;
        let epsox = p.epsrox * ORACLE_EPS0;
        let coxe = self.coxe();

        // (3.1.3) to (3.1.5): the channel charge and the charge thickness.
        // The oracle's thickness is `1.9 nm / (1 + T^0.7)`, with `T` the
        // field of (3.1.5) in MV/cm; `docs/bsim4.md` records the probes.
        let toxe = p.toxe();
        let toxm = p.toxm();
        let k1ox = s.k1 * toxe / toxm;
        let k2ox = s.k2 * toxe / toxm;
        // The flat-band term of the charge thickness (3.1.5) and of the
        // effective field of `mobmod` 2 (5.2.6) and of the high-k model of
        // `mobmod` 3 ((5.13) of the 4.6 manual), floored at zero as the
        // oracle forms it: four units in the first, `C0` in the other two.
        let flat_band = (s.vth0 - s.vfb - s.phis).max(0.0);
        let offset = 4.0 * flat_band;
        let toxp = p.toxp();
        let field = (vgsteff + offset) / (2.0 * toxp) * 1.0e-8;
        let xdc = 1.9e-9 / (1.0 + field.powf(0.7));
        let coxeff = 1.0 / (toxp / epsox + xdc / ORACLE_EPS_SI);
        let overdrive_field = vgsteff + self.universal_c0() * flat_band;
        let universal_field = overdrive_field / toxe;
        // The field of the high-k model is the same overdrive over `6 Toxe`
        // in V/m, counted in MV/cm (`mobility_high_k.sp`).
        let high_k_field = overdrive_field / (6.0e8 * toxe);

        // (1.3.2a): the width of one finger at this bias.
        let weff = s.weffp - 2.0 * (p.dwg * vgsteff + p.dwb * (phis_m_vbs.sqrt() - s.sqrt_phis));
        // The oracle keeps the width positive below 20 nm.
        let weff = if weff.value < 2.0e-8 {
            2.0e-8 * (4.0e-8 - weff) / (6.0e-8 - 2.0 * weff)
        } else {
            weff
        };

        // (5.1.1), (5.1.2): the bulk charge factor, as the oracle forms it.
        let r = s.leff / (s.leff + 2.0 * (p.xj * b.xdep).sqrt());
        let f_doping = (1.0 + p.lpeb / s.leff).sqrt() * k1ox / (2.0 * phis_m_vbs.sqrt()) + k2ox
            - p.k3b * s.phis * toxe / (s.weffp + p.w0);
        // The oracle scales the length term by `A0` and adds the width term
        // outside it; `docs/bsim4.md` records the probe.
        let abulk =
            1.0 + f_doping * (p.a0 * r * (1.0 - p.ags * vgsteff * r * r) + p.b0 / (s.weffp + p.b1));
        // The oracle floors the factor smoothly near zero; `docs/bsim4.md`
        // records the probe. Without it `vdsat` diverges for a small factor.
        let abulk = if abulk.value < 0.1 {
            (0.2 - abulk) / (3.0 - 20.0 * abulk)
        } else {
            abulk
        };
        // The body-bias multiplier acts after the floor, so the product can
        // sit below 0.1. The oracle limits the reciprocal of `1 + keta Vbseff`
        // below -0.9.
        let abulk = abulk / limited_one_plus(p.keta * b.vbs_eff);

        // (5.2.4), (5.2.7): the mobility. With `mobmod = 1` the oracle
        // scales the two vertical-field terms by `1 + uc Vbseff`, `uc` in
        // 1/V, and leaves the `ud` term outside the factor; the manual's
        // (5.2.5) is not what it computes (`docs/bsim4.md`). With
        // `mobmod = 2` the degradation is `(ua + uc Vbseff) Eeff^eu`
        // (5.2.6), with `Eeff` in V/m and no `ub` term, and on `mobmod = 3`,
        // the high-k model of the 4.6 line, the same with `Eeff` in MV/cm
        // over `6 Toxe`: each is the universal card's whose `ua` and `uc`
        // are scaled by `(1e-8 / 6)^eu` (`mobility_high_k.sp`).
        let field_arg = (vgsteff + 2.0 * vth) / toxe;
        let vertical = match p.mobmod {
            1 => (uat * field_arg + ubt * field_arg * field_arg) * (1.0 + uct * b.vbs_eff),
            2 => (uat + uct * b.vbs_eff) * universal_field.powf(p.eu),
            3 => (uat + uct * b.vbs_eff) * high_k_field.powf(p.eu),
            _ => (uat + uct * b.vbs_eff) * field_arg + ubt * field_arg * field_arg,
        };
        // The ud term is independent of the vertical-field terms. See
        // docs/bsim4.md and mobility_ud_46.sp for the release differences.
        let ud_term = match (p.release, p.mobmod) {
            (Release::Bsim45, 2) => Tangent::from(0.0),
            (Release::Bsim45, _) => {
                // Only the numerator retains the operating-point threshold
                // in the 4.5 small-signal response.
                let fixed = op.map_or(vth.value, |op| op.vth);
                udt * (fixed * toxe / (vgsteff + 2.0 * vth)).powi(2)
            }
            (Release::Bsim46, 3) => {
                // (5.13) with a prefactor of 2. The exponent follows the
                // same power law at every tempmod, after geometry scaling.
                let factor = 2.0 / (1.0 + vgsteff / self.high_k_threshold_overdrive(&s));
                udt * factor.powf(p.ucs)
            }
            (Release::Bsim46, _) => {
                // Both thresholds follow bias. Only the denominator uses
                // the magnitude smoothed over 10 mV.
                let magnitude = (vth * vth + 1.0e-4).sqrt();
                udt * (vth * toxe / (vgsteff + 2.0 * magnitude)).powi(2)
            }
        };
        let degradation = vertical + ud_term;
        // The oracle limits the denominator below `1 + T = 0.2`.
        let denominator = if degradation.value >= -0.8 {
            1.0 + degradation
        } else {
            (0.6 + degradation) / (7.0 + 10.0 * degradation)
        };
        // The stress effect leaves the mobility unchanged in the oracle.
        let ueff = u0 / denominator;
        let esat = 2.0 * vsat / ueff;
        let esatl = esat * s.leff;

        // (5.3.1), (5.3.2): the source/drain resistance. The reciprocal gate
        // factor and the body term of `prwb` are summed, and the sum is
        // floored smoothly at zero, so a negative `1 + prwg Vgsteff` leaves
        // a small positive resistance; at `prwg = prwb = 0` it is 1.002494.
        // The minimum `rdswmin` is added per junction width outside that
        // floor and the gate and body factors (`resistance_minimum.sp`).
        // With `rdsmod = 1` the oracle leaves `rdsw` and `rdswmin` out of
        // the current and puts `rsw` and `rdw` outside the device
        // (`external_resistance.sp`).
        let rds = if p.rdsmod == 1 {
            Tangent::from(0.0)
        } else {
            let t = 1.0 / (1.0 + p.prwg * vgsteff) + p.prwb * (phis_m_vbs.sqrt() - s.sqrt_phis);
            let smoothed = 0.5 * (t + (t * t + 0.01).sqrt());
            let junction_width = (1.0e6 * s.weffcj).powf(p.wr);
            (if p.rdsw == 0.0 {
                Tangent::from(0.0)
            } else {
                p.rdsw / junction_width * smoothed
            }) + p.rdswmin / junction_width
        };

        // (5.6.2): Vdsat is the smaller root of a V² - linear V + constant.
        // The oracle's coefficients carry Abulk on every term of `a`.
        let lambda = nonsaturation_coefficient(p, vgsteff);
        let v2 = vgsteff + 2.0 * vt;
        let vbsat = v2 / abulk;
        let k = rds * weff * coxe * vsat;
        let a = abulk * (abulk * k + 1.0 / lambda - 1.0);
        let linear = v2 * (2.0 / lambda - 1.0) + abulk * esatl + 3.0 * abulk * v2 * k;
        let constant = v2 * esatl + 2.0 * v2 * v2 * k;
        // Rationalize the smaller root so it tends to constant / linear as `a` vanishes.
        let discriminant = linear * linear - 4.0 * a * constant;
        let vdsat = 2.0 * constant / (linear + discriminant.sqrt());
        if discriminant.value < 0.0 || !vdsat.value.is_finite() || vdsat.value <= 0.0 {
            return Err(Unsupported("a saturation voltage without a positive root"));
        }

        // (5.6.3): rationalize the subtraction to reach zero at Vds = 0.
        let t0 = vdsat - vds - p.delta;
        let root = (t0 * t0 + 4.0 * p.delta * vdsat).sqrt();
        let vdseff = 2.0 * vdsat * vds / (vdsat + vds + p.delta + root);

        // (5.9.1) to (5.9.3): velocity overshoot, as the oracle forms it
        // (`docs/bsim4.md`). Vdsat and Vdseff above are those of the plain
        // field. `Esat Leff` is then scaled by `1 + lambda / (Leff ueff)
        // (T² - 1) / (T² + 1)`, `T = (Vds - Vdseff) / (Esat litl) + 1`, and
        // the channel conductance (5.4.4), the `pvag` factor and the Early
        // voltage at saturation (5.8.4) take the scaled field. The CLM
        // length `Leff + Vdsat / Esat` (5.7.5) takes it on the 4.6 line; on
        // the 4.5 line it keeps the plain field, and the oracle's
        // small-signal slopes of it are those of the scaled one. The card's
        // own `lambda` switches the term (`Params::scaled_for_dc`), and the
        // scaled coefficient acts with either sign.
        // (5.7.5), (5.7.14) and (5.9.3): `litl = sqrt(3 TOXE XJ)`, the
        // permittivity ratio 11.7 / 3.9 under the radical on the 4.5 line.
        // The fix of 4.6.3 carries the card's dielectric in it on the 4.6
        // line, `sqrt(3 (3.9 / epsrox) TOXE XJ)`, so a 4.6 card with another
        // `epsrox` has another length, in the CLM, in SCBE and in the
        // velocity overshoot alike (`docs/bsim4.md`).
        let litl = if p.release == Release::Bsim46 {
            (3.0 * 3.9 / p.epsrox * toxe * p.xj).sqrt()
        } else {
            (3.0 * toxe * p.xj).sqrt()
        };
        let overshoot = if p.lambda_ != 0.0 {
            let t = (vds - vdseff) / (esat * litl) + 1.0;
            let t2 = t * t;
            let factor = 1.0 + p.lambda_ / (s.leff * ueff) * (t2 - 1.0) / (t2 + 1.0);
            if !factor.value.is_finite() || factor.value <= 0.0 {
                return Err(REVERSED_OVERSHOOT_FIELD);
            }
            factor
        } else {
            Tangent::from(1.0)
        };
        let esat_ov = esat * overshoot;
        let esatl_ov = esatl * overshoot;
        let overshoot_field = esat_ov - esat;
        let esat_clm = if p.release == Release::Bsim46 {
            esat_ov
        } else if let Some(op) = op {
            esat_ov - op.overshoot_field
        } else {
            esat
        };

        // (5.4.4), (5.4.5): retain the per-finger conductance at zero bias.
        let qch0 = coxeff * vgsteff;
        let gch = weff / s.leff * ueff * qch0 * (1.0 - vdseff / (2.0 * vbsat))
            / (1.0 + vdseff / esatl_ov);
        // From a negative resistance of half the channel resistance on, the CLM
        // factor `1 + Rds gch / (1 + Rds gch)` of (5.7.5) is not positive and
        // leaves no current to report; the oracle prints `nan` there.
        if rds.value < 0.0 && 1.0 + 2.0 * rds.value * gch.value <= 0.0 {
            return Err(Unsupported(
                "a negative source/drain resistance of half the channel resistance or more",
            ));
        }
        // The series resistance and the CLM factor see one finger.
        let finger_conductance = gch / (1.0 + rds * gch);
        let idso = inst.nf.max(1.0) * finger_conductance * vdseff;

        // (5.7.5) to (5.7.7): channel-length modulation. The CLM and SCBE
        // length is `litl`, above.
        let pvag_term = limited_one_plus(p.pvag * vgsteff / esatl_ov);
        // (5.7.6): the pocket-implant factor, as the oracle forms it with the
        // square root of `Leff` in metres (`docs/bsim4.md`).
        let pocket = 1.0 / (1.0 + p.fprout * s.leff.sqrt() / (vgsteff + 2.0 * vt));
        let cclm =
            pocket * pvag_term * (1.0 + rds * finger_conductance) * (s.leff + vdsat / esat_clm)
                / (p.pclm * litl);
        // (5.8.4): the Early voltage at saturation uses the same lambda
        // and includes the drop across the series resistance of one finger.
        // It takes either sign: a negative lambda, or one above 2 without
        // a resistance, turns its denominator, and the oracle solves the
        // point with the Early voltage of that sign, lowering the current
        // as the drain rises, wherever the operand of the channel-length
        // modulation below is positive (`nonsaturation_negative.sp`). An
        // infinite one, lambda at 2 exactly without a resistance, leaves
        // the oracle without an operating point at every bias.
        let rds_vsat_coxw = rds * vsat * coxe * weff;
        let vasat =
            (esatl_ov + vdsat + 2.0 * rds_vsat_coxw * vgsteff * (1.0 - vdsat / (2.0 * vbsat)))
                / (2.0 / lambda - 1.0 + rds_vsat_coxw * abulk);
        if !vasat.value.is_finite() {
            return Err(Unsupported(
                "a non-saturation coefficient (a2) whose saturation Early voltage is not finite",
            ));
        }

        // (5.7.9), (5.7.10): DIBL output conductance.
        let theta_rout = p.pdiblc1
            * short_channel_factor(Tangent::<false>::from(p.drout * s.leff / s.lt0)).value
            + p.pdiblc2;
        let vadibl = if theta_rout > 0.0 {
            v2 / (theta_rout * dibl_body_scale(p.pdiblcb * b.vbs_eff))
                * (1.0 - abulk * vdsat / (abulk * vdsat + v2))
                * pvag_term
        } else {
            Tangent::from(f64::INFINITY)
        };

        // (5.7.15): the Early voltage of DITS, the drain-induced threshold
        // shift a pocket implant leaves in a long channel: `F_rout / pdits`
        // times `1 + (1 + pditsl Leff) exp(pditsd Vds)`, with the pocket
        // factor of (5.7.6) and the forward drain bias in volts. A zero
        // `pdits` switches the term off, as the oracle does.
        let vadits = if p.pdits > 0.0 {
            pocket / p.pdits * (1.0 + (1.0 + p.pditsl * s.leff) * (p.pditsd * vds).exp())
        } else {
            Tangent::from(f64::INFINITY)
        };

        let over = vds - vdseff;
        // (5.7.14): 1/Vascbe = Pscbe2 · exp(-Pscbe1 · litl / (Vds - Vdseff)) / Leff.
        // The oracle flushes the exponential where its argument passes -34.
        let scbe = if p.pscbe2 > 0.0 && over.value > 0.0 && p.pscbe1 * litl < 34.0 * over.value {
            let term = over * p.pscbe2 / s.leff * (-(p.pscbe1 * litl) / over).exp();
            if !term.value.is_finite() {
                return Err(Unsupported(
                    "a non-finite SCBE output conductance (pscbe1, pscbe2)",
                ));
            }
            term
        } else {
            Tangent::from(0.0)
        };

        // (5.8.1): the channel current with logarithmic CLM, linear DIBL
        // and DIBL-like DITS. Under an Early voltage of either sign the
        // oracle has an operating point as long as the operand of the
        // logarithm is positive and prints `nan` where it is not: at zero
        // and just below (`aborted/a2_zero.sp`, `aborted/a2_negative.sp`),
        // where the Early voltage is small and negative.
        let clm_operand = 1.0 + (cclm * over / vasat).value;
        if clm_operand.is_nan() || clm_operand <= 0.0 {
            return Err(Unsupported(
                "a non-saturation coefficient (a2) whose Early voltage leaves the channel-length modulation without a positive operand",
            ));
        }
        let clm = (cclm * over / vasat).ln_1p() / cclm;
        let ids_before_scbe = idso * (1.0 + clm) * (1.0 + over / vadibl) * (1.0 + over / vadits);
        // (6.1.1): impact ionisation.
        let alpha = self.impact_ionisation_coefficient(s.leff);
        // The oracle gives no substrate current for a non-positive `alpha`
        // or `beta0`, including the omitted `beta0`.
        let isub = if alpha > 0.0 && p.beta0 > 0.0 && over.value > 0.0 {
            ids_before_scbe * alpha * over * (-p.beta0 / over).exp()
        } else {
            Tangent::from(0.0)
        };
        let ids = ids_before_scbe * (1.0 + scbe);

        // (5.9.4)–(5.9.7): the source-end velocity limit acts on channel
        // current after impact ionisation. The oracle uses a sixth power
        // for positive adjusted velocity and leaves the current unlimited
        // when the adjusted velocity is negative.
        let charge_width = coxeff * weff;
        let velocity = if p.vtl != 0.0 {
            let backscatter = 1.0 / (p.xn + p.lc.max(0.0) / s.leff);
            let velocity = p.vtl * (1.0 - backscatter) / (1.0 + backscatter);
            if !velocity.is_finite() || velocity == 0.0 {
                return Err(Unsupported(
                    "a zero or non-finite backscattering-adjusted source-end velocity",
                ));
            }
            velocity
        } else {
            0.0
        };
        let (id, source_limit) = if velocity > 0.0 && ids.value > 0.0 {
            // The reported small-signal limit holds W*Coxeff fixed and uses
            // the derivative of Vgsteff with respect to effective body bias.
            let limit_overdrive = match op {
                Some(op) if TRACK || vbs != op.vbs => {
                    let body = self
                        .at_effective_body_bias(&s, Tangent::new(op.vbs_eff + (vbs - op.vbs), 1.0));
                    self.threshold_and_overdrive(&s, &body, vds, vgs, Some(op))?
                        .voltage
                }
                _ => vgsteff,
            };
            let limit = velocity
                * op.map_or(charge_width.value, |op| op.charge_width)
                * limit_overdrive
                * inst.nf.max(1.0);
            if !limit.value.is_finite() || limit.value <= 0.0 {
                return Err(Unsupported(
                    "a non-positive or non-finite source-end current limit",
                ));
            }
            // Use a ratio of at most one to keep the sixth power bounded.
            let (low, high) = if ids.value <= limit.value {
                (ids, limit)
            } else {
                (limit, ids)
            };
            let id = low / (1.0 + (low / high).powi(6)).powf(1.0 / 6.0);
            let source_limit = SourceLimit {
                current: limit.value,
                drain_slope: limit.value * (overdrive.drain_slope / limit_overdrive.value),
            };
            (id, Some(source_limit))
        } else {
            (ids, None)
        };

        Ok(Core {
            vbs,
            vbs_eff: b.vbs_eff.value,
            charge_width: charge_width.value,
            numerator_roundoff: overdrive.numerator_roundoff,
            vth: vth.value,
            vgsteff: vgsteff.value,
            abulk: abulk.value,
            ueff: ueff.value,
            vdsat: vdsat.value,
            vdseff: vdseff.value,
            id: id.value,
            id_before_velocity_limit: ids.value,
            body_slope: id.slope,
            source_limit,
            isub: isub.value,
            leff: s.leff,
            weff: weff.value,
            overshoot_field: overshoot_field.value,
        })
    }

    fn impact_ionisation_coefficient(&self, leff: f64) -> f64 {
        (self.params.alpha0 + self.params.alpha1 * leff) / leff
    }
}

/// Gate-dependent λ in (5.6.2) and (5.8.4). The two quadratics and their
/// smoothing constant are measured on `nonsaturation_gate.sp` (docs/bsim4.md).
/// The `a2` limits of a checked card apply where `Dc::for_current` has
/// confirmed the parameter check at the evaluated geometry. Elsewhere the
/// card's value is taken as the oracle takes it: a negative `a2` makes λ
/// negative and its Early voltage with it (`nonsaturation_negative.sp`).
fn nonsaturation_coefficient<const TRACK: bool>(
    p: &Params,
    vgsteff: Tangent<TRACK>,
) -> Tangent<TRACK> {
    const SMOOTHING: f64 = 1e-4;
    let mut a2 = p.a2;
    if p.paramchk == 1 {
        if a2 > 1.0 {
            // The upper check also clears a1. The lower check retains it.
            return Tangent::from(1.0);
        }
        a2 = a2.clamp(0.01, 1.0);
    }
    if p.a1 == 0.0 || (p.a1 > 0.0 && a2 == 1.0) {
        return Tangent::from(a2);
    }
    let shift = p.a1 * vgsteff;
    let raw = a2 + shift;
    if p.a1 < 0.0 {
        // λ (λ - raw) = smoothing (a2 - λ): the root next to zero of
        // λ² - x λ = a2 smoothing, x = raw - smoothing, with either sign. At
        // a positive a2 it is the positive root, which tends to zero beyond
        // the zero of the linear expression. A negative a2 gives both roots
        // the sign of x and leaves none real between its two zeros, where
        // the oracle prints `nan` (`nonsaturation_negative.sp`).
        let x = raw - SMOOTHING;
        let magnitude = (x * x + 4.0 * SMOOTHING * a2).sqrt();
        return if x.value < 0.0 {
            2.0 * SMOOTHING * a2 / (magnitude - x)
        } else {
            0.5 * (magnitude + x)
        };
    }
    // (λ - raw) (λ - 1) = smoothing (λ - a2), smaller root, of either sign
    // at a negative a2.
    // Rationalize the root to preserve a small λ near zero overdrive.
    let root = (1.0 - raw + SMOOTHING).hypot(2.0 * (SMOOTHING * shift).sqrt());
    (raw + SMOOTHING * a2) / (0.5 * (1.0 + raw + SMOOTHING + root))
}

/// Smooth the positive part of a value. The conjugate form retains the
/// small positive limit without cancellation on the negative side.
fn smooth_positive<const TRACK: bool>(value: Tangent<TRACK>, smoothing: f64) -> Tangent<TRACK> {
    let magnitude = value.hypot(Tangent::from(smoothing));
    if value.value < 0.0 {
        0.5 * smoothing * smoothing / (magnitude - value)
    } else {
        0.5 * (magnitude + value)
    }
}

/// Voltages relative to the operating source of the equivalent n-channel
/// device. A negative drain bias swaps the source and drain.
fn forward_biases(vds: f64, vgs: f64, vbs: f64) -> (f64, f64, f64) {
    if vds < 0.0 {
        (-vds, vgs - vds, vbs - vds)
    } else {
        (vds, vgs, vbs)
    }
}

/// The factor that turns the current into the operating drain of the
/// equivalent n-channel device into the current into its external drain:
/// positive in forward operation and negative in reverse operation.
fn frame_sign(vds: f64) -> f64 {
    if vds < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Smooth positive continuation of `1 + t` for the KETA and PVAG factors.
/// The value and slope match at `t = -0.9` (see the probes in `docs/bsim4.md`).
fn limited_one_plus<const TRACK: bool>(t: Tangent<TRACK>) -> Tangent<TRACK> {
    if t.value >= -0.9 {
        1.0 + t
    } else {
        (0.8 + t) / (17.0 + 20.0 * t)
    }
}

/// Additive floor in the denominator of (2.4.5) and (2.4.11).
fn length_factor_floor() -> f64 {
    2.0 * (-34.0_f64).exp()
}

/// The length factor 1 / (2 (cosh(x) - 1)) with the oracle's exponential
/// floor. The expm1 form resolves small arguments without cancellation.
fn short_channel_factor<const TRACK: bool>(x: Tangent<TRACK>) -> Tangent<TRACK> {
    let magnitude = x.value.abs();
    let exponent = if magnitude <= 34.0 {
        x.chain(-magnitude, || -x.value.signum())
    } else {
        Tangent::from(-34.0)
    };
    let exp_neg = exponent.exp();
    let delta = exponent.exp_m1();
    exp_neg / (delta * delta + length_factor_floor() * exp_neg)
}

/// The result of the n-channel core. Channel and substrate currents include
/// the fingers of one device and are scaled by `m` at the API boundary.
struct Core {
    vbs: f64,
    vbs_eff: f64,
    charge_width: f64,
    numerator_roundoff: f64,
    vth: f64,
    vgsteff: f64,
    abulk: f64,
    ueff: f64,
    vdsat: f64,
    vdseff: f64,
    id: f64,
    id_before_velocity_limit: f64,
    /// The channel-current derivative in the forward body voltage, when tracked.
    body_slope: f64,
    source_limit: Option<SourceLimit>,
    isub: f64,
    leff: f64,
    weff: f64,
    /// What velocity overshoot adds to `Esat` at this point, in V/m; zero
    /// without it. The small-signal CLM length of the 4.5 line is taken
    /// about it.
    overshoot_field: f64,
}

struct GateOverdrive<const TRACK: bool> {
    vth: Tangent<TRACK>,
    voltage: Tangent<TRACK>,
    drain_slope: f64,
    numerator_roundoff: f64,
}

/// The subthreshold swing factor (3.2.3): its sum, the short-channel
/// factor of its `cdsc` term and the slope of the limit below 0.5.
struct Swing<const TRACK: bool> {
    n: Tangent<TRACK>,
    factor: Tangent<TRACK>,
    limited_slope: f64,
}

/// The threshold of the equivalent n-channel device, its drain slope at
/// the fixed swing factor, and the logarithm of the pocket-implant DITS
/// term (2.3.3), zero when the term is off.
struct Threshold<const TRACK: bool> {
    vth: Tangent<TRACK>,
    dibl_factor: f64,
    drain_slope: f64,
    pocket_log: f64,
}

struct SourceLimit {
    current: f64,
    drain_slope: f64,
}

/// The normalized gate-overdrive numerator and the rounding of the sum
/// with 1. The stencil holds that rounding at the operating point for a
/// smooth small-signal slope.
fn overdrive_numerator<const TRACK: bool>(
    x: Tangent<TRACK>,
    roundoff_at_op: Option<f64>,
) -> (Tangent<TRACK>, f64) {
    if x.value > 34.0 {
        let roundoff = roundoff_at_op.unwrap_or(0.0);
        return (x + roundoff, roundoff);
    }
    let exp = if x.value < -34.0 {
        Tangent::from((-34.0_f64).exp())
    } else {
        x.exp()
    };
    let smooth = exp.ln_1p();
    let roundoff = roundoff_at_op.unwrap_or_else(|| (1.0 + exp.value).ln() - smooth.value);
    (smooth + roundoff, roundoff)
}

/// The gate-overdrive denominator exponential, which saturates above 34.
fn bounded_exp<const TRACK: bool>(x: Tangent<TRACK>) -> Tangent<TRACK> {
    if x.value < -700.0 {
        Tangent::from(0.0)
    } else if x.value > 34.0 {
        Tangent::from(34.0_f64.exp())
    } else {
        x.exp()
    }
}

/// The body-bias factor `1 + T` of `lt` and `ltw`, limited as the manual
/// limits it below `T = -0.5`.
fn body_scale<const TRACK: bool>(t: Tangent<TRACK>) -> Tangent<TRACK> {
    let (value, slope) = limited_below_half(1.0 + t.value);
    t.chain(value, || slope)
}

/// A factor limited below 0.5 as `(3x - 2) / (8x - 5)`: the value and its
/// derivative with respect to `x`. The limit is continuous with slope 1
/// at 0.5 and approaches 3/8 from above as `x` decreases.
fn limited_below_half(x: f64) -> (f64, f64) {
    if x >= 0.5 {
        (x, 1.0)
    } else {
        let denominator = 8.0 * x - 5.0;
        (
            (3.0 * x - 2.0) / denominator,
            1.0 / (denominator * denominator),
        )
    }
}

/// The body factor `1 + t` of the DIBL output term, which the oracle floors
/// smoothly below 0.1 rather than at the length helper's -0.5.
fn dibl_body_scale<const TRACK: bool>(t: Tangent<TRACK>) -> Tangent<TRACK> {
    let x = 1.0 + t;
    if x.value >= 0.1 {
        x
    } else {
        (0.2 - x) / (3.0 - 20.0 * x)
    }
}

/// Silicon bandgap in eV at `t` kelvin (12.7.4).
fn silicon_bandgap(t: f64) -> f64 {
    1.16 - 7.02e-4 * t.powi(2) / (t + 1108.0)
}

/// The intrinsic carrier concentration of silicon at `t` kelvin, in m⁻³
/// (12.7.3, 12.7.4).
fn intrinsic(t: f64, vt: f64) -> f64 {
    let eg = silicon_bandgap(t);
    1.45e16 * (t / 300.15).powf(1.5) * (21.5565981 - eg / (2.0 * vt)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(extra: &[(&str, f64)]) -> Dc {
        let mut p = Params::with_polarity(Polarity::Nmos);
        for (n, v) in [("vth0", 0.3), ("k1", 0.275), ("k2", 0.0), ("toxe", 4e-9)] {
            p.set(n, v);
        }
        for (n, v) in extra {
            p.set(n, *v);
        }
        Dc::new(p, Polarity::Nmos, 27.0)
    }

    fn vth(dc: &Dc, l: f64, vds: f64, vbs: f64) -> Result<f64, Unsupported> {
        let inst = Instance {
            l,
            ..Instance::default()
        };
        dc.vth(&inst, vds, 1.5, vbs)
    }

    #[test]
    fn what_the_oracle_decks_do_not_reach_is_refused() {
        let inst = Instance::default();
        let dc = card(&[]);
        assert!(dc.vth(&inst, 1.0, 1.0, 0.0).is_ok());
        // dvt1 = dvt1w = 0 with dvt0 = dvt0w = 0 is a number, not a NaN.
        let z = card(&[("dvt0", 0.0), ("dvt1", 0.0), ("dvt0w", 0.0), ("dvt1w", 0.0)]);
        assert!(z.vth(&inst, 1.0, 1.0, 0.0).unwrap().is_finite());
    }

    /// A card that omits `k1`, `k2` or `vth0` takes the value the oracle
    /// gives it, and the geometry terms of an omitted coefficient move
    /// nothing (`threshold_omitted.sp`). ngspice-47 on 10 µm by 10 µm
    /// devices at `Vds = 1 mV` and `Vgs = 1.5 V`, from `Vbs = 0` to
    /// `-8 V` and at `+0.5 V`, on the base card of that deck.
    #[test]
    fn omitted_k1_k2_and_vth0_follow_the_oracle() {
        let wide = Instance {
            l: 1.0e-5,
            ..Instance::default()
        };
        let base = [
            ("toxe", 4e-9),
            ("lpe0", 0.0),
            ("k3", 0.0),
            ("dvt0", 0.0),
            ("eta0", 0.0),
        ];
        let card = |polarity: Polarity, extra: &[(&str, f64)]| {
            let mut p = Params::with_polarity(polarity);
            for (n, v) in base {
                p.set(n, v);
            }
            for (n, v) in extra {
                assert!(p.set(n, *v), "{n}");
            }
            Dc::new(p, polarity, 27.0)
        };
        let held = |dc: &Dc, want: [f64; 5]| {
            for (vbs, want) in [0.0, -0.25, -1.0, -8.0, 0.5].into_iter().zip(want) {
                let got = dc.vth(&wide, 1.0e-3, 1.5, vbs).unwrap();
                assert!(
                    (got / want - 1.0).abs() < 1e-12,
                    "{vbs} V: {got} against {want}"
                );
            }
        };
        // `vth0` from the flat-band voltage: `vfb + Φs + k1 sqrt(Φs)`.
        held(
            &card(Polarity::Nmos, &[("vfb", -0.9), ("k1", 0.275), ("k2", 0.3)]),
            [
                0.1701697143992152,
                0.2804813888002863,
                0.5918526468922513,
                3.137308480016902,
                -0.0722312165068392,
            ],
        );
        // `k1` omitted: 0.53 V^½, and `lk1` does not move the default.
        held(
            &card(Polarity::Nmos, &[("vth0", 0.3), ("k2", 0.3)]),
            [
                0.3,
                0.4431250366868732,
                0.8346820351483331,
                3.793385692914583,
                -0.0285782939285446,
            ],
        );
        held(
            &card(Polarity::Nmos, &[("vth0", 0.3), ("k2", 0.3), ("lk1", 0.1)]),
            [
                0.3,
                0.4431250366868732,
                0.8346820351483331,
                3.793385692914583,
                -0.0285782939285446,
            ],
        );
        // `k2` omitted: -0.0186 V, and `lk2` does not move the default.
        held(
            &card(Polarity::Nmos, &[("vth0", 0.3), ("k1", 0.275)]),
            [
                0.3,
                0.3307416269932846,
                0.4032728657559396,
                0.7187449067946795,
                0.2163304307721823,
            ],
        );
        held(
            &card(
                Polarity::Nmos,
                &[("vth0", 0.3), ("k1", 0.275), ("lk2", 0.01)],
            ),
            [
                0.3,
                0.3307416269932846,
                0.4032728657559396,
                0.7187449067946795,
                0.2163304307721823,
            ],
        );
        // Both omitted: the pair (2.2.8) to (2.2.12) derive, which
        // saturates the body effect at the default `vbm` of -3 V.
        held(
            &card(Polarity::Nmos, &[("vth0", 0.3)]),
            [
                0.3,
                0.3433863310191259,
                0.4370976364501065,
                0.6421543897569607,
                0.1721256201871743,
            ],
        );
        // The derivation reads the geometry terms of its inputs: at 1 µm,
        // `lvbm = -37` is the `vbm = -40 V` of the explicit card.
        let short = Instance::default();
        let moved = card(
            Polarity::Nmos,
            &[("vth0", 0.3), ("vbm", -3.0), ("lvbm", -37.0)],
        );
        for (vbs, want) in [
            (-0.25, 0.325513132411585),
            (-1.0, 0.387408895475474),
            (-8.0, 0.6962612898025666),
            (0.5, 0.2324852351776181),
        ] {
            let got = moved.vth(&short, 1.0e-3, 1.5, vbs).unwrap();
            assert!(
                (got / want - 1.0).abs() < 1e-12,
                "{vbs} V: {got} against {want}"
            );
        }
        // A card that omits `vfb` together with `vth0` has the flat-band
        // voltage at -1 V, on either release line.
        for extra in [
            &[("k1", 0.275), ("k2", 0.3)][..],
            &[("version", 4.6), ("k1", 0.275), ("k2", 0.3)][..],
        ] {
            held(
                &card(Polarity::Nmos, extra),
                [
                    0.0701697143992152,
                    0.1804813888002863,
                    0.4918526468922513,
                    3.037308480016902,
                    -0.1722312165068392,
                ],
            );
        }
        // A p-channel card omits `vth0` to the negated value: at the
        // mirrored biases the oracle prints the digits of the n-channel
        // card for it and for the card that writes `vth0 = -0.170169714399215`.
        let omitted = card(Polarity::Pmos, &[("vfb", -0.9), ("k1", 0.275), ("k2", 0.3)]);
        let written = card(
            Polarity::Pmos,
            &[
                ("vth0", -0.170169714399215),
                ("vfb", -0.9),
                ("k1", 0.275),
                ("k2", 0.3),
            ],
        );
        for (vbs, want) in [(0.0, 0.1701697143992152), (-1.0, 0.5918526468922513)].into_iter() {
            let got = omitted.vth(&wide, -1.0e-3, -1.5, -vbs).unwrap();
            assert!(
                (got / want - 1.0).abs() < 1e-12,
                "{vbs} V: {got} against {want}"
            );
            let twin = written.vth(&wide, -1.0e-3, -1.5, -vbs).unwrap();
            assert!(
                (twin / want - 1.0).abs() < 1e-12,
                "{vbs} V: {twin} against {want}"
            );
        }
        // The oracle fails the operating point where the derivation
        // divides by zero; the core names the card.
        let reason = Unsupported("vbm at or above zero on a card that omits k1 and k2");
        for vbm in [0.0, 0.4] {
            let dc = card(Polarity::Nmos, &[("vth0", 0.3), ("vbm", vbm)]);
            assert_eq!(dc.vth(&wide, 1.0, 1.5, 0.0), Err(reason.clone()));
            assert_eq!(dc.evaluate(&wide, 1.0, 1.5, 0.0), Err(reason.clone()));
            assert_eq!(dc.drain_current(&wide, 1.0, 1.5, 0.0), Err(reason.clone()));
        }
    }

    /// `delvto` adds to the signed `vth0` (2.5.5). A given `vfb` shifts
    /// by `+delvto` for NMOS and `-delvto` for PMOS. An omitted `vfb`
    /// follows from the shifted `vth0`. Poly-gate depletion (1.2.4)
    /// uses the shifted `vfb`. The shifts cancel in the difference used
    /// by charge thickness (3.1.3 to 3.1.5). See the oracle probes in
    /// `docs/bsim4.md`.
    #[test]
    fn delvto_shifts_the_threshold_and_the_flat_band_together() {
        let inst = Instance::default();
        let shifted = Instance {
            delvto: 0.01,
            ..inst.clone()
        };
        for (vds, vgs, vbs) in [(1.0, 1.5, 0.0), (0.05, 0.4, -1.5)] {
            let moved = card(&[]).vth(&shifted, vds, vgs, vbs).unwrap();
            let plain = card(&[]).vth(&inst, vds, vgs, vbs).unwrap();
            assert!((moved - plain - 0.01).abs() < 1e-12);
        }
        // On a p-channel card the shift is added to its negative `vth0`,
        // so the magnitude the oracle reports falls.
        let pmos = |delvto: f64| {
            let mut params = Params::with_polarity(Polarity::Pmos);
            for (n, v) in [("vth0", -0.3), ("k1", 0.275), ("k2", 0.0), ("toxe", 4e-9)] {
                params.set(n, v);
            }
            let instance = Instance {
                delvto,
                ..Instance::default()
            };
            Dc::new(params, Polarity::Pmos, 27.0)
                .vth(&instance, -1.0, -1.5, 0.0)
                .unwrap()
        };
        assert!((pmos(0.01) - (pmos(0.0) - 0.01)).abs() < 1e-12);
        // For NMOS with `vfb` given, the equivalent card has
        // `vth0 + delvto` and `vfb + delvto`, preserving their difference.
        let at = |dc: &Dc, inst: &Instance| dc.evaluate(inst, 3.0, 3.0, 0.0).unwrap().id;
        let moved = at(&card(&[("vfb", -0.9)]), &shifted);
        let same = at(&card(&[("vth0", 0.31), ("vfb", -0.89)]), &inst);
        let other = at(&card(&[("vth0", 0.31), ("vfb", -0.9)]), &inst);
        assert!((moved - same).abs() < 1e-15);
        assert!((moved - other).abs() > 1e-6 * moved.abs());
        // The poly-gate depletion reads the moved `vfb`: the same identity
        // holds with the gate doped, where `vfb` moves the current alone.
        let doped = [("vfb", -0.9), ("ngate", 5.0e18)];
        let moved = at(&card(&doped), &shifted);
        let same = at(
            &card(&[("vth0", 0.31), ("vfb", -0.89), ("ngate", 5.0e18)]),
            &inst,
        );
        let other = at(&card(&[("vth0", 0.31), doped[0], doped[1]]), &inst);
        assert!((moved - same).abs() < 1e-15);
        assert!((moved - other).abs() > 1e-6 * moved.abs());
        // An omitted `vfb` follows from the shifted `vth0` of the card, so
        // there the shifted instance is the card with `vth0 + delvto`.
        let moved = at(&card(&[]), &shifted);
        let same = at(&card(&[("vth0", 0.31)]), &inst);
        assert!((moved - same).abs() < 1e-15);
    }

    /// `mulu0` as the oracle applies it: a multiplier on the `u0` of the
    /// card after its geometry scaling. A multiplier that leaves the
    /// mobility non-positive is refused, as a non-positive `u0` on the card
    /// is.
    #[test]
    fn mulu0_scales_the_mobility_of_the_card() {
        let inst = Instance::default();
        let scaled = Instance {
            mulu0: 1.1,
            ..inst.clone()
        };
        let u0 = card(&[]).params.u0;
        let at = |dc: &Dc, inst: &Instance| dc.evaluate(inst, 1.0, 1.5, -1.0).unwrap().id;
        let moved = at(&card(&[]), &scaled);
        let same = at(&card(&[("u0", u0 * 1.1)]), &inst);
        assert!((moved - same).abs() < 1e-14 * moved.abs());
        // The scaling comes after the geometry terms of `u0`.
        let geometry = [("lu0", 1.0e-9), ("wu0", 1.0e-8)];
        let moved = at(&card(&geometry), &scaled);
        let same = at(
            &card(&[("u0", u0 * 1.1), ("lu0", 1.1e-9), ("wu0", 1.1e-8)]),
            &inst,
        );
        let other = at(&card(&[("u0", u0 * 1.1), geometry[0], geometry[1]]), &inst);
        assert!((moved - same).abs() < 1e-14 * moved.abs());
        assert!((moved - other).abs() > 1e-9 * moved.abs());
        for mulu0 in [0.0, -1.0] {
            let zeroed = Instance {
                mulu0,
                ..inst.clone()
            };
            assert_eq!(
                card(&[]).evaluate(&zeroed, 1.0, 1.5, 0.0),
                Err(Unsupported(
                    "low-field mobility u0 at the temperature of evaluation outside the positive finite range"
                ))
            );
        }
    }

    /// The oracle's BSIM4 reads `dtemp` on an instance and it moves no
    /// operating-point quantity (`docs/bsim4.md`).
    #[test]
    fn dtemp_moves_nothing() {
        let inst = Instance::default();
        let raised = Instance {
            dtemp: 300.0,
            ..inst.clone()
        };
        let dc = card(&[]);
        assert_eq!(dc.vth(&raised, 1.0, 1.5, 0.0), dc.vth(&inst, 1.0, 1.5, 0.0));
        assert_eq!(
            dc.evaluate(&raised, 1.0, 1.5, 0.0),
            dc.evaluate(&inst, 1.0, 1.5, 0.0)
        );
        assert_eq!(
            dc.drain_current(&raised, 1.0, 1.5, 0.0),
            dc.drain_current(&inst, 1.0, 1.5, 0.0)
        );
    }

    /// The pocket-implant DITS shift (2.3.3) as the oracle forms it: the
    /// swing factor times the thermal voltage times
    /// `ln(1 + dvtp0 (1 + exp(-dvtp1 Vds)) / Leff)`, with no square root
    /// and off at a binned `dvtp0` at or below zero. The shifts are the
    /// oracle's, between the card with the term and the same card without
    /// (`docs/bsim4.md`).
    #[test]
    fn the_pocket_dits_shift_is_the_oracle_s_logarithm() {
        let inst = Instance::default();
        let short = Instance {
            l: 0.15e-6,
            ..inst.clone()
        };
        let long = Instance {
            l: 10e-6,
            ..inst.clone()
        };
        let plain = card(&[]);
        let (base, base_short, base_long) = (
            plain.vth(&inst, 1.0, 1.0, 0.0).unwrap(),
            plain.vth(&short, 1.0, 1.0, -1.0).unwrap(),
            plain.vth(&long, 1.0, 1.0, -1.0).unwrap(),
        );
        let mut shifts = Vec::new();
        for (terms, instance, vbs, reference, want) in [
            (
                &[("dvtp0", 1e-7)][..],
                &inst,
                0.0,
                base,
                5.431655233597399e-3,
            ),
            (
                &[("dvtp0", 1e-7)][..],
                &short,
                -1.0,
                base_short,
                2.4252753385573478e-2,
            ),
            (
                &[("dvtp0", 1e-7), ("dvtp1", 1.0)][..],
                &inst,
                0.0,
                base,
                3.819485557854607e-3,
            ),
            (
                &[("dvtp0", 1e-7), ("dvtp1", 1.0)][..],
                &long,
                -1.0,
                base_long,
                3.8722663014312264e-4,
            ),
        ] {
            let got = card(terms).vth(instance, 1.0, 1.0, vbs).unwrap() - reference;
            assert!((got - want).abs() <= 1e-9 * want, "{got} vs {want}");
            shifts.push(got);
        }
        // The length term scales `dvtp0` by the effective length in
        // micrometres, `1e-7 + 2e-7 / 1` here, so the shift is the first
        // one times the ratio of the two logarithms.
        let scaled = card(&[("dvtp0", 1e-7), ("ldvtp0", 2e-7)])
            .vth(&inst, 1.0, 1.0, 0.0)
            .unwrap()
            - base;
        let want = shifts[0] * 1.6f64.ln() / 1.2f64.ln();
        assert!((scaled - want).abs() <= 1e-9 * want, "{scaled} vs {want}");
        // A binned `dvtp0` at or below zero leaves the term off.
        for terms in [
            (&[("dvtp0", -1e-7)][..]),
            (&[("dvtp0", 1e-7), ("ldvtp0", -1e-7)][..]),
            (&[("dvtp0", 1e-7), ("ldvtp0", -2e-7)][..]),
        ] {
            assert_eq!(card(terms).vth(&inst, 1.0, 1.0, 0.0).unwrap(), base);
        }
    }

    /// The card's final electrical thickness sets the gate capacitance,
    /// while its initial thickness sets the default extraction thickness.
    #[test]
    fn oxide_defaults_are_independent_of_card_order() {
        let mut p = Params::default();
        p.set("dtox", 0.5e-9);
        assert_eq!((p.toxe(), p.toxp(), p.toxm()), (3e-9, 3e-9, 3e-9));
        p.set("toxp", 4e-9);
        let mut reversed = Params::default();
        reversed.set("toxp", 4e-9);
        reversed.set("dtox", 0.5e-9);
        assert_eq!(p, reversed);
        let derived = Dc::new(p.clone(), Polarity::Nmos, 27.0);
        assert_eq!(p.toxm(), 3e-9);
        let mut control = Params::default();
        control.set("toxe", 4e-9 + 0.5e-9);
        control.set("toxp", 4e-9);
        assert_eq!(
            derived.coxe(),
            Dc::new(control, Polarity::Nmos, 27.0).coxe()
        );
        p.set("toxe", 5e-9);
        assert_eq!((p.toxe(), p.toxp(), p.toxm()), (5e-9, 4e-9, 5e-9));
        p.set("toxm", 0.0);
        assert_eq!(p.toxm(), 0.0);
    }

    #[test]
    fn invalid_oxide_thicknesses_are_refused_before_evaluating_the_threshold() {
        for (key, value, parameter) in [
            ("toxm", 0.0, "toxm"),
            ("toxm", -1e-9, "toxm"),
            ("toxm", f64::NAN, "toxm"),
            ("dtox", -4e-9, "toxe"),
            ("dtox", -5e-9, "toxe"),
            ("dtox", f64::INFINITY, "toxe"),
        ] {
            let mut p = Params::default();
            p.set("toxp", 4e-9);
            p.set(key, value);
            let dc = Dc::new(p, Polarity::Nmos, 27.0);
            let inst = Instance::default();
            for error in [
                dc.vth(&inst, 1.0, 1.0, 0.0).unwrap_err(),
                dc.drain_current(&inst, 1.0, 1.0, 0.0).unwrap_err(),
                dc.evaluate(&inst, 1.0, 1.0, 0.0).unwrap_err(),
            ] {
                assert!(error.0.contains(parameter), "{key} = {value}: {error}");
            }
        }
    }

    #[test]
    fn finite_thresholds_at_zero_drain_bias_and_with_negative_coefficients() {
        // The finite length factor multiplies zero at Vds = 0.
        assert_eq!(
            vth(&card(&[("dsub", 0.0)]), 1e-6, 0.0, 0.0).unwrap(),
            vth(&card(&[]), 1e-6, 0.0, 0.0).unwrap()
        );
        // A negative narrow-width coefficient and a negative short-channel
        // one are held to the oracle (`pinned_sky130_nfet_01v8.sp` and
        // `threshold_negative_dvt0.sp`).
        assert!(vth(&card(&[("dvt0w", -1.0)]), 0.15e-6, 1.5, 0.0).is_ok());
        // With only toxp given, use the initial 3 nm for extraction.
        let mut p = Params::default();
        for (n, v) in [("vth0", 0.3), ("k1", 0.275), ("k2", 0.0), ("toxp", 6e-9)] {
            p.set(n, v);
        }
        let derived = Dc::new(p.clone(), Polarity::Nmos, 27.0);
        p.set("toxe", 6e-9);
        p.set("toxm", 3e-9);
        let explicit = Dc::new(p, Polarity::Nmos, 27.0);
        let inst = Instance::default();
        assert_eq!(
            derived.vth(&inst, 1.0, 1.0, 0.0).unwrap(),
            explicit.vth(&inst, 1.0, 1.0, 0.0).unwrap()
        );
        // A negative k2 moves its limiter with vbm (`body_limit_vbm.sp`).
        assert!(vth(&card(&[("k2", -0.1), ("vbm", -8.0)]), 1e-6, 1.5, -6.0).is_ok());
        assert!(vth(&card(&[("k2", -0.1)]), 1e-6, 1.5, -6.0).is_ok());
    }

    /// A `vbm` below the limit of (2.5.9) takes its place at every entry
    /// point. ngspice-47 at `Vds = 1 V`, `Vgs = 1.5 V`, `Vbs = -6 V` on
    /// the base card with `k2 = -0.1`: `vth = 0.3302489727640176 V` and
    /// `id = 2.066943410323035e-3 A` at the default `vbm`, and
    /// `vth = 0.2109719160398507 V` and `id = 2.491100127635636e-3 A`
    /// at `vbm = -8 V`.
    #[test]
    fn a_lower_vbm_takes_the_place_of_the_body_limit() {
        let inst = Instance::default();
        let default = card(&[("k2", -0.1)])
            .evaluate(&inst, 1.0, 1.5, -6.0)
            .unwrap();
        assert!(
            (default.vth - 0.3302489727640176).abs() < 1e-15,
            "{}",
            default.vth
        );
        assert!(
            (default.id / 2.066943410323035e-3 - 1.0).abs() < 1e-12,
            "{}",
            default.id
        );
        let moved = card(&[("k2", -0.1), ("vbm", -8.0)]);
        let op = moved.evaluate(&inst, 1.0, 1.5, -6.0).unwrap();
        assert!((op.vth - 0.2109719160398507).abs() < 1e-15, "{}", op.vth);
        assert!(
            (op.id / 2.491100127635636e-3 - 1.0).abs() < 1e-12,
            "{}",
            op.id
        );
        assert_eq!(moved.vth(&inst, 1.0, 1.5, -6.0), Ok(op.vth));
        assert_eq!(moved.drain_current(&inst, 1.0, 1.5, -6.0), Ok(op.id));
    }

    /// A negative short-channel coefficient is (2.4.3) and (2.4.7) as
    /// written, which raises the threshold at a short length, and a `dvt1`
    /// at exactly zero with `dvt0` active puts the length factor of (2.4.5)
    /// at its exponential floor. ngspice-47 prints both
    /// (`threshold_negative_dvt0.sp` and `threshold_length_floor.sp`).
    #[test]
    fn a_negative_dvt0_and_a_zero_dvt1_hold_the_oracle_digits() {
        // The cards of the decks: the pocket, narrow-width and DIBL terms off.
        let off = [("lpe0", 0.0), ("k3", 0.0), ("eta0", 0.0), ("keta", 0.0)];
        let mut zero = vec![("dvt0", -2.2), ("dvt2", 0.0)];
        zero.extend(off);
        assert_eq!(
            vth(&card(&zero), 0.15e-6, 1.5, 0.0).unwrap(),
            3.362112349806456e-01
        );
        assert_eq!(
            vth(&card(&zero), 0.3e-6, 1.5, 0.0).unwrap(),
            3.023677249512319e-01
        );
        assert!(vth(&card(&zero), 0.15e-6, 1.5, -2.0).is_ok());
        let mut flat = vec![("dvt0", 2.2), ("dvt1", 0.0), ("dvt2", 0.0)];
        flat.extend(off);
        let floor = card(&flat)
            .vth(
                &Instance {
                    l: 0.15e-6,
                    ..Instance::default()
                },
                1.5,
                1.5,
                0.0,
            )
            .unwrap();
        let want = -1.19334369780996e+14;
        assert!(
            (floor - want).abs() <= 1e-9 * want.abs(),
            "{floor} vs {want}"
        );
    }

    #[test]
    fn zero_scaled_dsub_is_held_only_without_a_current_solve() {
        let inst = Instance::default();
        let dc = card(&[("dsub", 0.5), ("ldsub", -0.5)]);
        let direct = card(&[("dsub", 0.0)]);
        assert_eq!(
            dc.vth(&inst, 0.1, 1.5, 0.0).unwrap(),
            direct.vth(&inst, 0.1, 1.5, 0.0).unwrap()
        );
        let reason = Unsupported("current at the DIBL length-factor floor (dsub)");
        assert_eq!(dc.evaluate(&inst, 0.1, 1.5, 0.0), Err(reason.clone()));
        assert_eq!(dc.drain_current(&inst, 0.1, 1.5, 0.0), Err(reason.clone()));
        for selector in ["rbodymod", "rdsmod"] {
            let mut network = dc.clone();
            network.params.set(selector, 1.0);
            assert_eq!(network.vth(&inst, 0.1, 1.5, 0.0), Err(reason.clone()));
        }
    }

    #[test]
    fn every_entry_point_checks_the_effective_threshold_parameters() {
        let inst = Instance::default();
        for (terms, parameter) in [
            (&[("dsub", 0.5), ("ldsub", -0.6)], "dsub"),
            (&[("dvt1w", 5.3e6), ("ldvt1w", -6.0e6)], "dvt1w"),
            (&[("nsub", 6.0e16), ("lnsub", -6.0e16)], "nsub"),
            (&[("nsub", 6.0e16), ("lnsub", -1.0e17)], "nsub"),
        ] {
            let dc = card(terms);
            let errors = [
                dc.vth(&inst, 0.1, 1.5, 0.0).unwrap_err(),
                dc.drain_current(&inst, 0.1, 1.5, 0.0).unwrap_err(),
                dc.evaluate(&inst, 0.1, 1.5, 0.0).unwrap_err(),
            ];
            assert!(errors.iter().all(|e| e.0.contains(parameter)), "{errors:?}");
        }
    }

    #[test]
    fn invalid_effective_doping_and_pocket_lengths_are_refused() {
        let short = Instance::default();
        let long = Instance {
            l: 4.0e-6,
            ..short.clone()
        };
        for (terms, parameter) in [
            (&[("ndep", 1.0e17), ("lndep", -2.0e17)][..], "ndep"),
            (&[("ndep", 1.0e17), ("wndep", -2.0e18)], "ndep"),
            (&[("ndep", 1.0e17), ("pndep", -2.0e18)], "ndep"),
            (&[("nsd", 1.0e20), ("lnsd", -2.0e20)], "nsd"),
            (&[("lphin", -2.0)], "surface potential"),
            (&[("llpe0", -2.0e-6)], "lpe0"),
            (&[("llpeb", -2.0e-6)], "lpeb"),
        ] {
            let dc = card(terms);
            let errors = [
                dc.vth(&short, 0.1, 1.5, 0.0).unwrap_err(),
                dc.drain_current(&short, 0.1, 1.5, 0.0).unwrap_err(),
                dc.evaluate(&short, 0.1, 1.5, 0.0).unwrap_err(),
            ];
            assert!(errors.iter().all(|e| e.0.contains(parameter)), "{errors:?}");
        }
        let dc = card(&[("ndep", 1.0e17), ("lndep", -2.0e17), ("llpeb", -2.0e-6)]);
        assert!(dc.vth(&long, 0.1, 1.5, 0.0).unwrap().is_finite());
    }

    /// The geometry terms of `ud`, `ud1` and `prt` reach the current and
    /// those of `dvt0w`, `dvt1w` and `dvt2w` the threshold as for every
    /// other parameter: the card with the term is the card that writes the
    /// sum (`geometry_scaling_residual.sp`). `nsub` and `xt` move nothing on
    /// a card that gives `k1`, `k2` and `vth0`.
    #[test]
    fn residual_geometry_terms_scale_like_every_other_parameter() {
        let inst = Instance::default();
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * b.abs().max(1e-300);
        let at = |temp: f64, terms: &[(&str, f64)]| {
            let mut p = Params::with_polarity(Polarity::Nmos);
            for (n, v) in [("vth0", 0.3), ("k1", 0.275), ("k2", 0.0), ("toxe", 4e-9)] {
                p.set(n, v);
            }
            for (n, v) in terms {
                assert!(p.set(n, *v), "{n}");
            }
            Dc::new(p, Polarity::Nmos, temp)
        };
        let dibl = [("eta0", 0.08), ("dsub", 0.1)];
        let bias = (0.1, 1.5, -1.0);
        let plain = at(27.0, &dibl).vth(&inst, 0.1, 1.5, 0.0).unwrap();
        for (term, value) in [("lud", 3.0e16), ("wud", 3.0e17), ("pud", 3.0e17)] {
            let mut terms = dibl.to_vec();
            terms.extend([("ud", 3.0e15), (term, value)]);
            let with = at(27.0, &terms);
            let mut sum = dibl.to_vec();
            sum.extend([("ud", 3.3e16)]);
            let written = at(27.0, &sum);
            let a = with.evaluate(&inst, bias.0, bias.1, bias.2).unwrap();
            let b = written.evaluate(&inst, bias.0, bias.1, bias.2).unwrap();
            assert!(near(a.id, b.id) && near(a.gmb, b.gmb), "{term}");
            assert_eq!(with.vth(&inst, 0.1, 1.5, 0.0).unwrap(), plain);
        }
        let resistance = [
            ("eta0", 0.08),
            ("dsub", 0.1),
            ("rdsw", 200.0),
            ("rdswmin", 100.0),
            ("vsat", 8.0e4),
            ("tnom", 25.0),
        ];
        for temp in [125.0, -40.0] {
            let mut terms = dibl.to_vec();
            terms.extend([("ud", 3.0e16), ("ud1", 1.0e15), ("lud1", 1.0e16)]);
            let mut sum = dibl.to_vec();
            sum.extend([("ud", 3.0e16), ("ud1", 1.1e16)]);
            let a = at(temp, &terms).evaluate(&inst, 0.1, 1.5, -1.0).unwrap();
            let b = at(temp, &sum).evaluate(&inst, 0.1, 1.5, -1.0).unwrap();
            assert!(near(a.id, b.id), "ud1 at {temp}");

            let mut terms = resistance.to_vec();
            terms.extend([
                ("prt", 0.0),
                ("lprt", 20.0),
                ("wprt", 200.0),
                ("pprt", 400.0),
            ]);
            let mut sum = resistance.to_vec();
            sum.extend([("prt", 80.0)]);
            let a = at(temp, &terms).evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
            let b = at(temp, &sum).evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
            assert!(near(a.id, b.id) && near(a.vdsat, b.vdsat), "prt at {temp}");
        }
        let narrow = Instance {
            w: 0.15e-6,
            l: 0.1e-6,
            ..Instance::default()
        };
        let short_narrow = [
            ("k3", 80.0),
            ("dvt0", 2.2),
            ("dvt0w", 1.0),
            ("dvt1w", 5.3e6),
            ("dvt2w", -0.032),
        ];
        let base = at(27.0, &short_narrow)
            .vth(&narrow, 0.05, 1.5, -1.0)
            .unwrap();
        for (term, value, parameter, sum) in [
            ("ldvt0w", 2.0, "dvt0w", 21.0),
            ("ldvt1w", 1.0e7, "dvt1w", 1.053e8),
            ("ldvt2w", 0.05, "dvt2w", 0.468),
            ("wdvt0w", 0.8, "dvt0w", 6.33333333333),
            ("pdvt0w", 0.6, "dvt0w", 41.0),
        ] {
            let mut terms = short_narrow.to_vec();
            terms.extend([(term, value)]);
            let mut sum_terms = short_narrow.to_vec();
            sum_terms.extend([(parameter, sum)]);
            let a = at(27.0, &terms).vth(&narrow, 0.05, 1.5, -1.0).unwrap();
            let b = at(27.0, &sum_terms).vth(&narrow, 0.05, 1.5, -1.0).unwrap();
            assert!(near(a, b), "{term}: {a} {b}");
            assert!((a - base).abs() > 1e-3 * base.abs(), "{term} is inert");
        }
        for (term, value) in [
            ("lnsub", 1.0e17),
            ("wnsub", 1.0e18),
            ("pnsub", 1.0e18),
            ("lxt", 1.0e-7),
            ("wxt", 1.0e-7),
            ("pxt", 1.0e-7),
        ] {
            let mut terms = short_narrow.to_vec();
            terms.extend([(term, value)]);
            assert_eq!(
                at(27.0, &terms).vth(&narrow, 0.05, 1.5, -1.0).unwrap(),
                base,
                "{term}"
            );
        }
    }

    #[test]
    fn dsub_omitted_follows_drout() {
        let by_drout = card(&[("eta0", 0.08), ("drout", 0.25)]);
        let by_dsub = card(&[("eta0", 0.08), ("dsub", 0.25)]);
        let a = vth(&by_drout, 0.15e-6, 1.5, 0.0).unwrap();
        let b = vth(&by_dsub, 0.15e-6, 1.5, 0.0).unwrap();
        assert_eq!(a, b);
        // Given, dsub wins over drout.
        let both = card(&[("eta0", 0.08), ("drout", 0.9), ("dsub", 0.25)]);
        assert_eq!(a, vth(&both, 0.15e-6, 1.5, 0.0).unwrap());
    }

    /// The oracle's parameter check is fatal on a `drout` that is negative
    /// after the geometry scaling, with `dsub` given or omitted and on a
    /// checked or an unchecked card alike (`aborted/drout_scaled.sp`); the
    /// two current entry points refuse it and the threshold, which it does
    /// not enter, stays available. Zero passes the check. The `gds` of
    /// `threshold_limits.sp` exercises the DIBL length factor at its floor.
    #[test]
    fn a_drout_that_is_negative_after_the_geometry_scaling_is_refused() {
        let short = Instance {
            l: 0.15e-6,
            ..Instance::default()
        };
        let long = Instance {
            l: 10e-6,
            ..Instance::default()
        };
        let threshold = card(&[]).vth(&short, 1.0, 1.5, 0.0).unwrap();
        for terms in [
            (&[("drout", 0.56), ("ldrout", -0.1)][..]),
            (&[("drout", 0.56), ("ldrout", -0.1), ("dsub", 0.56)][..]),
            (&[("drout", 0.56), ("wdrout", -6.0), ("dsub", 0.56)][..]),
            (&[("ldrout", -0.1)][..]),
            (&[("drout", -0.5), ("dsub", 0.56)][..]),
        ] {
            let dc = card(terms);
            let errors = [
                dc.drain_current(&short, 1.0, 1.5, 0.0),
                dc.evaluate(&short, 1.0, 1.5, 0.0).map(|op| op.id),
            ];
            for error in errors {
                assert_eq!(
                    error,
                    Err(Unsupported(
                        "a negative DIBL output-conductance coefficient (drout)"
                    )),
                    "{terms:?}"
                );
            }
            assert_eq!(dc.vth(&short, 1.0, 1.5, 0.0), Ok(threshold), "{terms:?}");
        }
        // Where the scaling leaves it positive, the card is that of the
        // scaled value written on it.
        let scaled = card(&[("drout", 0.56), ("ldrout", -0.1)]);
        let written = card(&[("drout", 0.55)]);
        assert_eq!(
            scaled.drain_current(&long, 2.0, 1.5, 0.0),
            written.drain_current(&long, 2.0, 1.5, 0.0)
        );
        // Zero passes the oracle's check. The `gds` of `threshold_limits.sp`
        // holds the DIBL output-conductance length factor at its floor.
        let zero = card(&[("drout", 0.0), ("dsub", 0.56)]);
        let op = zero.evaluate(&short, 2.0, 1.5, 0.0).unwrap();
        assert!(op.id.is_finite() && op.vth.is_finite(), "{op:?}");
        assert_eq!(zero.drain_current(&short, 2.0, 1.5, 0.0), Ok(op.id));
    }

    /// The geometry coefficients of `ngate` convert from m⁻³ above `1e23`,
    /// the base parameter above `1e24`.
    #[test]
    fn ngate_geometry_terms_use_their_own_unit_threshold() {
        let mut p = Params::with_polarity(Polarity::Nmos);
        assert!(p.set("ngate", 5.0e18));
        assert!(p.set("lngate", 2.0e23));
        assert!((p.geometry.ngate[0] - 2.0e17).abs() < 1.0e3);
        assert!(p.set("wngate", 1.0e23));
        assert_eq!(p.geometry.ngate[1], 1.0e23);
        assert!(p.set("pngate", 1.0001e23));
        assert!((p.geometry.ngate[2] - 1.0001e17).abs() < 1.0e5);
        // The base keeps its `1e24` threshold.
        assert!(p.set("ngate", 5.0e23));
        assert_eq!(p.ngate, 5.0e23);
    }

    #[test]
    fn zero_source_end_velocity_is_singular_only_for_current() {
        let inst = Instance {
            w: 8.0e-6,
            ..Instance::default()
        };
        let want = card(&[]).vth(&inst, 2.0, 1.5, 0.0).unwrap();
        for (term, value) in [
            ("lvtl", -2.0e4),
            ("wvtl", -1.6e5),
            ("pvtl", -1.6e5),
            ("xn", 0.995),
        ] {
            let dc = card(&[("vtl", 2.0e4), ("pscbe2", 0.0), (term, value)]);
            assert_eq!(dc.vth(&inst, 2.0, 1.5, 0.0).unwrap(), want);
            let errors = [
                dc.drain_current(&inst, 2.0, 1.5, 0.0).unwrap_err(),
                dc.evaluate(&inst, 2.0, 1.5, 0.0).unwrap_err(),
            ];
            assert!(
                errors.iter().all(|e| e.0.contains("source-end velocity")),
                "{errors:?}"
            );
        }
    }

    #[test]
    fn a_loaded_threshold_reports_the_geometry_cancelled_velocity() {
        let inst = Instance {
            nrs: 1.0,
            ..Instance::default()
        };
        for load in [("rsh", 10.0), ("rdsmod", 1.0), ("rbodymod", 1.0)] {
            let dc = card(&[("vtl", 2.0e4), ("lvtl", -2.0e4), load]);
            assert_eq!(
                dc.vth(&inst, 2.0, 1.5, 0.0),
                Err(Unsupported("source-end velocity vtl scaled to zero")),
                "{load:?}"
            );
        }
    }

    #[test]
    fn substrate_doping_at_geometry_cancellation_matches_the_oracle() {
        // Values printed by ngspice-47 for the length, width and product
        // terms separately. The product probe keeps the other side at 1 µm.
        for (binunit, size, side_term, area_term, expected) in [
            (1, 1.37e-6, -8.22e16, -8.22e16, [0.0, 0.0, 0.0]),
            (1, 0.13e-6, -7.8e15, -7.8e15, [8.0, 8.0, 0.0]),
            (2, 1.37e-6, -8.22e10, -8.22e4, [8.0, 8.0, 8.0]),
            (2, 0.13e-6, -7.8e9, -7.8e3, [0.0, 0.0, 0.0]),
        ] {
            let mut p = Params::with_polarity(Polarity::Nmos);
            p.binunit = binunit;
            p.nsub = 6e16;
            for (terms, l, w, want) in [
                ([side_term, 0.0, 0.0], size, 1e-6, expected[0]),
                ([0.0, side_term, 0.0], 1e-6, size, expected[1]),
                ([0.0, 0.0, area_term], size, 1e-6, expected[2]),
            ] {
                p.geometry.nsub = terms;
                assert_eq!(p.scaled(l, w).unwrap().nsub, want, "{binunit} {terms:?}");
            }
        }
    }

    /// The scaling the oracle applies to a card (the geometry probe in
    /// `docs/bsim4.md`): `p + lp/Leff + wp/Weff' + pp/(Leff Weff')`, with
    /// the effective length and the width of one finger in micrometres.
    #[test]
    fn geometry_terms_scale_a_card_by_the_effective_size_of_one_finger() {
        let mut p = Params::with_polarity(Polarity::Nmos);
        for (n, v) in [
            ("vth0", 0.3),
            ("lvth0", 0.01),
            ("wvth0", 0.1),
            ("pvth0", 0.1),
            ("lat", 1.0e4),
        ] {
            assert!(p.set(n, v), "{n}");
        }
        let scaled = p.scaled(0.8e-6, 2.5e-6).unwrap();
        let want = 0.3 + 0.01 / 0.8 + 0.1 / 2.5 + 0.1 / (0.8 * 2.5);
        assert!((scaled.vth0 - want).abs() < 1e-15);
        assert_eq!(
            scaled.geometry.at_[0], 1.0e4,
            "the terms themselves are kept"
        );
        assert_eq!(p.vth0, 0.3, "the card is not changed");

        // Through the core: four fingers of 1 um and one finger of 1 um
        // see the same width, and `lint` shortens the length the terms see.
        let scaled = card(&[("lvth0", 0.1), ("wvth0", 0.1), ("lint", 1.0e-7)]);
        let plain = card(&[("vth0", 0.4), ("lint", 1.0e-7)]);
        let one = Instance::default();
        let four = Instance {
            w: 4.0e-5,
            nf: 4.0,
            ..Instance::default()
        };
        let a = scaled.vth(&one, 0.0, 1.5, 0.0).unwrap();
        let b = scaled.vth(&four, 0.0, 1.5, 0.0).unwrap();
        let c = plain.vth(&one, 0.0, 1.5, 0.0).unwrap();
        assert!((a - b).abs() < 1e-3 * a, "{a} vs {b}");
        let shift = 0.1 / 0.8 + 0.1 / 10.0;
        assert!((a - (c - 0.1 + shift)).abs() < 1e-12, "{a}");

        // Mobility coefficients keep their card units. The device's own
        // geometry parameters do not take geometry scaling.
        let mut q = Params::default();
        assert!(q.set("lu0", 2.0e7));
        assert_eq!(q.geometry.u0[0], 2.0e7);
        assert!(!q.set("llint", 1.0e-8));
    }

    /// A card with no series resistance, no output-conductance terms and no
    /// impact ionisation: the current is (5.4.4) alone.
    fn intrinsic_card() -> Dc {
        card(&[
            ("toxm", 4e-9),
            ("toxp", 4e-9),
            ("lpe0", 0.0),
            ("k3", 0.0),
            ("eta0", 0.0),
            ("etab", 0.0),
            ("dvt0", 0.0),
            ("dvt0w", 0.0),
            ("ua", 0.0),
            ("ub", 0.0),
            ("uc", 0.0),
            ("ud", 0.0),
            ("up", 0.0),
            ("rdsw", 0.0),
            ("rdswmin", 0.0),
            ("a0", 1.0),
            ("ags", 0.0),
            ("b0", 0.0),
            ("b1", 0.0),
            ("keta", 0.0),
            ("pclm", 1e-6),
            ("pscbe2", 0.0),
            ("pdiblc1", 0.0),
            ("pdiblc2", 0.0),
            ("alpha0", 0.0),
            ("a1", 0.0),
            ("a2", 1.0),
            ("delta", 0.01),
            ("vsat", 2e7),
            ("u0", 0.04),
        ])
    }

    fn wide(inst_l: f64) -> Instance {
        Instance {
            w: 10e-6,
            l: inst_l,
            ..Instance::default()
        }
    }

    #[test]
    fn the_linear_current_is_the_charge_times_the_field() {
        let dc = intrinsic_card();
        let inst = wide(1e-6);
        let op = dc.evaluate(&inst, 0.01, 1.5, 0.0).unwrap();
        // Vgsteff = 1.2 V, Abulk = 1.1246, Vdsat = Esat Leff (Vgsteff + 2 vt)
        // / (Abulk Esat Leff + Vgsteff + 2 vt), all from the oracle deck
        // `current_terms.sp`.
        assert!((op.vgsteff - 1.2).abs() < 1e-8);
        assert!((op.vdsat - 1.11179).abs() < 2e-6);
        // Id = W/L ueff Coxeff Vgsteff Vdseff (1 - Vdseff / 2 Vb) / (1 + Vdseff / Esat Leff):
        // the oracle prints 3.885022e-05 A for this bias.
        assert!(
            (op.id - 3.885022e-5).abs() / 3.885022e-5 < 2e-6,
            "{}",
            op.id
        );
    }

    #[test]
    fn the_saturation_current_is_flat_and_positive() {
        let dc = intrinsic_card();
        let inst = wide(1e-6);
        let a = dc.evaluate(&inst, 2.0, 1.5, 0.0).unwrap();
        let b = dc.evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
        assert!((a.id - 2.188742e-3).abs() / 2.188742e-3 < 2e-6, "{}", a.id);
        // With small positive pclm, the saturated channel still has a positive slope.
        assert!(b.id > a.id && a.gds > 0.0 && a.gds < 1e-6);
        assert!(a.gm > 1e-3, "{}", a.gm);
    }

    #[test]
    fn subthreshold_current_follows_the_swing_and_the_derivative_agrees() {
        let dc = intrinsic_card();
        let inst = wide(1e-6);
        let a = dc.evaluate(&inst, 0.01, -0.4, 0.0).unwrap();
        let b = dc.evaluate(&inst, 0.01, -0.3, 0.0).unwrap();
        // Deep in subthreshold the swing is n vt with n = 1 + NFACTOR
        // Cdep / Cox = 1.1518 (`gate_overdrive.sp`), to the 1e-4 that the
        // `ln(1 + exp)` of (3.1.6a) adds this far below threshold.
        let swing = (b.id / a.id).ln();
        assert!(
            (swing / (0.1 / (1.1518 * dc.vt())) - 1.0).abs() < 5e-4,
            "{}",
            swing
        );
        // gm is the slope of the current the oracle prints (3.664405e-08 A
        // at Vgs = 0.2 V, met to 1e-5): a coarse difference agrees with it.
        let mid = dc.evaluate(&inst, 0.01, 0.2, 0.0).unwrap();
        assert!(
            (mid.id - 3.664405e-8).abs() / 3.664405e-8 < 1e-5,
            "{}",
            mid.id
        );
        // In deep subthreshold gm = Id / (n vt), which the difference meets.
        assert!(
            (a.gm * 1.1518 * dc.vt() / a.id - 1.0).abs() < 1e-4,
            "{}",
            a.gm
        );
    }

    #[test]
    fn a_p_channel_threshold_is_a_magnitude_and_reverse_operation_swaps() {
        // The intrinsic n-channel card, with the threshold of a p-channel one.
        let mut p = intrinsic_card().params.clone();
        p.vth0 = -0.3;
        let pmos_card = Dc::new(p, Polarity::Pmos, 27.0);
        let nmos_card = intrinsic_card();
        let inst = wide(1e-6);
        // A p-channel card is the n-channel device with the voltages
        // negated: the threshold, a magnitude as the oracle prints it, and
        // the internal quantities and the conductances coincide.
        let nmos = nmos_card.evaluate(&inst, 0.01, 1.5, 0.0).unwrap();
        let pmos = pmos_card.evaluate(&inst, -0.01, -1.5, 0.0).unwrap();
        for (a, b) in [
            (pmos.vth, nmos.vth),
            (pmos.vgsteff, nmos.vgsteff),
            (pmos.vdsat, nmos.vdsat),
            (pmos.vdseff, nmos.vdseff),
            (pmos.gm, nmos.gm),
            (pmos.gds, nmos.gds),
            (pmos.gmb, nmos.gmb),
        ] {
            assert!((a - b).abs() <= 1e-15 * b.abs(), "{a} vs {b}");
        }
        // The current is positive into the drain of the n-channel card and
        // negative into that of the p-channel card; both have gm, gds and
        // gmb positive in forward operation.
        assert!((pmos.id + nmos.id).abs() < 1e-15 * nmos.id.abs());
        assert!(nmos.id > 0.0 && pmos.id < 0.0);
        for op in [&nmos, &pmos] {
            assert!(op.gm > 0.0 && op.gds > 0.0 && op.gmb > 0.0);
        }
        // Vds reversed: the drain acts as the source, the current reverses.
        for (dc, forward_bias, reverse_bias) in [
            (nmos_card, (1.0, 1.5, 0.0), (-1.0, 0.5, -1.0)),
            (pmos_card, (-1.0, -1.5, 0.0), (1.0, -0.5, 1.0)),
        ] {
            let (vds, vgs, vbs) = forward_bias;
            let forward = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
            // The same gate and body voltages referred to the new source,
            // the old drain.
            let (vds, vgs, vbs) = reverse_bias;
            let reverse = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
            assert!((reverse.id + forward.id).abs() < 1e-15 * forward.id.abs());
            assert!((reverse.vdsat - forward.vdsat).abs() < 1e-12);
            // With the gate and body referred to the external source, the
            // terminal derivative carries the gate and body derivatives too:
            // dId/dVds = gds + gm + gmb of the forward device.
            let mixed = forward.gds + forward.gm + forward.gmb;
            assert!(
                (reverse.gds / mixed - 1.0).abs() < 1e-9,
                "{} vs {}",
                reverse.gds,
                mixed
            );
        }
    }

    #[test]
    fn the_current_scales_with_the_fingers_and_the_multiplicity() {
        let dc = intrinsic_card();
        let one = Instance {
            w: 10e-6,
            l: 1e-6,
            ..Instance::default()
        };
        let split = Instance {
            w: 10e-6,
            l: 1e-6,
            nf: 2.0,
            ..Instance::default()
        };
        let doubled = Instance {
            w: 20e-6,
            l: 1e-6,
            ..Instance::default()
        };
        let parallel = Instance {
            m: 2.0,
            ..one.clone()
        };
        let a = dc.evaluate(&one, 0.5, 1.5, 0.0).unwrap().id;
        assert_eq!(dc.evaluate(&parallel, 0.5, 1.5, 0.0).unwrap().id, 2.0 * a);
        let b = dc.evaluate(&split, 0.5, 1.5, 0.0).unwrap().id;
        let c = dc.evaluate(&doubled, 0.5, 1.5, 0.0).unwrap().id;
        // nf shares the width: two fingers of 5 um each, not twice the width.
        assert!((b - a).abs() / a < 1e-12);
        assert!((c - a).abs() / a > 0.9);
    }

    /// The oracle's parameter check resets a selector it has no model for
    /// to its default of 0 with a warning: `rdsmod` other than 0 or 1, and
    /// `mobmod` other than 0, 1, 2 and 3; `mobmod` 3, the high-k model of
    /// the 4.6 line, on the 4.5 line. An omitted `ua`, `uc` and `uc1` then
    /// take the defaults of `mobmod` 0 (`selector_reset.sp`). The check
    /// sees the integer the oracle reads the card value as: `2.5` is 3 and
    /// `1.5` is 2 (`a_fractional_selector_is_the_nearest_integer`).
    #[test]
    fn a_selector_the_oracle_resets_takes_its_default() {
        // The selector each reset leaves the card with.
        type Selector = fn(&Params) -> i32;
        let inst = wide(1e-6);
        let evaluate = |card: &Dc| card.evaluate(&inst, 1.0, 1.5, 0.0).unwrap();
        let mut control = intrinsic_card();
        assert!(control.params.set("ua", 1.0e-9));
        let plain = evaluate(&control);
        assert!(control.params.set("mobmod", 2.0) && control.params.set("ua", 1.0e-15));
        let universal = evaluate(&control);
        assert_ne!(plain, universal);
        assert!(
            control.params.set("mobmod", 0.0)
                && control.params.set("ua", 1.0e-9)
                && control.params.set("rdsmod", 1.0)
        );
        let external = evaluate(&control);
        assert_ne!(plain, external);
        let selectors: [(&str, [f64; 4], Selector); 2] = [
            ("rdsmod", [2.0, 3.0, -1.0, 1.5], |p| p.rdsmod),
            ("mobmod", [3.0, 4.0, -1.0, 2.5], Params::mobility_model),
        ];
        for (name, values, selector) in selectors {
            for value in values {
                let mut card = intrinsic_card();
                assert!(card.params.set("ua", 1.0e-9) && card.params.set(name, value));
                let reset = Dc::new(card.params.clone(), Polarity::Nmos, 27.0);
                assert_eq!(selector(&reset.params), 0, "{name} = {value}");
                assert_eq!(evaluate(&reset), plain, "{name} = {value}");
            }
        }
        // The card keeps a `mobmod` of 3, written so or as the `2.5` the
        // oracle reads as 3: the one value whose reset depends on the line.
        // It keeps no other value it resets.
        for (value, written) in [(3.0, 3), (4.0, 0), (-1.0, 0), (2.5, 3)] {
            let mut card = intrinsic_card().params;
            assert!(card.set("mobmod", value));
            assert_eq!(card.mobmod, written, "mobmod = {value}");
        }
        // A card that writes `rdsmod` after the value it resets carries
        // the resistance the oracle has a model for.
        let mut kept = intrinsic_card();
        assert!(kept.params.set("ua", 1.0e-9) && kept.params.set("rdsmod", 2.0));
        assert!(kept.params.set("rdsmod", 1.0));
        assert_eq!(kept.params.rdsmod, 1);
        assert_eq!(evaluate(&kept), external);
        // An omitted `ua` is the default of the model the reset selects, by
        // every spelling of the reset: a card that writes `mobmod = 2` and
        // then a value the oracle resets is the card that writes 0
        // (`mmt` beside `mmu` in `selector_reset.sp`).
        let omitted = || {
            let mut card = intrinsic_card();
            card.params.ua_given = false;
            card.params.uc_given = false;
            card.params.uc1_given = false;
            card
        };
        let mut default = omitted();
        assert!(default.params.set("mobmod", 0.0));
        assert_eq!(default.params.ua, 1.0e-9);
        for value in [3.0, 4.0, -1.0, 2.5] {
            let mut card = omitted();
            assert!(card.params.set("mobmod", 2.0));
            assert_eq!(card.params.ua, 1.0e-15);
            assert!(card.params.set("mobmod", value));
            assert_eq!(
                (card.params.ua, card.params.uc, card.params.uc1),
                (1.0e-9, -4.65e-11, -5.6e-11),
                "mobmod = {value}"
            );
            assert_eq!(evaluate(&card), evaluate(&default), "mobmod = {value}");
        }
        // A selector written to the public field, past `Params::set`, is
        // the selector of the card that writes that value last: the reset
        // and the defaults of an omitted `ua`, `uc` and `uc1` are taken
        // where the card is scaled for an instance, at every entry point.
        // `ub` and a reverse body bias carry `uc` into the comparison.
        let body = |card: &Dc| {
            (
                card.evaluate(&inst, 1.0, 1.5, -0.3).unwrap(),
                card.drain_current(&inst, 1.0, 1.5, -0.3).unwrap(),
                card.vth(&inst, 1.0, 1.5, -0.3).unwrap(),
            )
        };
        let with_ub = |mut card: Dc| {
            assert!(card.params.set("ub", 1.0e-18));
            card
        };
        let mut reset = with_ub(omitted());
        assert!(reset.params.set("mobmod", 0.0));
        for previous in [1.0, 2.0] {
            let mut selected = with_ub(omitted());
            assert!(selected.params.set("mobmod", previous));
            assert_ne!(body(&selected), body(&reset), "mobmod = {previous}");
            for value in [3, 4, -1, i32::MAX, i32::MIN] {
                let mut card = selected.clone();
                card.params.mobmod = value;
                // The field write leaves the card's own values as they
                // stand: the defaults of the model written before it.
                assert_eq!(card.params.ua, selected.params.ua);
                assert_eq!(card.params.uc, selected.params.uc);
                assert_eq!(
                    body(&card),
                    body(&reset),
                    "mobmod = {previous}, then {value} in the field"
                );
                let scaled = card.params.scaled(1.0e-6, 1.0e-5).unwrap();
                assert_eq!(
                    (scaled.mobmod, scaled.ua, scaled.uc, scaled.uc1),
                    (0, 1.0e-9, -4.65e-11, -5.6e-11),
                    "mobmod = {previous}, then {value} in the field"
                );
            }
        }
        // A value the card wrote is kept through the reset of a field, as
        // through the reset of a card.
        let mut written = with_ub(omitted());
        assert!(written.params.set("mobmod", 2.0) && written.params.set("ua", 2.0e-9));
        let mut by_card = written.clone();
        assert!(by_card.params.set("mobmod", 3.0));
        written.params.mobmod = 3;
        assert_eq!(body(&written), body(&by_card));
        assert_ne!(body(&written), body(&reset));
        // On the 4.6 line a field of 3 is the high-k model itself, which
        // evaluates with the `ua` the card holds, here the `mobmod = 2`
        // default the earlier write left, and is neither the universal card
        // nor the reset; any other value without a model is reset.
        let mut line = with_ub(omitted());
        assert!(line.params.set("version", 4.6) && line.params.set("mobmod", 2.0));
        let mut line_reset = line.clone();
        assert!(line_reset.params.set("mobmod", 0.0));
        let mut high_k = line.clone();
        high_k.params.mobmod = 3;
        let scaled = high_k.params.scaled(1.0e-6, 1.0e-5).unwrap();
        assert_eq!((scaled.mobmod, scaled.ua), (3, 1.0e-15));
        assert_ne!(body(&high_k), body(&line_reset));
        assert_ne!(body(&high_k), body(&line));
        for value in [4, -1] {
            let mut card = line.clone();
            card.params.mobmod = value;
            assert_eq!(body(&card), body(&line_reset), "4.6, mobmod field {value}");
        }
        // An `rdsmod` field without a model is the internal resistance of
        // the reset, whatever external resistances the card writes.
        let mut internal = intrinsic_card();
        assert!(
            internal.params.set("ua", 1.0e-9)
                && internal.params.set("rdsw", 200.0)
                && internal.params.set("rsw", 50.0)
                && internal.params.set("rdw", 50.0)
        );
        let mut selected = internal.clone();
        assert!(selected.params.set("rdsmod", 1.0));
        assert_ne!(body(&selected), body(&internal));
        for value in [2, 3, -1, i32::MAX, i32::MIN] {
            let mut card = selected.clone();
            card.params.rdsmod = value;
            assert_eq!(body(&card), body(&internal), "rdsmod field {value}");
            assert_eq!(card.params.scaled(1.0e-6, 1.0e-5).unwrap().rdsmod, 0);
        }
        // The line decides what a `mobmod` of 3 is, whichever of the two
        // the card writes first: the high-k model on the 4.6 line and the
        // reset on the 4.5 line.
        for order in [["version", "mobmod"], ["mobmod", "version"]] {
            for (version, model) in [(4.6, 3), (4.5, 0)] {
                let mut card = intrinsic_card().params;
                for name in order {
                    let value = if name == "version" { version } else { 3.0 };
                    assert!(card.set(name, value), "{name}");
                }
                assert_eq!(card.mobility_model(), model, "{order:?} at {version}");
            }
        }
    }

    /// The oracle reads `mobmod` and `rdsmod` as the nearest integer, a
    /// half taken upward, before its parameter check resets a selector it
    /// has no model for: `mobmod = 2.4` is the universal model and
    /// `rdsmod = 1.1` the external resistance, not the reset, and a 4.6
    /// card that writes `mobmod = 2.5` is the high-k model, the card that
    /// writes `mobmod = 3`. It
    /// reads `paramchk` the same way, and a card is a checked one at 1
    /// alone: `paramchk = 0.5` is a checked card and `1.5`, read as 2, is
    /// not (`selector_fraction.sp`, `docs/bsim4.md`).
    #[test]
    fn a_fractional_selector_is_the_nearest_integer() {
        let inst = wide(1e-6);
        // `ua`, `uc` and `uc1` are omitted, so that each card takes the
        // defaults of the model it is read as; `ub` and a reverse body bias
        // tell `mobmod` 1 from 0.
        let mobility = |version: f64, writes: &[f64]| {
            let mut card = intrinsic_card();
            card.params.ua_given = false;
            card.params.uc_given = false;
            card.params.uc1_given = false;
            assert!(card.params.set("version", version) && card.params.set("ub", 1.0e-18));
            for &value in writes {
                assert!(card.params.set("mobmod", value), "mobmod = {value}");
            }
            card
        };
        let point = |card: &Dc| card.evaluate(&inst, 1.0, 1.5, -0.3).unwrap();
        // The double next below a half: a half added to it rounds to one.
        let below_half = 0.499_999_999_999_999_94;
        assert!(below_half < 0.5);
        for version in [4.5, 4.6] {
            let models = [0.0, 1.0, 2.0].map(|model| mobility(version, &[model]));
            assert_ne!(point(&models[0]), point(&models[1]), "{version}");
            assert_ne!(point(&models[1]), point(&models[2]), "{version}");
            for (value, model) in [
                (0.4, 0),
                (0.49, 0),
                (-0.4, 0),
                (-0.5, 0),
                (0.5, 1),
                (0.6, 1),
                (1.4, 1),
                (1.49, 1),
                (below_half, 1),
                (1.5, 2),
                (2.4, 2),
                (2.49, 2),
            ] {
                let card = mobility(version, &[value]);
                let whole = &models[model];
                assert_eq!(card.params, whole.params, "mobmod = {value} at {version}");
                assert_eq!(point(&card), point(whole), "mobmod = {value} at {version}");
            }
            // Read as 4 or more, or below 0: reset on either line.
            for value in [3.5, 3.6, 4.4, -0.6, -1.4, 1.0e10, -1.0e10] {
                let card = mobility(version, &[value]);
                assert_eq!(
                    card.params, models[0].params,
                    "mobmod = {value} at {version}"
                );
            }
            // A second write is read the same way and takes the defaults of
            // the model it selects.
            assert_eq!(mobility(version, &[2.0, 0.5]).params, models[1].params);
            assert_eq!(mobility(version, &[1.0, 2.4]).params, models[2].params);
        }
        // Read as 3: the reset on the 4.5 line, where the oracle prints the
        // card as `mobmod = 0`, and the high-k model on the 4.6 line, the
        // card that writes `mobmod = 3` exactly, whichever of `version` and
        // `mobmod` the card writes first.
        let high_k = mobility(4.6, &[3.0]);
        assert_ne!(point(&high_k), point(&mobility(4.6, &[0.0])));
        for value in [2.5, 2.6, 3.4, 3.49] {
            let reset = mobility(4.5, &[value]);
            assert_eq!(reset.params.mobmod, 3, "mobmod = {value}");
            assert_eq!(reset.params.mobility_model(), 0, "mobmod = {value}");
            assert_eq!(
                point(&reset),
                point(&mobility(4.5, &[0.0])),
                "mobmod = {value}"
            );
            for order in [["version", "mobmod"], ["mobmod", "version"]] {
                let mut card = intrinsic_card();
                card.params.ua_given = false;
                card.params.uc_given = false;
                card.params.uc1_given = false;
                for name in order {
                    let written = if name == "version" { 4.6 } else { value };
                    assert!(card.params.set(name, written), "{name}");
                }
                assert!(card.params.set("ub", 1.0e-18));
                assert_eq!(card.params, high_k.params, "{order:?} at {value}");
                assert_eq!(point(&card), point(&high_k), "{order:?} at {value}");
            }
        }
        // `rdsmod`: 1 is the external resistance; 0, and any other integer
        // through the reset, the internal one.
        let resistance = |value: f64| {
            let mut card = intrinsic_card();
            assert!(card.params.set("ua", 1.0e-9) && card.params.set("rdsmod", value));
            card
        };
        let models = [resistance(0.0), resistance(1.0)];
        assert_ne!(point(&models[0]), point(&models[1]));
        for (value, model) in [
            (0.4, 0),
            (0.49, 0),
            (-0.4, 0),
            (-0.5, 0),
            (-0.6, 0),
            (1.5, 0),
            (1.6, 0),
            (2.4, 0),
            (0.5, 1),
            (0.6, 1),
            (1.1, 1),
            (1.4, 1),
            (1.49, 1),
            (below_half, 1),
        ] {
            let card = resistance(value);
            assert_eq!(card.params.rdsmod, model as i32, "rdsmod = {value}");
            assert_eq!(card.params, models[model].params, "rdsmod = {value}");
            assert_eq!(point(&card), point(&models[model]), "rdsmod = {value}");
        }
        // `paramchk`: the cards write `a2 = 0.005`, which the parameter
        // check of a checked card sets to 0.01 at the geometry it confirms
        // and an unchecked card uses as written. The card keeps the integer
        // the oracle reads; 1 alone is a check.
        let checked_card = |value: f64| {
            let mut card = intrinsic_card();
            assert!(card.params.set("a2", 0.005) && card.params.set("paramchk", value));
            card.with_checked_geometry(&inst)
        };
        let controls = [checked_card(0.0), checked_card(1.0), checked_card(2.0)];
        assert_ne!(point(&controls[0]), point(&controls[1]));
        assert_eq!(point(&controls[0]), point(&controls[2]));
        for (value, read) in [
            (0.4, 0),
            (0.49, 0),
            (-0.4, 0),
            (-0.5, 0),
            (-0.6, -1),
            (0.5, 1),
            (0.6, 1),
            (1.4, 1),
            (1.49, 1),
            (below_half, 1),
            (1.5, 2),
            (1.6, 2),
            (2.4, 2),
            (2.5, 3),
            (1.0e10, i32::MAX),
            (-1.0e10, i32::MIN),
        ] {
            let card = checked_card(value);
            assert_eq!(card.params.paramchk, read, "paramchk = {value}");
            let control = &controls[usize::from(read == 1)];
            assert_eq!(point(&card), point(control), "paramchk = {value}");
        }
    }

    /// The parameter check of a checked card sets an `a2` below 0.01, a
    /// negative one included, to 0.01 at the geometry it confirms
    /// (`nonsaturation_zero.sp`). A geometry the comparison confirms does not
    /// make an unchecked card a checked one: zero leaves the coefficient at
    /// every bias and is refused by name, and a negative value is taken as
    /// the oracle takes it, which on this card has no operating point at
    /// `Vds = 1 V` (`aborted/a2_negative.sp`), at a confirmed geometry as at
    /// any other.
    #[test]
    fn a_non_positive_a2_is_clamped_on_a_checked_card_alone() {
        let inst = wide(1e-6);
        let at = |paramchk: f64, a2: f64, checked: bool| {
            let mut dc = intrinsic_card();
            assert!(dc.params.set("paramchk", paramchk) && dc.params.set("a2", a2));
            let dc = if checked {
                dc.with_checked_geometry(&inst)
            } else {
                dc
            };
            dc.evaluate(&inst, 1.0, 1.5, 0.0)
        };
        let floor = at(1.0, 0.01, true).unwrap();
        let unconfirmed = Unsupported(
            "a scaled a2 outside 0.01 to 1 without a confirmed parameter check at this geometry",
        );
        // The oracle reads `paramchk` as the nearest integer, a half taken
        // upward: 0.5, 0.6, 1.4 and 1.49 are the checked card.
        for paramchk in [1.0, 0.5, 0.6, 1.4, 1.49] {
            for a2 in [0.0, -0.005, -0.5, 0.005] {
                assert_eq!(
                    at(paramchk, a2, true).unwrap(),
                    floor,
                    "paramchk = {paramchk}, a2 = {a2}"
                );
                assert_eq!(
                    at(paramchk, a2, false),
                    Err(unconfirmed.clone()),
                    "paramchk = {paramchk}, a2 = {a2}"
                );
            }
        }
        // With `paramchk` at 0, or at 2, which is no check either, both
        // current entry points refuse the card by the oracle's outcome,
        // whether or not the geometry is confirmed: zero, which leaves the
        // coefficient at every bias, by name, and -0.5 and -0.005, which the
        // oracle takes as written and leaves without an operating point
        // here, by the operand of the channel-length modulation. 1.5 and 1.6
        // are read as 2, where the fraction dropped would make the card a
        // checked one (`aborted/a2_zero_paramchk_fraction.sp`), 0.4 as 0
        // and 2.4 as 2.
        let zero = Unsupported("a zero non-saturation coefficient (a2)");
        let operand = Unsupported(
            "a non-saturation coefficient (a2) whose Early voltage leaves the channel-length modulation without a positive operand",
        );
        for paramchk in [0.0, 2.0, 1.5, 1.6, 0.4, 2.4, -0.6] {
            for (a2, refused) in [(0.0, &zero), (-0.5, &operand), (-0.005, &operand)] {
                for checked in [false, true] {
                    let mut dc = intrinsic_card();
                    assert!(dc.params.set("paramchk", paramchk) && dc.params.set("a2", a2));
                    let dc = if checked {
                        dc.with_checked_geometry(&inst)
                    } else {
                        dc
                    };
                    for result in [
                        dc.drain_current(&inst, 1.0, 1.5, 0.0).map(|_| ()),
                        dc.evaluate(&inst, 1.0, 1.5, 0.0).map(|_| ()),
                    ] {
                        assert_eq!(
                            result,
                            Err(refused.clone()),
                            "paramchk = {paramchk}, a2 = {a2}, confirmed: {checked}"
                        );
                    }
                    assert!(dc.vth(&inst, 1.0, 1.5, 0.0).is_ok());
                }
            }
        }
        // Below the limit and above zero the unchecked card uses the value,
        // at a confirmed geometry as at any other.
        let below = at(0.0, 0.005, false).unwrap();
        assert!(below.vdsat < floor.vdsat && below.vdsat > 0.0);
        assert_eq!(at(0.0, 0.005, true).unwrap(), below);
    }

    /// A zero `a2` under a gate coefficient: with `a1` positive the smoothed
    /// coefficient of (5.6.2) is positive at every overdrive and ngspice-47
    /// solves the card (`a1 = 0.1` on the base card of `current_terms.sp` at
    /// `paramchk = 0`); with `a1` negative the root next to zero is zero,
    /// the oracle prints NaN, and the core refuses the card by `a2`.
    #[test]
    fn a_zero_a2_is_held_under_a_positive_a1_and_refused_under_a_negative_one() {
        let inst = wide(1e-6);
        let mut dc = intrinsic_card();
        assert!(
            dc.params.set("paramchk", 0.0) && dc.params.set("a1", 0.1) && dc.params.set("a2", 0.0)
        );
        let op = dc.evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
        for (got, want) in [
            (op.id, 2.188610651940653e-3),
            (op.vdsat, 1.102714908882817),
            (op.vdseff, 1.096_950_734_750_38),
            (op.gm, 3.593483767198723e-3),
            (op.gds, 1.641592907208924e-7),
            (op.gmb, 3.841404170016981e-4),
        ] {
            assert!(
                (got - want).abs() / want.abs() < 2e-5,
                "{got:e} against {want:e}"
            );
        }
        let op = dc.evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
        for (got, want) in [
            (op.id, 1.906915257279179e-4),
            (op.gds, 3.725205231239541e-3),
        ] {
            assert!(
                (got - want).abs() / want.abs() < 2e-5,
                "{got:e} against {want:e}"
            );
        }
        assert!(dc.params.set("a1", -0.1));
        let zero = Unsupported("a zero non-saturation coefficient (a2)");
        assert_eq!(dc.drain_current(&inst, 3.0, 1.5, 0.0), Err(zero.clone()));
        assert_eq!(dc.evaluate(&inst, 0.05, 1.5, 0.0), Err(zero.clone()));
        assert!(dc.vth(&inst, 3.0, 1.5, 0.0).is_ok());
    }

    #[test]
    fn what_is_not_held_to_the_oracle_is_refused() {
        let inst = wide(1e-6);
        for (parameter, value, reason) in [
            (
                "rdswmin",
                -100.0,
                "a source/drain resistance that is negative without a confirmed parameter check at this geometry",
            ),
            (
                "pclm",
                0.0,
                "non-positive channel-length modulation coefficient (pclm)",
            ),
            // A checked card clamps a2 below 0.01 at the confirmed geometry
            // alone (`a_non_positive_a2_is_clamped_on_a_checked_card_alone`).
            (
                "a2",
                0.0,
                "a scaled a2 outside 0.01 to 1 without a confirmed parameter check at this geometry",
            ),
            (
                "pdits",
                -1.0,
                "a negative DITS output-conductance coefficient (pdits)",
            ),
            (
                "pditsl",
                -1.0e6,
                "a negative DITS channel-length coefficient (pditsl)",
            ),
            (
                "fprout",
                -100.0,
                "a negative pocket-implant output-conductance coefficient (fprout)",
            ),
        ] {
            let mut dc = intrinsic_card();
            assert!(dc.params.set(parameter, value));
            assert_eq!(dc.evaluate(&inst, 1.0, 1.5, 0.0), Err(Unsupported(reason)));
            assert_eq!(
                dc.drain_current(&inst, 1.0, 1.5, 0.0),
                Err(Unsupported(reason))
            );
            assert_eq!(
                dc.vth(&inst, 1.0, 1.5, 0.0),
                intrinsic_card().vth(&inst, 1.0, 1.5, 0.0)
            );
        }

        let mut scbe = intrinsic_card();
        scbe.params.set("pscbe1", 1e8);
        scbe.params.set("pscbe2", 1e-5);
        // (5.7.14) on the drain bias in excess of Vdseff, beside the current
        // of the same card without the effect.
        let plain = |card: &Dc, vds: f64| {
            let mut params = card.params.clone();
            params.set("pscbe2", 0.0);
            Dc::new(params, Polarity::Nmos, 27.0)
                .evaluate(&inst, vds, 1.5, 0.0)
                .unwrap()
                .id
        };
        // In the linear region the drain bias has not reached the branch.
        assert_eq!(
            scbe.evaluate(&inst, 0.5, 1.5, 0.0).unwrap().id,
            plain(&scbe, 0.5)
        );
        assert!(scbe.evaluate(&inst, 3.0, 1.5, 0.0).unwrap().id > plain(&scbe, 3.0));
        assert_eq!(
            scbe.vth(&inst, 3.0, 1.5, 0.0),
            intrinsic_card().vth(&inst, 3.0, 1.5, 0.0)
        );

        // The length keeps the Si/SiO2 permittivity ratio: at 3 V and
        // epsrox = 5.2, pscbe1 = 7e8 leaves a term of 3e-6 where the gate
        // dielectric would leave 3e-7, and 9e8 flushes it towards zero.
        scbe.params.set("epsrox", 5.2);
        for (pscbe1, below, above) in [(9e8, 0.0, 1.0e-7), (7e8, 1.0e-6, 1.0e-5)] {
            scbe.params.set("pscbe1", pscbe1);
            let term = scbe.evaluate(&inst, 3.0, 1.5, 0.0).unwrap().id / plain(&scbe, 3.0) - 1.0;
            assert!(
                term > below && term < above,
                "pscbe1 = {pscbe1}: term {term:e}"
            );
        }

        // rsh without positive diffusion squares adds nothing.
        let mut c = intrinsic_card();
        c.params.set("rsh", 10.0);
        // The external resistances of a 4.6 card are refused before any solve.
        let mut external = intrinsic_card();
        external.params.set("rdsmod", 1.0);
        external.params.set("rswmin", 50.0);
        external.params.set("rdwmin", 150.0);
        assert_eq!(
            (external.params.rswmin, external.params.rdwmin),
            (50.0, 150.0)
        );
        // The fixed contacts remain with zero rsw and rdw. The default
        // external resistances lower the current further, independently
        // of rdsw and rdswmin.
        let plain = intrinsic_card().evaluate(&inst, 1.0, 1.5, 0.0).unwrap().id;
        let mut none = intrinsic_card();
        none.params.set("rdsmod", 1.0);
        none.params.set("rsw", 0.0);
        none.params.set("rdw", 0.0);
        let contact_only = none.evaluate(&inst, 1.0, 1.5, 0.0).unwrap().id;
        assert!(contact_only < plain);
        // The oracle's parameter check sets an external resistance the card
        // writes negative to zero, so a negative `rsw` is the card without
        // it at every entry point (`external_resistance_negative.sp`).
        let mut source_zero = intrinsic_card();
        source_zero.params.set("rdsmod", 1.0);
        source_zero.params.set("rsw", 0.0);
        let mut negative = source_zero.clone();
        negative.params.set("rsw", -100.0);
        assert_eq!(
            negative.evaluate(&inst, 1.0, 1.5, 0.0),
            source_zero.evaluate(&inst, 1.0, 1.5, 0.0)
        );
        assert_eq!(
            negative.drain_current(&inst, 1.0, 1.5, 0.0),
            source_zero.drain_current(&inst, 1.0, 1.5, 0.0)
        );
        assert_eq!(
            negative.vth(&inst, 1.0, 1.5, 0.0),
            source_zero.vth(&inst, 1.0, 1.5, 0.0)
        );
        none.params.set("rdsw", 5000.0);
        none.params.set("rdswmin", 5000.0);
        assert_eq!(
            none.evaluate(&inst, 1.0, 1.5, 0.0).unwrap().id,
            contact_only
        );
        // A positive alpha0 alone does not activate substrate current
        // when the effective coefficient is non-positive.
        none.params.set("alpha0", 1e-6);
        none.params.set("alpha1", -10.0);
        none.params.set("beta0", 10.0);
        assert_eq!(none.evaluate(&inst, 3.0, 1.5, 0.0).unwrap().isub, 0.0);
        assert!(external.evaluate(&inst, 1.0, 1.5, 0.0).unwrap().id < contact_only);
        let a = c.evaluate(&inst, 1.0, 1.5, 0.0).unwrap().id;
        assert_eq!(
            a,
            intrinsic_card().evaluate(&inst, 1.0, 1.5, 0.0).unwrap().id
        );
    }

    /// The `ctl` card of `velocity_overshoot.sp` with `extra`, as that deck
    /// and its 125 °C and -40 °C copies write their cards.
    fn overshoot_card(extra: &[(&str, f64)]) -> Dc {
        let mut dc = card(&[
            ("u0", 0.04),
            ("lpe0", 0.0),
            ("dvt0", 0.0),
            ("k3", 0.0),
            ("eta0", 0.0),
            ("ud", 0.0),
            ("rdsw", 0.0),
            ("ua", 0.0),
            ("ub", 0.0),
            ("uc", 0.0),
            ("pscbe2", 0.0),
        ]);
        for (name, value) in extra {
            assert!(dc.params.set(name, *value), "{name}");
        }
        dc
    }

    #[test]
    fn velocity_overshoot_holds_the_oracle_digits_on_both_lines() {
        // ngspice-47, `velocity_overshoot.sp` and its 125 °C and -40 °C
        // copies, 10 µm by 0.1 µm at (1.5, 1.2, 0) V: `m1`, the card without
        // the coefficient; `m5`, `lambda = 1e-9`; `m160`, the same on the 4.6
        // line, where the CLM length takes the scaled field too; and `m148`,
        // whose `llambda` scales the coefficient to `-1e-9`. Each row is id,
        // gm, gds and gmbs.
        let inst = wide(1e-7);
        let cards = [
            overshoot_card(&[]),
            overshoot_card(&[("lambda", 1e-9)]),
            overshoot_card(&[("lambda", 1e-9), ("version", 4.6)]),
            overshoot_card(&[("lambda", 1e-9), ("llambda", -2e-10)]),
        ];
        for (celsius, vth, vdsat, oracle) in [
            (
                27.0,
                2.999768777233502e-1,
                2.777103835391405e-1,
                [
                    [
                        7.654807486334058e-3,
                        9.16789435102882e-3,
                        1.976936346495445e-3,
                        1.227687897880802e-3,
                    ],
                    [
                        8.128704791540613e-3,
                        9.905214714065674e-3,
                        2.126815922429493e-3,
                        1.315363825688772e-3,
                    ],
                    [
                        8.261577317643654e-3,
                        1.007854132603955e-2,
                        2.221341141863977e-3,
                        1.337649757079333e-3,
                    ],
                    [
                        6.951153921893418e-3,
                        8.135920877827487e-3,
                        1.744676660310103e-3,
                        1.101823816576398e-3,
                    ],
                ],
            ),
            (
                125.0,
                2.640615020778396e-1,
                3.570302623837023e-1,
                [
                    [
                        5.821259563656605e-3,
                        6.982268757012278e-3,
                        1.58179462083080e-3,
                        8.972010255660311e-4,
                    ],
                    [
                        6.28125064622875e-3,
                        7.760721855418778e-3,
                        1.739129069125883e-3,
                        9.775590409269275e-4,
                    ],
                    [
                        6.385450315055587e-3,
                        7.892408426245945e-3,
                        1.82842197404514e-3,
                        9.971343812456197e-4,
                    ],
                    [
                        4.916036406599105e-3,
                        5.611146667536485e-3,
                        1.209848084093171e-3,
                        7.530054965058141e-4,
                    ],
                ],
            ),
            (
                -40.0,
                3.245312671952809e-1,
                2.139532337993501e-1,
                [
                    [
                        9.374628392556074e-3,
                        1.107317583019484e-2,
                        2.295823757012069e-3,
                        1.537815891657471e-3,
                    ],
                    [
                        9.82010357856085e-3,
                        1.170954555055306e-2,
                        2.424309624387891e-3,
                        1.624132925900975e-3,
                    ],
                    [
                        9.964021150644093e-3,
                        1.189591497814113e-2,
                        2.510271833084058e-3,
                        1.646704119750939e-3,
                    ],
                    [
                        8.80561317568288e-3,
                        1.028645780481639e-2,
                        2.131138286240803e-3,
                        1.429042749326127e-3,
                    ],
                ],
            ),
        ] {
            for (index, (card, want)) in cards.iter().zip(oracle).enumerate() {
                let dc = Dc {
                    temp_k: celsius + KELVIN,
                    ..card.clone()
                };
                let op = dc.evaluate(&inst, 1.5, 1.2, 0.0).unwrap();
                // The coefficient moves neither the threshold nor the
                // saturation voltage: both are those of the plain field.
                for (what, got, want) in [
                    ("vth", op.vth, vth),
                    ("vdsat", op.vdsat, vdsat),
                    ("id", op.id, want[0]),
                    ("gm", op.gm, want[1]),
                    ("gds", op.gds, want[2]),
                    ("gmbs", op.gmb, want[3]),
                ] {
                    assert!(
                        (got - want).abs() <= 1.0e-6 * want.abs(),
                        "{celsius} °C card {index} {what}: {got:e} against the oracle's {want:e}"
                    );
                }
                let id = dc.drain_current(&inst, 1.5, 1.2, 0.0).unwrap();
                assert_eq!(id, op.id, "{celsius} °C card {index}");
            }
        }
    }

    #[test]
    fn the_card_s_own_lambda_switches_velocity_overshoot() {
        // ngspice-47, `velocity_overshoot.sp`, 10 µm by 0.1 µm at
        // (1.5, 1.2, 0) V.
        let inst = wide(1e-7);
        let at = |inst: &Instance, extra: &[(&str, f64)]| {
            overshoot_card(extra).evaluate(inst, 1.5, 1.2, 0.0).unwrap()
        };
        let control = at(&inst, &[]);
        // Omitted, zero or negative on the card, the term is off though the
        // length term scales it above zero (`m158`, `m159`, `m157`).
        for extra in [
            &[("llambda", 1e-10)][..],
            &[("lambda", 0.0), ("llambda", 1e-10)],
            &[("lambda", -1e-9), ("llambda", 4e-10)],
        ] {
            assert_eq!(at(&inst, extra), control, "{extra:?}");
        }
        // Above zero on the card, the scaled value acts with either sign:
        // it raises the current above zero and lowers it below, through the
        // length term (`m148`) and the width term (`m156`) alike.
        let on = at(&inst, &[("lambda", 1e-9)]);
        let by_length = at(&inst, &[("lambda", 1e-9), ("llambda", -2e-10)]);
        let by_width = at(&inst, &[("lambda", 1e-9), ("wlambda", -2e-8)]);
        assert!(on.id > control.id && by_length.id < control.id);
        assert!((by_width.id - by_length.id).abs() <= 1e-12 * by_length.id);
        // Neither moves the overdrive, the saturation voltage or the
        // effective drain voltage, which the oracle forms before the term.
        for op in [&on, &by_length] {
            assert_eq!(
                (op.vth, op.vgsteff, op.vdsat, op.vdseff),
                (control.vth, control.vgsteff, control.vdsat, control.vdseff)
            );
        }
        // A coefficient the geometry scales to zero leaves the current of
        // the control (`m150`, at 0.2 µm).
        let long = wide(2e-7);
        let zero = at(&long, &[("lambda", 1e-9), ("llambda", -2e-10)]);
        let long_control = at(&long, &[]);
        assert!((zero.id - long_control.id).abs() <= 1e-9 * long_control.id);
        assert!((zero.id - 4.20912402916949e-3).abs() <= 1e-6 * zero.id);
        // The CLM length keeps the plain field on the 4.5 line and takes the
        // scaled one on the 4.6 line, which differs in nothing else here.
        let four_six = at(&inst, &[("lambda", 1e-9), ("version", 4.6)]);
        assert!(four_six.id > on.id);
        assert_eq!(at(&inst, &[("version", 4.6)]).id, control.id);
    }

    #[test]
    fn the_4_5_line_prints_the_slopes_of_the_clm_length_at_the_scaled_field() {
        // ngspice-47, `velocity_overshoot.sp`, 10 µm by 0.1 µm at
        // (1.5, 1.2, 0) V. On the 4.5 line the CLM length `Leff + Vdsat /
        // Esat` keeps the plain field in value, and the conductances the
        // oracle prints carry the slopes of the scaled one: its `gds` is
        // 0.31 % above the slope of the current at `lambda = 1e-9` and 1.9 %
        // at `1e-8`, which the deck holds at `2e-4`. Without the coefficient,
        // and on the 4.6 line, the printed conductance is the slope.
        let inst = wide(1e-7);
        let printed_over_slope = |extra: &[(&str, f64)]| {
            let dc = overshoot_card(extra);
            let h = 1e-5;
            let id = |vds: f64| dc.drain_current(&inst, vds, 1.2, 0.0).unwrap();
            let slope = (id(1.5 + h) - id(1.5 - h)) / (2.0 * h);
            dc.evaluate(&inst, 1.5, 1.2, 0.0).unwrap().gds / slope
        };
        assert!((printed_over_slope(&[]) - 1.0).abs() < 1e-6);
        assert!((printed_over_slope(&[("lambda", 1e-9)]) - 1.003137).abs() < 1e-5);
        assert!((printed_over_slope(&[("lambda", 1e-8)]) - 1.019207).abs() < 1e-5);
        for lambda in [1e-9, 1e-8] {
            let ratio = printed_over_slope(&[("lambda", lambda), ("version", 4.6)]);
            assert!((ratio - 1.0).abs() < 1e-6, "{lambda:e}: {ratio}");
        }
    }

    #[test]
    fn a_velocity_overshoot_that_reverses_the_saturation_field_is_refused() {
        // 10 µm by 0.1 µm at (1.5, 1.2, 0) V with `lambda` scaled to -5e-9
        // and -6e-9: the factor on `Esat Leff` is -0.21 and -0.46. On the
        // 4.5 line ngspice-47 prints a negative drain current
        // (`tests/bsim4_decks/refused/velocity_overshoot_reversed_field.sp`),
        // on the 4.6 line it cannot solve the operating point
        // (`tests/bsim4_decks/aborted/velocity_overshoot_reversed_field.sp`).
        let inst = wide(1e-7);
        let reason = Unsupported(
            "a saturation field that velocity overshoot (lambda) leaves at or below zero",
        );
        for (version, llambda) in [(4.5, -6e-10), (4.5, -7e-10), (4.6, -6e-10)] {
            let dc =
                overshoot_card(&[("version", version), ("lambda", 1e-9), ("llambda", llambda)]);
            assert_eq!(dc.evaluate(&inst, 1.5, 1.2, 0.0), Err(reason.clone()));
            assert_eq!(dc.drain_current(&inst, 1.5, 1.2, 0.0), Err(reason.clone()));
            // The coefficient does not reach the threshold.
            assert_eq!(
                dc.vth(&inst, 1.5, 1.2, 0.0),
                overshoot_card(&[("version", version)]).vth(&inst, 1.5, 1.2, 0.0)
            );
        }
        // The refusal is of the bias, not of the card: at Vds = 0.05 V the
        // bracket of (5.9.3) is small, the factor is above zero and the
        // oracle's point is held (`m155` of `velocity_overshoot.sp`).
        let dc = overshoot_card(&[("lambda", 1e-9), ("llambda", -6e-10)]);
        let low = dc.evaluate(&inst, 0.05, 1.2, 0.0).unwrap();
        for (what, got, want) in [
            ("id", low.id, 1.228237474449122e-3),
            ("gm", low.gm, 1.430546323335061e-3),
            ("gds", low.gds, 2.110237802623268e-2),
        ] {
            assert!(
                (got - want).abs() <= 1.0e-6 * want.abs(),
                "{what}: {got:e} against the oracle's {want:e}"
            );
        }
    }

    /// The `base` card of `mobility_universal.sp`: the intrinsic card at
    /// `mobmod = 2` with `ua = 1e-15` and no temperature coefficients of the
    /// mobility, as the deck's copies away from 27 °C write it.
    fn universal_card(extra: &[(&str, f64)]) -> Dc {
        let mut dc = intrinsic_card();
        for (name, value) in [("mobmod", 2.0), ("ua", 1.0e-15), ("ua1", 0.0), ("uc1", 0.0)] {
            assert!(dc.params.set(name, value), "{name}");
        }
        for (name, value) in extra {
            assert!(dc.params.set(name, *value), "{name}");
        }
        dc
    }

    #[test]
    fn the_universal_mobility_of_mobmod_2_holds_the_oracle_digits() {
        // ngspice-47, `mobility_universal.sp` and its 125 °C and -40 °C
        // copies, 10 µm by 1 µm at (0.05, 1.5, 0) V: `m1`, the `base` card,
        // at the three temperatures.
        let inst = wide(1e-6);
        let base = universal_card(&[]);
        // An omitted `ua` takes `1e-15` on a `mobmod = 2` card, and `ub` and
        // `ud` leave the BSIM4.5 drain current unchanged on `m2` to `m4`.
        let mut omitted_params = intrinsic_card().params;
        omitted_params.ua_given = false;
        assert!(
            omitted_params.set("mobmod", 2.0)
                && omitted_params.set("ua1", 0.0)
                && omitted_params.set("uc1", 0.0)
        );
        assert_eq!(omitted_params.ua, 1.0e-15);
        let omitted = Dc::new(omitted_params, Polarity::Nmos, 27.0);
        let written = universal_card(&[("ub", 1.0e-18), ("ud", 1.0e14)]);
        for (celsius, oracle) in [
            (
                27.0,
                [
                    1.518051073041309e-4, // id
                    2.99999999999958e-1,  // vth
                    1.112042165751153e+0, // vdsat
                    1.015800266652435e-4, // gm
                    2.965597114984017e-3, // gds
                    1.503484441282513e-5, // gmbs
                ],
            ),
            (
                125.0,
                [
                    1.017723825689875e-4, // id
                    2.640846243544473e-1, // vth
                    1.159284785462628e+0, // vdsat
                    6.526522445265242e-5, // gm
                    1.990176601893361e-3, // gds
                    9.191634495144478e-6, // gmbs
                ],
            ),
            (
                -40.0,
                [
                    2.17999700030329e-4,  // id
                    3.245543894718885e-1, // vth
                    1.079563442198047e+0, // vdsat
                    1.502564193312187e-4, // gm
                    4.255563974816572e-3, // gds
                    2.297611648504185e-5, // gmbs
                ],
            ),
        ] {
            let at = |dc: &Dc| Dc {
                temp_k: celsius + KELVIN,
                ..dc.clone()
            };
            let op = at(&base).evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
            assert_eq!(
                op,
                at(&omitted).evaluate(&inst, 0.05, 1.5, 0.0).unwrap(),
                "{celsius} °C: the omitted ua"
            );
            assert_eq!(
                op,
                at(&written).evaluate(&inst, 0.05, 1.5, 0.0).unwrap(),
                "{celsius} °C: ub and ud written"
            );
            for (what, got, want) in [
                ("id", op.id, oracle[0]),
                ("vth", op.vth, oracle[1]),
                ("vdsat", op.vdsat, oracle[2]),
                ("gm", op.gm, oracle[3]),
                ("gds", op.gds, oracle[4]),
                ("gmbs", op.gmb, oracle[5]),
            ] {
                assert!(
                    (got - want).abs() <= 1.0e-6 * want.abs(),
                    "{celsius} °C {what}: {got:e} against the oracle's {want:e}"
                );
            }
        }
        // `m15`: a written `vfb = 0` puts the flat-band term below zero, where
        // the oracle floors it, so the field is `Vgsteff / Toxe` alone.
        let floored = universal_card(&[("vfb", 0.0)])
            .evaluate(&inst, 0.05, 1.5, 0.0)
            .unwrap();
        for (what, got, want) in [
            ("id", floored.id, 1.643240299356161e-4),
            ("gm", floored.gm, 1.159635673736193e-4),
            ("gds", floored.gds, 3.210148262626639e-3),
        ] {
            assert!(
                (got - want).abs() <= 1.0e-6 * want.abs(),
                "the floored flat-band term, {what}: {got:e} against the oracle's {want:e}"
            );
        }
        // `m18` beside `m19`: the threshold the stress shifts is the `VTH0`
        // of the field. The stressed card prints the control that writes the
        // shifted `vth0`, to the oracle's digits.
        let mut stressed = universal_card(&[("vfb", -0.5)]);
        for (name, value) in [("kvth0", 5.0e-8), ("saref", 3.0e-6), ("sbref", 3.0e-6)] {
            assert!(stressed.params.set(name, value), "{name}");
        }
        let control = universal_card(&[("vfb", -0.5), ("vth0", 0.3714285713928572)]);
        let stressed_inst = Instance {
            sa: 0.5e-6,
            sb: 0.5e-6,
            ..inst
        };
        let op = stressed.evaluate(&stressed_inst, 0.05, 1.5, 0.0).unwrap();
        // The control's `vth0` is the oracle's printed shift, fifteen digits
        // of it; the current and the conductances agree to a part in 1e9.
        let control_op = control.evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
        for (got, want) in [
            (op.id, control_op.id),
            (op.gm, control_op.gm),
            (op.gds, control_op.gds),
            (op.gmb, control_op.gmb),
        ] {
            assert!(
                (got - want).abs() <= 1.0e-9 * want.abs(),
                "{got:e} against {want:e}"
            );
        }
        for (what, got, want) in [
            ("id", op.id, 1.538468403062474e-4),
            ("vth", op.vth, 3.71428571392815e-1),
            ("gm", op.gm, 1.165417371094738e-4),
            ("gmbs", op.gmb, 1.72748007298508e-5),
        ] {
            assert!(
                (got - want).abs() <= 1.0e-6 * want.abs(),
                "the stressed card, {what}: {got:e} against the oracle's {want:e}"
            );
        }
        // `m39`: a negative `ua` below the limit of the mobility denominator.
        let limited = universal_card(&[("ua", -4.0e-15)])
            .evaluate(&inst, 0.05, 1.5, 0.0)
            .unwrap();
        for (what, got, want) in [
            ("id", limited.id, 1.45786229538518e-3),
            ("gm", limited.gm, 2.330796154358346e-3),
            ("gds", limited.gds, 2.84701180084612e-2),
        ] {
            assert!(
                (got - want).abs() <= 1.0e-6 * want.abs(),
                "below the denominator limit, {what}: {got:e} against the oracle's {want:e}"
            );
        }
        // A non-finite geometry-scaled exponent still fails both current
        // entry points. The threshold does not need the mobility.
        let refused = universal_card(&[("weu", f64::INFINITY)]);
        let reason = Unsupported("a non-finite mobility exponent (eu)");
        assert_eq!(refused.evaluate(&inst, 0.05, 1.5, 0.0), Err(reason.clone()));
        assert_eq!(refused.drain_current(&inst, 0.05, 1.5, 0.0), Err(reason));
        assert!(refused.vth(&inst, 0.05, 1.5, 0.0).is_ok());
        // `m7`: `eu = 0` is held; the degradation is then `ua + uc Vbseff`.
        let unit_field = universal_card(&[("eu", 0.0)])
            .evaluate(&inst, 0.05, 1.5, 0.0)
            .unwrap();
        assert!((unit_field.id - 1.907064721708812e-4).abs() <= 1.0e-6 * 1.907064721708812e-4);
        // The same effective exponent from a negative base and a length term.
        let cancelled = universal_card(&[("eu", -1.0), ("leu", 1.0)]);
        assert_eq!(
            cancelled.evaluate(&inst, 0.05, 1.5, 0.0).unwrap(),
            unit_field
        );
    }

    /// The `base` card of `mobility_high_k.sp`: the intrinsic card on the
    /// 4.6 line at `mobmod = 3`, the high-k model, with `ua = 1e-9`,
    /// `uc = -4.65e-11` and no temperature coefficients of the mobility,
    /// `ud = 0`, as the deck's copies away from 27 °C write it.
    fn high_k_card(extra: &[(&str, f64)]) -> Dc {
        let mut dc = intrinsic_card();
        for (name, value) in [
            ("version", 4.6),
            ("mobmod", 3.0),
            ("ua", 1.0e-9),
            ("uc", -4.65e-11),
            ("ud", 0.0),
            ("ua1", 0.0),
            ("ub1", 0.0),
            ("uc1", 0.0),
        ] {
            assert!(dc.params.set(name, value), "{name}");
        }
        for (name, value) in extra {
            assert!(dc.params.set(name, *value), "{name}");
        }
        dc
    }

    /// The high-k mobility of `mobmod = 3` is the `ua` and `uc` terms of
    /// the universal model over a field in MV/cm: the card prints the
    /// `mobmod = 2` card beside it in `mobility_high_k.sp`, whose `ua` and
    /// `uc` are scaled by `(1e-8 / 6)^eu`.
    #[test]
    fn the_high_k_mobility_of_mobmod_3_holds_the_oracle_digits() {
        // ngspice-47, `mobility_high_k.sp` and its 125 °C and -40 °C
        // copies, 10 µm by 1 µm at (0.05, 1.5, 0) V: `m1`, the `base` card,
        // at the three temperatures, and `m2`, the same card at
        // `Vbs = -1.5 V`, where `uc` enters.
        let inst = wide(1e-6);
        let base = high_k_card(&[]);
        for (celsius, oracle) in [
            (
                27.0,
                [
                    1.907064720638448e-4, // id
                    2.999999999999579e-1, // vth
                    1.199999997881798e+0, // vgsteff
                    1.111789954660988e+0, // vdsat
                    4.953369355988979e-2, // vdseff
                    1.658628206201853e-4, // gm
                    3.725517807818716e-3, // gds
                    2.468482087641895e-5, // gmbs
                ],
            ),
            (
                125.0,
                [
                    1.287805315205723e-4, // id
                    2.640846243544473e-1, // vth
                    1.235914987813859e+0, // vgsteff
                    1.159100224134977e+0, // vdsat
                    4.955339072464104e-2, // vdseff
                    1.085926562920947e-4, // gm
                    2.518307877082122e-3, // gds
                    1.538579090847505e-5, // gmbs
                ],
            ),
            (
                -40.0,
                [
                    2.725202157964567e-4, // id
                    3.245543894718885e-1, // vth
                    1.175445610523294e+0, // vgsteff
                    1.079223076663327e+0, // vdsat
                    4.951909388798792e-2, // vdseff
                    2.422316583074983e-4, // gm
                    5.319776929785123e-3, // gds
                    3.723306022956067e-5, // gmbs
                ],
            ),
        ] {
            let at = |dc: &Dc| Dc {
                temp_k: celsius + KELVIN,
                ..dc.clone()
            };
            let op = at(&base).evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
            for (what, got, want) in [
                ("id", op.id, oracle[0]),
                ("vth", op.vth, oracle[1]),
                ("vgsteff", op.vgsteff, oracle[2]),
                ("vdsat", op.vdsat, oracle[3]),
                ("vdseff", op.vdseff, oracle[4]),
                ("gm", op.gm, oracle[5]),
                ("gds", op.gds, oracle[6]),
                ("gmbs", op.gmb, oracle[7]),
            ] {
                assert!(
                    (got - want).abs() <= 1.0e-6 * want.abs(),
                    "{celsius} °C {what}: {got:e} against the oracle's {want:e}"
                );
            }
            // `m9`, the `mobmod = 2` twin of the base card: the same
            // degradation through the field in V/m and `ua` and `uc` in
            // its units.
            let scale = (1.0e-8_f64 / 6.0).powf(1.67);
            let twin = at(&universal_card(&[
                ("version", 4.6),
                ("ua", 1.0e-9 * scale),
                ("uc", -4.65e-11 * scale),
                ("ub", 0.0),
                ("ud", 0.0),
            ]))
            .evaluate(&inst, 0.05, 1.5, 0.0)
            .unwrap();
            for (what, got, want) in [
                ("id", op.id, twin.id),
                ("gm", op.gm, twin.gm),
                ("gds", op.gds, twin.gds),
                ("gmbs", op.gmb, twin.gmb),
            ] {
                assert!(
                    (got - want).abs() <= 1.0e-9 * want.abs(),
                    "{celsius} °C {what}: {got:e} against the twin's {want:e}"
                );
            }
        }
        // `m2`: `uc` enters as `ua + uc Vbseff`.
        let body = base.evaluate(&inst, 0.05, 1.5, -1.5).unwrap();
        for (what, got, want) in [
            ("id", body.id, 1.628922760586819e-4),
            ("gm", body.gm, 1.653733402554028e-4),
            ("gds", body.gds, 3.174256628470043e-3),
        ] {
            assert!(
                (got - want).abs() <= 1.0e-6 * want.abs(),
                "at Vbs = -1.5 V, {what}: {got:e} against the oracle's {want:e}"
            );
        }
        // `m21`, the `dflt` card that omits `ua`, `uc` and `ud`: on the 4.6
        // line they default to `1e-9`, `-4.65e-11` and 0, the values of the
        // base card, and `ub` and `ub1` do not enter (`m84`, the `all` card).
        let mut omitted = intrinsic_card();
        omitted.params.ua_given = false;
        omitted.params.uc_given = false;
        omitted.params.uc1_given = false;
        omitted.params.ud_given = false;
        assert!(
            omitted.params.set("version", 4.6)
                && omitted.params.set("mobmod", 3.0)
                && omitted.params.set("ua1", 0.0)
        );
        assert_eq!(
            (omitted.params.ua, omitted.params.uc, omitted.params.ud),
            (1.0e-9, -4.65e-11, 0.0)
        );
        let written = high_k_card(&[("ub", 1.0e-19), ("ub1", -1.0e-15)]);
        for dc in [&omitted, &written] {
            let op = dc.evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
            assert!((op.id - 1.907064720638448e-4).abs() <= 1.0e-6 * 1.907064720638448e-4);
        }
        // The model holds whichever of `version` and `mobmod` the card
        // writes first.
        for order in [["version", "mobmod"], ["mobmod", "version"]] {
            let mut card = intrinsic_card();
            for name in order {
                let value = if name == "version" { 4.6 } else { 3.0 };
                assert!(card.params.set(name, value), "{name}");
            }
            for (name, value) in [
                ("ua", 1.0e-9),
                ("uc", -4.65e-11),
                ("ud", 0.0),
                ("ua1", 0.0),
                ("ub1", 0.0),
                ("uc1", 0.0),
            ] {
                assert!(card.params.set(name, value), "{name}");
            }
            assert_eq!(card.params, base.params, "{order:?}");
            assert_eq!(
                card.evaluate(&inst, 0.05, 1.5, 0.0).unwrap(),
                base.evaluate(&inst, 0.05, 1.5, 0.0).unwrap(),
                "{order:?}"
            );
        }
    }

    #[test]
    fn the_mobility_exponents_are_floored_after_geometry_scaling() {
        let inst = wide(1e-6);
        for (model, exponent, length) in [(2, "eu", "leu"), (3, "eu", "leu"), (3, "ucs", "lucs")] {
            let card = |extra: &[(&str, f64)]| {
                let mut dc =
                    high_k_card(&[("mobmod", f64::from(model)), ("ua", 0.2), ("ud", 30.0)]);
                for &(name, value) in extra {
                    assert!(dc.params.set(name, value));
                }
                dc
            };
            let control = card(&[(exponent, 0.0)])
                .evaluate(&inst, 0.05, 1.5, 0.0)
                .unwrap();
            for (name, value) in [(exponent, -1.0), (length, -2.0)] {
                let reset = card(&[(name, value)]);
                assert_eq!(reset.evaluate(&inst, 0.05, 1.5, 0.0).unwrap(), control);
                assert_eq!(
                    reset.drain_current(&inst, 0.05, 1.5, 0.0).unwrap(),
                    control.id
                );
                assert_eq!(reset.vth(&inst, 0.05, 1.5, 0.0).unwrap(), control.vth);
            }
        }
    }

    #[test]
    fn the_high_k_exponent_scales_with_temperature_on_short_and_long_channels() {
        let inst = wide(1e-6);
        // The high-k model takes its own ud term on short channels and
        // away from tnom, for either sign of the coefficient.
        for ud in [1.0e14, -5.0] {
            let mut card = high_k_card(&[("ud", ud)]);
            for temp in [27.0, 125.0, -40.0] {
                card.temp_k = temp + KELVIN;
                for device in [&inst, &wide(0.15e-6)] {
                    let point = card.evaluate(device, 0.05, 1.5, 0.0).unwrap();
                    assert_eq!(
                        card.drain_current(device, 0.05, 1.5, 0.0).unwrap(),
                        point.id
                    );
                    assert_eq!(card.vth(device, 0.05, 1.5, 0.0).unwrap(), point.vth);
                }
            }
            card.temp_k = 125.0 + KELVIN;
            assert!(card.params.set("version", 4.5) && card.params.set("mobmod", 0.0));
            assert!(card.evaluate(&inst, 0.05, 1.5, 0.0).is_ok());
        }
        let mut default = intrinsic_card();
        default.params.ud_given = false;
        assert!(default.params.set("version", 4.6) && default.params.set("mobmod", 3.0));
        assert_eq!(default.params.ud, 0.0);
        assert!(default.evaluate(&inst, 0.05, 1.5, 0.0).is_ok());
        default.temp_k = 125.0 + KELVIN;
        assert!(default.evaluate(&inst, 0.05, 1.5, 0.0).is_ok());
        // The additive law for ud1 and the power law for ucste act
        // independently. A card with both coefficients folded into the
        // nominal parameters has the same current and conductances.
        let mut graded = high_k_card(&[("ud1", 100.0), ("ucste", 1.0)]);
        for temp in [27.0, 125.0, -40.0] {
            graded.temp_k = temp + KELVIN;
            let ratio = graded.temp_k / (27.0 + KELVIN);
            let mut control = high_k_card(&[
                ("ud", 100.0 * (ratio - 1.0)),
                ("ucs", 1.67 * ratio),
                ("ucste", 0.0),
            ]);
            control.temp_k = graded.temp_k;
            let point = |card: &Dc| card.evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
            assert_eq!(point(&graded), point(&control));
        }
        graded.temp_k = 125.0 + KELVIN;
        assert!(graded.params.set("ucste", 1e6));
        let reason = Unsupported("a non-finite temperature-adjusted mobility exponent (ucs)");
        assert_eq!(graded.evaluate(&inst, 0.05, 1.5, 0.0), Err(reason.clone()));
        assert_eq!(graded.drain_current(&inst, 0.05, 1.5, 0.0), Err(reason));
        assert!(graded.vth(&inst, 0.05, 1.5, 0.0).is_ok());
    }

    /// The `ud` term of the high-k model at `mobmod = 3` is
    /// `ud [2 / (1 + Vgsteff / Vgsteff,Vth)]^ucs` over the overdrive of
    /// (3.1.6) at the threshold with the body bias at zero. The record of
    /// the term is `1 / X2 = 1 / 2 + Vgsteff / (2 Vgsteff,Vth)`, read off
    /// the oracle as `ud / (id(ud = 0) / id - 1)` at `ud = 1e16` and
    /// `ucs = 1` on 10 µm by 100 µm devices at `tnom`
    /// (`docs/bsim4.md`, "The high-k mobility model").
    #[test]
    fn the_ud_term_of_mobmod_3_holds_the_oracle_digits_at_tnom() {
        let pair = |extra: &[(&str, f64)], polarity| {
            let card = |mobmod: f64, ud: f64| {
                let mut dc = Dc::new(intrinsic_card().params, polarity, 27.0);
                for (name, value) in [
                    ("version", 4.6),
                    ("mobmod", mobmod),
                    ("ua", 0.0),
                    ("uc", 0.0),
                    ("ud", ud),
                    ("ucs", 1.0),
                ] {
                    assert!(dc.params.set(name, value), "{name}");
                }
                for (name, value) in extra {
                    assert!(dc.params.set(name, *value), "{name}");
                }
                dc
            };
            (card(0.0, 0.0), card(3.0, 1.0e16))
        };
        // ngspice-47: the card, the gate bias, the body bias, the drain
        // bias, the length and the polarity of each record, and `1 / X2`.
        for (extra, vgs, vbs, vds, l, pmos, oracle) in [
            (&[][..], 1.5, 0.0, 0.05, 100e-6, false, 3.0059210756e1),
            (&[][..], 0.0, 0.0, 0.05, 100e-6, false, 5.0005970563e-1),
            (&[][..], 0.3, 0.0, 0.05, 100e-6, false, 1.0000005357e0),
            (&[][..], 0.5, 0.0, 0.05, 100e-6, false, 5.3035997839e0),
            (&[][..], 1.0, 0.0, 0.05, 100e-6, false, 1.7742743716e1),
            (&[][..], 3.0, 0.0, 0.05, 100e-6, false, 6.7008223914e1),
            (&[][..], 6.0, 0.0, 0.05, 100e-6, false, 1.4090625014e2),
            (
                &[("vth0", 0.6)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                2.2669402275e1,
            ),
            (
                &[("nfactor", 0.0)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                2.7231812107e1,
            ),
            (
                &[("nfactor", 2.0)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                3.3886753688e1,
            ),
            (
                &[("voff", 0.1)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                6.3390044181e3,
            ),
            (
                &[("voff", -0.15)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                1.6461891134e1,
            ),
            (
                &[("minv", 0.1)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                3.0981018865e1,
            ),
            (
                &[("cit", 1.0e-4)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                3.0321867837e1,
            ),
            (
                &[("toxe", 2.0e-9), ("toxm", 2.0e-9), ("toxp", 2.0e-9)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                4.0926254137e1,
            ),
            (
                &[("toxe", 8.0e-9)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                1.8812294672e1,
            ),
            (
                &[("toxm", 2.0e-9)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                2.3921380789e1,
            ),
            (&[][..], 1.5, -1.5, 0.05, 100e-6, false, 2.5878576357e1),
            (
                &[("ngate", 5.0e18)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                1.9733560450e1,
            ),
            (
                &[("lucs", 100.0)][..],
                1.5,
                0.0,
                0.05,
                100e-6,
                false,
                9.0355560887e2,
            ),
            (
                &[("vth0", -0.3)][..],
                -1.5,
                0.0,
                -0.05,
                100e-6,
                true,
                3.0059210756e1,
            ),
        ] {
            let polarity = if pmos { Polarity::Pmos } else { Polarity::Nmos };
            let (control, graded) = pair(extra, polarity);
            let inst = wide(l);
            let here = |dc: &Dc| dc.evaluate(&inst, vds, vgs, vbs).unwrap().id;
            let record = 1.0e16 / (here(&control) / here(&graded) - 1.0);
            assert!(
                (record - oracle).abs() <= 3.0e-6 * oracle,
                "{extra:?}: 1 / X2 {record:e}, oracle {oracle:e}"
            );
        }
        // The exponent: `ucs` of 0.5 and 2 are the powers of the record.
        let (_, graded) = pair(&[], Polarity::Nmos);
        let mut half = graded.clone();
        assert!(half.params.set("ucs", 0.5));
        let mut square = graded.clone();
        assert!(square.params.set("ucs", 2.0));
        let inst = wide(100e-6);
        let x2: f64 = 1.0 / 3.0059210756e1;
        let control = pair(&[], Polarity::Nmos).0;
        let id0 = control.evaluate(&inst, 0.05, 1.5, 0.0).unwrap().id;
        for (dc, power, oracle) in [(&half, 0.5, 5.4826297341e0), (&square, 2.0, 9.0355560887e2)] {
            let here = dc.evaluate(&inst, 0.05, 1.5, 0.0).unwrap().id;
            let record = 1.0e16 / (id0 / here - 1.0);
            assert!(
                (record - oracle).abs() <= 3.0e-6 * oracle,
                "ucs = {power}: 1 / X2^ucs {record:e}, oracle {oracle:e}"
            );
            assert!((x2.powf(power) - 1.0 / oracle).abs() <= 1.0e-6 / oracle);
        }
    }

    /// The intrinsic card at `mobmod` with the mobility coefficients of the
    /// vertical field, `uc` written.
    fn mobility_card(mobmod: i32, ua: f64, ub: f64, ud: f64, uc: f64) -> Dc {
        let mut dc = intrinsic_card();
        for (name, value) in [
            ("mobmod", mobmod as f64),
            ("ua", ua),
            ("ub", ub),
            ("ud", ud),
            ("uc", uc),
        ] {
            assert!(dc.params.set(name, value));
        }
        dc
    }

    /// ngspice-47 on `mobility_body_factor.sp`: at `mobmod = 1` the body
    /// coefficient scales the two vertical-field terms of the mobility by
    /// `1 + uc Vbseff`, `ud` stays outside, and the limit acts on the scaled
    /// degradation. A card of `mobmod = 1` at one body bias is then the card
    /// of `mobmod = 0` whose `ua` and `ub` carry the factor.
    #[test]
    fn the_body_factor_of_mobmod_1_scales_the_vertical_field_terms() {
        let inst = wide(1e-6);
        let (vds, vgs, vbs) = (0.05, 0.8, -1.5);
        let mobmod_1 = mobility_card(1, 1e-10, 0.0, 0.0, -0.05);
        let vbseff = mobmod_1
            .body::<false>(&mobmod_1.size(&inst).unwrap(), vbs)
            .vbs_eff
            .value;
        assert!(vbseff < -1.49 && vbseff > -1.5);
        let close = |a: f64, b: f64| {
            assert!(
                (a - b).abs() <= 1e-9 * b.abs().max(1e-300),
                "{a:e} against {b:e}"
            );
        };
        let held = |a: f64, b: f64| {
            assert!(
                (a - b).abs() <= 1e-5 * b.abs().max(1e-300),
                "{a:e} against the oracle's {b:e}"
            );
        };
        for (ua, ub, ud, uc) in [
            (1e-10, 0.0, 0.0, -0.05),
            (1e-10, 0.0, 0.0, 0.05),
            (1e-10, 1e-18, 0.0, -0.05),
            (1e-10, 0.0, 1e14, -0.05),
            (-3e-9, 0.0, 0.0, -0.05),
        ] {
            let factor = 1.0 + uc * vbseff;
            let one = mobility_card(1, ua, ub, ud, uc)
                .evaluate(&inst, vds, vgs, vbs)
                .unwrap();
            let zero = mobility_card(0, ua * factor, ub * factor, ud, 0.0)
                .evaluate(&inst, vds, vgs, vbs)
                .unwrap();
            for (a, b) in [
                (one.id, zero.id),
                (one.gm, zero.gm),
                (one.vdsat, zero.vdsat),
            ] {
                close(a, b);
            }
        }
        // The body conductance carries the slope of the factor, which the
        // equivalent card of `mobmod = 0` lacks: `gmbs` is the oracle's.
        let one = mobility_card(1, 1e-10, 0.0, 0.0, -0.05)
            .evaluate(&inst, vds, vgs, vbs)
            .unwrap();
        held(one.id, 4.663616895610923e-05);
        held(one.gm, 1.555271006488117e-04);
        held(one.gds, 8.604107827027235e-04);
        held(one.gmb, 1.423048480036917e-05);
        // The `ud` term is outside the factor: scaling it too moves the
        // current by more than the tolerance of the decks.
        let factor = 1.0 - 0.05 * vbseff;
        let one = mobility_card(1, 1e-10, 0.0, 1e15, -0.05)
            .evaluate(&inst, vds, vgs, vbs)
            .unwrap()
            .id;
        let outside = mobility_card(0, 1e-10 * factor, 0.0, 1e15, 0.0)
            .evaluate(&inst, vds, vgs, vbs)
            .unwrap()
            .id;
        let inside = mobility_card(0, 1e-10 * factor, 0.0, 1e15 * factor, 0.0)
            .evaluate(&inst, vds, vgs, vbs)
            .unwrap()
            .id;
        close(one, outside);
        assert!((one - inside).abs() > 1e-4 * one.abs());

        // At zero body bias the factor is one: `mobmod = 1` repeats `mobmod = 0`
        // in the current and in the gate and drain conductances. The body
        // conductance keeps the slope of the factor: `gmbs` is the oracle's.
        let one = mobility_card(1, 1e-10, 0.0, 0.0, -0.05)
            .evaluate(&inst, vds, vgs, 0.0)
            .unwrap();
        let zero = mobility_card(0, 1e-10, 0.0, 0.0, 0.0)
            .evaluate(&inst, vds, vgs, 0.0)
            .unwrap();
        close(one.id, zero.id);
        close(one.gm, zero.gm);
        held(one.id, 7.348008750709362e-05);
        held(one.gm, 1.567440318800748e-04);
        held(one.gmb, 2.397032400555698e-05);

        // An omitted `uc` takes `-0.0465` on a `mobmod = 1` card.
        let mut omitted = intrinsic_card();
        omitted.params.uc_given = false;
        assert!(omitted.params.set("mobmod", 1.0) && omitted.params.set("ua", 1e-10));
        assert_eq!((omitted.params.uc, omitted.params.uc1), (-0.0465, -0.056));
        let omitted = omitted.evaluate(&inst, vds, vgs, vbs).unwrap();
        let written = mobility_card(1, 1e-10, 0.0, 0.0, -0.0465)
            .evaluate(&inst, vds, vgs, vbs)
            .unwrap();
        close(omitted.id, written.id);
        close(omitted.gmb, written.gmb);
    }

    /// ngspice-47 on `diffusion_resistance.sp`: the intrinsic card with
    /// `rsh = 10`. The oracle solves a fixed resistance of `rsh` times the
    /// squares at each terminal that has positive squares, per device, and
    /// reports the intrinsic device behind it.
    #[test]
    fn the_diffusion_resistance_is_a_fixed_resistance_per_device() {
        let inst = wide(1e-6);
        let with = |nrs: f64, nrd: f64| Instance {
            nrs,
            nrd,
            ..inst.clone()
        };
        let near = |what: &str, got: f64, oracle: f64| {
            assert!(
                (got - oracle).abs() / oracle.abs().max(1e-30) < 2e-6,
                "{what}: {got:e} against the oracle's {oracle:e}"
            );
        };
        let mut dc = intrinsic_card();
        dc.params.set("rsh", 10.0);
        // The control: a negative sheet resistance or squares add
        // nothing, terminal by terminal.
        let control = intrinsic_card().evaluate(&inst, 0.5, 1.5, 0.0).unwrap();
        for (rsh, nrs, nrd) in [(10.0, -1.0, -1.0), (-10.0, 1.0, 1.0)] {
            dc.params.set("rsh", rsh);
            let bare = dc.evaluate(&with(nrs, nrd), 0.5, 1.5, 0.0).unwrap();
            assert_eq!(bare, control, "rsh = {rsh}, nrs = {nrs}, nrd = {nrd}");
        }
        dc.params.set("rsh", 10.0);
        assert_eq!(
            dc.evaluate(&with(-1.0, 1.0), 0.5, 1.5, 0.0).unwrap(),
            dc.evaluate(&with(0.0, 1.0), 0.5, 1.5, 0.0).unwrap()
        );

        // Both resistances. The source one raises the intrinsic body
        // bias, so the threshold and the gate overdrive move with the
        // current.
        let op = dc.evaluate(&with(1.0, 1.0), 0.5, 1.5, 0.0).unwrap();
        near("id", op.id, 1.421649459962245e-3);
        near("vth", op.vth, 3.021453503780848e-1);
        near("vgsteff", op.vgsteff, 1.183638152347086);
        near("vdsat", op.vdsat, 1.098403597013051);
        near("vdseff", op.vdseff, 4.642463294263679e-1);
        near("gm", op.gm, 1.54659863082864e-3);
        near("gds", op.gds, 2.181854816410581e-3);
        near("gmbs", op.gmb, 2.031842408107985e-4);
        near(
            "vth",
            dc.vth(&with(1.0, 1.0), 0.5, 1.5, 0.0).unwrap(),
            3.021453503780848e-1,
        );

        // Each terminal alone, and the squares scaling their own resistance.
        near(
            "the source resistance alone",
            dc.evaluate(&with(1.0, 0.0), 0.5, 1.5, 0.0).unwrap().id,
            1.451151334483352e-3,
        );
        near(
            "the drain resistance alone",
            dc.evaluate(&with(0.0, 1.0), 0.5, 1.5, 0.0).unwrap().id,
            1.476727007530426e-3,
        );
        near(
            "unequal squares",
            dc.evaluate(&with(3.0, 0.5), 0.5, 1.5, 0.0).unwrap().id,
            1.337396285814434e-3,
        );

        // Fingers and multiplicity do not divide the resistance, and
        // reverse operation swaps the operating source and drain.
        let fingers = Instance {
            nf: 4.0,
            ..with(1.0, 1.0)
        };
        near(
            "four fingers",
            dc.evaluate(&fingers, 0.5, 1.5, 0.0).unwrap().id,
            op.id,
        );
        let multiple = Instance {
            m: 3.0,
            ..with(1.0, 1.0)
        };
        near(
            "m = 3",
            dc.evaluate(&multiple, 0.5, 1.5, 0.0).unwrap().id,
            3.0 * op.id,
        );
        // In reverse operation the current leaves the external drain.
        near(
            "reverse",
            -dc.evaluate(&with(1.0, 1.0), -0.5, 1.0, -0.5).unwrap().id,
            op.id,
        );

        // The substrate current crosses the resistance at the operating
        // drain only: the 1 µm by 0.15 µm device at 3 V.
        dc.params.set("alpha0", 1e-6);
        dc.params.set("beta0", 10.0);
        let short = Instance {
            w: 1e-6,
            l: 0.15e-6,
            ..inst.clone()
        };
        let with = |nrs: f64, nrd: f64| Instance {
            nrs,
            nrd,
            ..short.clone()
        };
        let forward = dc.evaluate(&with(1.0, 1.0), 3.0, 1.5, 0.0).unwrap();
        near(
            "id with impact ionisation",
            forward.id,
            1.493265638911961e-3,
        );
        near("isub", forward.isub, 7.478892329487636e-5);
        let reverse = dc.evaluate(&with(1.0, 1.0), -3.0, -1.5, -3.0).unwrap();
        near(
            "reverse id with impact ionisation",
            -reverse.id,
            1.493265638911965e-3,
        );
        near("reverse isub", reverse.isub, 7.478892329487708e-5);
        let drain_only = dc.evaluate(&with(0.0, 1.0), 3.0, 1.5, 0.0).unwrap();
        near(
            "the drain resistance alone with impact ionisation",
            drain_only.id,
            1.535136010028469e-3,
        );
        near("its isub", drain_only.isub, 7.672708300192322e-5);

        // The same with the external resistances of an rdsmod 1 card.
        let mut contact = dc.clone();
        contact.params.set("rdsmod", 1.0);
        contact.params.set("rsw", 0.0);
        contact.params.set("rdw", 0.0);
        contact.params.set("prwg", 0.0);
        let alone = contact.evaluate(&with(0.0, 0.0), 3.0, 1.5, 0.0).unwrap();
        near("the contacts alone, id", alone.id, 1.535133227438246e-3);
        near("the contacts alone, isub", alone.isub, 8.121212889212825e-5);
        let mut resistive = contact.clone();
        resistive.params.set("rsw", 100.0);
        resistive.params.set("rdw", 100.0);
        let external_op = resistive.evaluate(&with(0.0, 0.0), 3.0, 1.5, 0.0).unwrap();
        near(
            "the external resistances, id",
            external_op.id,
            1.211320451533673e-3,
        );
        near(
            "the external resistances, isub",
            external_op.isub,
            4.041919266466304e-5,
        );
        let both_op = resistive.evaluate(&with(1.0, 1.0), 3.0, 1.5, 0.0).unwrap();
        near(
            "external and diffusion, id",
            both_op.id,
            1.18760668949937e-3,
        );
        near(
            "external and diffusion, isub",
            both_op.isub,
            3.81596781315906e-5,
        );
        let backwards = resistive
            .evaluate(&with(0.0, 0.0), -3.0, -1.5, -3.0)
            .unwrap();
        near("reverse, id", -backwards.id, 1.211320453373905e-3);
        near("reverse, isub", backwards.isub, 4.041919296677221e-5);
        dc.params.set("alpha0", 0.0);
        dc.params.set("beta0", 0.0);

        // On an rdsmod 1 card the diffusion resistance replaces the fixed
        // contact and adds to the external resistances; on an rdsmod 0
        // card it adds to the internal one.
        let both = Instance {
            nrs: 1.0,
            nrd: 1.0,
            ..inst.clone()
        };
        let mut external = dc.clone();
        external.params.set("rdsmod", 1.0);
        external.params.set("prwg", 0.0);
        near(
            "the default external resistances and the diffusion ones",
            external.evaluate(&both, 0.5, 1.5, 0.0).unwrap().id,
            1.344056727004215e-3,
        );
        external.params.set("rsw", 0.0);
        external.params.set("rdw", 0.0);
        near(
            "no contact beside a diffusion resistance",
            external.evaluate(&both, 0.5, 1.5, 0.0).unwrap().id,
            op.id,
        );
        let mut internal = dc.clone();
        internal.params.set("rdsw", 200.0);
        internal.params.set("prwg", 0.0);
        near(
            "the internal and the diffusion resistances",
            internal.evaluate(&both, 0.5, 1.5, 0.0).unwrap().id,
            1.343887400187029e-3,
        );
    }

    /// The m10 device of `diffusion_resistance_temperature.sp` at Vbs = 0.5 V
    /// with as = ad = 10 um² on the intrinsic card with `rsh = 10`. In
    /// ngspice-47 the source junction carries `3.221959135e-4 A` at 125 C,
    /// and its drop across the 10 ohm of the source diffusion resistance
    /// moves the intrinsic source: `id` falls from `9.861282967370481e-4 A`
    /// to `9.780667195038171e-4 A` and `vth` rises from `1.770032708937488e-1 V`
    /// to `1.777214311659651e-1 V`. A current the core does not model, at
    /// that size, is refused at every entry point.
    #[test]
    fn a_junction_current_that_moves_a_terminal_is_refused() {
        let inst = Instance {
            nrs: 1.0,
            nrd: 1.0,
            as_: 10.0e-12,
            ad: 10.0e-12,
            temp: 125.0,
            ..Instance::default()
        };
        let mut dc = intrinsic_card();
        dc.params.set("rsh", 10.0);
        dc.temp_k = inst.temp + KELVIN;
        let reason = Unsupported(
            "a body junction current across the resistance of its terminal, which is not modelled",
        );
        for rdsmod in [0.0, 1.0] {
            dc.params.set("rdsmod", rdsmod);
            assert_eq!(dc.evaluate(&inst, 0.5, 1.5, 0.5), Err(reason.clone()));
            assert_eq!(dc.drain_current(&inst, 0.5, 1.5, 0.5), Err(reason.clone()));
            assert_eq!(dc.vth(&inst, 0.5, 1.5, 0.5), Err(reason.clone()));
        }
        // In the cold the oracle's `1e-14 A` diode of the written zeros
        // conducts more at the same forward bias, the thermal voltage being
        // the smaller: 2.7e-4 A at 0.485 V at -40 C, a move of 2.7e-3 V.
        let cold = Instance {
            nrs: 1.0,
            nrd: 1.0,
            ps: 0.0,
            pd: 0.0,
            temp: -40.0,
            ..Instance::default()
        };
        dc.temp_k = cold.temp + KELVIN;
        assert_eq!(dc.evaluate(&cold, 0.5, 1.5, 0.5), Err(reason));
    }

    /// With equal 10 ohm resistances the direct source drop closely tracks
    /// the oracle's change in the observables at these three biases. The
    /// rise of the intrinsic source reduces the junction's forward bias. The probes are the intrinsic card
    /// with `rsh = 10`, at 125 C with 10 um² on each junction and at 27 C
    /// with the areas and perimeters written as zero, which select the
    /// oracle's `1e-14 A` diode in its 4.5.0 path; without the geometry the
    /// oracle prints the digits the core gives.
    #[test]
    fn the_terminal_junction_estimate_is_the_oracle_s_displacement() {
        let geometry = [
            (
                125.0,
                10.0e-12,
                (0.5, 1.5, 0.5),
                [
                    9.78066719503817e-4,
                    1.777214311659651e-1,
                    1.309275307226978e+00,
                ],
            ),
            (
                125.0,
                10.0e-12,
                (0.5, 0.5, 0.5),
                [
                    9.491819261099134e-5,
                    1.758889399845528e-1,
                    3.03281325856024e-1,
                ],
            ),
            (
                27.0,
                0.0,
                (0.5, 1.5, 0.5),
                [
                    1.528132369961439e-3,
                    2.106889501909887e-1,
                    1.274015955175862e+00,
                ],
            ),
        ];
        for (temp, area, bias @ (vds, vgs, vbs), [oracle_id, oracle_vth, oracle_vgsteff]) in
            geometry
        {
            let inst = Instance {
                nrs: 1.0,
                nrd: 1.0,
                as_: area,
                ad: area,
                ps: 0.0,
                pd: 0.0,
                temp,
                ..Instance::default()
            };
            let mut card = intrinsic_card();
            card.params.set("rsh", 10.0);
            card.temp_k = temp + KELVIN;
            let dc = card.for_current(&inst).unwrap();
            let nodes = dc.external_nodes(&inst, [vds, vgs, vbs], None).unwrap();
            let biases = nodes.junction_biases(vbs, None);
            let currents = [
                dc.junction_current_bound(&inst, biases[0], Junction::Source),
                dc.junction_current_bound(&inst, biases[1], Junction::Drain),
            ];
            let [source, drain] = nodes.junction_drops(currents);
            assert!(
                source > 0.0 && drain.abs() <= 1.0e-3 * source,
                "the source moves by {source:e} V and the drain by {drain:e} V"
            );
            let intrinsic = |source: f64, drain: f64| -> Result<(f64, f64, f64), Unsupported> {
                let body = dc.body_node(&inst, drain - source, vgs - source, vbs - source)?;
                Ok((drain - source, vgs - source, body))
            };
            let (d, g, b) = intrinsic(nodes.source, nodes.drain).unwrap();
            let nominal = dc.biased(&inst, d, g, b).unwrap();
            let (d, g, b) = intrinsic(nodes.source + source, nodes.drain + drain).unwrap();
            let moved = dc.biased(&inst, d, g, b).unwrap();
            for (what, got, without, oracle) in [
                ("id", moved.id, nominal.id, oracle_id),
                ("vth", moved.vth, nominal.vth, oracle_vth),
                ("vgsteff", moved.vgsteff, nominal.vgsteff, oracle_vgsteff),
            ] {
                let estimate = (got - without) / without;
                let measured = (oracle - without) / without;
                assert!(
                    estimate * measured > 0.0
                        && estimate.abs() >= 0.95 * measured.abs()
                        && (estimate / measured - 1.0).abs() <= 0.25,
                    "{what} at {temp} C, {bias:?}: the estimate moves it by {estimate:e}, the oracle by {measured:e}"
                );
            }
        }
    }

    /// A junction current whose drop across the resistance of its terminal
    /// moves no observable by more than half the tolerance leaves the card
    /// evaluated. On the same card at 27 C, with 10 um² on each junction,
    /// ngspice-47 prints `id = 1.528180695826215e-3 A` and
    /// `vth = 2.106861586782921e-1 V` at (0.5, 1.5, 0.5) V against
    /// `1.528186068141541e-3 A` and `2.106858483486918e-1 V` without the
    /// areas, and at (0.5, 1.5, 0.3) V `1.482928024176948e-3 A` and
    /// `vth = 2.522355963298407e-1 V` against `1.482928026528539e-3 A` and
    /// `2.522355962192794e-1 V`: moves of `3.5e-6` and `1.6e-9`. The core,
    /// which leaves the junction current out, is held to both within
    /// `1e-5`; with the areas and perimeters written as zero at the first
    /// bias, `id = 1.528132369961439e-3 A` and `vth = 2.106889501909887e-1 V`,
    /// within `1e-4`; and at zero and reverse bias the written zeros leave
    /// the digits where they were (`1.421649459962197e-3 A` against
    /// `1.421649459962245e-3 A`).
    #[test]
    fn a_junction_current_that_barely_moves_a_terminal_is_held() {
        let areas = Instance {
            nrs: 1.0,
            nrd: 1.0,
            as_: 10.0e-12,
            ad: 10.0e-12,
            ..Instance::default()
        };
        let written = Instance {
            nrs: 1.0,
            nrd: 1.0,
            ps: 0.0,
            pd: 0.0,
            ..Instance::default()
        };
        let omitted = Instance {
            nrs: 1.0,
            nrd: 1.0,
            ..Instance::default()
        };
        for rdsmod in [0.0, 1.0] {
            let mut dc = intrinsic_card();
            dc.params.set("rsh", 10.0);
            dc.params.set("rdsmod", rdsmod);
            for inst in [&areas, &written] {
                for bias in [(0.5, 1.5, 0.0), (0.5, 1.5, 0.5), (0.5, 1.5, 0.3)] {
                    assert_eq!(
                        dc.evaluate(inst, bias.0, bias.1, bias.2),
                        dc.evaluate(&omitted, bias.0, bias.1, bias.2),
                        "rdsmod={rdsmod}, {bias:?}"
                    );
                    assert_eq!(
                        dc.vth(inst, bias.0, bias.1, bias.2),
                        dc.vth(&omitted, bias.0, bias.1, bias.2)
                    );
                }
            }
            if rdsmod == 0.0 {
                let held = dc.evaluate(&areas, 0.5, 1.5, 0.5).unwrap();
                assert!((held.id / 1.528180695826215e-3 - 1.0).abs() < 1e-5);
                assert!((held.vth / 2.106861586782921e-1 - 1.0).abs() < 1e-5);
                let held = dc.evaluate(&areas, 0.5, 1.5, 0.3).unwrap();
                assert!((held.id / 1.482928024176948e-3 - 1.0).abs() < 1e-5);
                assert!((held.vth / 2.522355963298407e-1 - 1.0).abs() < 1e-5);
                // The written zeros select the oracle's `1e-14 A` diode in
                // its 4.5.0 path: `ibs = 1.376726018799477e-6 A` there, a
                // move of `3.5e-5`.
                let held = dc.evaluate(&written, 0.5, 1.5, 0.5).unwrap();
                assert!((held.id / 1.528132369961439e-3 - 1.0).abs() < 1e-4);
                assert!((held.vth / 2.106889501909887e-1 - 1.0).abs() < 1e-4);
            }
        }
        // A terminal without a resistance is not moved by its junction,
        // however large its current; the same junction behind the 10 ohm of
        // its diffusion resistance, at a forward body bias of 0.7 V, is.
        let bare = intrinsic_card();
        assert!(bare.evaluate(&areas, 0.5, 1.5, 0.7).is_ok());
        let mut source_only = intrinsic_card();
        source_only.params.set("rsh", 10.0);
        let unmoved = Instance {
            nrs: 0.0,
            ad: 0.0,
            ..areas.clone()
        };
        let moved = Instance {
            ad: 0.0,
            ..areas.clone()
        };
        assert!(source_only.evaluate(&unmoved, 0.5, 1.5, 0.7).is_ok());
        let reason = Unsupported(
            "a body junction current across the resistance of its terminal, which is not modelled",
        );
        assert_eq!(source_only.evaluate(&moved, 0.5, 1.5, 0.7), Err(reason));
    }

    #[test]
    fn gate_edge_junction_and_gidl_behind_resistance_are_refused() {
        // ngspice-47: with jswgs = 1e-9 the m10 device at Vbs = 0.5 V carries
        // 1.999946 mA and id = 936.402 uA; with agidl = 1e-5, bgidl = 1e8 at
        // (2.5, 0.5, -0.5) V igidl = 3.404309 mA and gds moves by 4.26 %.
        let inst = Instance {
            nrs: 1.0,
            nrd: 1.0,
            ..Instance::default()
        };
        let junction =
            Unsupported("a gate-edge junction current (jswgs, jswgd) behind a terminal resistance");
        let leakage =
            Unsupported("gate-induced drain leakage (agidl) behind a terminal resistance");
        for rdsmod in [0.0, 1.0] {
            for name in ["jswgs", "jswgd"] {
                let mut dc = intrinsic_card();
                dc.params.set("rsh", 10.0);
                dc.params.set("rdsmod", rdsmod);
                dc.params.set(name, 1.0e-9);
                assert_eq!(dc.evaluate(&inst, 0.5, 1.5, 0.5), Err(junction.clone()));
            }
            // Drain side forward, and the mirrored source side in reverse,
            // where the external source is the operating drain.
            for bias in [(2.5, 0.5, -0.5), (-2.5, -2.0, -0.5)] {
                let mut dc = intrinsic_card();
                dc.params.set("rsh", 10.0);
                dc.params.set("rdsmod", rdsmod);
                dc.params.set("agidl", 1.0e-5);
                dc.params.set("bgidl", 1.0e8);
                let got = dc.evaluate(&inst, bias.0, bias.1, bias.2);
                assert_eq!(got, Err(leakage.clone()), "{bias:?} rdsmod={rdsmod}");
            }
            // Negligible leakage at a bias below the band-bending threshold.
            let mut dc = intrinsic_card();
            dc.params.set("rsh", 10.0);
            dc.params.set("rdsmod", rdsmod);
            dc.params.set("agidl", 1.0e-5);
            assert!(dc.evaluate(&inst, 0.5, 1.5, 0.0).is_ok());
            // The 4.5 oracle does not read the gate-induced source leakage
            // parameters: a 4.5 card that writes them alone evaluates as the
            // card without them. The 4.6 line reads them (ngspice-47,
            // `version=4.62`, `agisl=1e-7 bgisl=1e6 cgisl=0.1 egisl=0`,
            // `(-0.1, -0.1, -0.5) V`: `igisl = 3.88651 uA`), so the same
            // card there is refused, and its control without `agisl` is not.
            let mut plain = intrinsic_card();
            plain.params.set("rsh", 10.0);
            plain.params.set("rdsmod", rdsmod);
            let mut source = plain.clone();
            for name in ["agisl", "bgisl", "cgisl", "egisl"] {
                source.params.set(name, 1.0e-5);
            }
            source.params.release = Release::Bsim45;
            plain.params.release = Release::Bsim45;
            assert_eq!(
                source.evaluate(&inst, 2.5, 0.5, -0.5),
                plain.evaluate(&inst, 2.5, 0.5, -0.5),
                "rdsmod={rdsmod}"
            );
            let mut active = plain.clone();
            active.params.release = Release::Bsim46;
            for (name, value) in [
                ("agisl", 1.0e-7),
                ("bgisl", 1.0e6),
                ("cgisl", 0.1),
                ("egisl", 0.0),
            ] {
                active.params.set(name, value);
            }
            let source_leakage =
                Unsupported("gate-induced source leakage (agisl) behind a terminal resistance");
            for vds in [-0.1, 0.1] {
                assert_eq!(
                    active.evaluate(&inst, vds, -0.1, -0.5),
                    Err(source_leakage.clone()),
                    "vds={vds} rdsmod={rdsmod}"
                );
            }
            // A gate above the physical source switches GISL off in
            // either direction, even with a reverse-biased body.
            assert!(active.evaluate(&inst, 0.5, 0.3, -0.5).is_ok());
            assert!(active.evaluate(&inst, -0.3, 0.1, -0.5).is_ok());
            active.params.set("agisl", 0.0);
            assert!(
                active.evaluate(&inst, -0.1, -0.1, -0.5).is_ok(),
                "rdsmod={rdsmod}"
            );
            // At 10 megohms the source drop matters even below 1 nA:
            // ngspice-47 gives 0.3874 nA for the reverse probe.
            active.params.set("rsh", 1e7);
            let source_resistance = Instance { nrd: 0.0, ..inst };
            assert!(active
                .evaluate(&source_resistance, -0.1, -0.1, -0.5)
                .is_ok());
            active.params.set("agisl", 1e-11);
            assert_eq!(
                active.evaluate(&source_resistance, -0.1, -0.1, -0.5),
                Err(source_leakage),
                "rdsmod={rdsmod}"
            );
        }
    }

    #[test]
    fn sub_nanoamp_gidl_across_a_large_resistance_is_refused() {
        // ngspice-47, `rsh=1e7 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0`,
        // `nrd=1`, `(0.1, 0, -0.4) V`: `igidl = 0.387 nA` shifts the intrinsic
        // drain by 3.87 mV and `gds` by 13.6 %.
        let inst = Instance {
            nrd: 1.0,
            ..Instance::default()
        };
        let mut dc = intrinsic_card();
        dc.params.set("rsh", 1.0e7);
        assert!(dc.evaluate(&inst, 0.1, 0.0, -0.4).is_ok());
        for (name, value) in [
            ("agidl", 1.0e-11),
            ("bgidl", 1.0e6),
            ("cgidl", 0.1),
            ("egidl", 0.0),
        ] {
            dc.params.set(name, value);
        }
        assert_eq!(
            dc.evaluate(&inst, 0.1, 0.0, -0.4),
            Err(Unsupported(
                "gate-induced drain leakage (agidl) behind a terminal resistance"
            ))
        );
    }

    #[test]
    fn a_zero_body_bias_coefficient_switches_terminal_leakage_off() {
        // ngspice-47, `rsh=1e7`, `w=10u l=1u`, no junction geometry: with
        // `cgidl = 0` (4.5, drain, `nrd=1 nrs=0`, `(0.1, 0, -0.4) V`) and
        // `cgisl = 0` (4.62, source, `nrd=0 nrs=1`, `(-0.1, -0.1, -0.5) V`)
        // the leakage is exactly zero and `gds = 12.726583 pS`, as with the
        // prefactor at zero. Only a nonzero C turns on 0.387409 nA.
        let probes = [
            (Release::Bsim45, "gidl", (1.0, 0.0), (0.1, 0.0, -0.4)),
            (Release::Bsim46, "gisl", (0.0, 1.0), (-0.1, -0.1, -0.5)),
        ];
        for (release, kind, (nrd, nrs), (vds, vgs, vbs)) in probes {
            let inst = Instance {
                nrd,
                nrs,
                ..Instance::default()
            };
            let name = |prefix: &str| format!("{prefix}{kind}");
            let mut dc = intrinsic_card();
            dc.params.release = release;
            dc.params.set("rsh", 1.0e7);
            if kind == "gisl" {
                dc.params.set("agidl", 0.0);
            }
            for (prefix, value) in [("a", 1.0e-11), ("b", 1.0e6), ("c", 0.0), ("e", 0.0)] {
                dc.params.set(&name(prefix), value);
            }
            assert!(dc.evaluate(&inst, vds, vgs, vbs).is_ok(), "{kind} c=0");
            let mut off = dc.clone();
            off.params.set(&name("a"), 0.0);
            assert_eq!(
                dc.evaluate(&inst, vds, vgs, vbs),
                off.evaluate(&inst, vds, vgs, vbs),
                "{kind}"
            );
            dc.params.set(&name("c"), 0.1);
            assert!(dc.evaluate(&inst, vds, vgs, vbs).is_err(), "{kind} c=0.1");
        }
    }

    #[test]
    fn a_negative_source_drain_resistance_is_refused_at_both_entry_points() {
        let inst = wide(1e-6);
        for rdsw in [-1.0, -10.0, -100.0] {
            let mut c = intrinsic_card();
            assert!(c.params.set("paramchk", 0.0));
            c.params.set("rdsw", rdsw);
            let reason = Err(Unsupported("a negative source/drain resistance (rdsw)"));
            assert_eq!(c.drain_current(&inst, 0.5, 1.5, 0.0), reason);
            assert_eq!(c.evaluate(&inst, 0.5, 1.5, 0.0).map(|op| op.id), reason);
            // A checked card is clamped where the geometry is confirmed
            // (`a_negative_internal_resistance_is_clamped_at_the_checked_geometry`)
            // and refused elsewhere.
            let mut checked = intrinsic_card();
            checked.params.set("rdsw", rdsw);
            let unconfirmed = Err(Unsupported(
                "a source/drain resistance that is negative without a confirmed parameter check at this geometry",
            ));
            assert_eq!(
                checked.drain_current(&inst, 0.5, 1.5, 0.0),
                unconfirmed.clone()
            );
            assert_eq!(
                checked.evaluate(&inst, 0.5, 1.5, 0.0).map(|op| op.id),
                unconfirmed
            );
        }
    }

    /// ngspice-47 keeps a negative internal minimum on an unchecked card. At
    /// `rdsw = 0` it prints the slopes of its current
    /// (`resistance_negative.sp`, which holds the values). Under a nonzero
    /// `rdsw` its printed `gm` departs from them from an onset that moves
    /// with the bias and with `prwg`, so the core refuses the pair.
    #[test]
    fn a_negative_minimum_resistance_is_kept_on_an_unchecked_card_without_rdsw() {
        let inst = wide(1e-6);
        let mut dc = intrinsic_card();
        for (name, value) in [
            ("vth0", 0.3),
            ("toxe", 4e-9),
            ("k1", 0.275),
            ("k2", 0.0),
            ("vsat", 8e4),
            ("paramchk", 0.0),
            ("rdsw", 0.0),
            ("rdswmin", -50.0),
        ] {
            assert!(dc.params.set(name, value));
        }
        assert!(dc.evaluate(&inst, 3.0, 1.5, 0.0).is_ok());

        let under = Unsupported(
            "a negative minimum source/drain resistance (rdswmin) under a nonzero gated resistance (rdsw)",
        );
        for (rdsw, rdswmin, held) in [
            (0.0, -50.0, true),
            (0.0, -1000.0, true),
            (200.0, -50.0, false),
            (200.0, -60.0, false),
            (200.0, -300.0, false),
            (2000.0, -800.0, false),
            (50.0, -50.0, false),
        ] {
            let mut c = intrinsic_card();
            for (name, value) in [
                ("vth0", 0.3),
                ("toxe", 4e-9),
                ("k1", 0.275),
                ("k2", 0.0),
                ("vsat", 8e4),
                ("paramchk", 0.0),
                ("rdsw", rdsw),
                ("rdswmin", rdswmin),
            ] {
                assert!(c.params.set(name, value));
            }
            let result = c.drain_current(&inst, 3.0, 1.5, 0.0).map(|_| ());
            if held {
                assert!(result.is_ok(), "rdsw = {rdsw}, rdswmin = {rdswmin}");
            } else {
                assert_eq!(
                    result,
                    Err(under.clone()),
                    "rdsw = {rdsw}, rdswmin = {rdswmin}"
                );
                assert_eq!(
                    c.evaluate(&inst, 3.0, 1.5, 0.0).map(|_| ()),
                    Err(under.clone())
                );
            }
            assert!(c.vth(&inst, 3.0, 1.5, 0.0).is_ok());
        }

        // -100 ohm on this device passes half the channel resistance at a high
        // gate bias, where ngspice-47 prints `nan`.
        assert!(dc.params.set("rdswmin", -1000.0));
        assert!(dc.evaluate(&inst, 3.0, 1.5, 0.0).is_ok());
        for vds in [0.5, 3.0] {
            let cancelled = Unsupported(
                "a negative source/drain resistance of half the channel resistance or more",
            );
            assert_eq!(
                dc.evaluate(&inst, vds, 3.0, 0.0).map(|_| ()),
                Err(cancelled.clone())
            );
            assert_eq!(dc.drain_current(&inst, vds, 3.0, 0.0), Err(cancelled));
        }
    }

    /// (5.7.15): the DITS Early voltage is `F_rout / pdits` times
    /// `1 + (1 + pditsl Leff) exp(pditsd Vds)`, and the current takes a third
    /// factor on the drain bias in excess of Vdseff. The oracle's 10 um x 1 um
    /// device of `dits_output_conductance.sp` at `Vds = 3 V`, `Vgs = 1.5 V`.
    #[test]
    fn dits_multiplies_the_current_after_the_other_output_terms() {
        let inst = wide(1e-6);
        let mut plain = intrinsic_card();
        plain.params.set("pclm", 0.5);
        let mut dits = plain.clone();
        for (name, value) in [("pdits", 1.0), ("pditsd", 0.0), ("pditsl", 0.0)] {
            assert!(dits.params.set(name, value));
        }
        let reference = plain.evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
        let at = |c: &Dc, vds: f64, id: f64, gds: f64| {
            let op = c.evaluate(&inst, vds, 1.5, 0.0).unwrap();
            assert!(
                ((op.id - id) / id).abs() < 1e-5 && ((op.gds - gds) / gds).abs() < 1e-5,
                "Vds = {vds}: id {} against {id}, gds {} against {gds}",
                op.id,
                op.gds
            );
        };
        // `pdits = 1` with the other coefficients at 0 gives 2 V.
        at(&dits, 3.0, 4.269678385870883e-03, 1.097142596392694e-03);
        let op = dits.evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
        assert_eq!(op.vth, reference.vth);
        assert_eq!(op.vdsat, reference.vdsat);
        assert_eq!(op.vdseff, reference.vdseff);
        // At zero drain bias the term is off: the oracle's conductance is
        // that of the card without DITS.
        let zero = dits.evaluate(&inst, 0.0, 1.5, 0.0).unwrap();
        assert_eq!(zero.id, 0.0);
        assert!(((zero.gds - 3.902746586869581e-03) / 3.902746586869581e-03).abs() < 1e-5);
        // A drain dependence makes the factor fall with Vds: the output
        // conductance turns negative.
        dits.params.set("pditsd", 1.0);
        at(&dits, 3.0, 2.389908473533572e-03, -8.17010699327671e-05);
        // A negative drain dependence is accepted, and a fast one saturates
        // within the first volt.
        dits.params.set("pditsd", -1.0);
        at(&dits, 3.0, 6.149448298208194e-03, 2.275986262718156e-03);
        dits.params.set("pditsd", 5.0);
        at(&dits, 3.0, 2.192926036500245e-03, 2.065383457984097e-06);
        // `pdits = 0` switches the term off whatever the other two are.
        dits.params.set("pdits", 0.0);
        assert_eq!(
            dits.evaluate(&inst, 3.0, 1.5, 0.0).unwrap().id,
            reference.id
        );
    }

    #[test]
    fn the_conductances_stay_on_the_branch_of_the_gate_resistance_pole() {
        // With prwg = -1 the factor 1/(1 + prwg Vgsteff) has a pole near
        // Vgsteff = 1; the oracle's gm there is -0.0459676 S, on the
        // unchecked card of `derivative_branches.sp`.
        let mut c = intrinsic_card();
        c.params.set("rdsw", 200.0);
        c.params.set("prwg", -1.0);
        c.params.set("vsat", 8.0e4);
        c.params.set("paramchk", 0.0);
        let inst = wide(1e-6);
        let op = c.evaluate(&inst, 1.5, 1.3, 0.0).unwrap();
        assert!(
            (op.gm - -0.0459676).abs() < 1e-3 * 0.0459676,
            "gm = {}",
            op.gm
        );
        // Put the pole 5 nV above the operating overdrive so the 10 nV
        // stencil straddles it and the one-sided slopes disagree.
        c.params.set("prwg", -1.0 / (op.vgsteff + 5.0e-9));
        assert_eq!(
            c.evaluate(&inst, 1.5, 1.3, 0.0).unwrap_err(),
            Unsupported("a conductance across a discontinuity of the current")
        );
    }

    /// (5.3.2): the body term of the resistance is `prwb` times the body
    /// helper of the width at bias, added to the reciprocal gate factor before
    /// the smooth floor. The oracle's `Vdsat` on the 10 um x 1 um device of
    /// `resistance_body.sp` at `Vds = 3 V`, `Vgs = 1.5 V` and `vsat = 8e4 m/s`.
    #[test]
    fn the_body_dependence_of_the_resistance_moves_vdsat_as_the_oracle_does() {
        let inst = wide(1e-6);
        let mut card = intrinsic_card();
        for (name, value) in [("rdsw", 200.0), ("vsat", 8.0e4), ("prwg", 0.0)] {
            assert!(card.params.set(name, value));
        }
        let vdsat = |prwb: f64, vbs: f64| {
            let mut c = card.clone();
            assert!(c.params.set("prwb", prwb));
            c.evaluate(&inst, 3.0, 1.5, vbs).unwrap().vdsat
        };
        let at = |prwb: f64, vbs: f64, oracle: f64| {
            assert!(
                ((vdsat(prwb, vbs) - oracle) / oracle).abs() < 1e-7,
                "prwb = {prwb}, Vbs = {vbs}: vdsat = {}",
                vdsat(prwb, vbs)
            );
        };
        at(0.0, -0.3, 0.868448380);
        at(0.3, -0.3, 0.868838236);
        at(-0.3, -0.3, 0.868057041);
        at(0.0, 0.6, 0.870278604);
        at(0.3, 0.6, 0.869028769);
        // A reverse body bias raises the resistance of a positive `prwb`, so
        // the saturation voltage rises; a forward bias lowers it.
        assert!(vdsat(0.3, -0.3) > vdsat(0.0, -0.3));
        assert!(vdsat(0.3, 0.6) < vdsat(0.0, 0.6));
        // The resistance leaves the threshold alone.
        let mut stressed = card.clone();
        stressed.params.set("prwb", 0.3);
        assert_eq!(
            stressed.vth(&inst, 3.0, 1.5, -0.6),
            card.vth(&inst, 3.0, 1.5, -0.6)
        );
    }

    #[test]
    fn negative_scaled_prwg_requires_the_checked_geometry_for_current() {
        let inst = wide(1e-6);
        let mut card = intrinsic_card();
        card.params.set("prwg", 0.5);
        card.params.set("lprwg", -1.0);
        card.params.set("rdsw", 200.0);
        let reason = Unsupported(
            "negative scaled prwg without a confirmed parameter check at this geometry",
        );
        assert_eq!(card.evaluate(&inst, 0.5, 1.5, 0.0), Err(reason.clone()));
        assert_eq!(
            card.drain_current(&inst, 0.5, 1.5, 0.0),
            Err(reason.clone())
        );
        // At intrinsic terminal biases the threshold does not use prwg.
        assert!(card.vth(&inst, 0.5, 1.5, 0.0).is_ok());
        let mut external = card.clone();
        external.params.set("rdsmod", 1.0);
        assert_eq!(external.vth(&inst, 0.5, 1.5, 0.0), Err(reason.clone()));
        let confirmed = card.with_checked_geometry(&inst);
        assert!(confirmed.evaluate(&inst, 0.5, 1.5, 0.0).is_ok());
        for (dimension, value) in [("w", 1e-6), ("l", 0.5e-6), ("nf", 2.0)] {
            let mut other = inst.clone();
            assert!(other.set(dimension, value));
            assert_eq!(
                confirmed.evaluate(&other, 0.5, 1.5, 0.0),
                Err(reason.clone()),
                "{dimension}"
            );
        }
    }

    /// The oracle's parameter check sets a negative `prwg` to zero on a
    /// confirmed geometry and keeps it on an unchecked card. On the 10 µm × 1 µm
    /// device with `rdsw = 200` and `vsat = 8e4 m/s` at `Vds = 0.5 V`,
    /// `Vgs = 1.5 V`, `Vbs = 0`, ngspice-47 prints `vdsat = 0.8802783166 V`
    /// for `prwg = -0.26` and for `prwg = -1` at `paramchk = 1`, the digits
    /// of `prwg = 0`, and `0.8843060199 V` for `prwg = -0.26` at
    /// `paramchk = 0` (`resistance_gate_check.sp`).
    #[test]
    fn a_negative_gate_dependence_of_the_resistance_is_zero_on_a_checked_card() {
        let inst = wide(1e-6);
        let evaluate = |paramchk: i32, prwg: f64| {
            let mut card = intrinsic_card();
            for (name, value) in [("rdsw", 200.0), ("vsat", 8.0e4), ("prwg", prwg)] {
                assert!(card.params.set(name, value));
            }
            assert!(card.params.set("paramchk", f64::from(paramchk)));
            card.with_checked_geometry(&inst)
                .evaluate(&inst, 0.5, 1.5, 0.0)
                .unwrap()
        };
        let same = |a: f64, b: f64| (a - b).abs() <= 1e-12 * b.abs().max(1e-30);
        let plain = evaluate(1, 0.0);
        assert!((plain.vdsat - 0.8802783166487365).abs() < 1e-12);
        for prwg in [-0.26, -1.0, -0.5] {
            let checked = evaluate(1, prwg);
            assert!(
                same(checked.vdsat, plain.vdsat)
                    && same(checked.id, plain.id)
                    && same(checked.gm, plain.gm)
                    && same(checked.gds, plain.gds)
                    && same(checked.gmb, plain.gmb),
                "prwg = {prwg} on a checked card: vdsat {} against {}",
                checked.vdsat,
                plain.vdsat
            );
        }
        let kept = evaluate(0, -0.26);
        assert!((kept.vdsat - 0.8843060199178472).abs() < 1e-12);
        assert!(kept.id < plain.id);
    }

    /// (5.3.1): the oracle adds `rdswmin / (1e6 Weffcj)^wr` to the gated and
    /// floored `rdsw` term, outside the gate and body factors. The operating
    /// point with a minimum is so the one of the card without it whose
    /// `rdsw` is larger by `rdswmin` over the floored gate factor.
    #[test]
    fn the_minimum_resistance_is_added_per_junction_width_outside_the_gate_factor() {
        let inst = wide(1e-6);
        let evaluate = |rdsw: f64, rdswmin: f64, prwg: f64, vbs: f64| {
            let mut c = intrinsic_card();
            for (name, value) in [
                ("rdsw", rdsw),
                ("rdswmin", rdswmin),
                ("vsat", 8.0e4),
                ("prwg", prwg),
                ("paramchk", 0.0),
            ] {
                assert!(c.params.set(name, value));
            }
            c.evaluate(&inst, 1.5, 1.5, vbs).unwrap()
        };
        for (prwg, vbs) in [(0.0, 0.0), (0.5, 0.0), (2.0, 0.0), (-1.0, 0.0), (0.5, -0.6)] {
            let t = 1.0 / (1.0 + prwg * evaluate(200.0, 0.0, prwg, vbs).vgsteff);
            let floor = 0.5 * (t + (t * t + 0.01).sqrt());
            let minimum = evaluate(200.0, 100.0, prwg, vbs);
            let shifted = evaluate(200.0 + 100.0 / floor, 0.0, prwg, vbs);
            assert!(
                ((minimum.vdsat - shifted.vdsat) / shifted.vdsat).abs() < 1e-12
                    && ((minimum.id - shifted.id) / shifted.id).abs() < 1e-12,
                "prwg = {prwg}, Vbs = {vbs}: vdsat {} against {}, id {} against {}",
                minimum.vdsat,
                shifted.vdsat,
                minimum.id,
                shifted.id
            );
        }
        // The minimum alone is a resistance.
        let alone = evaluate(0.0, 200.0, 0.0, 0.0);
        let gated = evaluate(200.0 / (0.5 * (1.0 + 1.01f64.sqrt())), 0.0, 0.0, 0.0);
        assert!(((alone.vdsat - gated.vdsat) / gated.vdsat).abs() < 1e-12);
        assert!(((alone.id - gated.id) / gated.id).abs() < 1e-12);
        // The minimum leaves the threshold and the gate overdrive alone.
        assert_eq!(alone.vth, evaluate(0.0, 0.0, 0.0, 0.0).vth);
        assert_eq!(alone.vgsteff, evaluate(0.0, 0.0, 0.0, 0.0).vgsteff);
    }

    /// (12.4.1) to (12.4.6) at `tempmod = 0`: the oracle adds `prt
    /// (T/Tnom - 1)` to `rdsw` and `rdswmin`, and to the external `rsw`,
    /// `rdw`, `rswmin` and `rdwmin`, each in its own unit. The operating
    /// point with `prt` is so the one of the card without it whose
    /// resistances carry the shift. The oracle sets an external resistance
    /// the shift makes negative to zero. An internal one it sets to zero at
    /// one geometry of the model only, so such a card is refused. The
    /// threshold does not move.
    #[test]
    fn the_series_resistance_gains_its_temperature_coefficient_as_the_oracle_does() {
        let inst = wide(1e-6);
        let close = |a: f64, b: f64| ((a - b) / b).abs() < 1e-12;
        let internal =
            |temp_c: f64, tnom: f64, paramchk: i32, prt: f64, rdsw: f64, rdswmin: f64| {
                let mut c = intrinsic_card();
                for (name, value) in [
                    ("vsat", 8.0e4),
                    ("tnom", tnom),
                    ("prt", prt),
                    ("rdsw", rdsw),
                    ("rdswmin", rdswmin),
                ] {
                    assert!(c.params.set(name, value));
                }
                assert!(c.params.set("paramchk", f64::from(paramchk)));
                Dc::new(c.params, Polarity::Nmos, temp_c)
            };
        let external = |temp_c: f64, tnom: f64, paramchk: i32, prt: f64, resistances: [f64; 4]| {
            let mut c = intrinsic_card();
            for (name, value) in [
                ("rdsmod", 1.0),
                ("prwg", 0.5),
                ("prwb", 0.2),
                ("tnom", tnom),
                ("prt", prt),
                ("rsw", resistances[0]),
                ("rdw", resistances[1]),
                ("rswmin", resistances[2]),
                ("rdwmin", resistances[3]),
            ] {
                assert!(c.params.set(name, value));
            }
            assert!(c.params.set("paramchk", f64::from(paramchk)));
            Dc::new(c.params, Polarity::Nmos, temp_c)
        };
        let shift = |temp_c: f64, tnom: f64| 454.0 * ((temp_c + KELVIN) / (tnom + KELVIN) - 1.0);
        for paramchk in [0, 1] {
            // (125 C, 25 C) raises the resistances, (0 C, -40 C) lowers
            // them and stays positive, (25 C, 25 C) is the nominal
            // temperature, where the coefficient is inert.
            for (temp_c, tnom) in [(125.0, 25.0), (0.0, -40.0), (25.0, 25.0)] {
                let delta = shift(temp_c, tnom);
                for prwg in [0.0, 0.5] {
                    let mut with = internal(temp_c, tnom, paramchk, 454.0, 200.0, 50.0);
                    let mut without =
                        internal(temp_c, tnom, paramchk, 0.0, 200.0 + delta, 50.0 + delta);
                    for dc in [&mut with, &mut without] {
                        assert!(dc.params.set("prwg", prwg));
                    }
                    for (vds, vgs, vbs) in [(3.0, 1.5, 0.0), (0.5, 1.5, -0.6)] {
                        let got = with.evaluate(&inst, vds, vgs, vbs).unwrap();
                        let want = without.evaluate(&inst, vds, vgs, vbs).unwrap();
                        assert!(
                            close(got.vdsat, want.vdsat) && close(got.id, want.id),
                            "internal, paramchk = {paramchk}, prwg = {prwg}, T = {temp_c}, tnom = {tnom}: vdsat {} against {}, id {} against {}",
                            got.vdsat,
                            want.vdsat,
                            got.id,
                            want.id
                        );
                        assert!(
                            close(got.gm, want.gm)
                                && close(got.gds, want.gds)
                                && close(got.gmb, want.gmb),
                            "internal, paramchk = {paramchk}, T = {temp_c}: the conductances"
                        );
                        assert_eq!(got.vth, want.vth);
                    }
                }
            }
            // At -40 C the shift is -98.98 ohm·µm, and a minimum of 50 ohm·µm
            // turns negative. The oracle sets it to zero at one geometry of
            // the model only, the instance it sets up first, and keeps it at
            // the others (ngspice-47 prints 2.310340775374993e-03 A, the
            // current of the card without any resistance, for a card whose
            // `rdsw` and `rdswmin` both turn negative, at that instance), so
            // the card is refused where the geometry is not confirmed. An
            // unchecked card keeps the negative minimum, which here sits
            // under a nonzero `rdsw` and is refused.
            let cold = internal(-40.0, 25.0, 1, 454.0, 200.0, 50.0);
            let reason = Unsupported(
                "a source/drain resistance that is negative without a confirmed parameter check at this geometry",
            );
            assert_eq!(
                cold.evaluate(&inst, 3.0, 1.5, 0.0).map(|_| ()),
                Err(reason.clone())
            );
            assert_eq!(cold.drain_current(&inst, 3.0, 1.5, 0.0), Err(reason));
            assert!(cold.vth(&inst, 3.0, 1.5, 0.0).is_ok());
            // A minimum of 100 ohm·µm stays positive and carries the shift.
            let delta = shift(-40.0, 25.0);
            let kept = internal(-40.0, 25.0, paramchk, 454.0, 200.0, 100.0);
            let without = internal(-40.0, 25.0, paramchk, 0.0, 200.0 + delta, 100.0 + delta);
            assert_eq!(
                kept.evaluate(&inst, 3.0, 1.5, 0.0),
                without.evaluate(&inst, 3.0, 1.5, 0.0)
            );
            // The card's own negative minimum, written so, is clamped or
            // refused as the shifted one is.
            let negative = internal(-40.0, 25.0, 1, 454.0, 200.0, -1.0);
            assert_eq!(
                negative.drain_current(&inst, 3.0, 1.5, 0.0),
                Err(Unsupported(
                    "a source/drain resistance that is negative without a confirmed parameter check at this geometry"
                ))
            );
            let unchecked = internal(-40.0, 25.0, 0, 454.0, 200.0, 50.0);
            assert_eq!(
                unchecked.drain_current(&inst, 3.0, 1.5, 0.0),
                Err(Unsupported(
                    "a negative minimum source/drain resistance (rdswmin) under a nonzero gated resistance (rdsw)"
                ))
            );

            for (temp_c, tnom) in [(125.0, 25.0), (-40.0, 25.0)] {
                let delta = shift(temp_c, tnom);
                // The external resistances are set to zero when negative,
                // whatever the card's parameter check.
                let expected = [100.0, 300.0, 50.0, 150.0].map(|value| (value + delta).max(0.0));
                for (vds, vgs, vbs) in [(3.0, 1.5, 0.0), (0.5, 1.5, -0.6)] {
                    let card = external(temp_c, tnom, paramchk, 454.0, [100.0, 300.0, 50.0, 150.0]);
                    let with = card.evaluate(&inst, vds, vgs, vbs).unwrap();
                    let without = external(temp_c, tnom, paramchk, 0.0, expected)
                        .evaluate(&inst, vds, vgs, vbs)
                        .unwrap();
                    assert_eq!(card.vth(&inst, vds, vgs, vbs), Ok(without.vth));
                    assert_eq!(card.drain_current(&inst, vds, vgs, vbs), Ok(without.id));
                    assert!(
                        close(with.vdsat, without.vdsat) && close(with.id, without.id),
                        "external, paramchk = {paramchk}, T = {temp_c}: vdsat {} against {}, id {} against {}",
                        with.vdsat,
                        without.vdsat,
                        with.id,
                        without.id
                    );
                    assert!(close(with.gds, without.gds) && close(with.gmb, without.gmb));
                }
            }
        }
        // The shift is not a factor on the resistances.
        let hot = internal(125.0, 25.0, 1, 454.0, 200.0, 50.0)
            .evaluate(&inst, 3.0, 1.5, 0.0)
            .unwrap();
        let delta = shift(125.0, 25.0);
        let scaled = internal(
            125.0,
            25.0,
            1,
            0.0,
            200.0 * (1.0 + delta),
            50.0 * (1.0 + delta),
        )
        .evaluate(&inst, 3.0, 1.5, 0.0)
        .unwrap();
        assert!(((hot.id - scaled.id) / scaled.id).abs() > 1e-3);
        // The threshold of a card without terminal resistances does not move.
        assert_eq!(
            internal(-40.0, 25.0, 1, 454.0, 200.0, 50.0).vth(&inst, 3.0, 1.5, 0.0),
            internal(-40.0, 25.0, 1, 0.0, 200.0, 50.0).vth(&inst, 3.0, 1.5, 0.0)
        );
        // The multiplicative law of `tempmod = 1` is held in
        // `the_temperature_model_of_tempmod_1_holds_the_oracle`.
    }

    /// `tempmod = 1` (12.2.6 to 12.2.10, 12.3.2, 12.4.7 to 12.4.12): each
    /// law the selector changes is a factor on the card's value, with the
    /// difference from `tnom` in kelvin: `1 + x1 ΔT` for the mobility
    /// coefficients and the resistances, `1 - at ΔT` for the velocity. At
    /// `tempmod = 0` each coefficient is added instead, times `T/Tnom - 1`.
    /// A card at `tempmod = 1` is so the card at `tempmod = 0` whose
    /// values carry the factor, and ngspice-47 prints the two alike to the
    /// last digit (`temperature_model*.sp`). Everything else is as at
    /// `tempmod = 0`: the threshold (12.1.1), `tvoff` (12.1.3), `ute`, the
    /// stress effect and the thermal voltage. The manual's default `at` is
    /// a gradient for the additive law; under the factor it takes the
    /// velocity below zero above `tnom`, where the oracle's parameter check
    /// is fatal (`aborted/vsat_at_tempmod.sp`).
    #[test]
    fn the_temperature_model_of_tempmod_1_holds_the_oracle() {
        const MOBILITY: [(&str, &str); 4] =
            [("ua", "ua1"), ("ub", "ub1"), ("uc", "uc1"), ("ud", "ud1")];
        const RESISTANCES: [&str; 6] = ["rdsw", "rdswmin", "rsw", "rdw", "rswmin", "rdwmin"];
        // The card at `tempmod = 0` that the laws predict for a card at
        // `tempmod = 1` with `terms`: each value carries its factor and each
        // coefficient is zero.
        fn scaled<'a>(terms: &[(&'a str, f64)], delta: f64) -> Vec<(&'a str, f64)> {
            let get = |name: &str| {
                terms
                    .iter()
                    .rev()
                    .find(|(n, _)| *n == name)
                    .map_or(0.0, |(_, v)| *v)
            };
            let governed = |name: &str| {
                MOBILITY.iter().any(|pair| pair.0 == name || pair.1 == name)
                    || ["vsat", "at", "prt"].contains(&name)
                    || RESISTANCES.contains(&name)
            };
            let mut out: Vec<(&str, f64)> = terms
                .iter()
                .copied()
                .filter(|(name, _)| !governed(name))
                .collect();
            let prt = get("prt");
            for (name, slope) in MOBILITY {
                out.push((name, get(name) * (1.0 + get(slope) * delta)));
                out.push((slope, 0.0));
            }
            out.push(("vsat", get("vsat") * (1.0 - get("at") * delta)));
            out.push(("at", 0.0));
            for name in RESISTANCES {
                out.push((name, get(name) * (1.0 + prt * delta)));
            }
            out.push(("prt", 0.0));
            out
        }
        fn with<'a>(base: &[(&'a str, f64)], extra: &[(&'a str, f64)]) -> Vec<(&'a str, f64)> {
            let mut all = base.to_vec();
            all.extend_from_slice(extra);
            all
        }
        let card = |polarity: Polarity, tempmod: i32, terms: &[(&str, f64)]| {
            let mut c = intrinsic_card();
            for (name, value) in terms {
                assert!(c.params.set(name, *value), "{name}");
            }
            assert!(c.params.set("tempmod", f64::from(tempmod)));
            Dc::new(c.params, polarity, 27.0)
        };
        let compare = |polarity: Polarity,
                       inst: &Instance,
                       tnom: f64,
                       biases: &[(f64, f64, f64)],
                       terms: &[(&str, f64)]| {
            for temp_c in [200.0, 125.0, 60.0, 27.0, -40.0] {
                let temp_k = temp_c + KELVIN;
                let one = Dc {
                    temp_k,
                    ..card(polarity, 1, terms)
                };
                let control = Dc {
                    temp_k,
                    ..card(polarity, 0, &scaled(terms, temp_k - (tnom + KELVIN)))
                };
                for &(vds, vgs, vbs) in biases {
                    let a = one.evaluate(inst, vds, vgs, vbs).unwrap();
                    let b = control.evaluate(inst, vds, vgs, vbs).unwrap();
                    let near = |x: f64, y: f64| ((x - y) / y.abs().max(1e-300)).abs() < 1e-12;
                    assert!(
                        near(a.id, b.id) && near(a.vdsat, b.vdsat) && near(a.vdseff, b.vdseff),
                        "T = {temp_c}, tnom = {tnom}, {terms:?} at ({vds}, {vgs}, {vbs}): id {} against {}, vdsat {} against {}",
                        a.id,
                        b.id,
                        a.vdsat,
                        b.vdsat
                    );
                    assert!(
                        near(a.gm, b.gm) && near(a.gds, b.gds) && near(a.gmb, b.gmb),
                        "T = {temp_c}, tnom = {tnom}, {terms:?}: the conductances at ({vds}, {vgs}, {vbs})"
                    );
                    assert!(
                        near(a.isub, b.isub),
                        "T = {temp_c}, tnom = {tnom}, {terms:?}: isub at ({vds}, {vgs}, {vbs})"
                    );
                    assert_eq!(a.vth, b.vth);
                    assert_eq!(one.drain_current(inst, vds, vgs, vbs), Ok(a.id));
                    assert_eq!(one.vth(inst, vds, vgs, vbs), Ok(a.vth));
                }
            }
        };

        let common: &[(&str, f64)] = &[
            ("vsat", 8.0e4),
            ("at", 1.0e-3),
            ("ua", 1.0e-10),
            ("ua1", 1.0e-12),
            ("ub", 5.0e-19),
            ("ub1", 1.0e-20),
            ("uc", -2.0e-11),
            ("uc1", 1.0e-12),
            ("ud", 2.0e-15),
            ("ud1", 3.0e-16),
            ("rdsw", 200.0),
            ("rdswmin", 100.0),
            ("prt", 2.0e-3),
        ];
        let device = wide(1e-6);
        let n_channel = [
            (3.0, 1.5, 0.0),
            (0.5, 1.5, 0.0),
            (0.5, 1.5, -1.0),
            (0.5, 0.9, 0.5),
            (3.0, 2.5, -1.5),
            (-1.0, 1.5, 0.0),
        ];
        let p_channel = n_channel
            .iter()
            .map(|&(d, g, b)| (-d, -g, -b))
            .collect::<Vec<_>>();
        let n = &n_channel[..];
        // The internal resistances, on a checked and an unchecked card, at
        // three nominal temperatures, with `mobmod = 1`, with the gate,
        // body and width dependence of the resistance, with impact
        // ionisation, on fingers with `m = 3`, and on a short and narrow
        // device.
        compare(Polarity::Nmos, &device, 27.0, n, common);
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(common, &[("paramchk", 0.0)]),
        );
        compare(
            Polarity::Nmos,
            &device,
            25.0,
            n,
            &with(common, &[("tnom", 25.0)]),
        );
        compare(
            Polarity::Nmos,
            &device,
            125.0,
            n,
            &with(common, &[("tnom", 125.0)]),
        );
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(common, &[("mobmod", 1.0)]),
        );
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(common, &[("prwg", 0.5), ("prwb", 0.2), ("wr", 1.2)]),
        );
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(common, &[("alpha0", 1.0e-6), ("beta0", 10.0)]),
        );
        compare(
            Polarity::Nmos,
            &Instance {
                nf: 2.0,
                m: 3.0,
                w: 20e-6,
                ..wide(1e-6)
            },
            27.0,
            n,
            common,
        );
        compare(
            Polarity::Nmos,
            &Instance {
                w: 0.5e-6,
                ..wide(0.15e-6)
            },
            27.0,
            n,
            common,
        );
        // The external resistances.
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(
                common,
                &[
                    ("rdsmod", 1.0),
                    ("rdsw", 0.0),
                    ("rdswmin", 0.0),
                    ("prwg", 0.5),
                    ("prwb", 0.2),
                    ("rsw", 100.0),
                    ("rdw", 300.0),
                    ("rswmin", 100.0),
                    ("rdwmin", 150.0),
                ],
            ),
        );
        // A negative coefficient on each law.
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(
                common,
                &[("ua1", -1.0e-12), ("at", -1.0e-3), ("prt", -2.0e-3)],
            ),
        );
        // The 4.6 line, where the multiplicative law holds too.
        compare(
            Polarity::Nmos,
            &device,
            27.0,
            n,
            &with(common, &[("version", 4.6), ("ud", 0.0), ("ud1", 0.0)]),
        );
        // A p-channel card at the mirrored biases, with and without the
        // stress effect, which keeps its own laws.
        compare(Polarity::Pmos, &device, 27.0, &p_channel, common);
        let stress = [
            ("ku0", 1.0e-7),
            ("kvsat", 0.8),
            ("kvth0", 2.0e-8),
            ("tku0", 0.01),
            ("saref", 1.04e-6),
            ("sbref", 1.04e-6),
        ];
        let stressed = Instance {
            w: 2e-6,
            sa: 0.3e-6,
            sb: 0.9e-6,
            ..wide(0.5e-6)
        };
        compare(Polarity::Nmos, &stressed, 27.0, n, &with(common, &stress));
        compare(
            Polarity::Pmos,
            &stressed,
            27.0,
            &p_channel,
            &with(common, &stress),
        );
        // Every coefficient at zero: the selector then moves nothing, and
        // the threshold (12.1.1), `tvoff` (12.1.3), `ute` and the users of
        // the thermal voltage are as at `tempmod = 0`.
        compare(
            Polarity::Nmos,
            &Instance {
                w: 3e-6,
                ..wide(0.3e-6)
            },
            27.0,
            n,
            &with(
                common,
                &[
                    ("ua1", 0.0),
                    ("ub1", 0.0),
                    ("uc1", 0.0),
                    ("ud1", 0.0),
                    ("at", 0.0),
                    ("prt", 0.0),
                    ("kt1", -0.11),
                    ("kt1l", 2.0e-8),
                    ("kt2", 0.022),
                    ("ute", -1.5),
                    ("tvoff", 0.01),
                    ("voff", -0.12),
                    ("nfactor", 1.5),
                    ("minv", 0.3),
                    ("cit", 2.0e-4),
                    ("cdsc", 5.0e-4),
                    ("cdscd", 2.0e-4),
                    ("cdscb", 1.0e-4),
                    ("dvtp0", 5.0e-8),
                    ("dvtp1", 0.5),
                    ("ngate", 3.0e20),
                ],
            ),
        );

        // The manual's default `at` is a gradient for the additive law. As
        // a factor on a card that omits it, it turns the velocity negative
        // above `tnom`; the oracle's parameter check is fatal there. The
        // threshold does not need the velocity.
        let omitted = card(Polarity::Nmos, 1, &[("vsat", 8.0e4)]);
        assert_eq!(omitted.params.at_, 3.3e4);
        let plain = card(Polarity::Nmos, 0, &[("vsat", 8.0e4)]);
        assert!(omitted.evaluate(&device, 3.0, 1.5, 0.0).is_ok());
        assert_eq!(
            omitted.vth(&device, 3.0, 1.5, 0.0),
            plain.vth(&device, 3.0, 1.5, 0.0)
        );
        let cold = Dc {
            temp_k: -40.0 + KELVIN,
            ..omitted.clone()
        };
        assert!(cold.evaluate(&device, 3.0, 1.5, 0.0).is_ok());
        assert_eq!(
            cold.vth(&device, 3.0, 1.5, 0.0),
            Dc {
                temp_k: -40.0 + KELVIN,
                ..plain.clone()
            }
            .vth(&device, 3.0, 1.5, 0.0)
        );
        let reason = Unsupported(
            "saturation velocity vsat at the temperature of evaluation outside the positive finite range",
        );
        for temp_c in [30.0, 125.0] {
            let hot = Dc {
                temp_k: temp_c + KELVIN,
                ..omitted.clone()
            };
            assert_eq!(
                hot.evaluate(&device, 3.0, 1.5, 0.0).map(|_| ()),
                Err(reason.clone()),
                "T = {temp_c}"
            );
            assert_eq!(
                hot.drain_current(&device, 3.0, 1.5, 0.0),
                Err(reason.clone())
            );
            assert!(hot.vth(&device, 3.0, 1.5, 0.0).is_ok());
        }
        // The oracle keeps a `tempmod` of 2, the model of 1 with the
        // pocket-implant shift of the threshold at the thermal voltage of
        // `tnom`, which is off on this card, and resets any other integer
        // to its default of 0 on the 4.5 line: 3 and -1 are the card at 0
        // (`the_other_integer_selectors_are_read_as_the_oracle_reads_them`
        // and `the_temperature_models_of_tempmod_2_and_3_hold_the_oracle`).
        let other = card(Polarity::Nmos, 2, common);
        assert_eq!(other.params.tempmod, 2);
        let one = card(Polarity::Nmos, 1, common);
        assert_eq!(
            other.vth(&device, 3.0, 1.5, 0.0),
            one.vth(&device, 3.0, 1.5, 0.0)
        );
        assert_eq!(
            other.evaluate(&device, 3.0, 1.5, 0.0),
            one.evaluate(&device, 3.0, 1.5, 0.0)
        );
        assert_eq!(
            other.drain_current(&device, 3.0, 1.5, 0.0),
            one.drain_current(&device, 3.0, 1.5, 0.0)
        );
        let hot = |tempmod: i32| Dc {
            temp_k: 125.0 + KELVIN,
            ..card(Polarity::Nmos, tempmod, common)
        };
        let zero = hot(0);
        assert_ne!(
            zero.evaluate(&device, 3.0, 1.5, 0.0),
            hot(1).evaluate(&device, 3.0, 1.5, 0.0)
        );
        for tempmod in [3, -1] {
            let reset = hot(tempmod);
            assert_eq!(
                reset.evaluate(&device, 3.0, 1.5, 0.0),
                zero.evaluate(&device, 3.0, 1.5, 0.0),
                "tempmod = {tempmod}"
            );
            assert_eq!(
                reset.vth(&device, 3.0, 1.5, 0.0),
                zero.vth(&device, 3.0, 1.5, 0.0),
                "tempmod = {tempmod}"
            );
            assert_eq!(
                reset.drain_current(&device, 3.0, 1.5, 0.0),
                zero.drain_current(&device, 3.0, 1.5, 0.0),
                "tempmod = {tempmod}"
            );
        }
    }

    /// `tempmod = 2`, on either line, is `tempmod = 1` with the
    /// pocket-implant DITS shift of the threshold at the thermal voltage of
    /// `tnom`, with no temperature dependence ((2.21) of the BSIM4.8.0
    /// manual); `tempmod = 3`, on the 4.6 line alone, is `tempmod = 2` with
    /// the mobility coefficients under a power law, `x (T/Tnom)^x1`
    /// ((13.20) to (13.23)), the velocity and the resistances keeping the
    /// factor of `tempmod = 1`. ngspice-47 prints each card beside the
    /// control the laws predict alike to the last digit, the power-law
    /// controls to `8e-12` (`temperature_model_later*.sp`), and resets
    /// `tempmod = 3` to 0 on the 4.5 line with a warning.
    #[test]
    fn the_temperature_models_of_tempmod_2_and_3_hold_the_oracle() {
        const MOBILITY: [(&str, &str); 4] =
            [("ua", "ua1"), ("ub", "ub1"), ("uc", "uc1"), ("ud", "ud1")];
        const POCKET: [(&str, f64); 3] = [("dvtp0", 5.0e-8), ("dvtp1", 0.5), ("nfactor", 1.5)];
        let card = |polarity: Polarity, tempmod: i32, terms: &[(&str, f64)]| {
            let mut c = intrinsic_card();
            for (name, value) in terms {
                assert!(c.params.set(name, *value), "{name}");
            }
            assert!(c.params.set("tempmod", f64::from(tempmod)));
            Dc::new(c.params, polarity, 27.0)
        };
        let common: &[(&str, f64)] = &[
            ("vsat", 8.0e4),
            ("at", 1.0e-3),
            ("ua", 1.0e-10),
            ("ua1", 1.0e-3),
            ("ub", 5.0e-19),
            ("ub1", 1.0e-2),
            ("uc", -2.0e-11),
            ("uc1", 1.0e-2),
            ("ud", 2.0e-15),
            ("ud1", 1.0e-2),
            ("rdsw", 200.0),
            ("rdswmin", 100.0),
            ("prt", 2.0e-3),
        ];
        let device = wide(1e-6);
        let n_channel = [
            (3.0, 1.5, 0.0),
            (0.5, 1.5, 0.0),
            (0.5, 1.5, -1.0),
            (0.5, 0.3, 0.0),
            (0.05, 0.3, 0.0),
        ];
        let p_channel = n_channel
            .iter()
            .map(|&(d, g, b)| (-d, -g, -b))
            .collect::<Vec<_>>();
        let near = |x: f64, y: f64| ((x - y) / y.abs().max(1e-300)).abs() < 1e-12;
        for temp_c in [200.0, 125.0, 27.0, -40.0] {
            let temp_k = temp_c + KELVIN;
            let tnom_k = 27.0 + KELVIN;
            // `tempmod = 2` is the model of 1 itself: the same point to the
            // last bit, the pocket-implant shift being off.
            for (polarity, biases) in [
                (Polarity::Nmos, &n_channel[..]),
                (Polarity::Pmos, &p_channel[..]),
            ] {
                let two = Dc {
                    temp_k,
                    ..card(polarity, 2, common)
                };
                let one = Dc {
                    temp_k,
                    ..card(polarity, 1, common)
                };
                for &(vds, vgs, vbs) in biases {
                    assert_eq!(
                        two.evaluate(&device, vds, vgs, vbs),
                        one.evaluate(&device, vds, vgs, vbs),
                        "T = {temp_c}"
                    );
                    assert_eq!(
                        two.drain_current(&device, vds, vgs, vbs),
                        one.drain_current(&device, vds, vgs, vbs),
                        "T = {temp_c}"
                    );
                    assert_eq!(
                        two.vth(&device, vds, vgs, vbs),
                        one.vth(&device, vds, vgs, vbs),
                        "T = {temp_c}"
                    );
                }
            }
            // With the pocket implant the shift at 2, against its value at
            // 1, is `Tnom/T - 1` of the shift at 1: the thermal voltage of
            // `tnom` against that of the evaluation.
            let mut pocket = common.to_vec();
            pocket.extend_from_slice(&POCKET);
            let plain = Dc {
                temp_k,
                ..card(Polarity::Nmos, 1, common)
            };
            let one = Dc {
                temp_k,
                ..card(Polarity::Nmos, 1, &pocket)
            };
            let two = Dc {
                temp_k,
                ..card(Polarity::Nmos, 2, &pocket)
            };
            for &(vds, vgs, vbs) in &n_channel[..] {
                let shift = one.vth(&device, vds, vgs, vbs).unwrap()
                    - plain.vth(&device, vds, vgs, vbs).unwrap();
                assert!(
                    shift > 0.0,
                    "the pocket implant raises the threshold at ({vds}, {vgs}, {vbs})"
                );
                let moved = two.vth(&device, vds, vgs, vbs).unwrap()
                    - one.vth(&device, vds, vgs, vbs).unwrap();
                assert!(
                    near(moved, shift * (tnom_k / temp_k - 1.0)),
                    "T = {temp_c} at ({vds}, {vgs}, {vbs}): the shift at 2 moved by {moved} against {}",
                    shift * (tnom_k / temp_k - 1.0)
                );
            }
            // `tempmod = 3` on the 4.6 line is `tempmod = 2` with the
            // mobility coefficients under the power law; `ud` is zero on a
            // 4.6 card, so `ud1` moves nothing there.
            let ratio = temp_k / tnom_k;
            let coefficient = |name: &str| common.iter().rev().find(|(n, _)| *n == name).unwrap().1;
            let mut power: Vec<(&str, f64)> = Vec::new();
            for (name, value) in common {
                let scaled = match MOBILITY.iter().find(|pair| pair.0 == *name) {
                    Some(&(_, x1)) => value * ratio.powf(coefficient(x1)),
                    None => *value,
                };
                // `ud` is zero on the 4.6 card, so the power leaves it at
                // zero, and each coefficient is zero on the control, which
                // must not apply the factor of its `tempmod = 2` again.
                let is_coefficient = MOBILITY.iter().any(|pair| pair.1 == *name);
                power.push((
                    *name,
                    if *name == "ud" || is_coefficient {
                        0.0
                    } else {
                        scaled
                    },
                ));
            }
            let mut line: Vec<(&str, f64)> = vec![("version", 4.6), ("ud", 0.0)];
            let three = Dc {
                temp_k,
                ..card(Polarity::Nmos, 3, &{
                    let mut terms = common.to_vec();
                    terms.extend_from_slice(&line);
                    terms
                })
            };
            line.extend_from_slice(&power);
            let control = Dc {
                temp_k,
                ..card(Polarity::Nmos, 2, &line)
            };
            for &(vds, vgs, vbs) in &n_channel[..] {
                let a = three.evaluate(&device, vds, vgs, vbs).unwrap();
                let b = control.evaluate(&device, vds, vgs, vbs).unwrap();
                assert!(
                    near(a.id, b.id) && near(a.vdsat, b.vdsat) && near(a.vdseff, b.vdseff),
                    "T = {temp_c} at ({vds}, {vgs}, {vbs}): id {} against {}",
                    a.id,
                    b.id
                );
                assert!(
                    near(a.gm, b.gm) && near(a.gds, b.gds) && near(a.gmb, b.gmb),
                    "T = {temp_c} at ({vds}, {vgs}, {vbs}): the conductances"
                );
                assert_eq!(a.vth, b.vth, "T = {temp_c}: the threshold does not move");
            }
            // The power law is not the factor of `tempmod = 1`: away from
            // `tnom` the two cards of the 4.6 line differ.
            if temp_c != 27.0 {
                let factor: Vec<(&str, f64)> = common
                    .iter()
                    .map(
                        |(name, value)| match MOBILITY.iter().find(|pair| pair.0 == *name) {
                            Some(&(_, x1)) => {
                                (*name, value * (1.0 + coefficient(x1) * (temp_k - tnom_k)))
                            }
                            None => (*name, *value),
                        },
                    )
                    .collect();
                let mut line: Vec<(&str, f64)> = vec![("version", 4.6)];
                line.extend_from_slice(&factor);
                line.push(("ud", 0.0));
                let one = Dc {
                    temp_k,
                    ..card(Polarity::Nmos, 2, &line)
                };
                assert_ne!(
                    three.evaluate(&device, 1.5, 1.5, 0.0).unwrap().id,
                    one.evaluate(&device, 1.5, 1.5, 0.0).unwrap().id,
                    "T = {temp_c}"
                );
            }
        }
    }

    /// (12.3.1) and (12.3.2) subtract where the laws of the mobility
    /// coefficients and of the resistances add, so the velocity takes the
    /// law the three share with `-at`. Negating a factor negates the
    /// product exactly, and a subtraction is the addition of the negated
    /// operand: the velocity is the subtraction the manual writes to the
    /// last bit, at both selectors, above and below `tnom`, with the
    /// gradient of either law and of either sign.
    #[test]
    fn the_saturation_velocity_is_the_subtraction_the_manual_writes_to_the_last_bit() {
        for (vsat, at) in [
            (8.0e4, 3.3e4),
            (1.1e5, 5.0e4),
            (7.3e4, -2.1e4),
            (9.0e4, 1.0e-3),
            (1.3e5, -7.0e-4),
            (8.0e4, 0.0),
        ] {
            for tnom in [27.0, 25.0, -10.0] {
                for temp_c in [-55.0, -40.0, 0.0, 26.9, 27.0, 85.0, 125.0, 200.0] {
                    let velocity = |tempmod: i32| {
                        let mut dc = intrinsic_card();
                        for (name, value) in [
                            ("vsat", vsat),
                            ("at", at),
                            ("tnom", tnom),
                            ("tempmod", f64::from(tempmod)),
                        ] {
                            assert!(dc.params.set(name, value), "{name}");
                        }
                        Dc {
                            temp_k: temp_c + KELVIN,
                            ..dc
                        }
                        .saturation_velocity_at_temperature()
                    };
                    let (t, t_nominal) = (temp_c + KELVIN, tnom + KELVIN);
                    let written = [
                        vsat - at * (t / t_nominal - 1.0),
                        vsat * (1.0 - at * (t - t_nominal)),
                    ];
                    for (tempmod, expected) in [0, 1].into_iter().zip(written) {
                        assert_eq!(
                            velocity(tempmod).to_bits(),
                            expected.to_bits(),
                            "tempmod = {tempmod}, vsat = {vsat}, at = {at}, tnom = {tnom}, T = {temp_c}"
                        );
                    }
                }
            }
        }
    }

    /// The oracle limits a swing factor below 0.5 with the function that
    /// limits the body factor of `lt`: it joins the identity with its slope
    /// at 0.5, approaches 3/8, and shows in the subthreshold swing.
    #[test]
    fn the_swing_factor_is_limited_below_half() {
        for x in [-1.0e3, -2.0, -0.5, 0.0, 0.25, 0.499, 0.5, 0.501, 1.0, 3.0] {
            let (value, slope) = limited_below_half(x);
            if x.abs() <= 3.0 && x != 0.5 {
                let step = 1.0e-6;
                let numeric = (limited_below_half(x + step).0 - limited_below_half(x - step).0)
                    / (2.0 * step);
                assert!(
                    ((numeric - slope) / slope).abs() < 1.0e-6,
                    "x = {x}: slope {slope} against {numeric}"
                );
            }
            assert!(
                value >= 0.375 && (x >= 0.5 || value > x),
                "x = {x}: {value}"
            );
        }
        assert_eq!(limited_below_half(0.5), (0.5, 1.0));
        assert!((limited_below_half(-1.0e9).0 - 0.375).abs() < 1.0e-9);

        let inst = wide(1e-6);
        let mut limited = intrinsic_card();
        limited.params.set("nfactor", -8.0);
        let sized = limited.size(&inst).unwrap();
        let ndep = limited.params.ndep * 1.0e6;
        let cdep = (ORACLE_EPS_SI * ORACLE_CHARGE * ndep / (2.0 * sized.phis)).sqrt();
        let n = limited_below_half(1.0 - 8.0 * cdep / limited.coxe()).0;
        let current = |vgs: f64| limited.drain_current(&inst, 0.05, vgs, 0.0).unwrap();
        let swing = 0.05 / (current(-0.1) / current(-0.15)).ln();
        assert!(
            ((swing / limited.vt() - n) / n).abs() < 2.0e-4,
            "swing factor {} against {}",
            swing / limited.vt(),
            n
        );
    }

    /// The oracle scales the offset by `1 + tvoff (T - Tnom)`; the card
    /// with the scaled offset gives the same operating point.
    #[test]
    fn the_offset_scales_with_its_temperature_coefficient() {
        let inst = wide(1e-6);
        let evaluate = |voff: f64, tvoff: f64, temp_c: f64| {
            let mut params = intrinsic_card().params;
            params.set("voff", voff);
            params.set("tvoff", tvoff);
            Dc::new(params, Polarity::Nmos, temp_c)
                .evaluate(&inst, 0.05, 0.1, 0.0)
                .unwrap()
        };
        let plain = evaluate(-0.08, 0.0, 27.0);
        let nominal = evaluate(-0.08, 0.01, 27.0);
        assert_eq!(nominal.vgsteff, plain.vgsteff);
        assert_eq!(nominal.id, plain.id);
        for (temp_c, difference) in [(125.0, 98.0), (-40.0, -67.0)] {
            let scaled = evaluate(-0.08, 0.01, temp_c);
            let shifted = evaluate(-0.08 * (1.0 + 0.01 * difference), 0.0, temp_c);
            assert!((scaled.vgsteff / shifted.vgsteff - 1.0).abs() < 1e-12);
            assert!((scaled.id / shifted.id - 1.0).abs() < 1e-12);
            assert!((scaled.gm / shifted.gm - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn nonpositive_device_dimensions_are_refused_before_evaluating_the_bias() {
        let inst = Instance {
            w: 0.1e-6,
            ..wide(1e-6)
        };
        for (name, dimension, reason) in [
            ("lint", inst.l, "invalid effective channel length"),
            ("wint", inst.w, "invalid effective channel width"),
            ("dwc", inst.w, "invalid effective junction width"),
            ("dwj", inst.w, "invalid effective junction width"),
        ] {
            for reduction in [0.5 * dimension, 0.6 * dimension] {
                let mut dc = intrinsic_card();
                dc.params.set("rdsw", 200.0);
                dc.params.set("wr", 0.5);
                dc.params.set(name, reduction);
                assert_eq!(dc.vth(&inst, 0.5, 1.5, 0.0), Err(Unsupported(reason)));
                assert_eq!(dc.evaluate(&inst, 0.5, 1.5, 0.0), Err(Unsupported(reason)));
                assert_eq!(
                    dc.drain_current(&inst, 0.5, 1.5, 0.0),
                    Err(Unsupported(reason))
                );
            }
        }
    }

    #[test]
    fn limits_keep_the_current_finite() {
        let inst = wide(1e-6);
        for (parameter, value, vbs) in [("keta", 0.8, -1.5), ("ua", -3e-9, 0.0)] {
            let mut dc = intrinsic_card();
            dc.params.set(parameter, value);
            let op = dc.evaluate(&inst, 0.5, 1.5, vbs).unwrap();
            assert!(op.id.is_finite() && op.id > 0.0 && op.vdsat.is_finite());
        }
        // A width below 20 nm at bias stays positive.
        let mut dc = intrinsic_card();
        dc.params.set("dwg", 6e-8);
        let narrow = Instance {
            w: 0.1e-6,
            l: 1e-6,
            ..Instance::default()
        };
        assert!(dc.evaluate(&narrow, 0.5, 1.5, 0.0).unwrap().id > 0.0);
    }

    #[test]
    fn card_units_and_diffusion_defaults_follow_the_oracle() {
        // A doping in m^-3 and a mobility in cm^2/(V s) are converted.
        let inst = wide(1e-6);
        let control = intrinsic_card().evaluate(&inst, 0.5, 1.5, 0.0).unwrap().id;
        let mut c = intrinsic_card();
        c.params.set("u0", 400.0);
        assert_eq!(c.evaluate(&inst, 0.5, 1.5, 0.0).unwrap().id, control);
        let mut n = Params::with_polarity(Polarity::Nmos);
        n.set("ndep", 1.7e23);
        n.set("nsd", 1e26);
        assert_eq!((n.ndep, n.nsd), (1.7e17, 1e20));
        // `dwj` follows `dwc`, which follows `wint`, until it is written.
        let size = |extra: &[(&str, f64)]| {
            card(extra)
                .size(&Instance {
                    w: 0.5e-6,
                    l: 1e-6,
                    ..Instance::default()
                })
                .unwrap()
        };
        let inherited = size(&[("wint", 7e-8)]).weffcj;
        assert_eq!(inherited, size(&[("wint", 7e-8), ("dwj", 7e-8)]).weffcj);
        assert_ne!(inherited, size(&[("wint", 7e-8), ("dwj", 0.0)]).weffcj);
        assert_eq!(size(&[("dwc", 7e-8)]).weffcj, size(&[("dwj", 7e-8)]).weffcj);
    }

    /// ngspice-47 on `poly_gate_depletion.sp`: the intrinsic card with
    /// `ngate = 1e21` at `Vds = 0.05 V`.
    #[test]
    fn poly_gate_depletion_lowers_the_overdrive_as_the_oracle_does() {
        let inst = wide(1e-6);
        let mut dc = intrinsic_card();
        dc.params.set("ngate", 1e21);
        let low = dc.evaluate(&inst, 0.05, 1.0, 0.0).unwrap();
        assert!((low.vgsteff - 0.69806672).abs() < 1e-5, "{}", low.vgsteff);
        assert!(
            (low.id - 1.0787516e-4).abs() / 1.0787516e-4 < 2e-5,
            "{}",
            low.id
        );
        let high = dc.evaluate(&inst, 0.05, 6.0, 0.0).unwrap();
        assert!((high.vgsteff - 5.62612587).abs() < 1e-5, "{}", high.vgsteff);
        assert!(
            (high.id - 9.3707746e-4).abs() / 9.3707746e-4 < 2e-5,
            "{}",
            high.id
        );
        // The threshold is not moved.
        assert_eq!(
            low.vth,
            intrinsic_card()
                .evaluate(&inst, 0.05, 1.0, 0.0)
                .unwrap()
                .vth
        );

        // ngate = 1e18 is off, and a doping above 1e24 is read in m^-3.
        let mut off = intrinsic_card();
        off.params.set("ngate", 1e18);
        assert_eq!(
            off.evaluate(&inst, 0.05, 3.0, 0.0).unwrap().vgsteff,
            intrinsic_card()
                .evaluate(&inst, 0.05, 3.0, 0.0)
                .unwrap()
                .vgsteff
        );
        let mut p = Params::with_polarity(Polarity::Nmos);
        assert!(p.set("ngate", 1e30) && p.set("ngate", 1e24));
        assert_eq!(p.ngate, 1e24);
        assert!(p.set("ngate", 1.01e24));
        assert!((p.ngate / 1.01e18 - 1.0).abs() < 1e-12, "{}", p.ngate);
        let mut weak = intrinsic_card();
        weak.params.set("ngate", 1e30);
        assert!((weak.evaluate(&inst, 0.05, 3.0, 0.0).unwrap().vgsteff - 2.7).abs() < 1e-4);
    }

    /// ngspice-47 on `nonsaturation_effect.sp`: `a2` below one lowers `Vdsat`
    /// without and with the series resistance; above one it raises it.
    #[test]
    fn the_non_saturation_coefficient_moves_vdsat_as_the_oracle_does() {
        let inst = wide(1e-6);
        let mut dc = intrinsic_card();
        dc.params.set("a2", 0.96);
        let op = dc.evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
        assert!((op.vdsat - 1.111738394).abs() < 1e-6, "{}", op.vdsat);
        assert!(
            (op.id - 1.9070639e-4).abs() / 1.9070639e-4 < 2e-5,
            "{}",
            op.id
        );
        dc.params.set("paramchk", 0.0);
        dc.params.set("a2", 1.1);
        let raised = dc.evaluate(&inst, 3.0, 1.5, 0.0).unwrap().vdsat;
        assert!((raised - 1.111902450).abs() < 1e-6, "{}", raised);
        // With the resistance: 0.483978 V against 0.501524 V at a2 = 1.
        let short = Instance {
            w: 10e-6,
            l: 0.15e-6,
            ..Instance::default()
        };
        let mut resistive = intrinsic_card();
        resistive.params.set("rdsw", 200.0);
        resistive.params.set("vsat", 8e4);
        resistive.params.set("prwg", 0.0);
        resistive.params.set("a2", 0.96);
        let op = resistive.evaluate(&short, 0.05, 1.5, 0.0).unwrap();
        assert!((op.vdsat - 0.483978309).abs() < 2e-6, "{}", op.vdsat);
        assert!(
            (op.id - 7.8685097e-4).abs() / 7.8685097e-4 < 2e-5,
            "{}",
            op.id
        );
        resistive.params.set("a2", 0.5);
        let op = resistive.evaluate(&short, 3.0, 1.5, 0.0).unwrap();
        assert!((op.vdsat - 0.255767406).abs() < 2e-6, "{}", op.vdsat);
        assert!(
            (op.id - 3.1501719e-3).abs() / 3.1501719e-3 < 2e-5,
            "{}",
            op.id
        );
    }

    /// ngspice-47 on the `base` card of `current_terms.sp` at `paramchk = 0`
    /// and `rdsw = 0`, where `Cclm` is large: an `a2` of 2 leaves the
    /// denominator of the Early voltage (5.8.4) at zero and the oracle prints
    /// a finite `Vdsat` and NaN for the current at every drain bias
    /// (`aborted/a2_two.sp`). At 2.1 and at the negative values the Early
    /// voltage is negative, and the oracle has an operating point only where
    /// the operand of the channel-length modulation is positive: on this card
    /// at the lowest drain bias alone (`nonsaturation_negative.sp` holds the
    /// same laws on cards that solve). At 1.99 the Early voltage is positive.
    #[test]
    fn a_saturation_early_voltage_of_either_sign_follows_the_oracle() {
        let inst = wide(1e-6);
        let mut dc = intrinsic_card();
        dc.params.set("paramchk", 0.0);
        let infinite = Unsupported(
            "a non-saturation coefficient (a2) whose saturation Early voltage is not finite",
        );
        dc.params.set("a2", 2.0);
        for vds in [3.0, 0.5, 0.05] {
            assert_eq!(
                dc.drain_current(&inst, vds, 1.5, 0.0),
                Err(infinite.clone())
            );
            assert_eq!(dc.evaluate(&inst, vds, 1.5, 0.0), Err(infinite.clone()));
        }
        let operand = Unsupported(
            "a non-saturation coefficient (a2) whose Early voltage leaves the channel-length modulation without a positive operand",
        );
        dc.params.set("a2", 2.1);
        for vds in [3.0, 0.5] {
            assert_eq!(dc.drain_current(&inst, vds, 1.5, 0.0), Err(operand.clone()));
            assert_eq!(dc.evaluate(&inst, vds, 1.5, 0.0), Err(operand.clone()));
        }
        let op = dc.evaluate(&inst, 0.05, 1.5, 0.0).unwrap();
        for (got, want) in [
            (op.id, 1.907075055305327e-4),
            (op.vdsat, 1.112438143983282),
            (op.vdseff, 4.953_397_515_404_8e-2),
            (op.gm, 1.658636843904316e-4),
            (op.gds, 3.725539106293223e-3),
            (op.gmb, 2.468_495_256_022_94e-5),
        ] {
            assert!(
                (got - want).abs() / want.abs() < 2e-5,
                "{got:e} against {want:e}"
            );
        }
        for a2 in [-0.005, -0.02, -0.05, -0.5, -5.0] {
            dc.params.set("a2", a2);
            for vds in [3.0, 0.5, 0.05] {
                assert_eq!(
                    dc.drain_current(&inst, vds, 1.5, 0.0),
                    Err(operand.clone()),
                    "a2 = {a2}, Vds = {vds}"
                );
                assert_eq!(
                    dc.evaluate(&inst, vds, 1.5, 0.0),
                    Err(operand.clone()),
                    "a2 = {a2}, Vds = {vds}"
                );
            }
        }
        dc.params.set("a2", 1.99);
        let op = dc.evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
        for (got, want) in [
            (op.id, 2.188971721157345e-3),
            (op.gds, 6.330199602162468e-8),
        ] {
            assert!(
                (got - want).abs() / want.abs() < 2e-5,
                "{got:e} against {want:e}"
            );
        }
    }

    /// The degenerate overrides of the review of #177 on the `base` card of
    /// `current_terms.sp` with `pclm = 0.5` and `paramchk = 0`: ngspice-47
    /// aborts the operating point of each (`tests/bsim4_decks/aborted/`),
    /// and both current entry points refuse the card by the parameter's
    /// name. `xj`, `toxp`, `vsat` and `u0` enter the current only, so
    /// `Dc::vth` keeps the threshold of the control; the doping, `toxe`
    /// and `epsrox` are refused by `Dc::vth` too.
    #[test]
    fn degenerate_card_values_are_refused_by_name_at_both_current_entry_points() {
        let inst = wide(1e-6);
        let degenerate = |terms: &[(&str, f64)], temp_c: f64| {
            let mut dc = intrinsic_card();
            dc.params.set("pclm", 0.5);
            dc.params.set("paramchk", 0.0);
            for (name, value) in terms {
                assert!(dc.params.set(name, *value), "{name}");
            }
            Dc::new(dc.params, Polarity::Nmos, temp_c)
        };
        const XJ: &str = "effective junction depth xj outside the positive finite range";
        const VSAT: &str =
            "saturation velocity vsat at the temperature of evaluation outside the positive finite range";
        const U0: &str =
            "low-field mobility u0 at the temperature of evaluation outside the positive finite range";
        let control = degenerate(&[("xj", 1e-9)], 27.0);
        for (terms, temp_c, reason) in [
            (&[("xj", 0.0)][..], 27.0, XJ),
            (&[("xj", -1e-7)][..], 27.0, XJ),
            (
                &[("toxp", 0.0)][..],
                27.0,
                "physical oxide thickness toxp outside the positive finite range",
            ),
            (
                &[("toxe", 0.0)][..],
                27.0,
                "electrical oxide thickness toxe outside the positive finite range",
            ),
            (&[("vsat", 0.0)][..], 27.0, VSAT),
            (&[("vsat", 1.0e5), ("at", 4.0e5)][..], 127.0, VSAT),
            (&[("u0", 0.0)][..], 27.0, U0),
            (&[("lu0", -0.08)][..], 27.0, U0),
            (
                &[("ndep", 0.0)][..],
                27.0,
                "effective channel doping ndep outside the positive finite range",
            ),
            (
                &[("nsd", 0.0)][..],
                27.0,
                "effective source/drain doping nsd outside the positive finite range",
            ),
            (
                &[("epsrox", 0.0)][..],
                27.0,
                "gate dielectric permittivity epsrox outside the positive finite range",
            ),
        ] {
            let dc = degenerate(terms, temp_c);
            let names: Vec<&str> = terms.iter().map(|(name, _)| *name).collect();
            for error in [
                dc.drain_current(&inst, 2.0, 1.5, 0.0),
                dc.evaluate(&inst, 2.0, 1.5, 0.0).map(|op| op.id),
            ] {
                assert_eq!(error, Err(Unsupported(reason)), "{names:?}");
            }
            let vth = dc.vth(&inst, 2.0, 1.5, 0.0);
            if names
                .iter()
                .all(|name| matches!(*name, "xj" | "toxp" | "vsat" | "at" | "u0" | "lu0"))
            {
                let threshold = degenerate(&[("xj", 1e-9)], temp_c)
                    .vth(&inst, 2.0, 1.5, 0.0)
                    .unwrap();
                assert_eq!(vth, Ok(threshold), "{names:?}");
            } else {
                assert_eq!(vth, Err(Unsupported(reason)), "{names:?}");
            }
        }

        // The positive control: a junction depth of 1 nm solves, at the
        // oracle's `id = 2.143753e-3 A` (`m8` in `current_terms.sp`).
        let op = control.evaluate(&inst, 2.0, 1.5, 0.0).unwrap();
        assert_eq!(control.drain_current(&inst, 2.0, 1.5, 0.0), Ok(op.id));
        assert!(
            (op.id - 2.1437527e-3).abs() / 2.1437527e-3 < 2e-4,
            "{}",
            op.id
        );
        for conductance in [op.gm, op.gds, op.gmb] {
            assert!(conductance.is_finite() && conductance > 0.0, "{op:?}");
        }
    }

    /// ngspice-47: a checked card (`paramchk = 1`) holds `a2` to 0.01
    /// through 1 at its checked geometry; the unchecked card keeps the value
    /// as written (`a2_clm_limits.sp`).
    #[test]
    fn a_checked_card_limits_a2_and_an_unchecked_card_does_not() {
        let short = Instance {
            w: 10e-6,
            l: 0.15e-6,
            ..Instance::default()
        };
        let vdsat = |paramchk: f64, a2: f64| {
            let mut dc = intrinsic_card();
            dc.params.set("rdsw", 200.0);
            dc.params.set("vsat", 8e4);
            dc.params.set("prwg", 0.0);
            dc.params.set("paramchk", paramchk);
            dc.params.set("a2", a2);
            dc.with_checked_geometry(&short)
                .evaluate(&short, 3.0, 1.5, 0.0)
                .unwrap()
                .vdsat
        };
        assert!((vdsat(1.0, 1.0) - 0.501523540).abs() < 2e-6);
        assert_eq!(vdsat(1.0, 1.1), vdsat(1.0, 1.0));
        assert_eq!(vdsat(1.0, 0.005), vdsat(1.0, 0.01));
        assert!((vdsat(0.0, 1.1) - 0.543296075).abs() < 2e-6);
        assert!((vdsat(0.0, 0.005) - 0.002369310).abs() < 2e-6);
    }

    /// The oracle's parameter check reaches one geometry of a model, the one
    /// set up last, and can skip a model altogether. A geometry-scaled `a2`
    /// outside 0.01 through 1 on a checked card is refused without the
    /// confirmation of that geometry, from both current entry points, while
    /// an in-range value and the other selectors need none
    /// (`refused/a2_gate_setup.sp`, `refused/a2_gate_prefix.sp`).
    #[test]
    fn out_of_range_scaled_a2_requires_the_checked_geometry_for_current() {
        let checked = wide(0.15e-6);
        let mut card = intrinsic_card();
        for (name, value) in [
            ("rdsw", 200.0),
            ("vsat", 8e4),
            ("prwg", 0.0),
            ("a2", 0.9),
            ("la2", 0.06),
        ] {
            assert!(card.params.set(name, value));
        }
        // 0.9 + 0.06 / 0.15 = 1.3 and 0.9 + 0.06 / 0.2 = 1.2 leave the range;
        // 0.9 + 0.06 / 1 = 0.96 stays in it.
        let reason = Unsupported(
            "a scaled a2 outside 0.01 to 1 without a confirmed parameter check at this geometry",
        );
        assert_eq!(card.evaluate(&checked, 3.0, 1.5, 0.0), Err(reason.clone()));
        assert_eq!(
            card.drain_current(&checked, 3.0, 1.5, 0.0),
            Err(reason.clone())
        );
        // At intrinsic terminal biases the threshold does not use a2.
        assert!(card.vth(&checked, 3.0, 1.5, 0.0).is_ok());
        let mut external = card.clone();
        external.params.set("rdsmod", 1.0);
        assert_eq!(external.vth(&checked, 3.0, 1.5, 0.0), Err(reason.clone()));
        assert!(card.evaluate(&wide(1e-6), 3.0, 1.5, 0.0).is_ok());
        for paramchk in [0.0, 2.0] {
            let mut other_selector = card.clone();
            other_selector.params.set("paramchk", paramchk);
            assert!(other_selector.evaluate(&checked, 3.0, 1.5, 0.0).is_ok());
        }

        // The confirmed geometry takes the clamp to 1; another size of the
        // same card, and another width or finger count, is still refused.
        let confirmed = card.with_checked_geometry(&checked);
        let point = confirmed.evaluate(&checked, 3.0, 1.5, 0.0).unwrap();
        assert!((point.vdsat - 0.501523540).abs() < 2e-6);
        for (dimension, value) in [("w", 1e-6), ("l", 0.2e-6), ("nf", 2.0)] {
            let mut other = checked.clone();
            assert!(other.set(dimension, value));
            assert_eq!(
                confirmed.evaluate(&other, 3.0, 1.5, 0.0),
                Err(reason.clone()),
                "{dimension}"
            );
        }
    }

    /// On the confirmed geometry the oracle's check clamps a positive `a2`
    /// to 0.01 through 1: from above it also clears `a1`, from below it
    /// keeps `a1` (`nonsaturation_gate.sp`, `a2_clm_limits.sp`).
    #[test]
    fn a_confirmed_parameter_check_clamps_a2_and_clears_a1_from_above_only() {
        let inst = wide(0.15e-6);
        let vdsat = |a1: f64, a2: f64| {
            let mut dc = intrinsic_card();
            assert!(dc.params.set("a1", a1));
            assert!(dc.params.set("a2", a2));
            dc.with_checked_geometry(&inst)
                .evaluate(&inst, 3.0, 1.5, 0.0)
                .unwrap()
                .vdsat
        };
        // A negative `a1` still moves the coefficient at `a2` of exactly 1,
        // so the cleared `a1` is seen.
        assert_eq!(vdsat(-0.5, 1.1), vdsat(0.0, 1.0));
        assert!((vdsat(-0.5, 1.0) - vdsat(0.0, 1.0)).abs() > 1e-3);
        // A retained `a1` moves the coefficient from the lower limit.
        assert_eq!(vdsat(0.5, 0.005), vdsat(0.5, 0.01));
        assert!((vdsat(0.5, 0.01) - vdsat(0.0, 0.01)).abs() > 1e-3);
    }

    /// The `lod` card of `stress_effect.sp`: the intrinsic card with the
    /// stress coefficients of the pinned sky130 `nfet_01v8` card.
    fn stress_card(polarity: Polarity, extra: &[(&str, f64)]) -> Dc {
        let mut dc = intrinsic_card();
        // The intrinsic card gives every value a polarity changes; the
        // threshold is the one it writes for the n-channel device.
        if polarity == Polarity::Pmos {
            assert!(dc.params.set("vth0", -0.3));
        }
        // The deck keeps the mobility degradation of the defaults.
        for (n, v) in [
            ("uc", -4.65e-11),
            ("ud", 1.0e14),
            ("vsat", 1.0e5),
            ("saref", 3.0e-6),
            ("sbref", 3.0e-6),
            ("kvth0", 9.8e-9),
            ("wkvth0", 2.0e-7),
            ("wlodvth", 1.0),
            ("ku0", -2.7e-8),
            ("kvsat", 0.2),
            ("wlodku0", 1.0),
        ] {
            assert!(dc.params.set(n, v));
        }
        for (n, v) in extra {
            assert!(dc.params.set(n, *v));
        }
        Dc { polarity, ..dc }
    }

    fn stressed(w: f64, nf: f64, sa: f64, sb: f64, sd: f64) -> Instance {
        Instance {
            w,
            l: 1e-6,
            nf,
            sa,
            sb,
            sd,
            ..Instance::default()
        }
    }

    #[test]
    fn the_stress_effect_needs_both_distances_and_a_gap_between_fingers() {
        let dc = stress_card(Polarity::Nmos, &[]);
        let (vds, vgs, vbs) = (1.0, 1.5, 0.0);
        let one = Instance {
            w: 10e-6,
            l: 1e-6,
            ..Instance::default()
        };
        let bare = dc.evaluate(&one, vds, vgs, vbs).unwrap();
        for inst in [
            stressed(10e-6, 1.0, 0.0, 0.0, 0.0),
            stressed(10e-6, 1.0, 1e-6, 0.0, 0.0),
            stressed(10e-6, 1.0, 0.0, 1e-6, 0.0),
            stressed(10e-6, 1.0, 0.0, 0.0, 1e-6),
            stressed(10e-6, 2.0, 1e-6, 1e-6, 0.0),
        ] {
            let op = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
            assert_eq!(op.id, bare.id, "{inst:?}");
        }
        // The reference distances leave the threshold, and `sd` turns the
        // effect on for several fingers.
        let at_reference = dc
            .evaluate(&stressed(10e-6, 1.0, 3e-6, 3e-6, 0.0), vds, vgs, vbs)
            .unwrap();
        assert!((at_reference.vth - bare.vth).abs() < 1e-12);
        assert_ne!(
            dc.evaluate(&stressed(10e-6, 2.0, 1e-6, 1e-6, 1e-6), vds, vgs, vbs)
                .unwrap()
                .id,
            bare.id
        );
    }

    /// ngspice-47 on `stress_effect.sp`: the threshold shift of (13.1.6),
    /// the velocity factor of (13.1.5) and the mobility the oracle leaves
    /// unchanged.
    #[test]
    fn the_stress_shift_and_velocity_factor_match_the_oracle() {
        let dc = stress_card(Polarity::Nmos, &[]);
        let (vds, vgs, vbs) = (1.0, 1.5, 0.0);
        let m3 = dc
            .evaluate(&stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0), vds, vgs, vbs)
            .unwrap();
        assert!((m3.vth - 0.307320261433).abs() < 1e-10);
        assert!(
            (m3.vdsat - 0.905341835919).abs() < 1e-7,
            "vdsat = {}",
            m3.vdsat
        );
        // Two fingers of 5 um: the mean over the fingers and the width of one
        // finger in the stress factor.
        let m9 = dc
            .evaluate(&stressed(10e-6, 2.0, 1e-6, 1e-6, 1e-6), vds, vgs, vbs)
            .unwrap();
        assert!((m9.vth - 0.303589743587).abs() < 1e-10);
        // A narrow device: the stress factor grows with 1/W.
        let m12 = dc
            .evaluate(&stressed(1e-6, 1.0, 1e-6, 1e-6, 0.0), vds, vgs, vbs)
            .unwrap();
        assert!((m12.vth - 0.306222222219).abs() < 1e-10);
        // The oracle limits `kvsat` to [-1, 1].
        let inst = stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0);
        for (beyond, bound) in [(2.0, 1.0), (-2.0, -1.0)] {
            let limited = stress_card(Polarity::Nmos, &[("kvsat", beyond)]);
            let at_bound = stress_card(Polarity::Nmos, &[("kvsat", bound)]);
            assert_eq!(
                limited.evaluate(&inst, vds, vgs, vbs),
                at_bound.evaluate(&inst, vds, vgs, vbs),
                "kvsat = {beyond}"
            );
        }
        // With `kvsat = 0` only the threshold moves: the stressed device is
        // the card at the shifted `vth0`, mobility included. The flat-band
        // voltage is given so that both cards derive the same charge
        // thickness.
        let phis = 0.820995508_f64;
        let vfb = 0.3 - phis - 0.275 * phis.sqrt();
        let dc = stress_card(Polarity::Nmos, &[("kvsat", 0.0), ("vfb", vfb)]);
        let mut moved = stress_card(Polarity::Nmos, &[("kvsat", 0.0), ("vfb", vfb)]);
        let factor = 1.0 + 2.0e-7 / 1.0e-5;
        let shift =
            9.8e-9 * (2.0 / 1.5 - 2.0 / 3.5) * 1.0e6 / (factor * factor + STRESS_BASE_FLOOR).sqrt();
        assert!(moved.params.set("vth0", 0.3 + shift));
        let a = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
        let b = moved
            .evaluate(&stressed(10e-6, 1.0, 0.0, 0.0, 0.0), vds, vgs, vbs)
            .unwrap();
        assert!((a.vth / b.vth - 1.0).abs() < 1e-12);
        assert!(
            (a.ueff / b.ueff - 1.0).abs() < 1e-12,
            "ueff {} vs {}",
            a.ueff,
            b.ueff
        );
        assert!((a.id / b.id - 1.0).abs() < 1e-7, "id {} vs {}", a.id, b.id);
    }

    #[test]
    fn a_p_channel_card_takes_the_stress_shift_on_its_own_vth0() {
        let dc = stress_card(Polarity::Pmos, &[]);
        let inst = Instance {
            w: 10e-6,
            l: 1e-6,
            ..Instance::default()
        };
        let bare = dc.vth(&inst, -1.0, -1.5, 0.0).unwrap();
        let n = stress_card(Polarity::Nmos, &[]);
        let inst_n = Instance {
            w: 10e-6,
            l: 1e-6,
            ..Instance::default()
        };
        assert!((bare - n.vth(&inst_n, 1.0, 1.5, 0.0).unwrap()).abs() < 1e-12);
        let shifted = dc
            .vth(&stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0), -1.0, -1.5, 0.0)
            .unwrap();
        assert!((shifted - 0.292679738565).abs() < 1e-10);
        assert!(shifted < bare);
    }

    #[test]
    fn an_omitted_vfb_follows_the_vth0_of_the_card() {
        // Φs at `tnom` for the default doping is 0.820995508 V
        // (`threshold_potentials.sp`), so the card's flat-band voltage is
        // `vth0 - Φs - k1 √Φs`. The stress shift must not move it.
        let phis = 0.820995508_f64;
        let vfb = 0.3 - phis - 0.275 * phis.sqrt();
        let inst = stressed(10e-6, 1.0, 5e-7, 5e-7, 0.0);
        let (vds, vgs, vbs) = (0.02, 1.5, 0.0);
        let omitted = stress_card(Polarity::Nmos, &[]);
        let given = stress_card(Polarity::Nmos, &[("vfb", vfb)]);
        let a = omitted.evaluate(&inst, vds, vgs, vbs).unwrap().id;
        let b = given.evaluate(&inst, vds, vgs, vbs).unwrap().id;
        assert!((a / b - 1.0).abs() < 1e-9);
        let shift = 9.8e-9 / (1.0 + 2.0e-7 / 1.0e-5) * 2.0e6 * (2.0 / 1.5 - 2.0 / 3.5);
        let moved = stress_card(Polarity::Nmos, &[(("vfb"), vfb + shift)]);
        let c = moved.evaluate(&inst, vds, vgs, vbs).unwrap().id;
        assert!((a / c - 1.0).abs() > 1e-5);
    }

    /// ngspice-47: `tku0` divides `ku0` by `1 + tku0 (T/Tnom - 1)` at the
    /// temperature of evaluation, and moves nothing else.
    #[test]
    fn the_stress_temperature_coefficient_scales_ku0_as_the_oracle_does() {
        let inst = stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0);
        let (vds, vgs, vbs) = (1.0, 1.5, 0.0);
        for (temp_c, tku0) in [(127.0, 0.01), (-40.0, 0.01), (60.0, -0.02)] {
            let factor = 1.0 + tku0 * ((temp_c + KELVIN) / (27.0 + KELVIN) - 1.0);
            let hot = Dc {
                temp_k: temp_c + KELVIN,
                ..stress_card(
                    Polarity::Nmos,
                    &[("ku0", 1.0e-7), ("kvsat", 1.0), ("tku0", tku0)],
                )
            };
            let control = Dc {
                temp_k: temp_c + KELVIN,
                ..stress_card(
                    Polarity::Nmos,
                    &[("ku0", 1.0e-7 / factor), ("kvsat", 1.0), ("tku0", 0.0)],
                )
            };
            assert_eq!(
                hot.evaluate(&inst, vds, vgs, vbs),
                control.evaluate(&inst, vds, vgs, vbs),
                "T = {temp_c} C, tku0 = {tku0}"
            );
            assert_eq!(
                hot.vth(&inst, vds, vgs, vbs),
                Dc {
                    temp_k: temp_c + KELVIN,
                    ..stress_card(Polarity::Nmos, &[])
                }
                .vth(&inst, vds, vgs, vbs)
            );
        }
        let hot = Dc {
            temp_k: 127.0 + KELVIN,
            ..stress_card(
                Polarity::Nmos,
                &[("ku0", 1.0e-7), ("kvsat", 1.0), ("tku0", 0.01)],
            )
        };
        let point = hot.evaluate(&inst, vds, vgs, vbs).unwrap();
        assert!((point.vdsat - 1.007990690926577).abs() < 1e-9);
        assert!((point.id - 1.198195806280052e-3).abs() < 1e-12);
        // At `tnom` the coefficient is inert.
        let at_tnom = stress_card(
            Polarity::Nmos,
            &[("ku0", 1.0e-7), ("kvsat", 1.0), ("tku0", 0.3)],
        );
        let without = stress_card(Polarity::Nmos, &[("ku0", 1.0e-7), ("kvsat", 1.0)]);
        assert_eq!(
            at_tnom.evaluate(&inst, vds, vgs, vbs),
            without.evaluate(&inst, vds, vgs, vbs)
        );
    }

    /// ngspice-47: `stk2` and `steta0` shift the card's `k2` and `eta0`, as
    /// the oracle shifts them: by their value times `Inv − Invref` over the
    /// base of the threshold shift raised to `lodk2` and to `lodeta0`. The
    /// stressed card is the card with `k2` and `eta0` moved, at the body
    /// limit and in the bulk charge factor included.
    #[test]
    fn the_stress_shifts_of_k2_and_eta0_match_the_oracle() {
        let inst = stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0);
        let (vds, vgs, vbs) = (1.0, 1.5, -1.0);
        for (terms, expected) in [
            (vec![("stk2", 1.0e-9)], 0.4299285589562384),
            (vec![("stk2", 1.0e-9), ("lodk2", 0.0)], 0.429943489359591),
            (vec![("stk2", 1.0e-9), ("lodk2", 10.0)], 0.4298066934702381),
        ] {
            let dc = stress_card(Polarity::Nmos, &terms);
            let op = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
            assert!((op.vth - expected).abs() < 1e-12, "{terms:?}: {}", op.vth);
            let mut control = stress_card(Polarity::Nmos, &[]);
            assert!(control
                .params
                .set("k2", dc.stress_shifts(&inst).unwrap().k2));
            assert_eq!(control.evaluate(&inst, vds, vgs, vbs), Ok(op));
            // Off the stress effect the card is its own control.
            let bare = Instance {
                w: 10e-6,
                l: 1e-6,
                ..Instance::default()
            };
            assert_eq!(
                dc.evaluate(&bare, vds, vgs, vbs),
                stress_card(Polarity::Nmos, &[]).evaluate(&bare, vds, vgs, vbs)
            );
        }
        // `steta0` moves `eta0` alone: `etab` stays, and the smooth floor
        // of the DIBL coefficient sees the shifted sum. A short channel
        // gives the coefficient its DIBL.
        let short = Instance {
            w: 10e-6,
            l: 0.15e-6,
            sa: 1e-6,
            sb: 1e-6,
            ..Instance::default()
        };
        let (vds, vgs, vbs) = (0.05, 1.5, -1.0);
        for (eta0, steta0, etab) in [
            (0.08, 1.0e-9, 0.05),
            (0.0, 1.0e-11, 0.0),
            (0.0, -1.0e-9, 0.0),
            (0.02, 1.0e-8, 0.0),
        ] {
            let dc = stress_card(
                Polarity::Nmos,
                &[
                    ("dsub", 0.56),
                    ("eta0", eta0),
                    ("steta0", steta0),
                    ("etab", etab),
                ],
            );
            let mut control = stress_card(
                Polarity::Nmos,
                &[("dsub", 0.56), ("eta0", eta0), ("etab", etab)],
            );
            assert!(control
                .params
                .set("eta0", eta0 + dc.stress_shifts(&short).unwrap().eta0));
            assert_eq!(
                dc.evaluate(&short, vds, vgs, vbs),
                control.evaluate(&short, vds, vgs, vbs),
                "eta0 = {eta0}, steta0 = {steta0}, etab = {etab}"
            );
        }
        // ngspice-47 at `Vds = 0.05 V`, `Vgs = 1.5 V`, `Vbs = 0 V`.
        let dc = stress_card(
            Polarity::Nmos,
            &[
                ("wkvth0", -1.1e-5),
                ("stk2", 1.0e-9),
                ("steta0", 1.0e-9),
                ("eta0", 0.08),
                ("dsub", 0.56),
            ],
        );
        let op = dc.evaluate(&short, 0.05, 1.5, 0.0).unwrap();
        assert!((op.vth - 0.4182411438639905).abs() < 1e-12, "{}", op.vth);
        assert!(
            (op.vdsat / 0.4379765720166234 - 1.0).abs() < 1e-10,
            "{}",
            op.vdsat
        );
        assert!(
            (op.id / 1.06152995571451e-3 - 1.0).abs() < 1e-10,
            "{}",
            op.id
        );
        // A `k2` the stress makes negative is held at `vbm = -3` and where a
        // lower `vbm` takes the body limit's place (`stress_k2_vbm.sp`).
        let far = stressed(10e-6, 1.0, 1e-5, 1e-5, 0.0);
        assert!(stress_card(Polarity::Nmos, &[("stk2", 1.0e-6)])
            .vth(&far, 1.0, 1.5, -5.0)
            .is_ok());
        let moved = stress_card(Polarity::Nmos, &[("stk2", 1.0e-6), ("vbm", -5.0)]);
        let op = moved.evaluate(&far, 1.0, 1.5, -5.0).unwrap();
        assert_eq!(moved.vth(&far, 1.0, 1.5, -5.0), Ok(op.vth));
        // Without both distances, and on fingers without a gap, nothing
        // shifts.
        for bare in [
            Instance {
                w: 10e-6,
                l: 1e-6,
                ..Instance::default()
            },
            stressed(10e-6, 2.0, 1e-6, 1e-6, 0.0),
        ] {
            let dc = stress_card(Polarity::Nmos, &[("stk2", 1.0e-6), ("steta0", 1.0e-6)]);
            assert_eq!(
                dc.evaluate(&bare, vds, vgs, vbs),
                stress_card(Polarity::Nmos, &[]).evaluate(&bare, vds, vgs, vbs)
            );
        }
    }

    /// ngspice-47: every shift of the threshold divides by the root of
    /// `Kstress_vth0² + 1e-9`, so a stress factor at zero or below it is
    /// held, and the base is even in the factor.
    #[test]
    fn a_stress_factor_at_zero_or_below_it_is_held() {
        let inst = stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0);
        for (wkvth0, kvth0, expected) in [
            (-0.9999e-5, 1.0e-11, 0.3726447687036628),
            (-1.0e-5, 1.0e-11, 0.5409354407738898),
            (-1.1e-5, 9.8e-9, 0.3746666629324897),
        ] {
            let dc = stress_card(Polarity::Nmos, &[("wkvth0", wkvth0), ("kvth0", kvth0)]);
            let vth = dc.vth(&inst, 1.0, 1.5, 0.0).unwrap();
            assert!((vth - expected).abs() < 1e-12, "wkvth0 = {wkvth0}: {vth}");
            assert!(dc.evaluate(&inst, 1.0, 1.5, 0.0).is_ok());
        }
        // A factor of -1 shifts as one of 1.
        let negative = stress_card(Polarity::Nmos, &[("wkvth0", -2.0e-5), ("kvth0", 1.0e-11)]);
        let positive = stress_card(Polarity::Nmos, &[("wkvth0", 0.0), ("kvth0", 1.0e-11)]);
        assert_eq!(
            negative.evaluate(&inst, 1.0, 1.5, 0.0),
            positive.evaluate(&inst, 1.0, 1.5, 0.0)
        );
        let op = positive.evaluate(&inst, 1.0, 1.5, 0.0).unwrap();
        assert!((op.vth - 0.3000076190467714).abs() < 1e-12, "{}", op.vth);
        assert!(
            (op.id / 1.76831699166041e-3 - 1.0).abs() < 1e-10,
            "{}",
            op.id
        );
    }

    #[test]
    fn stress_terms_not_held_to_the_oracle_are_refused() {
        let inst = stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0);
        // A width term that takes the factor of the saturation velocity to
        // zero or below it reaches no term of the threshold, so `Dc::vth`
        // still returns.
        let dc = stress_card(Polarity::Nmos, &[("wku0", -1.1e-5)]);
        for error in [
            dc.drain_current(&inst, 1.0, 1.5, 0.0).unwrap_err(),
            dc.evaluate(&inst, 1.0, 1.5, 0.0).unwrap_err(),
        ] {
            assert!(error.0.contains("non-positive stress factor"), "{error:?}");
        }
        assert!(dc.vth(&inst, 1.0, 1.5, 0.0).is_ok());
        // Off the stress effect the card evaluates.
        assert!(dc
            .evaluate(&stressed(10e-6, 1.0, 0.0, 0.0, 0.0), 1.0, 1.5, 0.0)
            .is_ok());
        // A `tku0` that zeroes the factor of the stress effect, and a
        // fractional finger count.
        let dc = stress_card(Polarity::Nmos, &[("tku0", -1.0 / (400.15 / 300.15 - 1.0))]);
        let hot = Dc {
            temp_k: 127.0 + KELVIN,
            ..dc
        };
        assert_eq!(
            hot.evaluate(&inst, 1.0, 1.5, 0.0).map(|_| ()),
            Err(Unsupported(
                "a zero or non-finite temperature factor of the stress effect (tku0)"
            ))
        );
        assert!(hot.vth(&inst, 1.0, 1.5, 0.0).is_ok());
        let dc = stress_card(Polarity::Nmos, &[]);
        // A count below one, and references at or below zero, abort the
        // oracle; none is rounded or shifted into range.
        let below_one = stressed(10e-6, 0.5, 1e-6, 1e-6, 0.0);
        assert!(dc.vth(&below_one, 1.0, 1.5, 0.0).is_err());
        for (parameter, value) in [("saref", 0.0), ("sbref", 0.0), ("saref", -0.1e-6)] {
            let bad = stress_card(Polarity::Nmos, &[(parameter, value)]);
            assert!(bad.vth(&inst, 1.0, 1.5, 0.0).is_err(), "{parameter}");
            assert!(bad.evaluate(&inst, 1.0, 1.5, 0.0).is_err(), "{parameter}");
        }
        // A fractional finger count.
        let half = stressed(10e-6, 2.5, 1e-6, 1e-6, 1e-6);
        assert_eq!(
            dc.vth(&half, 1.0, 1.5, 0.0),
            Err(Unsupported(
                "a fractional finger count with the stress effect"
            ))
        );
    }

    /// The intrinsic card of `stress_effect_references.sp`: the velocity
    /// coefficients of the pinned sky130 card taken off, so that only the
    /// coefficients `extra` gives act.
    fn reference_card(polarity: Polarity, extra: &[(&str, f64)]) -> Dc {
        let mut dc = stress_card(polarity, &[("wkvth0", 0.0), ("ku0", 0.0), ("kvsat", 0.0)]);
        for (n, v) in extra {
            assert!(dc.params.set(n, *v));
        }
        dc
    }

    /// ngspice-47 on `stress_effect_references.sp`: each stress factor is
    /// `1 + lk / Le^llod + wk / Wf^wlod + pk / (Le^llod Wf^wlod)`, with `Le`
    /// the drawn length and `Wf` the adjusted width of one finger, both in
    /// metres; an exponent the card omits is zero, and a negative one is
    /// carried as written. Every card below has a factor of 1.3 at `L = 1 µm`
    /// and `W = 1 µm`, where they print alike, and parts at the other sizes.
    #[test]
    fn stress_references_away_from_one_follow_the_oracle() {
        let at = |l: f64, w: f64| Instance {
            w,
            l,
            nf: 1.0,
            sa: 1e-6,
            sb: 1e-6,
            sd: 0.0,
            ..Instance::default()
        };
        let (vds, vgs, vbs) = (1.0, 1.5, 0.0);
        let at_one_um = 0.3057435897410466_f64;
        // The length reference of the threshold factor at 2, 3, 0 and -1.
        for (lkvth0, llodvth, l, want) in [
            (3e-13, 2.0, 0.15e-6, 0.3008223537352938),
            (3e-13, 2.0, 0.5e-6, 0.3043860064831745),
            (3e-13, 2.0, 1e-6, at_one_um),
            (3e-13, 2.0, 5e-6, 0.3020122170309975),
            (3e-19, 3.0, 0.5e-6, 0.3028380015472646),
            (3e-19, 3.0, 1e-6, at_one_um),
            (3e-19, 3.0, 2e-6, 0.3047228915640713),
            (0.3, 0.0, 0.15e-6, 0.3091169916400777),
            (0.3, 0.0, 1e-6, at_one_um),
            (0.3, 0.0, 5e-6, 0.3015664335659702),
            (3e5, -1.0, 0.15e-6, 0.311342929415956),
            (3e5, -1.0, 0.5e-6, 0.3083906279459463),
            (3e5, -1.0, 1e-6, at_one_um),
            (3e5, -1.0, 5e-6, 0.3008145454544803),
        ] {
            let dc = reference_card(Polarity::Nmos, &[("lkvth0", lkvth0), ("llodvth", llodvth)]);
            let vth = dc.vth(&at(l, 10e-6), vds, vgs, vbs).unwrap();
            assert!(
                (vth - want).abs() < 1e-9,
                "lkvth0 = {lkvth0}, llodvth = {llodvth}, L = {l}: {vth}"
            );
        }
        // `xl` enters the reference; on fingers the distance is the mean over
        // the fingers and the length is the drawn one.
        let with_xl = reference_card(
            Polarity::Nmos,
            &[("lkvth0", 3e-13), ("llodvth", 2.0), ("xl", 0.1e-6)],
        );
        let vth = with_xl.vth(&at(1e-6, 10e-6), vds, vgs, vbs).unwrap();
        assert!((vth - 0.3059832229559995).abs() < 1e-9, "{vth}");
        let fingers = reference_card(Polarity::Nmos, &[("lkvth0", 3e-13), ("llodvth", 2.0)]);
        for (nf, sd, want) in [
            (2.0, 1e-6, 0.3028717948701014),
            (4.0, 0.5e-6, 0.3009273504262323),
        ] {
            let inst = Instance {
                nf,
                sd,
                ..at(1e-6, 10e-6)
            };
            let vth = fingers.vth(&inst, vds, vgs, vbs).unwrap();
            assert!((vth - want).abs() < 1e-9, "nf = {nf}: {vth}");
        }
        // The product term takes both exponents and the width of one finger.
        for (pkvth0, llodvth, wlodvth, l, w, want) in [
            (1e-24, 2.0, 2.0, 0.5e-6, 1e-6, 0.3019298386514211),
            (1e-24, 2.0, 2.0, 1e-6, 1e-6, 0.3037333333320228),
            (1e-24, 2.0, 2.0, 2e-6, 5e-6, 0.304851485146137),
            (1e-6, 0.5, 0.5, 0.15e-6, 1e-6, 0.3033056230481578),
            (1e-6, 0.5, 0.5, 1e-6, 1e-6, 0.3037333333320228),
            (1e-6, 0.5, 0.5, 5e-6, 10e-6, 0.3017840595188223),
            (1e-12, 0.0, 2.0, 0.5e-6, 1e-6, 0.3048246078816259),
            (1e-12, 0.0, 2.0, 1e-6, 1e-6, 0.3037333333320228),
            (1.0, -1.0, 1.0, 0.5e-6, 1e-6, 0.3064328130090046),
            (1.0, -1.0, 1.0, 1e-6, 1e-6, 0.3037333333320228),
            (1.0, -1.0, 1.0, 2e-6, 5e-6, 0.3034999999991072),
            (1.0, 1.0, -1.0, 0.5e-6, 1e-6, 0.3032164027538452),
            (1.0, 1.0, -1.0, 1e-6, 1e-6, 0.3037333333320228),
            (1.0, 1.0, -1.0, 2e-6, 5e-6, 0.3013999999999429),
        ] {
            let dc = reference_card(
                Polarity::Nmos,
                &[
                    ("pkvth0", pkvth0),
                    ("llodvth", llodvth),
                    ("wlodvth", wlodvth),
                ],
            );
            let vth = dc.vth(&at(l, w), vds, vgs, vbs).unwrap();
            assert!(
                (vth - want).abs() < 1e-9,
                "pkvth0 = {pkvth0}, llodvth = {llodvth}, wlodvth = {wlodvth}, {l} x {w}: {vth}"
            );
        }
        // The velocity factor has the same form with its own references, and
        // is seen through `vdsat` and the current; these cards shift no
        // threshold.
        let at_one_um = 0.9192774837112927_f64;
        for (extra, l, w, want) in [
            (
                vec![("lku0", 3e-13), ("llodku0", 2.0)],
                0.15e-6,
                10e-6,
                0.4607225708206986,
            ),
            (
                vec![("lku0", 3e-13), ("llodku0", 2.0)],
                0.5e-6,
                10e-6,
                0.7894881131890112,
            ),
            (
                vec![("lku0", 3e-13), ("llodku0", 2.0)],
                1e-6,
                10e-6,
                at_one_um,
            ),
            (
                vec![("lku0", 3e-13), ("llodku0", 2.0)],
                5e-6,
                10e-6,
                1.047899289901453,
            ),
            (
                vec![("lku0", 3e-4), ("llodku0", 0.5)],
                0.5e-6,
                10e-6,
                0.7946141714850665,
            ),
            (
                vec![("lku0", 3e-4), ("llodku0", 0.5)],
                1e-6,
                10e-6,
                at_one_um,
            ),
            (
                vec![("lku0", 3e-4), ("llodku0", 0.5)],
                5e-6,
                10e-6,
                1.047811759912072,
            ),
            (
                vec![("lku0", 0.3), ("llodku0", 0.0)],
                0.15e-6,
                10e-6,
                0.4823811880930383,
            ),
            (
                vec![("lku0", 0.3), ("llodku0", 0.0)],
                1e-6,
                10e-6,
                at_one_um,
            ),
            (
                vec![("lku0", 0.3), ("llodku0", 0.0)],
                5e-6,
                10e-6,
                1.047718170425824,
            ),
            (
                vec![("lku0", 3e5), ("llodku0", -1.0)],
                1e-6,
                10e-6,
                at_one_um,
            ),
            (
                vec![("lku0", 3e5), ("llodku0", -1.0)],
                5e-6,
                10e-6,
                1.04740279428055,
            ),
            (
                vec![("pku0", 1e-18), ("llodku0", 2.0), ("wlodku0", 1.0)],
                0.5e-6,
                1e-6,
                0.7838840751975586,
            ),
            (
                vec![("pku0", 1e-18), ("llodku0", 2.0), ("wlodku0", 1.0)],
                1e-6,
                1e-6,
                0.9163391146036736,
            ),
            (
                vec![("pku0", 1e-18), ("llodku0", 2.0), ("wlodku0", 1.0)],
                2e-6,
                5e-6,
                0.996141659284774,
            ),
            (
                vec![("pku0", 1e-24), ("llodku0", 2.0), ("wlodku0", 2.0)],
                0.5e-6,
                1e-6,
                0.7838840751975586,
            ),
            (
                vec![("pku0", 1e-24), ("llodku0", 2.0), ("wlodku0", 2.0)],
                1e-6,
                1e-6,
                0.9163391146036736,
            ),
            (
                vec![("pku0", 1e-24), ("llodku0", 2.0), ("wlodku0", 2.0)],
                2e-6,
                5e-6,
                0.9962971483542107,
            ),
        ] {
            let mut terms: Vec<(&str, f64)> = vec![("kvth0", 0.0), ("ku0", 1e-7), ("kvsat", 1.0)];
            terms.extend_from_slice(&extra);
            let dc = reference_card(Polarity::Nmos, &terms);
            let op = dc.evaluate(&at(l, w), vds, vgs, vbs).unwrap();
            assert!(
                (op.vdsat / want - 1.0).abs() < 1e-8,
                "{terms:?}, {l} x {w}: vdsat = {}",
                op.vdsat
            );
        }
        let dc = reference_card(
            Polarity::Nmos,
            &[
                ("kvth0", 0.0),
                ("ku0", 1e-7),
                ("kvsat", 1.0),
                ("lku0", 3e-13),
                ("llodku0", 2.0),
            ],
        );
        let op = dc.evaluate(&at(1e-6, 10e-6), vds, vgs, vbs).unwrap();
        assert!(
            (op.id / 1.786405300799754e-3 - 1.0).abs() < 1e-8,
            "id = {}",
            op.id
        );
        // The shifts of `k2` and `eta0` divide by the root of that factor,
        // raised to `lodk2` and to `lodeta0`.
        let shifts = reference_card(
            Polarity::Nmos,
            &[
                ("lkvth0", 3e-13),
                ("llodvth", 2.0),
                ("wkvth0", 2e-7),
                ("wlodvth", 1.0),
                ("stk2", 1e-9),
                ("lodk2", 0.5),
                ("steta0", 1e-9),
                ("lodeta0", 2.0),
                ("eta0", 0.08),
                ("etab", 0.05),
                ("ku0", -2.7e-8),
                ("kvsat", 0.2),
                ("wlodku0", 1.0),
            ],
        );
        let op = shifts.evaluate(&at(1e-6, 10e-6), vds, vgs, vbs).unwrap();
        assert!((op.vth - 0.3056565646367186).abs() < 1e-9, "{}", op.vth);
        assert!(
            (op.id / 1.753607180179097e-3 - 1.0).abs() < 1e-8,
            "id = {}",
            op.id
        );
        let on_fingers = Instance {
            nf: 2.0,
            sd: 1e-6,
            ..at(1e-6, 10e-6)
        };
        let vth = shifts.vth(&on_fingers, vds, vgs, -1.0).unwrap();
        assert!((vth - 0.424976743186511).abs() < 1e-9, "{vth}");
        // A p-channel card at the mirrored biases takes both factors with
        // its own `vth0`.
        let pmos = reference_card(
            Polarity::Pmos,
            &[
                ("vfb", -0.7701697147159039),
                ("lkvth0", 3e-13),
                ("llodvth", 2.0),
                ("pkvth0", 1e-24),
                ("wlodvth", 2.0),
                ("ku0", 1e-7),
                ("kvsat", 1.0),
                ("wlodku0", 2.0),
                ("lku0", 3e-13),
                ("llodku0", 2.0),
                ("pku0", 1e-24),
            ],
        );
        let op = pmos.evaluate(&at(1e-6, 1e-6), -vds, -vgs, 0.0).unwrap();
        assert!((op.vth - 0.2967536231878688).abs() < 1e-9, "{}", op.vth);
        assert!(
            (op.vdsat / 0.9175526895666531 - 1.0).abs() < 1e-8,
            "vdsat = {}",
            op.vdsat
        );
        assert!(
            (op.id.abs() / 1.787633604611736e-4 - 1.0).abs() < 1e-8,
            "id = {}",
            op.id
        );
    }

    #[test]
    fn a_4_6_card_takes_the_4_6_defaults_and_temperature_coefficients() {
        let inst = wide(1e-6);
        let reference = intrinsic_card();
        // An omitted `ud` is 0 on a 4.6 card, so the card is the 4.5 card
        // with `ud = 0`: same current, same threshold.
        let mut c = intrinsic_card();
        c.params.ud_given = false;
        c.params.ud = 1.0e14;
        assert!(c.params.set("version", 4.6));
        assert_eq!(c.params.ud, 0.0);
        assert_eq!(
            c.evaluate(&inst, 0.1, 1.5, 0.0).unwrap(),
            reference.evaluate(&inst, 0.1, 1.5, 0.0).unwrap()
        );
        assert_eq!(
            c.vth(&inst, 0.1, 1.5, 0.0),
            reference.vth(&inst, 0.1, 1.5, 0.0)
        );

        // `prt` is inert at `tnom`, and follows (12.4.1) on the 4.6 line
        // as on the 4.5 one.
        c.params.set("prt", 454.0);
        c.params.set("tnom", 25.0);
        assert!(c.drain_current(&inst, 0.1, 1.5, 0.0).is_ok());
        let hot = Dc {
            temp_k: 125.0 + KELVIN,
            ..c.clone()
        };
        let shift = 454.0 * (hot.temp_k / (25.0 + KELVIN) - 1.0);
        let mut shifted = hot.clone();
        assert!(shifted.params.set("prt", 0.0));
        assert!(shifted.params.set("rdsw", shifted.params.rdsw + shift));
        assert!(shifted
            .params
            .set("rdswmin", shifted.params.rdswmin + shift));
        assert_eq!(
            hot.evaluate(&inst, 0.1, 1.5, 0.0),
            shifted.evaluate(&inst, 0.1, 1.5, 0.0)
        );
        assert_eq!(
            hot.vth(&inst, 0.1, 1.5, 0.0),
            shifted.vth(&inst, 0.1, 1.5, 0.0)
        );

        // With ud = 0, the multiplicative law leaves zero at every
        // temperature. The additive law activates the term away from tnom.
        const TNOM: f64 = 27.0;
        for tempmod in [0, 1] {
            let version_4_6 = |ud1: f64| {
                let mut dc = intrinsic_card();
                assert!(dc.params.set("version", 4.6));
                assert!(dc.params.set("tempmod", f64::from(tempmod)));
                // The velocity keeps a positive factor away from `tnom`.
                assert!(dc.params.set("at", 1.0e-3));
                assert!(dc.params.set("ud1", ud1));
                assert_eq!(dc.params.ud, 0.0);
                dc
            };
            for temp_c in [TNOM, 125.0, -40.0] {
                let one = Dc {
                    temp_k: temp_c + KELVIN,
                    ..version_4_6(3.0e16)
                };
                let control = Dc {
                    temp_k: temp_c + KELVIN,
                    ..version_4_6(0.0)
                };
                let plain = control.evaluate(&inst, 1.0, 1.5, 0.0).unwrap();
                let point = one.evaluate(&inst, 1.0, 1.5, 0.0).unwrap();
                assert_eq!(point != plain, tempmod == 0 && temp_c != TNOM);
                assert_eq!(one.drain_current(&inst, 1.0, 1.5, 0.0).unwrap(), point.id);
                assert_eq!(one.vth(&inst, 1.0, 1.5, 0.0).unwrap(), plain.vth);
            }
        }
    }

    #[test]
    fn stress_agrees_across_releases_at_zero_ud() {
        let inst = stressed(10e-6, 1.0, 1e-6, 1e-6, 0.0);
        let old = stress_card(Polarity::Nmos, &[("ud", 0.0)]);
        let new = stress_card(Polarity::Nmos, &[("version", 4.62), ("ud", 0.0)]);
        // The stressed pairs m2/m3 and m6/m7 of mobility_ud_46.sp.
        for gate in [0.6, 0.18] {
            let point = new.evaluate(&inst, 0.02, gate, 0.0).unwrap();
            assert_eq!(point, old.evaluate(&inst, 0.02, gate, 0.0).unwrap());
            assert_eq!(new.drain_current(&inst, 0.02, gate, 0.0).unwrap(), point.id);
        }
    }

    #[test]
    fn the_4_6_ud_term_follows_the_threshold_in_both_factors() {
        let inst = wide(0.3e-6);
        for model in [0, 1, 2] {
            let mut dc = intrinsic_card();
            for (name, value) in [
                ("version", 4.6),
                ("mobmod", f64::from(model)),
                ("ud", 3e16),
                ("dsub", 0.1),
                ("eta0", 0.08),
            ] {
                assert!(dc.params.set(name, value));
            }
            let point = dc.evaluate(&inst, 0.1, 1.5, -1.0).unwrap();
            let current = |body| dc.drain_current(&inst, 0.1, 1.5, body).unwrap();
            let step = 1e-5;
            let slope = (current(-1.0 + step) - current(-1.0 - step)) / (2.0 * step);
            assert!((point.gmb / slope - 1.0).abs() < 1e-6);
        }
    }

    /// The CLM and SCBE length on the 4.6 line carries the card's
    /// dielectric, the fix of 4.6.3: `sqrt(3 (3.9 / epsrox) TOXE XJ)`, where
    /// the 4.5 line keeps `sqrt(3 TOXE XJ)`. ngspice-47, `clm_length_46.sp`
    /// and its 125 °C and −40 °C copies, on the `highk` and `lowk` cards of
    /// `output_conductance.sp` at (3, 1.5, 0) V on 10 µm by 1 µm, at 27,
    /// 125 and −40 °C. `m1` and `m2` are the control at 3.9 on both lines,
    /// which the oracle prints alike; `m4` and `m6` are 4.6 cards at 2.5 and
    /// 5.2; `m45` and `m46` the 4.5 cards whose junction depth is theirs
    /// times `3.9 / epsrox`, which the oracle prints as the 4.6 cards to all
    /// digits; and `m3` and `m5` the 4.5 cards at the same dielectric, whose
    /// `gds` the 4.6 one leaves by `1.5e-2` and `1.1e-2`. Each row is id,
    /// gm, gds and gmbs.
    #[test]
    fn the_clm_length_of_a_4_6_card_carries_the_cards_dielectric() {
        let inst = wide(1e-6);
        let length_card = |version: f64, epsrox: f64, xj: f64| {
            let mut dc = card(&[
                ("toxm", 4e-9),
                ("toxp", 4e-9),
                ("lpe0", 0.0),
                ("k3", 0.0),
                ("eta0", 0.0),
                ("etab", 0.0),
                ("dvt0", 0.0),
                ("dvt0w", 0.0),
                ("ua", 0.0),
                ("ub", 0.0),
                ("uc", 0.0),
                ("ud", 0.0),
                ("up", 0.0),
                ("rdsw", 0.0),
                ("rdswmin", 0.0),
                ("rsh", 0.0),
                ("prwg", 0.0),
                ("prwb", 0.0),
                ("a0", 0.0),
                ("ags", 0.0),
                ("b0", 0.0),
                ("b1", 0.0),
                ("keta", 0.0),
                ("pclm", 0.5),
                ("pdiblc1", 0.0),
                ("pdiblc2", 0.0),
                ("alpha0", 0.0),
                ("a1", 0.0),
                ("a2", 1.0),
                ("delta", 0.01),
                ("vsat", 2e7),
                ("pscbe1", 1e8),
                ("pscbe2", 0.0),
                ("xj", xj),
                ("epsrox", epsrox),
                ("u0", 0.04),
            ]);
            assert!(dc.params.set("version", version));
            dc
        };
        for (celsius, control, low, high, low_four_five, high_four_five) in [
            (
                27.0,
                [
                    2.465531528964875e-3,
                    4.045637933158927e-3,
                    2.35986440925678e-6,
                    6.131240654006311e-4,
                ],
                [
                    1.609194008809502e-3,
                    2.634542036106741e-3,
                    1.563060712427353e-6,
                    3.992697818439879e-4,
                ],
                [
                    3.233779490132042e-3,
                    5.31696046462359e-3,
                    3.060533566040872e-6,
                    8.057954061110458e-4,
                ],
                [
                    1.609172870391556e-3,
                    2.634530096507709e-3,
                    1.540207431532369e-6,
                    3.992679723753838e-4,
                ],
                [
                    3.233811859596679e-3,
                    5.316979282559442e-3,
                    3.09521797403246e-6,
                    8.057982580047853e-4,
                ],
            ),
            (
                125.0,
                [
                    1.603427700032142e-3,
                    2.526915212200033e-3,
                    9.885655794017553e-7,
                    3.809097105842448e-4,
                ],
                [
                    1.046372554193814e-3,
                    1.645249881240477e-3,
                    6.507350883078747e-7,
                    2.480287068552434e-4,
                ],
                [
                    2.103309210894483e-3,
                    3.32152418618062e-3,
                    1.288147737444377e-6,
                    5.006471264159607e-4,
                ],
                [
                    1.046367609791068e-3,
                    1.64524776625643e-3,
                    6.451198383313683e-7,
                    2.48028255583833e-4,
                ],
                [
                    2.103316838826342e-3,
                    3.321527548706382e-3,
                    1.296763586467688e-6,
                    5.006478361957137e-4,
                ],
            ),
            (
                -40.0,
                [
                    3.626829735381778e-3,
                    6.116141036037992e-3,
                    5.061296600089758e-6,
                    9.291487162730994e-4,
                ],
                [
                    2.367403633737512e-3,
                    3.983382169691924e-3,
                    3.379352934218821e-6,
                    6.051038739492396e-4,
                ],
                [
                    4.756480563853928e-3,
                    8.03717925799694e-3,
                    6.524602372193354e-6,
                    1.221062358431352e-3,
                ],
                [
                    2.367330308177052e-3,
                    3.983333100775921e-3,
                    3.30364592689438e-6,
                    6.050977994160372e-4,
                ],
                [
                    4.756591775784825e-3,
                    8.037255968704598e-3,
                    6.637896873129174e-6,
                    1.22107195073628e-3,
                ],
            ),
        ] {
            let at = |dc: &Dc| Dc {
                temp_k: celsius + KELVIN,
                ..dc.clone()
            };
            let held = |what: &str, op: &OperatingPoint, oracle: [f64; 4]| {
                for (name, got, want) in [
                    ("id", op.id, oracle[0]),
                    ("gm", op.gm, oracle[1]),
                    ("gds", op.gds, oracle[2]),
                    ("gmbs", op.gmb, oracle[3]),
                ] {
                    assert!(
                        (got - want).abs() <= 1.0e-6 * want.abs(),
                        "{celsius} C, {what}, {name}: {got:e} against the oracle's {want:e}"
                    );
                }
            };
            // The control: at 3.9 the two lines are one card.
            for version in [4.5, 4.6] {
                let dc = at(&length_card(version, 3.9, 1.5e-7));
                held(
                    "the control at 3.9",
                    &dc.evaluate(&inst, 3.0, 1.5, 0.0).unwrap(),
                    control,
                );
            }
            for (epsrox, scaled, four_six, four_five, twin) in [
                (2.5, 2.34e-7, low, low_four_five, "m45"),
                (5.2, 1.125e-7, high, high_four_five, "m46"),
            ] {
                let line_4_6 = at(&length_card(4.6, epsrox, 1.5e-7));
                let op = line_4_6.evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
                held("the 4.6 card", &op, four_six);
                assert_eq!(line_4_6.drain_current(&inst, 3.0, 1.5, 0.0).unwrap(), op.id);
                // The law: the 4.6 card is the 4.5 card whose junction depth
                // the fix scales, as the oracle prints it.
                let line_4_5 = at(&length_card(4.5, epsrox, scaled));
                assert_eq!(
                    line_4_5.evaluate(&inst, 3.0, 1.5, 0.0).unwrap(),
                    op,
                    "{twin}"
                );
                // The 4.5 card at the same dielectric is another card.
                let same = at(&length_card(4.5, epsrox, 1.5e-7));
                held(
                    "the 4.5 card",
                    &same.evaluate(&inst, 3.0, 1.5, 0.0).unwrap(),
                    four_five,
                );
                // At 3.9 the length is the 4.5 one at every depth.
                let depth = at(&length_card(4.6, 3.9, scaled));
                assert_eq!(
                    depth.evaluate(&inst, 3.0, 1.5, 0.0),
                    at(&length_card(4.5, 3.9, scaled)).evaluate(&inst, 3.0, 1.5, 0.0)
                );
            }
        }
    }

    #[test]
    fn an_external_resistance_on_a_4_6_card_holds_the_oracle_digits() {
        // ngspice-47, the `gated` card of `external_resistance.sp` written on
        // the 4.6 line, 10 µm by 1 µm at (0.5, 1.5, 0) V and at 27, 125 and
        // -40 °C (`external_resistance_46*.sp`): the 4.6.5 code prints the
        // operating point of the 4.5.0 one.
        let inst = wide(1e-6);
        let mut four_five = intrinsic_card();
        for (name, value) in [("rdsmod", 1.0), ("prwg", 0.5), ("prwb", 0.2)] {
            assert!(four_five.params.set(name, value), "{name}");
        }
        let mut four_six = four_five.clone();
        assert!(four_six.params.set("version", 4.6));
        for (celsius, oracle) in [
            (
                27.0,
                [
                    1.45134223991749e-3,  // id
                    3.01270093209231e-1,  // vth
                    1.10388373668036e+00, // vdsat
                    1.57580927742225e-3,  // gm
                    2.17130913633406e-3,  // gds
                    2.06970346829776e-4,  // gmbs
                ],
            ),
            (
                125.0,
                [
                    9.30134882429302e-4,  // id
                    2.64859248431546e-1,  // vth
                    1.15415860358723e+00, // vdsat
                    9.58762609399899e-4,  // gm
                    1.39198011466654e-3,  // gds
                    1.28308086298923e-4,  // gmbs
                ],
            ),
            (
                -40.0,
                [
                    2.13688916658044e-3,  // id
                    3.26487664262558e-1,  // vth
                    1.06737858390903e+00, // vdsat
                    2.40429804137507e-3,  // gm
                    3.23518801497107e-3,  // gds
                    3.11355374317772e-4,  // gmbs
                ],
            ),
        ] {
            let at = |dc: &Dc| Dc {
                temp_k: celsius + KELVIN,
                ..dc.clone()
            };
            let op = at(&four_six).evaluate(&inst, 0.5, 1.5, 0.0).unwrap();
            assert_eq!(
                op,
                at(&four_five).evaluate(&inst, 0.5, 1.5, 0.0).unwrap(),
                "{celsius} °C"
            );
            for (what, got, want) in [
                ("id", op.id, oracle[0]),
                ("vth", op.vth, oracle[1]),
                ("vdsat", op.vdsat, oracle[2]),
                ("gm", op.gm, oracle[3]),
                ("gds", op.gds, oracle[4]),
                ("gmbs", op.gmb, oracle[5]),
            ] {
                assert!(
                    (got - want).abs() <= 1.0e-6 * want.abs(),
                    "{celsius} °C {what}: {got:e} against the oracle's {want:e}"
                );
            }
        }
    }

    /// The intrinsic card with impact ionisation and the substrate-resistance
    /// network of the probes, on `extra` resistances.
    fn network(extra: &[(&str, f64)]) -> Dc {
        let mut dc = intrinsic_card();
        dc.params.set("alpha0", 1.0e-6);
        dc.params.set("beta0", 10.0);
        dc.params.set("rbodymod", 1.0);
        for (name, value) in extra {
            assert!(dc.params.set(name, *value), "{name}");
        }
        dc
    }

    /// Every observable of a card with the substrate-resistance network is
    /// that of the card without it at the body bias the substrate current
    /// lifts the intrinsic body to (`docs/bsim4.md`, the substrate
    /// network), and those are the oracle's digits.
    #[test]
    fn the_substrate_network_lifts_the_intrinsic_body_by_its_resistance_times_the_substrate_current(
    ) {
        let inst = wide(1e-6);
        // `gds` is a difference of currents in the oracle and here, at an
        // error of about 1e-6.
        let near = |what: &str, got: f64, oracle: f64| {
            assert!(
                (got - oracle).abs() / oracle.abs().max(1e-30) < 1.0e-5,
                "{what}: {got:e} against the oracle's {oracle:e}"
            );
        };
        let net = network(&[]);
        assert!((net.body_resistance(&inst).unwrap().unwrap() - 25.0).abs() < 1.0e-8);
        let mut bare = intrinsic_card();
        bare.params.set("alpha0", 1.0e-6);
        bare.params.set("beta0", 10.0);
        for (vds, vgs, vbs, oracle) in [
            (
                3.0,
                1.5,
                0.0,
                [
                    2.999199690473e-1, // vth
                    2.189161776729e-3, // id
                    2.111967340441e-5, // isub
                    3.594178733272e-3, // gm
                    6.983288979695e-8, // gds
                    3.841832066472e-4, // gmbs
                ],
            ),
            (
                3.0,
                1.5,
                -1.0,
                [
                    4.218055991844e-1,
                    1.845479609413e-3,
                    2.205453542266e-5,
                    3.364123306603e-3,
                    5.298463995568e-8,
                    3.010967177931e-4,
                ],
            ),
        ] {
            let op = net.evaluate(&inst, vds, vgs, vbs).unwrap();
            let lifted = bare
                .evaluate(&inst, vds, vgs, vbs + 25.0 * op.isub)
                .unwrap();
            // A conductance is a difference of currents, so it carries the
            // roundoff of the stencil; the other quantities are exact to
            // digits.
            let same = |what: &str, a: f64, b: f64, roundoff: f64| {
                assert!(
                    (a - b).abs() <= roundoff * b.abs().max(1.0e-30),
                    "Vbs = {vbs}: {what}: {a:e} against {b:e} without the network"
                );
            };
            for (what, a, b) in [
                ("vth", op.vth, lifted.vth),
                ("vgsteff", op.vgsteff, lifted.vgsteff),
                ("vdsat", op.vdsat, lifted.vdsat),
                ("vdseff", op.vdseff, lifted.vdseff),
                ("id", op.id, lifted.id),
                ("isub", op.isub, lifted.isub),
            ] {
                same(what, a, b, 1.0e-11);
            }
            for (what, a, b) in [
                ("gm", op.gm, lifted.gm),
                ("gds", op.gds, lifted.gds),
                ("gmbs", op.gmb, lifted.gmb),
            ] {
                same(what, a, b, 1.0e-5);
            }
            let [vth, id, isub, gm, gds, gmbs] = oracle;
            near("vth", op.vth, vth);
            near(
                "vth at the threshold entry point",
                net.vth(&inst, vds, vgs, vbs).unwrap(),
                vth,
            );
            near("id", op.id, id);
            near(
                "drain_current",
                net.drain_current(&inst, vds, vgs, vbs).unwrap(),
                id,
            );
            near("isub", op.isub, isub);
            near("gm", op.gm, gm);
            near("gds", op.gds, gds);
            near("gmbs", op.gmb, gmbs);
        }
    }

    /// The network is three parallel paths from the intrinsic body to the
    /// external bulk node: `rbpb`, `rbsb + rbps` and `rbdb + rbpd`, each
    /// resistance with `gbmin` in parallel and floored at 1 mΩ, for the
    /// whole device.
    #[test]
    fn the_substrate_resistances_form_three_parallel_paths_per_device() {
        // `gbmin` shunts each 50 ohm path by 5e-8 relative.
        let near = |what: &str, got: f64, want: f64| {
            assert!(
                (got - want).abs() <= 1.0e-7 * want.abs(),
                "{what}: {got:e} against {want:e}"
            );
        };
        let network_of =
            |extra: &[(&str, f64)]| network(extra).body_resistance(&wide(1e-6)).unwrap();
        near("all 50 ohm", network_of(&[]).unwrap(), 25.0);
        near(
            "rbpb = 10",
            network_of(&[("rbpb", 10.0)]).unwrap(),
            100.0 / 12.0,
        );
        for name in ["rbps", "rbsb", "rbpd", "rbdb"] {
            let mut extra = vec![
                ("rbpb", 50.0),
                ("rbps", 50.0),
                ("rbpd", 50.0),
                ("rbsb", 50.0),
                ("rbdb", 50.0),
            ];
            extra.retain(|(n, _)| *n != name);
            extra.push((name, 10.0));
            near(name, network_of(&extra).unwrap(), 150.0 / 7.0);
        }
        let all = |value: f64, gbmin: f64| {
            network_of(&[
                ("rbpb", value),
                ("rbps", value),
                ("rbpd", value),
                ("rbsb", value),
                ("rbdb", value),
                ("gbmin", gbmin),
            ])
        };
        // The floor at 1 mΩ takes a zero and a negative resistance alike,
        // and `gbmin` shunts the floor too: 1 mΩ with 1 mS, 1 mΩ with 1 pS.
        near(
            "the floor",
            all(0.0, 1.0e-3).unwrap(),
            0.5 / (1000.0 + 1.0e-3),
        );
        near(
            "a negative resistance",
            all(-50.0, 1.0e-12).unwrap(),
            0.5 / (1000.0 + 1.0e-9),
        );
        near(
            "one path",
            network_of(&[
                ("rbps", 1.0e9),
                ("rbpd", 1.0e9),
                ("rbsb", 1.0e9),
                ("rbdb", 1.0e9),
            ])
            .unwrap(),
            50.0,
        );
        // `gbmin` shunts each resistance: 1 MΩ in parallel with 1 kΩ.
        let shunted = 999.001;
        near(
            "gbmin",
            all(1.0e6, 1.0e-3).unwrap(),
            1.0 / (1.0 / shunted + 2.0 / (2.0 * shunted)),
        );
        assert_eq!(
            network(&[("rbodymod", 0.0)])
                .body_resistance(&wide(1e-6))
                .unwrap(),
            None
        );

        // The multiplicity is m networks in parallel: the lift per device is
        // the same, so every observable but the currents and conductances
        // is that of one device.
        let inst = wide(1e-6);
        let one = network(&[]).evaluate(&inst, 3.0, 1.5, 0.0).unwrap();
        let three = Instance {
            m: 3.0,
            ..inst.clone()
        };
        let scaled = network(&[]).evaluate(&three, 3.0, 1.5, 0.0).unwrap();
        for (what, a, b) in [
            ("vth", scaled.vth, one.vth),
            ("vgsteff", scaled.vgsteff, one.vgsteff),
            ("vdsat", scaled.vdsat, one.vdsat),
            ("vdseff", scaled.vdseff, one.vdseff),
            ("id", scaled.id / 3.0, one.id),
            ("isub", scaled.isub / 3.0, one.isub),
            ("gm", scaled.gm / 3.0, one.gm),
            ("gds", scaled.gds / 3.0, one.gds),
            ("gmbs", scaled.gmb / 3.0, one.gmb),
        ] {
            assert!(
                (a - b).abs() <= 1.0e-11 * b.abs().max(1.0e-30),
                "m = 3: {what}: {a:e} against {b:e}"
            );
        }
    }

    /// The body term of an external source/drain resistance sees the
    /// intrinsic body node, which the substrate network lifts, and not the
    /// external bulk node: the oracle's digits at a lift of about 0.087 V.
    #[test]
    fn the_body_term_of_an_external_resistance_sees_the_intrinsic_body() {
        let inst = wide(1e-6);
        let near = |what: &str, got: f64, oracle: f64| {
            assert!(
                (got - oracle).abs() / oracle.abs().max(1e-30) < 1.0e-5,
                "{what}: {got:e} against the oracle's {oracle:e}"
            );
        };
        let external = [
            ("rdsmod", 1.0),
            ("rsw", 100.0),
            ("rdw", 100.0),
            ("prwb", 0.3),
        ];
        let gated = [
            ("rdsmod", 1.0),
            ("rsw", 100.0),
            ("rdw", 100.0),
            ("prwg", 0.5),
            ("prwb", 0.3),
        ];
        for (extra, (vds, vgs, vbs), oracle) in [
            (
                &external[..],
                (3.0, 1.5, 0.0),
                [
                    2.898607529172372e-1,
                    2.139048288363055e-3,
                    1.748742918265209e-4,
                    3.543587660266329e-3,
                    7.347131182801793e-8,
                    3.825319507147607e-4,
                ],
            ),
            (
                &external[..],
                (3.0, 1.5, -1.0),
                [
                    4.149094361590536e-1,
                    1.789135026015721e-3,
                    1.82867998020642e-4,
                    3.309451563428966e-3,
                    5.519162137680759e-8,
                    3.008517602585322e-4,
                ],
            ),
            (
                &gated[..],
                (3.0, 1.5, 0.0),
                [
                    2.882173665343293e-1,
                    2.174868883240578e-3,
                    1.7773985758215e-4,
                    3.571805419436845e-3,
                    7.47633471407208e-8,
                    3.842357228637588e-4,
                ],
            ),
        ] {
            let mut dc = network(&[
                ("alpha0", 1.0e-5),
                ("prwg", 0.0),
                ("rbpb", 500.0),
                ("rbps", 500.0),
                ("rbpd", 500.0),
                ("rbsb", 1.0e5),
                ("rbdb", 1.0e5),
            ]);
            for (name, value) in extra {
                dc.params.set(name, *value);
            }
            let op = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
            let [vth, id, isub, gm, gds, gmbs] = oracle;
            near("vth", op.vth, vth);
            near("id", op.id, id);
            near("isub", op.isub, isub);
            near("gm", op.gm, gm);
            near("gds", op.gds, gds);
            near("gmbs", op.gmb, gmbs);
        }
    }

    #[test]
    fn a_coupled_trial_returns_its_shifted_source_relative_body_bias() {
        let inst = wide(1e-6);
        let dc = network(&[("rdsmod", 1.0), ("rsw", 100.0), ("rdw", 200.0)])
            .for_current(&inst)
            .unwrap();
        let ports = [3.0, 1.5, -0.2];
        let nominal = dc.external_nodes(&inst, ports, None).unwrap();
        let shift = 2.0e-5;
        let trial = dc
            .external_nodes(&inst, ports, Some((&nominal, [1.0e-9, -2.0e-9], shift)))
            .unwrap();
        let body = dc
            .loaded_body_node(
                &inst,
                trial.drain - trial.source,
                ports[1] - trial.source,
                ports[2] - trial.source,
                shift,
            )
            .unwrap();
        assert_ne!(trial.source, nominal.source);
        assert_ne!(body, nominal.vbs);
        assert_eq!(trial.vbs, body);
    }

    /// The scalable network of `rbodymod = 2` (8.3.2) as the oracle forms
    /// it: the resistance the substrate current crosses is `@m[vbs]` over
    /// `@m[isub]` of ngspice-47 (`docs/bsim4.md`), at `Vds = 3 V`,
    /// `Vgs = 1.5 V` and `Vbs = 0`.
    #[test]
    fn the_scalable_substrate_network_follows_the_oracle() {
        #[derive(Clone, Copy)]
        struct Geom(f64, f64, f64);
        let (a, b, c, d) = (
            Geom(10e-6, 1e-6, 1.0),
            Geom(1e-6, 1e-6, 1.0),
            Geom(10e-6, 5e-6, 1.0),
            Geom(10e-6, 1e-6, 2.0),
        );
        let instance = |g: Geom, m: f64| Instance {
            w: g.0,
            l: g.1,
            nf: g.2,
            m,
            ..Instance::default()
        };
        const FIVE: [(&str, f64); 26] = [
            ("rbps0", 50.0),
            ("rbpsl", 0.0),
            ("rbpsw", 0.0),
            ("rbpsnf", 0.0),
            ("rbpd0", 50.0),
            ("rbpdl", 0.0),
            ("rbpdw", 0.0),
            ("rbpdnf", 0.0),
            ("rbpbx0", 100.0),
            ("rbpbxl", 0.0),
            ("rbpbxw", 0.0),
            ("rbpbxnf", 0.0),
            ("rbpby0", 100.0),
            ("rbpbyl", 0.0),
            ("rbpbyw", 0.0),
            ("rbpbynf", 0.0),
            ("rbsbx0", 100.0),
            ("rbsby0", 100.0),
            ("rbdbx0", 100.0),
            ("rbdby0", 100.0),
            ("rbsdbxl", 0.0),
            ("rbsdbxw", 0.0),
            ("rbsdbxnf", 0.0),
            ("rbsdbyl", 0.0),
            ("rbsdbyw", 0.0),
            ("rbsdbynf", 0.0),
        ];
        let crossed = |extra: &[(&str, f64)], inst: &Instance| {
            let mut dc = network(extra);
            dc.params.set("rbodymod", 2.0);
            let op = dc.evaluate(inst, 3.0, 1.5, 0.0).unwrap();
            dc.body_node(inst, 3.0, 1.5, 0.0).unwrap() / op.isub
        };
        let check = |what: &str, extra: &[(&str, f64)], inst: Instance, oracle: f64| {
            let got = crossed(extra, &inst);
            assert!(
                (got - oracle).abs() <= 1.0e-5 * oracle.abs(),
                "{what}: {got:e} against the oracle's {oracle:e}"
            );
        };
        // One resistance, the two paths of `rbpb` in parallel.
        for (what, extra, oracle) in [
            ("one resistance", vec![], 50.000007),
            ("rbpbx0 = 300", vec![("rbpbx0", 300.0)], 75.000011),
            ("rbpby0 = 300", vec![("rbpby0", 300.0)], 75.000011),
            (
                "both at 300",
                vec![("rbpbx0", 300.0), ("rbpby0", 300.0)],
                150.000021,
            ),
            (
                "300 and 1e6",
                vec![("rbpbx0", 300.0), ("rbpby0", 1.0e6)],
                299.910069,
            ),
            ("one path at zero", vec![("rbpbx0", 0.0)], 0.001000),
            (
                "one resistance, gbmin = 1e-3",
                vec![("gbmin", 1.0e-3)],
                43.478271,
            ),
        ] {
            check(what, &extra, instance(a, 1.0), oracle);
        }
        check("m = 3", &[], instance(a, 3.0), 50.0 / 3.0);
        // Three resistances: the two contacts at `gbmin`.
        for (what, extra, oracle) in [
            ("three", vec![("rbps0", 50.0), ("rbpd0", 50.0)], 50.000007),
            (
                "three, rbpd0 = 200",
                vec![("rbps0", 50.0), ("rbpd0", 200.0)],
                50.000007,
            ),
            (
                "one resistance on one of rbps0 and rbpd0 alone",
                vec![("rbps0", 50.0), ("rbpbx0", 300.0)],
                75.000011,
            ),
            (
                "three, one contact pair",
                vec![
                    ("rbps0", 50.0),
                    ("rbpd0", 50.0),
                    ("rbsbx0", 100.0),
                    ("rbsby0", 100.0),
                ],
                50.000007,
            ),
            (
                "three, gbmin = 1e-3",
                vec![("rbps0", 50.0), ("rbpd0", 50.0), ("gbmin", 1.0e-3)],
                43.650800,
            ),
        ] {
            check(what, &extra, instance(a, 1.0), oracle);
        }
        // Five resistances, and their scaling by `Leff`, by the width of one
        // finger and by the number of fingers.
        fn five(changes: &[(&'static str, f64)]) -> Vec<(&'static str, f64)> {
            let mut extra: Vec<(&str, f64)> = FIVE.to_vec();
            for (name, value) in changes {
                match extra.iter_mut().find(|(n, _)| n == name) {
                    Some(slot) => slot.1 = *value,
                    None => extra.push((name, *value)),
                }
            }
            extra
        }
        let label = |changes: &[(&str, f64)]| {
            changes
                .iter()
                .map(|(name, value)| format!("{name} = {value}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        for (changes, geom, oracle) in [
            (vec![], a, 25.000002),
            (vec![], b, 25.000018),
            (vec![("gbmin", 1.0e-3)], a, 23.809526),
            (vec![("rbsbx0", 300.0), ("rbsby0", 300.0)], a, 28.571431),
            (vec![("rbdbx0", 300.0), ("rbdby0", 300.0)], a, 28.571432),
            (vec![("rbsbx0", 300.0)], a, 26.315791),
            (vec![("rbps0", 300.0)], a, 30.434785),
            (vec![("rbps0", 0.0)], a, 20.000161),
            (vec![("rbpsw", 1.0)], a, 31.428574),
            (vec![("rbpsw", 1.0)], b, 25.000018),
            (vec![("rbpsw", 1.0)], d, 30.000002),
            (vec![("rbpsnf", 1.0)], d, 27.272729),
            (vec![("rbpdl", 1.0)], c, 30.000017),
            (vec![("rbpbynf", 1.0)], d, 28.571431),
            (vec![("rbpbxnf", 1.0)], d, 28.571431),
            (vec![("rbpbxl", 1.0)], c, 31.250053),
            (vec![("rbsdbxnf", 1.0)], d, 26.923079),
            (vec![("rbsdbynf", 1.0)], d, 26.923079),
            (vec![("rbsdbxl", 1.0)], c, 28.571489),
            (vec![("rbsdbxw", 1.0)], a, 29.245286),
            (vec![("rbsdbxw", 1.0)], d, 28.571431),
            (vec![("rbsdbyw", 1.0)], a, 29.245286),
            (vec![("rbpsw", -1.0)], a, 20.754718),
            (vec![("rbpsw", -1.0)], d, 21.428573),
        ] {
            let what = if changes.is_empty() {
                "five".to_string()
            } else {
                label(&changes)
            };
            check(&what, &five(&changes), instance(geom, 1.0), oracle);
        }
        // The geometry is `Leff` and the effective width of one finger, on the
        // one-resistance network.
        for (changes, geom, oracle) in [
            (vec![("rbpbxw", 1.0), ("wint", 1.0e-7)], a, 90.740754),
            (vec![("rbpbxw", 1.0), ("wint", 1.0e-7)], d, 82.758633),
            (vec![("rbpbxw", 1.0), ("xw", 1.0e-7)], a, 90.991004),
            (vec![("rbpbyl", 1.0), ("lint", 1.0e-7)], a, 44.444449),
            (vec![("rbpbyl", 1.0), ("lint", 1.0e-7)], c, 82.758880),
            (vec![("rbpbyl", 1.0), ("xl", 1.0e-7)], a, 52.380961),
        ] {
            check(&label(&changes), &changes, instance(geom, 1.0), oracle);
        }
    }

    /// What is not held to the oracle is refused: a negative resistance of
    /// the scalable network, and a forward-biased body junction whose
    /// current, which the DC core does not model, would move the intrinsic
    /// body through the network. That current is the oracle's zero-area
    /// diode, a decade per 60 mV and larger at a colder temperature; a card
    /// of the 4.6 line has none. A third value of `rbodymod` is not refused
    /// but reset to 0, as the oracle resets it: the card without a network.
    #[test]
    fn the_substrate_network_refuses_what_is_not_held_to_the_oracle() {
        let inst = Instance {
            as_: 0.0,
            ad: 0.0,
            ps: 0.0,
            pd: 0.0,
            ..wide(1e-6)
        };
        let outside = network(&[("rbodymod", 3.0)]);
        assert_eq!(outside.params.rbodymod, 0);
        assert!(!outside.has_body_network());
        let mut bare = intrinsic_card();
        assert!(bare.params.set("alpha0", 1.0e-6) && bare.params.set("beta0", 10.0));
        assert_eq!(
            outside.evaluate(&inst, 1.0, 1.5, 0.0),
            bare.evaluate(&inst, 1.0, 1.5, 0.0)
        );
        assert_eq!(
            outside.vth(&inst, 1.0, 1.5, 0.0),
            bare.vth(&inst, 1.0, 1.5, 0.0)
        );
        assert_eq!(
            outside.drain_current(&inst, 1.0, 1.5, 0.0),
            bare.drain_current(&inst, 1.0, 1.5, 0.0)
        );
        // The oracle finds no operating point for a negative one, or for
        // both paths of `rbpb` at zero.
        for extra in [
            vec![("rbodymod", 2.0), ("rbpby0", -100.0)],
            vec![("rbodymod", 2.0), ("rbpbx0", 0.0), ("rbpby0", 0.0)],
            vec![("rbodymod", 2.0), ("rbps0", -50.0), ("rbpd0", 50.0)],
        ] {
            let scalable = network(&extra);
            let reason = Unsupported(
                "a negative or non-finite resistance of the scalable substrate network (rbodymod = 2)",
            );
            assert_eq!(scalable.vth(&inst, 1.0, 1.5, 0.0).unwrap_err(), reason);
            assert_eq!(
                scalable.drain_current(&inst, 1.0, 1.5, 0.0).unwrap_err(),
                reason
            );
            assert_eq!(
                scalable
                    .evaluate(&inst, 1.0, 1.5, 0.0)
                    .map(|_| ())
                    .unwrap_err(),
                reason
            );
        }

        let net = network(&[]);
        let reason = Unsupported(
            "a body junction behind the substrate-resistance network, whose current is not modelled",
        );
        // The source junction at 0.7 V, and the drain junction of the same
        // bias in reverse operation.
        for (vds, vgs, vbs) in [(3.0, 1.5, 0.7), (-0.7, 1.5, 0.0)] {
            assert_eq!(
                net.vth(&inst, vds, vgs, vbs).unwrap_err(),
                reason,
                "Vbs = {vbs}"
            );
            assert_eq!(net.drain_current(&inst, vds, vgs, vbs).unwrap_err(), reason);
            assert_eq!(
                net.evaluate(&inst, vds, vgs, vbs).map(|_| ()).unwrap_err(),
                reason
            );
        }
        // 0.5 V at 27 C is held. The diode is smaller at a hotter
        // temperature: 0.65 V is refused at 27 C and held at 125 C, and the
        // 0.5 V is refused at -40 C.
        assert!(net.evaluate(&inst, 3.0, 1.5, 0.5).is_ok());
        assert!(net.evaluate(&inst, -0.5, 1.5, 0.0).is_ok());
        assert!(net.evaluate(&inst, 3.0, 1.5, 0.65).is_err());
        let hot = Dc {
            temp_k: 125.0 + KELVIN,
            ..net.clone()
        };
        assert!(hot.evaluate(&inst, 3.0, 1.5, 0.65).is_ok());
        let cold = Dc {
            temp_k: -40.0 + KELVIN,
            ..net.clone()
        };
        assert_eq!(cold.vth(&inst, 3.0, 1.5, 0.5).unwrap_err(), reason);
        assert_eq!(
            cold.evaluate(&inst, 3.0, 1.5, 0.5).map(|_| ()).unwrap_err(),
            reason
        );
        // Without the network the junction current does not reach these
        // observables, and the oracle's 4.6 path has no zero-area diode.
        let mut bare = intrinsic_card();
        bare.params.set("alpha0", 1.0e-6);
        bare.params.set("beta0", 10.0);
        assert!(bare.evaluate(&inst, 3.0, 1.5, 0.7).is_ok());
        assert!(bare.evaluate(&inst, -0.7, 1.5, 0.0).is_ok());
        let mut later = network(&[]);
        later.params.set("version", 4.6);
        assert!(later.evaluate(&inst, 3.0, 1.5, 0.7).is_ok());
    }
    /// The network of five equal resistances at `value` ohms.
    fn equal_network(value: f64) -> Dc {
        network(&[
            ("rbpb", value),
            ("rbps", value),
            ("rbpd", value),
            ("rbsb", value),
            ("rbdb", value),
        ])
    }

    /// The estimate behind the guard is the oracle's own displacement of
    /// the intrinsic body. At a forward body bias of 0.5 V each lowered
    /// resistance moves the junction's node and the share of its current
    /// that reaches the body, and the node's own current, which the
    /// estimate leaves out, keeps the estimate above the oracle. Under
    /// the lift of the substrate current the junction sits at half the
    /// lift, and the loop gain of the body solve amplifies what it moves:
    /// by an eighth on the 40 ohm network, where the gain is `0.12`. The
    /// oracle's digits are `v(#body)` of probes with the junction areas
    /// written, so that the zero-area diode conducts, and without them
    /// (`docs/bsim4.md`, the substrate-resistance network).
    #[test]
    fn the_junction_estimate_is_the_oracle_s_body_displacement() {
        let inst = Instance {
            as_: 0.0,
            ad: 0.0,
            ps: 0.0,
            pd: 0.0,
            ..wide(1e-6)
        };
        for (extra, oracle_body) in [
            (&[][..], 4.99968355735207e-1),
            (&[("rbsb", 10.0)][..], 4.99990567866156e-1),
            (&[("rbps", 10.0)][..], 4.999551318843801e-1),
            (&[("rbpb", 10.0)][..], 4.999894476200326e-1),
            (&[("rbpd", 10.0)][..], 4.999725028004488e-1),
            (&[("rbdb", 10.0)][..], 4.99973245394073e-1),
        ] {
            let dc = network(extra);
            let body = dc.body_node(&inst, 0.1, 0.0, 0.5).unwrap();
            let gain = dc.body_loop_gain(&inst, 0.1, 0.0, body).unwrap();
            let [_, drop] = dc.junction_displacement_bounds(&inst, 0.1, body, 0.5);
            let estimated = drop / (1.0 - gain);
            let oracle = 0.5 - oracle_body;
            assert!(
                (estimated / oracle - 1.0).abs() < 0.005 && estimated > oracle,
                "{extra:?}: estimated {estimated:e}, the oracle's {oracle:e}"
            );
        }
        // Under the lift: `v(#body)` with the junction areas written and,
        // on the 40 ohm network, without them, which is the body the core
        // solves for.
        let forty = equal_network(40.0);
        let fifty = equal_network(50.0);
        for (dc, without_junction, with_junction) in [
            (&forty, 8.179069745981972e-1, 8.179061408240956e-1),
            (&fifty, 1.029662134252012e+00, 1.029606902969045e+00),
        ] {
            let body = dc.body_node(&inst, 10.0, 5.0, 0.0).unwrap();
            let gain = dc.body_loop_gain(&inst, 10.0, 5.0, body).unwrap();
            let [_, unamplified] = dc.junction_displacement_bounds(&inst, 10.0, body, 0.0);
            let estimated = unamplified / (1.0 - gain);
            let oracle = without_junction - with_junction;
            assert!(
                (estimated / oracle - 1.0).abs() < 0.01,
                "lift {body:e}: estimated {estimated:e}, the oracle's {oracle:e}"
            );
        }
        // On the 40 ohm network the gain is `0.12`: without it the
        // estimate is an eighth low.
        let body = forty.body_node(&inst, 10.0, 5.0, 0.0).unwrap();
        let gain = forty.body_loop_gain(&inst, 10.0, 5.0, body).unwrap();
        let [_, unamplified] = forty.junction_displacement_bounds(&inst, 10.0, body, 0.0);
        let oracle = 8.179069745981972e-1 - 8.179061408240956e-1;
        assert!(
            (unamplified / oracle - 1.0).abs() > 0.1 && (0.1..0.15).contains(&gain),
            "gain {gain:e}: without it {unamplified:e}, the oracle's {oracle:e}"
        );
    }

    #[test]
    fn the_body_current_estimate_uses_geometry_on_the_forward_terminal() {
        let mut dc = network(&[("jss", 0.1), ("jsws", 1e-7), ("permod", 0.0)]);
        for release in [Release::Bsim45, Release::Bsim46] {
            dc.params.release = release;
            let zero = Instance {
                as_: 0.0,
                ad: 0.0,
                pd: 0.0,
                ps: 0.0,
                ..wide(1e-6)
            };
            let [_, baseline] = dc.junction_displacement_bounds(&zero, 0.5, 0.5, 0.5);
            for (field, value, source_side) in [
                ("as", 1e-11, true),
                ("ps", 1e-5, true),
                ("ad", 1e-11, false),
                ("pd", 1e-5, false),
            ] {
                let mut inst = zero.clone();
                assert!(inst.set(field, value));
                let [_, source] = dc.junction_displacement_bounds(&inst, 0.5, 0.5, 0.5);
                let [_, drain] = dc.junction_displacement_bounds(&inst, -0.5, 0.0, 0.0);
                let (forward, other) = if source_side {
                    (source, drain)
                } else {
                    (drain, source)
                };
                assert!(forward > 90.0 * baseline, "{release:?} {field}");
                assert_eq!(other, baseline);
            }
        }
    }

    /// Set rbodymod=0 on the m3 probe in refused/junction_drain_area.sp
    /// to measure @m3[ibd] at the applied 0.5 V junction bias.
    #[test]
    fn the_drain_area_current_tracks_the_oracle_over_temperature() {
        let inst = Instance {
            ad: 1e-11,
            pd: 0.0,
            ..wide(1e-6)
        };
        let mut dc = network(&[("jsd", 0.1), ("njd", 1.3632)]);
        for (temp, oracle) in [
            (-40.0, 3.014594556285146e-9),
            (27.0, 1.441442023804651e-6),
            (125.0, 3.653583875850231e-4),
        ] {
            dc.temp_k = temp + KELVIN;
            let current = dc.junction_current_bound(&inst, 0.5, Junction::Drain);
            // The oracle includes the -1 of the diode equation.
            assert!(
                (current / oracle - 1.0).abs() < 2e-4,
                "{temp} °C: {current:e}"
            );
        }
    }

    /// A card that leaves `njd` unwritten gives its drain junction the
    /// emission coefficient of its source junction: in the oracle's 4.5.0
    /// path a zero-area junction carries `1e-14 · exp(V / (njs · Vt))` on
    /// either terminal, and a written `njd` replaces it on the drain alone
    /// (`docs/bsim4.md`, the substrate-resistance network). The guard took
    /// the manual's default of 1 for an unwritten `njd`, and judged a
    /// forward-biased drain junction on the sky130 cards too strong by
    /// `exp(V (1 - 1/njs) / Vt)`: 4 times at `njs = 1.0773` and 172 times
    /// at `njs = 1.3632`, at 0.5 V. It refused the reverse call of a pair
    /// at a forward body bias that the forward call passes. The currents
    /// are the oracle's `@m[ibd]` at 0.5 V and 27 °C.
    #[test]
    fn an_unwritten_njd_takes_the_emission_coefficient_of_the_source_junction() {
        let inst = Instance {
            as_: 0.0,
            ad: 0.0,
            ps: 0.0,
            pd: 0.0,
            ..wide(1e-6)
        };
        let resistances = [
            ("rbpb", 500.0),
            ("rbps", 500.0),
            ("rbpd", 500.0),
            ("rbsb", 1.0e5),
            ("rbdb", 1.0e5),
        ];
        let mut unwritten = network(&resistances);
        unwritten.params.set("njs", 1.3632);
        // The source junction forward by 0.5 V, then the drain junction:
        // on equal resistances the two nodes respond alike.
        let [_, source] = unwritten.junction_displacement_bounds(&inst, 0.5, 0.5, 0.5);
        let [_, drain] = unwritten.junction_displacement_bounds(&inst, -0.5, 0.0, 0.0);
        assert!(source > 0.0);
        assert_eq!(drain, source, "the drain junction follows `njs`");
        let mut written = network(&resistances);
        written.params.set("njs", 1.3632);
        written.params.set("njd", 1.0);
        let [_, stronger] = written.junction_displacement_bounds(&inst, -0.5, 0.0, 0.0);
        let oracle = 2.486981793e-06 / 1.441491524e-08;
        assert!(
            ((stronger / source) / oracle - 1.0).abs() < 1.0e-4,
            "a written `njd`: {stronger:e} against {source:e}, the oracle's ratio {oracle}"
        );
        // The channel is off: the gate sits a volt below the drain terminal,
        // which conducts in reverse and is the operating source.
        assert!(unwritten.evaluate(&inst, -0.5, -1.5, 0.0).is_ok());
        let reason = Unsupported(
            "a body junction behind the substrate-resistance network, whose current is not modelled",
        );
        // At the m2 bias, ngspice-47 gives 0.2085355516 V with njd = 0.9.
        // The zero-area estimate using njs would accept 0.2070636281 V.
        for emission in [0.9, 1.0] {
            let mut field = unwritten.clone();
            field.params.njd = emission;
            let mut card = unwritten.clone();
            card.params.set("njd", emission);
            for dc in [field, card] {
                assert_eq!(dc.evaluate(&inst, -0.5, -1.5, 0.0), Err(reason.clone()));
            }
        }
    }

    /// The oracle's junction of a lifted body sits at the node between the
    /// external bulk node and the intrinsic body, and carries the current
    /// of the forward bias there, not of the lift. On equal resistances the
    /// node is at half the lift: a lift of 0.75 V, three times what a
    /// junction at the body itself could be held at, leaves the oracle's
    /// body within a tenth of a microvolt. Where the node's resistance to
    /// the bulk node is the smaller one, it stays at the bulk potential
    /// whatever the lift. Both instances are returned at the oracle's
    /// digits by every entry point, the second in reverse operation too,
    /// and are those of the card without the network at the lifted body
    /// bias. At 12 V on the 50 ohm network the node carries `6.8 mA` in the
    /// oracle and its body sits `0.085 V` lower: refused.
    #[test]
    fn the_junction_of_a_lifted_body_is_judged_at_its_side_node() {
        let inst = Instance {
            as_: 0.0,
            ad: 0.0,
            ps: 0.0,
            pd: 0.0,
            ..wide(1e-6)
        };
        let near = |what: &str, got: f64, oracle: f64, tolerance: f64| {
            assert!(
                (got - oracle).abs() / oracle.abs().max(1e-30) < tolerance,
                "{what}: {got:e} against the oracle's {oracle:e}"
            );
        };
        let mut bare = intrinsic_card();
        bare.params.set("alpha0", 1.0e-6);
        bare.params.set("beta0", 10.0);

        // The node near the bulk node: `rbsb` and `rbdb` at 5 ohm. The
        // oracle's junction carries `1e-13 A`, and a probe without the
        // junction areas prints the same digits.
        let asym = network(&[("rbsb", 5.0), ("rbdb", 5.0)]);
        let op = asym.evaluate(&inst, 10.0, 5.0, 0.0).unwrap();
        for (what, got, oracle) in [
            ("vth", op.vth, 1.534060529910522e-1),
            ("vgsteff", op.vgsteff, 4.846593947008799e+00),
            ("vdsat", op.vdsat, 3.687593942059745e+00),
            ("vdseff", op.vdseff, 3.681766732811345e+00),
            ("isub", op.isub, 3.882472288757088e-02),
            ("id", op.id, 2.991435703740746e-02),
            ("gm", op.gm, 1.234442521846832e-02),
            ("gmbs", op.gmb, -2.14847121895251e-2),
        ] {
            near(what, got, oracle, 1.0e-6);
        }
        // `gds` is a difference of currents on 30 mA.
        near("gds", op.gds, 5.103353290907991e-08, 2.0e-5);
        near(
            "vth at the threshold entry point",
            asym.vth(&inst, 10.0, 5.0, 0.0).unwrap(),
            1.534060529910522e-1,
            1.0e-5,
        );
        near(
            "drain_current",
            asym.drain_current(&inst, 10.0, 5.0, 0.0).unwrap(),
            2.991435703740746e-02,
            1.0e-5,
        );
        // The lift is 0.69 V, above the 0.51 V at which the junction would
        // conduct if it sat at the body.
        let lifted = bare
            .evaluate(
                &inst,
                10.0,
                5.0,
                asym.body_resistance(&inst).unwrap().unwrap() * op.isub,
            )
            .unwrap();
        for (what, a, b, roundoff) in [
            ("vth", op.vth, lifted.vth, 1.0e-11),
            ("vgsteff", op.vgsteff, lifted.vgsteff, 1.0e-11),
            ("vdsat", op.vdsat, lifted.vdsat, 1.0e-11),
            ("vdseff", op.vdseff, lifted.vdseff, 1.0e-11),
            ("id", op.id, lifted.id, 1.0e-11),
            ("isub", op.isub, lifted.isub, 1.0e-11),
            ("gm", op.gm, lifted.gm, 1.0e-5),
            ("gds", op.gds, lifted.gds, 1.0e-5),
            ("gmbs", op.gmb, lifted.gmb, 1.0e-5),
        ] {
            assert!(
                (a - b).abs() <= roundoff * b.abs().max(1.0e-30),
                "{what}: {a:e} against {b:e} without the network"
            );
        }

        // The node at half the lift: 20 ohm resistances at 12 V. The
        // oracle's junction carries `1.9e-8 A` and moves its body by
        // `9e-8 V`, which `gds`, the most responsive of the nine, shows.
        let twenty = equal_network(20.0);
        let op = twenty.evaluate(&inst, 12.0, 5.0, 0.0).unwrap();
        let oracle = [
            1.327490062037182e-1,  // vth
            4.867250993796121e+00, // vgsteff
            3.475704040897919e+00, // vdsat
            3.471633351287252e+00, // vdseff
            7.476263353307312e-02, // isub
            2.831743849198226e-02, // id
            1.16372973492273e-02,  // gm
            2.261880944792325e-08, // gds
            -3.23573099038071e-02, // gmbs
        ];
        for (what, got, oracle) in [
            ("vth", op.vth, oracle[0]),
            ("vgsteff", op.vgsteff, oracle[1]),
            ("vdsat", op.vdsat, oracle[2]),
            ("vdseff", op.vdseff, oracle[3]),
            ("isub", op.isub, oracle[4]),
            ("id", op.id, oracle[5]),
            ("gm", op.gm, oracle[6]),
            ("gds", op.gds, oracle[7]),
            ("gmbs", op.gmb, oracle[8]),
        ] {
            near(what, got, oracle, 5.0e-5);
        }
        // Reverse operation at the same operating point: the external
        // drain is the operating source and the body follows it down. The
        // oracle prints the digits of the forward device; the conductances
        // are converted as the deck harness converts them, where `gds` is
        // a difference of the gate and body conductances.
        let reverse = twenty.evaluate(&inst, -12.0, -7.0, -12.0).unwrap();
        for (what, got, oracle, tolerance) in [
            ("vth", reverse.vth, oracle[0], 5.0e-5),
            ("vgsteff", reverse.vgsteff, oracle[1], 5.0e-5),
            ("vdsat", reverse.vdsat, oracle[2], 5.0e-5),
            ("vdseff", reverse.vdseff, oracle[3], 5.0e-5),
            ("isub", reverse.isub, oracle[4], 5.0e-5),
            ("id", -reverse.id, oracle[5], 5.0e-5),
            ("gm", -reverse.gm, oracle[6], 5.0e-5),
            (
                "gds",
                reverse.gds + reverse.gm + reverse.gmb,
                oracle[7],
                2.0e-4,
            ),
            ("gmbs", -reverse.gmb, oracle[8], 5.0e-5),
        ] {
            near(&format!("reverse {what}"), got, oracle, tolerance);
        }

        let fifty = equal_network(50.0);
        let reason = Unsupported(
            "a body junction behind the substrate-resistance network, whose current is not modelled",
        );
        assert_eq!(fifty.vth(&inst, 12.0, 5.0, 0.0).unwrap_err(), reason);
        assert_eq!(
            fifty.drain_current(&inst, 12.0, 5.0, 0.0).unwrap_err(),
            reason
        );
        assert_eq!(
            fifty
                .evaluate(&inst, 12.0, 5.0, 0.0)
                .map(|_| ())
                .unwrap_err(),
            reason
        );
        // A bias beyond the exponential's range is not estimated, whatever
        // the network: at the 1 mΩ floor the oracle's junction carries
        // `2.9 A` at 1.5 V and lowers its body by `7e-4 V`.
        let floored = equal_network(0.0);
        assert_eq!(
            floored
                .evaluate(&inst, 3.0, 1.5, 1.5)
                .map(|_| ())
                .unwrap_err(),
            reason
        );
    }

    /// A card whose substrate current lifts the intrinsic body by volts
    /// through the substrate-resistance network: impact ionisation under a
    /// strong body effect, as `body_resistance_peak.sp` writes it.
    fn peak_card(temp_c: f64) -> Dc {
        let mut p = Params::with_polarity(Polarity::Nmos);
        for (name, value) in [
            ("toxe", 1.0e-8),
            ("toxm", 1.0e-8),
            ("toxp", 1.0e-8),
            ("u0", 0.07),
            ("vth0", 0.8),
            ("k1", 1.0),
            ("k2", -0.05),
            ("k3", 0.0),
            ("k3b", 0.4),
            ("lpe0", 0.0),
            ("lpeb", -2.0e-7),
            ("eta0", 0.04),
            ("etab", 0.0),
            ("dvt0", 0.0),
            ("dvt0w", 0.0),
            ("dvt1", 0.5),
            ("dvt2", -0.2),
            ("dsub", 0.4),
            ("ua", -1.0e-10),
            ("ub", 4.0e-18),
            ("uc", 7.0e-11),
            ("ud", 0.0),
            ("up", 0.0),
            ("a0", 0.97),
            ("ags", 0.6),
            ("b0", 0.0),
            ("b1", 0.0),
            ("keta", 0.08),
            ("rdsw", 5000.0),
            ("prwg", 0.0),
            ("prwb", 0.6),
            ("rdswmin", 0.0),
            ("wr", 1.0),
            ("a1", 0.4),
            ("a2", 0.55),
            ("vsat", 1.0e5),
            ("alpha0", 4.0e-5),
            ("beta0", 37.0),
            ("pclm", 0.2),
            ("pdiblc1", 0.2),
            ("pdiblc2", 0.0002),
            ("pdiblcb", -0.27),
            ("drout", 0.36),
            ("pvag", 2.0),
            ("pscbe1", 4.0e9),
            ("pscbe2", 1.7e-6),
            ("delta", 0.15),
            ("nfactor", 0.28),
            ("voff", -0.2),
            ("cit", -0.001),
            ("nsub", 6.0e16),
            ("ndep", 1.7e17),
            ("nsd", 1.0e20),
            ("xj", 1.5e-7),
            ("tnom", 30.0),
            ("rsh", 0.0),
            ("rbodymod", 1.0),
            ("rbpb", 50.0),
            ("rbps", 50.0),
            ("rbpd", 50.0),
            ("rbsb", 50.0),
            ("rbdb", 50.0),
            ("gbmin", 1.0e-12),
        ] {
            assert!(p.set(name, value), "{name}");
        }
        Dc::new(p, Polarity::Nmos, temp_c)
    }

    /// The residual of the body equation at `body`, relative to the
    /// unloaded body bias `vbs`: the bias less the drop the substrate
    /// current leaves across the network.
    fn body_residual(dc: &Dc, inst: &Instance, vds: f64, vgs: f64, vbs: f64, body: f64) -> f64 {
        let resistance = dc
            .body_resistance(inst)
            .unwrap()
            .expect("the card has the network");
        let core = dc
            .core_n::<false>(inst, vds, vgs, body, None)
            .expect("the intrinsic point");
        body - vbs - resistance * core.isub
    }

    /// The damped Newton the solve of the body used before it bracketed its
    /// root: from the unloaded bias, along the finite-difference slope of the
    /// residual, halving each step until the residual shrinks. Returns the
    /// bias it ends at.
    fn unbracketed_newton(dc: &Dc, inst: &Instance, vds: f64, vgs: f64, vbs: f64) -> f64 {
        let mut body = vbs;
        for _ in 0..50 {
            let r = body_residual(dc, inst, vds, vgs, vbs, body);
            if r.abs() <= 1.0e-13 * (1.0 + body.abs()) {
                return body;
            }
            let step = 1.0e-7 * (1.0 + body.abs());
            let slope = (body_residual(dc, inst, vds, vgs, vbs, body + step) - r) / step;
            let newton = if slope.is_finite() && slope != 0.0 {
                r / slope
            } else {
                r
            }
            .clamp(-0.5, 0.5);
            let mut damping = 1.0;
            let trial = loop {
                let trial = body - damping * newton;
                let r_trial = body_residual(dc, inst, vds, vgs, vbs, trial);
                if r_trial.abs() < r.abs() || damping <= 1.0e-4 {
                    break trial;
                }
                damping *= 0.5;
            };
            body = trial;
        }
        body
    }

    /// The substrate current first rises and then falls as the body rises
    /// from a reverse bias, while the threshold falls and the drain bias
    /// left over shrinks, so the residual of the body equation has a
    /// stationary point of its own between the unloaded bias and its root.
    /// From the unloaded bias the damped Newton runs into that point and
    /// stays there, volts short of the root, wherever the unloaded drop is
    /// deep enough. The solve brackets the root first, from the drop the
    /// unloaded current would give, and finds it where ngspice-47 leaves its
    /// intrinsic body (`body_resistance_peak.sp` and its 125 C and -40 C
    /// copies: `m2#body`, `m4#body` and `m6#body`), on the points that trap
    /// the damped Newton and on those that do not.
    #[test]
    fn the_body_solve_brackets_its_root_beyond_the_stationary_point() {
        let inst = Instance {
            w: 30e-6,
            l: 1.5e-6,
            ..Instance::default()
        };
        for (temp_c, vds, vgs, vbs, traps, oracle_body, oracle_isub) in [
            (
                27.0,
                20.0,
                10.0,
                -10.0,
                true,
                -4.141403985,
                2.343438405969864e-1,
            ),
            (
                27.0,
                20.0,
                5.0,
                0.0,
                true,
                5.523497252e-1,
                2.209398900075025e-2,
            ),
            (
                27.0,
                20.0,
                5.0,
                -5.0,
                true,
                4.768306998e-1,
                2.190732279940081e-1,
            ),
            (
                125.0,
                20.0,
                10.0,
                -10.0,
                false,
                -4.972696496,
                2.010921401639619e-1,
            ),
            (
                125.0,
                20.0,
                5.0,
                0.0,
                false,
                5.331886887e-1,
                2.132754753823991e-2,
            ),
            (
                125.0,
                20.0,
                5.0,
                -5.0,
                true,
                4.133451582e-1,
                2.165338063265409e-1,
            ),
            (
                -40.0,
                20.0,
                10.0,
                -10.0,
                true,
                -3.595532614,
                2.561786954553981e-1,
            ),
            (
                -40.0,
                20.0,
                5.0,
                0.0,
                true,
                5.701679328e-1,
                2.28067173067676e-2,
            ),
            (
                -40.0,
                20.0,
                5.0,
                -5.0,
                true,
                5.089892485e-1,
                2.203595699395277e-1,
            ),
        ] {
            let dc = peak_card(temp_c);
            let unloaded = body_residual(&dc, &inst, vds, vgs, vbs, vbs);
            assert!(unloaded < -1.0, "{temp_c} C {vbs} V: {unloaded}");
            let stalled = unbracketed_newton(&dc, &inst, vds, vgs, vbs);
            let residual = body_residual(&dc, &inst, vds, vgs, vbs, stalled);
            if traps {
                assert!(
                    residual < -1.0 && (stalled - oracle_body).abs() > 1.0,
                    "{temp_c} C {vbs} V: the damped Newton reaches {stalled} with {residual}"
                );
            } else {
                assert!(
                    residual.abs() <= 1.0e-13 * (1.0 + stalled.abs()),
                    "{temp_c} C {vbs} V: the damped Newton reaches {stalled} with {residual}"
                );
            }
            let solved = dc.body_node(&inst, vds, vgs, vbs).unwrap();
            assert!(
                (solved - oracle_body).abs() <= 2e-9,
                "{temp_c} C {vbs} V: the body {solved}, the oracle's {oracle_body}"
            );
            assert!(solved > vbs);
            let residual = body_residual(&dc, &inst, vds, vgs, vbs, solved);
            assert!(
                residual.abs() <= 1.0e-13 * (1.0 + solved.abs()),
                "{temp_c} C {vbs} V: the residual {residual}"
            );
            let point = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
            assert!(
                ((point.isub - oracle_isub) / oracle_isub).abs() <= 2e-9,
                "{temp_c} C {vbs} V: isub {}, the oracle's {oracle_isub}",
                point.isub
            );
        }
    }

    /// Where the residual crosses zero between two adjacent floating-point
    /// biases, with a slope in the thousands, the root is the closer of the
    /// two to the precision of the arithmetic: the solve returns it, within a
    /// nanovolt of the equation, where ngspice-47 leaves the body of `m5` of
    /// `body_resistance_peak_cold.sp`.
    #[test]
    fn the_body_solve_ends_on_the_closer_of_two_adjacent_biases() {
        let inst = Instance {
            w: 30e-6,
            l: 1.5e-6,
            ..Instance::default()
        };
        let (vds, vgs, vbs) = (20.0, 5.0, -2.0);
        let dc = peak_card(-40.0);
        let solved = dc.body_node(&inst, vds, vgs, vbs).unwrap();
        assert!((solved - 5.4208610253e-1).abs() <= 1e-9);
        let residual = body_residual(&dc, &inst, vds, vgs, vbs, solved);
        assert!(residual.abs() <= 1.0e-9 * (1.0 + solved.abs()));
        // Neither adjacent bias meets the ordinary tolerance of the solve.
        let tolerance = 1.0e-13 * (1.0 + solved.abs());
        let above = body_residual(&dc, &inst, vds, vgs, vbs, solved.next_up());
        assert!(
            above.abs() > tolerance && above.signum() != residual.signum(),
            "the residual moves {above} {residual} between adjacent biases"
        );
        let point = dc.evaluate(&inst, vds, vgs, vbs).unwrap();
        assert!(((point.isub - 1.0168344409545e-1) / 1.0168344409545e-1).abs() <= 1e-8);
    }

    /// The bracket of the body solve ends only on adjacent floating-point
    /// biases: `m5` of `body_resistance_peak_cold.sp` at `Vbs = -0.57 V`
    /// leaves a bracket three steps wide where interpolation makes no
    /// progress, and the oracle's values are `isub = 0.04510649270 A`
    /// and `id = 0.03611682772 A`.
    #[test]
    fn the_body_solve_bisects_where_interpolation_stalls() {
        let inst = Instance {
            w: 30e-6,
            l: 1.5e-6,
            ..Instance::default()
        };
        let point = peak_card(-40.0)
            .evaluate(&inst, 20.0, 5.0, -0.57)
            .expect("a root the oracle solves");
        assert!(((point.isub - 0.04510649270) / 0.04510649270).abs() <= 1e-8);
        assert!(((point.id - 0.03611682772) / 0.03611682772).abs() <= 1e-8);
    }

    /// `m15` of `body_resistance_peak_cold.sp` with a body term on the
    /// contacts (`prwb = 0.6`): the oracle's `isub` is `0.1491005680880785 A`,
    /// and the core's coupled Newton reaches a second root of its own
    /// equations at `1.38 A`. The point is refused, never returned wrong.
    #[test]
    fn a_body_dependent_contact_at_a_lifted_body_is_not_answered_wrongly() {
        let inst = Instance {
            w: 30e-6,
            l: 1.5e-6,
            ..Instance::default()
        };
        let mut p = peak_card(-40.0).params;
        for (name, value) in [
            ("rdsmod", 1.0),
            ("rsw", 100.0),
            ("rdw", 100.0),
            ("rswmin", 0.0),
            ("rdwmin", 0.0),
            ("prwb", 0.6),
        ] {
            assert!(p.set(name, value), "{name}");
        }
        let dc = Dc::new(p, Polarity::Nmos, -40.0);
        if let Ok(point) = dc.evaluate(&inst, 20.0, 5.0, -2.0) {
            assert!(((point.isub - 0.1491005680880785) / 0.1491005680880785).abs() <= 1e-6);
        }
    }

    /// Where the deck confirms that the oracle checked the one geometry it
    /// sets the model up at, the clamp of an internal resistance the
    /// temperature makes negative is the oracle's (`resistance_prt_clamp.sp`
    /// and its 125 C and -40 C copies): the minimum at zero and `rdsw`
    /// shifted, and the card without any resistance when both turn negative.
    /// An unchecked card, and a size the check did not cover, stay refused.
    #[test]
    fn a_negative_internal_resistance_is_clamped_at_the_checked_geometry() {
        let inst = wide(1e-6);
        let close = |a: f64, b: f64| ((a - b) / b).abs() < 1e-12;
        let internal = |temp_c: f64, prt: f64, rdsw: f64, rdswmin: f64| {
            let mut c = intrinsic_card();
            for (name, value) in [
                ("vsat", 8.0e4),
                ("tnom", 25.0),
                ("prt", prt),
                ("rdsw", rdsw),
                ("rdswmin", rdswmin),
                ("paramchk", 1.0),
            ] {
                assert!(c.params.set(name, value));
            }
            Dc::new(c.params, Polarity::Nmos, temp_c)
        };
        let shift = 454.0 * ((-40.0 + KELVIN) / (25.0 + KELVIN) - 1.0);
        let reason = Unsupported(
            "a source/drain resistance that is negative without a confirmed parameter check at this geometry",
        );
        for (with, without) in [
            (
                internal(-40.0, 454.0, 200.0, 50.0),
                internal(-40.0, 0.0, 200.0 + shift, 0.0),
            ),
            (
                internal(-40.0, 454.0, 50.0, 50.0),
                internal(-40.0, 0.0, 0.0, 0.0),
            ),
        ] {
            // Without the geometry the check covered, the card is refused.
            assert_eq!(
                with.evaluate(&inst, 3.0, 1.5, 0.0).map(|_| ()),
                Err(reason.clone())
            );
            let confirmed = with.clone().with_checked_geometry(&inst);
            for (vds, vgs, vbs) in [(3.0, 1.5, 0.0), (0.5, 1.5, -0.6)] {
                let got = confirmed.evaluate(&inst, vds, vgs, vbs).unwrap();
                let want = without.evaluate(&inst, vds, vgs, vbs).unwrap();
                assert!(
                    close(got.vdsat, want.vdsat) && close(got.id, want.id),
                    "vdsat {} against {}, id {} against {}",
                    got.vdsat,
                    want.vdsat,
                    got.id,
                    want.id
                );
                assert!(
                    close(got.gm, want.gm) && close(got.gds, want.gds) && close(got.gmb, want.gmb),
                    "the conductances"
                );
                assert_eq!(got.vth, want.vth);
            }
            // Another size of the model was not the one the oracle checked.
            let other = wide(0.15e-6);
            assert_eq!(
                confirmed.evaluate(&other, 3.0, 1.5, 0.0).map(|_| ()),
                Err(reason.clone())
            );
            // The parameter check off, the oracle keeps the negative value:
            // a gated term below zero is refused by `rdsw`, and a negative
            // minimum under a nonzero `rdsw` by `rdswmin`.
            let mut unchecked = with.clone();
            assert!(unchecked.params.set("paramchk", 0.0));
            let unchecked = unchecked.with_checked_geometry(&inst);
            let kept = Unsupported(if with.params.rdsw == 50.0 {
                "a negative source/drain resistance (rdsw)"
            } else {
                "a negative minimum source/drain resistance (rdswmin) under a nonzero gated resistance (rdsw)"
            });
            assert_eq!(
                unchecked.evaluate(&inst, 3.0, 1.5, 0.0).map(|_| ()),
                Err(kept)
            );
        }
    }

    /// The oracle reads `binunit`, `tempmod`, `diomod`, `geomod`, `permod`
    /// and `rbodymod` as it reads `mobmod` and `rdsmod`, the nearest
    /// integer with a half taken upward, and its parameter check resets an
    /// integer it has no model for to the selector's default with a
    /// warning: `diomod` to 1 outside 0 to 2, `permod` to 1 outside 0 and 1,
    /// `rbodymod` to 0 outside 0 to 2, and `tempmod` to 0 above 3 and, on
    /// the 4.5 line alone, at 3, which the 4.6 line keeps as `mobmod` keeps
    /// its 3. `binunit` and `geomod` it keeps as it reads them. A card
    /// carries the reading (`Params::set`), and a value written to the
    /// public field is the value a card writes last: the reset holds where
    /// the card is scaled (`Params::reset_selectors`). Where the dropped
    /// fraction would read as another model, the core's answer for that
    /// model is the other one: for the geometry units, the temperature
    /// model, the substrate network, and for the junction diode and the
    /// perimeter, which move the bulk current alone and are refused behind
    /// a terminal resistance rather than evaluated as another model. A
    /// `geomod` fraction moves no answer of the core beyond the junction
    /// bound it takes from a layout the instance leaves open.
    /// `selector_fraction_unit.sp`, `selector_fraction_tempmod.sp`,
    /// `selector_fraction_body.sp` and `refused/selector_fraction_junction.sp`
    /// hold each fraction beside its control to the oracle's digits.
    #[test]
    fn the_other_integer_selectors_are_read_as_the_oracle_reads_them() {
        type Selector = fn(&Params) -> i32;
        type Reading = (&'static str, Selector, &'static [(f64, i32)]);
        fn field(params: &mut Params, name: &str, value: i32) {
            match name {
                "binunit" => params.binunit = value,
                "geomod" => params.geomod = value,
                "tempmod" => params.tempmod = value,
                "diomod" => params.diomod = value,
                "permod" => params.permod = value,
                "rbodymod" => params.rbodymod = value,
                _ => unreachable!(),
            }
        }
        fn selector(params: &Params, name: &str) -> i32 {
            match name {
                "binunit" => params.binunit,
                "geomod" => params.geomod,
                "tempmod" => params.temperature_model(),
                "diomod" => params.diomod,
                "permod" => params.permod,
                "rbodymod" => params.rbodymod,
                _ => unreachable!(),
            }
        }
        const BELOW_HALF: f64 = 0.499_999_999_999_999_94;
        let below_half = BELOW_HALF;
        // The integer the oracle leaves on a card of the 4.5 line, by the
        // value the card writes. A `tempmod` of 2 or 3 the card keeps; the
        // 3 is the reset on this line (`temperature_model`).
        let read: [Reading; 6] = [
            (
                "binunit",
                |p| p.binunit,
                &[
                    (0.4, 0),
                    (-0.4, 0),
                    (0.5, 1),
                    (1.4, 1),
                    (BELOW_HALF, 1),
                    (1.5, 2),
                    (3.0, 3),
                    (-0.6, -1),
                ],
            ),
            (
                "geomod",
                |p| p.geomod,
                &[
                    (0.4, 0),
                    (-0.4, 0),
                    (0.5, 1),
                    (1.4, 1),
                    (BELOW_HALF, 1),
                    (1.5, 2),
                    (3.0, 3),
                    (-0.6, -1),
                ],
            ),
            (
                "tempmod",
                |p| p.tempmod,
                &[
                    (0.4, 0),
                    (-0.4, 0),
                    (-0.6, 0),
                    (0.5, 1),
                    (1.4, 1),
                    (BELOW_HALF, 1),
                    (1.5, 2),
                    (2.0, 2),
                    (2.5, 3),
                    (3.0, 3),
                    (3.4, 3),
                    (3.5, 0),
                    (4.0, 0),
                    (1.0e10, 0),
                ],
            ),
            (
                "diomod",
                |p| p.diomod,
                &[
                    (0.4, 0),
                    (-0.4, 0),
                    (0.5, 1),
                    (1.4, 1),
                    (BELOW_HALF, 1),
                    (1.5, 2),
                    (2.0, 2),
                    (3.0, 1),
                    (-0.6, 1),
                    (1.0e10, 1),
                ],
            ),
            (
                "permod",
                |p| p.permod,
                &[
                    (0.4, 0),
                    (-0.4, 0),
                    (0.5, 1),
                    (1.4, 1),
                    (BELOW_HALF, 1),
                    (1.5, 1),
                    (2.0, 1),
                    (3.0, 1),
                    (-0.6, 1),
                    (1.0e10, 1),
                ],
            ),
            (
                "rbodymod",
                |p| p.rbodymod,
                &[
                    (0.4, 0),
                    (-0.4, 0),
                    (0.5, 1),
                    (1.4, 1),
                    (BELOW_HALF, 1),
                    (1.5, 2),
                    (2.0, 2),
                    (3.0, 0),
                    (-0.6, 0),
                    (1.0e10, 0),
                ],
            ),
        ];
        for (name, selector, table) in read {
            for &(value, integer) in table {
                let mut params = Params::with_polarity(Polarity::Nmos);
                assert!(params.set(name, value), "{name} = {value}");
                assert_eq!(selector(&params), integer, "{name} = {value}");
            }
        }
        // The card keeps the last value it writes, as for any parameter.
        let mut last = Params::with_polarity(Polarity::Nmos);
        assert!(
            last.set("permod", 2.0)
                && last.set("permod", 0.5)
                && last.set("diomod", 3.0)
                && last.set("diomod", 1.5)
        );
        assert_eq!((last.permod, last.diomod), (1, 2));
        // `tempmod = 3` is the one value whose reset depends on the line:
        // the card keeps it, and the model is 0 on the 4.5 line and 3 on the
        // 4.6 line, whichever of `tempmod` and `version` is written first.
        for order in [["tempmod", "version"], ["version", "tempmod"]] {
            for (version, model) in [(4.5, 0), (4.6, 3)] {
                let mut params = Params::with_polarity(Polarity::Nmos);
                for name in order {
                    let value = if name == "version" { version } else { 2.5 };
                    assert!(params.set(name, value), "{name}");
                }
                assert_eq!(
                    (params.tempmod, params.temperature_model()),
                    (3, model),
                    "{order:?} at {version}"
                );
            }
        }
        // A value written to the public field is the value a card writes
        // last: the reset holds where the card is scaled for an instance.
        let scaled = |version: f64, name: &str, value: i32| {
            let mut params = Params::with_polarity(Polarity::Nmos);
            assert!(params.set("version", version));
            field(&mut params, name, value);
            selector(&params.scaled(1.0e-6, 1.0e-5).unwrap(), name)
        };
        // (selector, value in the field, what the oracle leaves on the 4.5
        // line, what on the 4.6 line)
        for (name, value, on_45, on_46) in [
            ("binunit", 2, 2, 2),
            ("binunit", -1, -1, -1),
            ("binunit", i32::MAX, i32::MAX, i32::MAX),
            ("geomod", 3, 3, 3),
            ("geomod", -1, -1, -1),
            ("geomod", i32::MIN, i32::MIN, i32::MIN),
            ("tempmod", 2, 2, 2),
            ("tempmod", 3, 0, 3),
            ("tempmod", 4, 0, 0),
            ("tempmod", -1, 0, 0),
            ("tempmod", i32::MAX, 0, 0),
            ("diomod", 0, 0, 0),
            ("diomod", 2, 2, 2),
            ("diomod", 3, 1, 1),
            ("diomod", -1, 1, 1),
            ("diomod", i32::MIN, 1, 1),
            ("permod", 0, 0, 0),
            ("permod", 1, 1, 1),
            ("permod", 2, 1, 1),
            ("permod", 3, 1, 1),
            ("permod", -1, 1, 1),
            ("permod", i32::MAX, 1, 1),
            ("rbodymod", 0, 0, 0),
            ("rbodymod", 1, 1, 1),
            ("rbodymod", 2, 2, 2),
            ("rbodymod", 3, 0, 0),
            ("rbodymod", -1, 0, 0),
            ("rbodymod", i32::MAX, 0, 0),
        ] {
            assert_eq!(
                scaled(4.5, name, value),
                on_45,
                "{name} field {value} at 4.5"
            );
            assert_eq!(
                scaled(4.6, name, value),
                on_46,
                "{name} field {value} at 4.6"
            );
        }

        let inst = wide(1e-6);
        let point = |dc: &Dc, inst: &Instance| {
            (
                dc.evaluate(inst, 3.0, 1.5, -0.3).unwrap(),
                dc.drain_current(inst, 3.0, 1.5, -0.3).unwrap(),
                dc.vth(inst, 3.0, 1.5, -0.3).unwrap(),
            )
        };
        // `binunit`: the geometry coefficients are micrometres at 1 and
        // metres at every other integer; `lvth0 = 1e-8` tells them apart.
        let unit = |binunit: f64| card(&[("lvth0", 1.0e-8), ("binunit", binunit)]);
        let micro = point(&unit(1.0), &inst);
        let metre = point(&unit(0.0), &inst);
        assert_ne!(micro, metre);
        assert_eq!(point(&unit(2.0), &inst), metre);
        assert_eq!(point(&unit(-1.0), &inst), metre);
        for value in [0.4, -0.4] {
            assert_eq!(point(&unit(value), &inst), metre, "binunit = {value}");
        }
        for value in [0.5, 1.4, below_half] {
            assert_eq!(point(&unit(value), &inst), micro, "binunit = {value}");
        }
        assert_eq!(point(&unit(1.5), &inst), metre, "binunit = 1.5");
        assert_ne!(point(&unit(0.5), &inst), metre, "the fraction dropped");
        assert_ne!(point(&unit(1.5), &inst), micro, "the fraction dropped");

        // `tempmod`: at 125 C the velocity of 1, `vsat (1 - at (T - Tnom))`,
        // is not the velocity of 0, `vsat - at (T/Tnom - 1)`; 2 is the model
        // of 1 itself on either line, 3 on the 4.5 line is the reset to 0,
        // and 3 on the 4.6 line the model of 2 with the mobility
        // coefficients under a power law
        // (`the_temperature_models_of_tempmod_2_and_3_hold_the_oracle`).
        let hot = |extra: &[(&str, f64)]| Dc {
            temp_k: 125.0 + KELVIN,
            ..card(extra)
        };
        let temperature = |version: f64, tempmod: f64| {
            hot(&[
                ("vsat", 8.0e4),
                ("at", 1.0e-3),
                ("prt", 2.0e-3),
                ("rdswmin", 100.0),
                ("version", version),
                ("tempmod", tempmod),
            ])
        };
        let zero = point(&temperature(4.5, 0.0), &inst);
        let one = point(&temperature(4.5, 1.0), &inst);
        assert_ne!(zero, one);
        for value in [0.4, -0.4, -0.6, 3.0, 2.5, 3.4, 4.0] {
            assert_eq!(
                point(&temperature(4.5, value), &inst),
                zero,
                "tempmod = {value}"
            );
        }
        for value in [0.5, 1.4, below_half, 1.5, 2.0] {
            assert_eq!(
                point(&temperature(4.5, value), &inst),
                one,
                "tempmod = {value}"
            );
        }
        let one_46 = point(&temperature(4.6, 1.0), &inst);
        assert_eq!(point(&temperature(4.6, 2.0), &inst), one_46);
        // 3 on the 4.6 line is evaluated: the model of 2 with the mobility
        // coefficients under the power law, which at the card's default
        // `ua1` of `1e-9` moves the point from `one_46` by roundoff alone.
        let three_46 = point(&temperature(4.6, 3.0), &inst);
        assert_ne!(three_46, point(&temperature(4.6, 0.0), &inst));
        for value in [2.5, 3.4] {
            assert_eq!(
                point(&temperature(4.6, value), &inst),
                three_46,
                "tempmod = {value}"
            );
        }
        // A field of 3 is the reset on the 4.5 line and the model itself
        // on the 4.6 line.
        let mut field_card = temperature(4.5, 1.0);
        field_card.params.tempmod = 3;
        assert_eq!(point(&field_card, &inst), zero);
        let mut line = temperature(4.6, 1.0);
        line.params.tempmod = 3;
        assert_eq!(point(&line, &inst), three_46);

        // `rbodymod`: the five resistances beside impact ionisation lift
        // the intrinsic body at 1; the scalable network of 2, of which the
        // card writes no prefactor, moves the point by little.
        let body = |rbodymod: f64| {
            card(&[
                ("alpha0", 1.0e-6),
                ("beta0", 20.0),
                ("rbpb", 5.0e5),
                ("rbpd", 5.0e5),
                ("rbps", 5.0e5),
                ("rbdb", 5.0e5),
                ("rbsb", 5.0e5),
                ("rbodymod", rbodymod),
            ])
        };
        let plain = point(&body(0.0), &inst);
        let network = point(&body(1.0), &inst);
        let scalable = point(&body(2.0), &inst);
        assert_ne!(plain, network);
        assert_ne!(network, scalable);
        for value in [0.4, -0.4, 3.0, -0.6, 2.5] {
            assert_eq!(point(&body(value), &inst), plain, "rbodymod = {value}");
        }
        for value in [0.5, 1.4, below_half] {
            assert_eq!(point(&body(value), &inst), network, "rbodymod = {value}");
        }
        assert_eq!(point(&body(1.5), &inst), scalable, "rbodymod = 1.5");

        // `diomod` and `permod` move the bulk current alone: behind the
        // terminal resistances the core refuses the breakdown of 0 and 2,
        // and the isolation sidewall of `permod = 0`, and evaluates 1.
        let external: &[(&str, f64)] = &[
            ("rdsmod", 1.0),
            ("rsw", 50.0),
            ("rdw", 50.0),
            ("prwg", 0.0),
            ("paramchk", 0.0),
        ];
        let refused = Unsupported(
            "a body junction current across the resistance of its terminal, which is not modelled",
        );
        let diode = |diomod: f64| {
            let mut extra = external.to_vec();
            extra.extend([
                ("jss", 1.0e-2),
                ("jsws", 1.0e-9),
                ("jswgs", 0.0),
                ("bvs", 3.0),
                ("xjbvs", 1.0),
                ("ijthsfwd", 0.01),
                ("diomod", diomod),
            ]);
            card(&extra)
        };
        let junction = Instance {
            as_: 5.0e-12,
            ad: 5.0e-12,
            ps: 20.0e-6,
            pd: 20.0e-6,
            ..wide(1e-6)
        };
        let ordinary = point(&diode(1.0), &junction);
        for value in [0.0, 2.0, 0.4, -0.4, 1.5] {
            let dc = diode(value);
            assert_eq!(
                dc.evaluate(&junction, 3.0, 1.5, -0.3),
                Err(refused.clone()),
                "diomod = {value}"
            );
            assert_eq!(
                dc.vth(&junction, 3.0, 1.5, -0.3),
                Err(refused.clone()),
                "diomod = {value}"
            );
            assert_eq!(
                dc.drain_current(&junction, 3.0, 1.5, -0.3),
                Err(refused.clone()),
                "diomod = {value}"
            );
        }
        for value in [0.5, 1.4, below_half, 3.0, -0.6] {
            assert_eq!(
                point(&diode(value), &junction),
                ordinary,
                "diomod = {value}"
            );
        }
        let edge = Instance {
            as_: 5.0e-12,
            ad: 5.0e-12,
            ps: 10.0e-6,
            pd: 10.0e-6,
            ..wide(1e-6)
        };
        let perimeter = |permod: f64| {
            let mut extra = external.to_vec();
            extra.extend([
                ("jss", 0.0),
                ("jsws", 10.0),
                ("jswgs", 0.0),
                ("permod", permod),
            ]);
            card(&extra)
        };
        let isolated = point(&perimeter(1.0), &edge);
        for value in [0.0, 0.4, -0.4] {
            let dc = perimeter(value);
            assert_eq!(
                dc.evaluate(&edge, 3.0, 1.5, -0.3),
                Err(refused.clone()),
                "permod = {value}"
            );
            assert_eq!(
                dc.vth(&edge, 3.0, 1.5, -0.3),
                Err(refused.clone()),
                "permod = {value}"
            );
            assert_eq!(
                dc.drain_current(&edge, 3.0, 1.5, -0.3),
                Err(refused.clone()),
                "permod = {value}"
            );
        }
        for value in [0.5, 1.4, below_half, 1.5, 2.0, 3.0, -0.6] {
            assert_eq!(
                point(&perimeter(value), &edge),
                isolated,
                "permod = {value}"
            );
        }

        // `geomod` decides the junction of a card whose instance omits the
        // area and the perimeter: at 0 the core knows the layout and at
        // every other integer it does not, which the oracle keeps alike.
        // A card with no junction densities tells the two apart without a
        // current; with any, the core refuses the junction whichever the
        // selector, as the layout is not modelled.
        let layout = |geomod: f64| {
            let mut extra = external.to_vec();
            extra.extend([
                ("jss", 0.0),
                ("dmcg", 2.0e-7),
                ("dmci", 2.0e-7),
                ("geomod", geomod),
            ]);
            card(&extra)
        };
        let saturation = |dc: &Dc| match dc.junction_saturation(&inst, Junction::Drain) {
            JunctionSaturation::Known(current) => Ok(current),
            JunctionSaturation::LayoutDependent { fixed, geometric } => Err((fixed, geometric)),
            JunctionSaturation::Unbounded => panic!("no junction density is written"),
        };
        assert_eq!(saturation(&layout(0.0)), Ok(0.0));
        assert_eq!(saturation(&layout(0.4)), Ok(0.0));
        let unresolved = Err((1.0e-14, 0.0));
        for value in [1.0, 2.0, 3.0, -1.0, 0.5, 1.4, 1.5, 2.5, -0.6, below_half] {
            assert_eq!(saturation(&layout(value)), unresolved, "geomod = {value}");
        }
    }
}
