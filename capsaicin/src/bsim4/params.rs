//! The parameters of the BSIM4 DC core, and the defaults of the manual.
//!
//! The set is the one the two PDKs' cards can reach, as recorded in
//! `docs/bsim4.md`: the process, threshold-voltage, channel-charge,
//! bulk-charge, mobility (`mobmod` 0, 1 and 2, and the high-k model of
//! `mobmod` 3 on the 4.6 line), source/drain resistance
//! (`rdsmod` 0 and 1), drain-current, output-conductance, impact-ionisation,
//! GIDL, junction-diode (`diomod` 0 to 2), layout, stress (chapter 13) and
//! substrate-resistance network (chapter 8.3) parameters, with the
//! temperature coefficients of `tempmod` 0, 1, 2 and 3. Every
//! default is the one Appendix A of the BSIM4.5.0 manual gives (BSIM Group,
//! UC Berkeley, *BSIM4.5.0 MOSFET Model — User's Manual*, 2005; see row
//! "BSIM4.5.0 manual" of `docs/sources.md`); a card that omits a parameter
//! gets the default, as it does in the oracle. A card that declares the
//! 4.6 line with `version` ([`Release`]) gets that line's default for `ud`
//! and `vfb`, the two that differ, and a card that selects `mobmod = 1`
//! gets that model's defaults for `uc` and `uc1`; one that selects
//! `mobmod = 2` gets that model's default for `ua`.
//!
//! Parameters of the gate and intrinsic capacitances, gate-tunnelling, non-quasi-static, noise
//! and well-proximity models are not here: no card of either PDK reaches
//! them from the DC core.

/// A finite card or public-field override can be zero. Keep omission distinct
/// until the source parameters and instance geometry are available.
pub(super) fn given(value: f64) -> Option<f64> {
    (value != f64::NEG_INFINITY).then_some(value)
}

/// The channel polarity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Polarity {
    #[default]
    Nmos,
    Pmos,
}

/// The BSIM4 release a card declares with `version`. It selects the code
/// the oracle runs and the defaults of the parameters the card omits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Release {
    /// BSIM4.5.0, `version = 4.5`.
    #[default]
    Bsim45,
    /// The 4.6 line, `version = 4.6` to `4.65`: the oracle runs its
    /// BSIM4.6.5 code for every release of the line.
    Bsim46,
}

impl Release {
    /// The release a card's `version` selects; `None` for a value outside
    /// the two lines (4.7, 4.8, or no `version` at all, which the oracle
    /// runs as 4.8.3).
    pub fn of(version: f64) -> Option<Self> {
        match version {
            4.5 => Some(Self::Bsim45),
            v if (4.6..4.7).contains(&v) => Some(Self::Bsim46),
            _ => None,
        }
    }

    /// The default of an omitted `ud`: the manual's value differs between
    /// the two lines (`docs/bsim4.md`, the 4.6 defaults).
    pub fn ud(self) -> f64 {
        match self {
            Self::Bsim45 => 1.0e14,
            Self::Bsim46 => 0.0,
        }
    }

    /// The default of an omitted `vfb`.
    pub fn vfb(self) -> f64 {
        match self {
            Self::Bsim45 => 0.0,
            Self::Bsim46 => -1.0,
        }
    }
}

macro_rules! parameters {
    (
        $( $(#[$meta:meta])* pub $name:ident : $ty:ty = $default:expr , )*

        given {
            $( $(#[$flag_meta:meta])* $card:literal => $flag:ident , )*
        }
    ) => {
        /// The size-independent parameters of one model card.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Params {
            $( $(#[$meta])* pub $name: $ty, )*
            $( $(#[$flag_meta])* pub $flag: bool, )*
            /// The release the card declares with `version`.
            pub release: Release,
            /// The `l`, `w` and `p` terms of the geometry scaling.
            pub geometry: Geometry,
        }

        impl Default for Params {
            fn default() -> Self {
                Self {
                    $( $name: $default, )*
                    $( $flag: false, )*
                    release: Release::default(),
                    geometry: Geometry::default(),
                }
            }
        }

        impl Params {
            /// Every parameter with its name on a card.
            pub fn names() -> impl Iterator<Item = &'static str> {
                [ $(stringify!($name),)* ].into_iter().map(|n| match n {
                    "at_" => "at",
                    "lambda_" => "lambda",
                    n => n,
                })
            }

            /// The default parameters of one polarity. An n-channel card
            /// takes the table as it stands; a p-channel card takes the same
            /// table with `vth0 = -0.7`, `u0 = 0.025`, `eu = 1.0` and
            /// `ucs = 1.0`, the defaults the manual and the oracle give
            /// per polarity.
            pub fn with_polarity(p: Polarity) -> Self {
                match p {
                    Polarity::Nmos => Self::default(),
                    Polarity::Pmos => Self {
                        vth0: -0.7,
                        u0: 0.025,
                        eu: 1.0,
                        ucs: 1.0,
                        ..Self::default()
                    },
                }
            }

            /// Sets `name = value` from a card. Names are those of the
            /// manual, in any case. Returns `false` for a name outside the
            /// DC core; the caller reports it.
            pub fn set(&mut self, name: &str, value: f64) -> bool {
                if name.eq_ignore_ascii_case("version") {
                    let Some(release) = Release::of(value) else {
                        return false;
                    };
                    self.release = release;
                    // An omitted `ud` or `vfb` takes the default of the
                    // release the card declares.
                    if !self.ud_given {
                        self.ud = release.ud();
                    }
                    if !self.vfb_given {
                        self.vfb = release.vfb();
                    }
                    return true;
                }
                if name.eq_ignore_ascii_case("mobmod") {
                    // The oracle reads the selector as an integer first
                    // (`integer_selector`): `2.4` is 2 and `2.5` is 3. Its
                    // parameter check then resets a selector it has no
                    // mobility model for to its default of 0 with a
                    // warning: on either line, any integer but 0 to 3.
                    // `mobmod = 3` it resets on the 4.5 line alone, and a
                    // card may declare its `version` after the selector:
                    // the card keeps the 3 it wrote, and `mobility_model`
                    // gives the model its line leaves it with. An omitted
                    // `ua`, `uc` or `uc1` takes the default of that model,
                    // for 3 those of the reset (`ua_default`).
                    let selector = Self::integer_selector(value);
                    let model = if (0..=3).contains(&selector) { selector } else { 0 };
                    self.take_mobility_defaults(model);
                    self.mobmod = model;
                    return true;
                }
                if name.eq_ignore_ascii_case("rdsmod") {
                    // The same reading and the same reset: the oracle has
                    // resistance models for 0 and 1 alone, so `1.1` is 1
                    // and `1.5`, read as 2, is reset.
                    let selector = Self::integer_selector(value);
                    self.rdsmod = if selector == 1 { 1 } else { 0 };
                    return true;
                }
                if name.eq_ignore_ascii_case("paramchk") {
                    // The same reading, and no reset: the card keeps the
                    // integer, and it is a checked card at 1 alone. `0.5`
                    // is 1; `1.5` is 2, no check, where the fraction
                    // dropped would make it a checked card
                    // (`selector_fraction.sp`,
                    // `aborted/a2_zero_paramchk_fraction.sp`).
                    self.paramchk = Self::integer_selector(value);
                    return true;
                }
                let lower = name.to_ascii_lowercase();
                match lower.as_str() {
                    $( $card => self.$flag = true, )*
                    _ => {}
                }
                // `at` and `lambda` are fields spelled with a trailing
                // underscore; a card spells them without it.
                let lower = match lower.as_str() {
                    "at" => "at_".to_string(),
                    "lambda" => "lambda_".to_string(),
                    "at_" | "lambda_" => return false,
                    _ => lower,
                };
                if self.set_geometry(&lower, value) {
                    return true;
                }
                if self.set_selector(&lower, value) {
                    return true;
                }
                let value = Self::at_card_boundary(&lower, value);
                match lower.as_str() {
                    $( stringify!($name) => { self.$name = value as $ty; true } )*
                    _ => false,
                }
            }

            /// Sets the integer selector the card spells `name` as the
            /// oracle reads it: the nearest integer, a half taken upward
            /// (`integer_selector`). The oracle keeps `binunit` and `geomod`
            /// as it reads them, and its parameter check resets one it has
            /// no model for to the selector's default with a warning
            /// (`reset_selector`): `diomod` to 1 outside 0 to 2, `permod` to
            /// 1 outside 0 and 1, `rbodymod` to 0 outside 0 to 2, and
            /// `tempmod` to 0 outside 0 to 3. A `tempmod` the card writes of
            /// 2 or 3 is a model the later manuals define and the core
            /// holds (`Dc::mobility_coefficients_at_temperature`); on the
            /// 4.5 line the 3 is the reset, decided with the line the card
            /// declares (`Params::temperature_model`). Returns `false` for
            /// any other name.
            fn set_selector(&mut self, name: &str, value: f64) -> bool {
                let selector = Self::integer_selector(value);
                match name {
                    "binunit" => self.binunit = selector,
                    "capmod" => self.capmod = Self::reset_selector(selector, 0..=2, 2),
                    "geomod" => self.geomod = selector,
                    "tempmod" => self.tempmod = Self::reset_selector(selector, 0..=3, 0),
                    "diomod" => self.diomod = Self::reset_selector(selector, 0..=2, 1),
                    "permod" => self.permod = Self::reset_selector(selector, 0..=1, 1),
                    "rbodymod" => self.rbodymod = Self::reset_selector(selector, 0..=2, 0),
                    "rgatemod" => self.rgatemod = Self::reset_selector(selector, 0..=3, 0),
                    _ => return false,
                }
                true
            }
        }
    };
}

/// The parameters the oracle scales by the effective geometry of one
/// finger: a card's `l<p>`, `w<p>` and `p<p>` enter `Vth`, `Vgsteff`,
/// `Vdsat` and the current through `p + lp/Leff + wp/Weff' + pp/(Leff
/// Weff')`, with `Leff` and `Weff'` of (1.3.5) and (1.3.6) in
/// micrometres for `binunit = 1` and metres otherwise. `docs/bsim4.md` records the
/// probes that settled the form, the geometry and the set.
macro_rules! geometry_scaled {
    ($($(#[$meta:meta])* $name:ident),* $(,)?) => {
        /// The length, width and product terms of the geometry scaling, as
        /// `[l, w, p]`, in the unit of the parameter times the selected length unit to
        /// the power of the term. An omitted source-leakage geometry term
        /// is negative infinity until it inherits its drain counterpart.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Geometry {
            $(
                $(#[$meta])*
                #[doc = concat!("The `l", stringify!($name), "`, `w", stringify!($name), "` and `p", stringify!($name), "` terms.")]
                pub $name: [f64; 3],
            )*
        }

        impl Default for Geometry {
            fn default() -> Self {
                Self {
                    $($name: match stringify!($name) {
                        "agisl" | "bgisl" | "cgisl" | "egisl" => [f64::NEG_INFINITY; 3],
                        _ => [0.0; 3],
                    },)*
                }
            }
        }

        impl Geometry {
            /// The parameters whose geometry scaling is not supported.
            pub const UNHELD: [&'static str; 0] = [];

            /// The `[l, w, p]` terms of the parameter the card spells
            /// `name`, matched case-insensitively.
            pub fn term(&self, name: &str) -> Option<[f64; 3]> {
                $(
                    if name.eq_ignore_ascii_case(stringify!($name).trim_end_matches('_')) {
                        return Some(self.$name);
                    }
                )*
                None
            }

            /// The first unheld parameter with a nonzero term, as the card
            /// spells it.
            pub fn unheld(&self) -> Option<&'static str> {
                Self::UNHELD
                    .into_iter()
                    .find(|name| self.term(name).is_some_and(|terms| terms != [0.0; 3]))
            }
        }

        impl Params {
            /// Sets a `l<p>`, `w<p>` or `p<p>` term of the geometry
            /// scaling. Returns `false` for any other name.
            fn set_geometry(&mut self, name: &str, value: f64) -> bool {
                $(
                    if name == concat!("l", stringify!($name)).trim_end_matches('_') {
                        self.geometry.$name[0] = Self::at_geometry_boundary(stringify!($name).trim_end_matches('_'), value);
                        return true;
                    }
                    if name == concat!("w", stringify!($name)).trim_end_matches('_') {
                        self.geometry.$name[1] = Self::at_geometry_boundary(stringify!($name).trim_end_matches('_'), value);
                        return true;
                    }
                    if name == concat!("p", stringify!($name)).trim_end_matches('_') {
                        self.geometry.$name[2] = Self::at_geometry_boundary(stringify!($name).trim_end_matches('_'), value);
                        return true;
                    }
                )*
                false
            }

            /// Convert doping inputs from m⁻³ to cm⁻³ at the card boundary.
            /// Mobility uses the units of the combined instance value.
            fn at_card_boundary(name: &str, value: f64) -> f64 {
                match name {
                    "ndep" if value > 1.0e20 => value * 1.0e-6,
                    "nsd" if value > 1.0e23 => value * 1.0e-6,
                    "ngate" if value > 1.0e24 => value * 1.0e-6,
                    _ => value,
                }
            }

            /// An omitted `ua` defaults to `1e-9` m/V for `mobmod` 0 and 1
            /// and to `1e-15` in `(m/V)^eu` for `mobmod` 2. `mobmod` 3
            /// takes the default of 0: it is the model the oracle's reset
            /// leaves a card of the 4.5 line with (`selector_reset.sp`),
            /// and on the 4.6 line the high-k model's own default, in
            /// `(MV/cm)^eu` (`mobility_high_k.sp`). `None` for any other
            /// selector.
            fn ua_default(mobmod: i32) -> Option<f64> {
                match mobmod {
                    0 | 1 | 3 => Some(1.0e-9),
                    2 => Some(1.0e-15),
                    _ => None,
                }
            }

            /// Defaults for omitted `uc` and `uc1`. `uc` is in m/V² for
            /// `mobmod` 0, in 1/V for `mobmod` 1, and in `(m/V)^eu/V` for
            /// `mobmod` 2 (`docs/bsim4.md`). `uc1` shares those units at
            /// `tempmod` 0; at `tempmod` 1 the same number is in 1/K.
            /// `mobmod` 3 takes the defaults of 0 on either line, as in
            /// `ua_default`. `None` for any other selector.
            fn uc_defaults(mobmod: i32) -> Option<(f64, f64)> {
                match mobmod {
                    0 | 2 | 3 => Some((-4.65e-11, -5.6e-11)),
                    1 => Some((-0.0465, -0.056)),
                    _ => None,
                }
            }

            /// The same conversion for an `l<p>`, `w<p>` or `p<p>` term.
            /// The oracle's threshold for `ngate` is `1e23` there, against
            /// `1e24` for the base parameter.
            fn at_geometry_boundary(name: &str, value: f64) -> f64 {
                match name {
                    "ngate" if value > 1.0e23 => value * 1.0e-6,
                    _ => Self::at_card_boundary(name, value),
                }
            }

            /// The card as the oracle scales it for one finger of
            /// effective length `leff` and width `weff`, in metres: every
            /// parameter of [`Geometry`] becomes `p + lp/Leff + wp/Weff' +
            /// pp/(Leff Weff')`. `None` when a scaled value leaves the
            /// finite range.
            pub fn scaled(&self, leff: f64, weff: f64) -> Option<Params> {
                self.scaled_for_dc(leff, weff).filter(|p| p.eu.is_finite())
            }

            /// DC checks the scaled exponent only for currents at `mobmod` 2
            /// and 3. The threshold and the other mobility models do not use it.
            pub(super) fn scaled_for_dc(&self, leff: f64, weff: f64) -> Option<Params> {
                let mut p = self.clone();
                // Before the scaling: the reset gives an omitted `ua`,
                // `uc` and `uc1` their defaults, which the geometry terms
                // then add to.
                p.reset_selectors();
                if !p.dsub_given {
                    p.dsub = p.drout;
                }
                p.inherit_source_leakage();
                crate::bsim4::charge::resolve_overlap_defaults(&mut p);
                // Round each inverse geometry factor before multiplying the card
                // term. At cancellation this decides whether nsub is positive.
                let unit = if p.binunit == 1 { 1.0e-6 } else { 1.0 };
                let inv_l = unit / leff;
                let inv_w = unit / weff;
                let inv_area = (unit * unit) / (leff * weff);
                $(
                    let [lt, wt, pt] = p.geometry.$name;
                    p.$name = p.$name + lt * inv_l + wt * inv_w + pt * inv_area;
                )*
                $(
                    if stringify!($name) != "eu" && !p.$name.is_finite() {
                        return None;
                    }
                )*
                if p.u0 > 1.0 {
                    p.u0 *= 1.0e-4;
                }
                if !self.vtl_given || self.vtl <= 0.0 {
                    p.vtl = 0.0;
                }
                // The card's own `lambda` switches velocity overshoot
                // (5.9.1): omitted or at or below zero, the term is off
                // whatever the scaling makes of it; above zero, the
                // scaled value acts with either sign.
                if self.lambda_ <= 0.0 {
                    p.lambda_ = 0.0;
                }
                Some(p)
            }
        }
    };
}

geometry_scaled! {
    // Process parameters.
    ndep, nsd, ngate, nsub, vbm, xt, xj,
    // Threshold voltage (Chapter 2).
    vth0, vfb, k1, k2, k3, k3b, w0, lpe0, lpeb,
    dvt0, dvt1, dvt2, dvt0w, dvt1w, dvt2w, dvtp0, dvtp1,
    eta0, etab, dsub, phin, kt1, kt1l, kt2,
    // Channel charge and subthreshold swing (Chapter 3).
    minv, voff, tvoff, nfactor, cdsc, cdscd, cdscb, cit,
    // Bulk charge, mobility and source/drain resistance (Chapter 5).
    a0, ags, b0, b1, keta,
    u0, ua, ub, uc, ud, ud1, ucs, ucste, eu, up, lp, ute, ua1, ub1, uc1,
    prwg, prwb, rdsw, wr, prt,
    // Saturation (5.6), velocity overshoot (5.9.1) and source-end
    // velocity limit (5.9.2).
    a1, a2, vsat, at_, delta, lambda_, vtl, xn,
    // Output conductance (5.7) and impact ionisation (6.1).
    pclm, pdiblc1, pdiblc2, pdiblcb, drout, pvag, fprout, pdits, pditsd, pscbe1, pscbe2,
    alpha0, alpha1, beta0,
    // Gate-induced drain and source leakage (Chapter 6).
    agidl, bgidl, cgidl, egidl, agisl, bgisl, cgisl, egisl,
    // Width at bias (1.3.2a).
    dwg, dwb,
    // Charge and capacitance (Chapter 7).
    noff, voffcv, clc, cle, acde, moin,
    cgsl, cgdl, ckappas, ckappad, cf,
}

parameters! {
    // Model selectors reached by the cards (Appendix A.1).
    /// `mobmod`: mobility model selector; 0, 1, 2 or 3. At 1 the oracle scales
    /// the vertical-field degradation by `1 + uc Vbseff`; at 2 the degradation
    /// is `(ua + uc Vbseff) Eeff^eu`, the universal mobility model (5.2.6),
    /// and at 3, on the 4.6 line, the same over a field in MV/cm, the
    /// high-k model ((5.13) of the 4.6 manual) (`docs/bsim4.md`). A card that writes any other value is left with
    /// 0, as in the oracle, except 3, which it keeps: the oracle resets
    /// that one on the 4.5 line alone (`Params::mobility_model`). A value
    /// written to this field is taken as the one a card writes last: the
    /// reset, and the defaults it gives an omitted `ua`, `uc` and `uc1`
    /// (`ua_given`, `uc_given`, `uc1_given`), hold for it where the card is
    /// scaled for an instance (`Params::scaled`).
    pub mobmod: i32 = 0,
    /// `rdsmod`: where the source/drain resistance lives; 0 or 1. Any
    /// other value is the 0 the oracle resets it to, on a card
    /// (`Params::set`) and in this field alike.
    pub rdsmod: i32 = 0,
    /// `tempmod`: temperature model; 0, 1, 2 and, on the 4.6 line, 3. The
    /// oracle reads a card's value as the nearest integer, a half taken
    /// upward, and keeps 2, and 3 on the 4.6 line, which the later manuals
    /// define: at 2 the laws of 1 with the pocket-implant DITS shift of the
    /// threshold at the thermal voltage of `tnom`, at 3 those with the
    /// mobility coefficients under a power law. Any other value is reset
    /// to its default of 0 with a warning: `tempmod = 1.5` is 2 and
    /// `tempmod = 3` is 0 on the 4.5 line, whichever of `tempmod` and
    /// `version` the card writes first (`Params::temperature_model`). A
    /// value written to this field is taken as the one a card writes last:
    /// the reset holds for it where the card is scaled for an instance
    /// (`Params::scaled`).
    pub tempmod: i32 = 0,
    /// `capmod`: intrinsic capacitance model. Values outside 0 to 2 reset to 2.
    /// The charge model supports 2.
    pub capmod: i32 = 2,
    /// `xpart`: channel charge partition; below 0.5 the 40/60 drain/source
    /// split, at 0.5 50/50, above it 0/100.
    pub xpart: f64 = 0.0,
    /// `noff`, `voffcv`: the charge model's own swing and threshold offset
    /// (7.2.9).
    pub noff: f64 = 1.0,
    pub voffcv: f64 = 0.0,
    /// `clc`, `cle`: channel-length modulation of the charge model (7.2.8).
    pub clc: f64 = 1.0e-7,
    pub cle: f64 = 0.6,
    /// `acde`, `moin`: the charge thickness in accumulation and depletion
    /// (7.3.2) and the surface potential in inversion (7.3.5).
    pub acde: f64 = 1.0,
    pub moin: f64 = 15.0,
    /// `llc`, `lwc`, `lwlc`: length reductions of the charge model; omitted
    /// ones take `ll`, `lw` and `lwl`.
    pub llc: f64 = 0.0,
    pub lwc: f64 = 0.0,
    pub lwlc: f64 = 0.0,
    /// `cgso`, `cgdo`, `cgbo`: gate overlap capacitance with the source
    /// and drain per unit width, and with the body per unit length, in F/m.
    /// Omitted ones are computed (Appendix A, note 6) from the base
    /// parameters, where the card is scaled for an instance.
    pub cgso: f64 = 0.0,
    pub cgdo: f64 = 0.0,
    pub cgbo: f64 = 0.0,
    /// `cgsl`, `cgdl`, `ckappas`, `ckappad`: the bias-dependent overlap
    /// (7.5.2); an omitted `ckappad` takes `ckappas`.
    pub cgsl: f64 = 0.0,
    pub cgdl: f64 = 0.0,
    pub ckappas: f64 = 0.6,
    pub ckappad: f64 = 0.6,
    /// `cf`: outer fringing capacitance per unit width in F/m; omitted it
    /// is computed (7.5.1).
    pub cf: f64 = 0.0,
    /// `diomod`: junction diode model; 0, 1 and 2. A card's value is read
    /// as the oracle reads it, and any other integer is reset to 1, on a
    /// card (`Params::set`) and in this field alike.
    pub diomod: i32 = 1,
    /// `binunit`: geometry coefficients use micrometres at 1, metres
    /// otherwise. A card's value is read as the oracle reads it, the
    /// nearest integer with a half taken upward, and the oracle keeps
    /// whatever integer results: `binunit = 1.5` is 2, metres.
    pub binunit: i32 = 1,
    /// `paramchk`: a selector of 1 applies the limits of `a2` (0.01 to 1)
    /// and zeroes a negative `prwg` at the geometry reached by the check.
    /// Any other integer is no check. A card's value is read as the oracle
    /// reads it, the nearest integer with a half taken upward
    /// (`Params::integer_selector`).
    pub paramchk: i32 = 1,
    /// `geomod`: geometry of the end diffusions (Chapter 11). A card's value
    /// is read as the oracle reads it, the nearest integer with a half taken
    /// upward, and the oracle keeps whatever integer results, -1 included,
    /// which it warns about.
    pub geomod: i32 = 0,
    /// `permod`: a given `ps`/`pd` includes the gate-edge perimeter; 0 or
    /// 1. A card's value is read as the oracle reads it, and any other
    /// integer, 2 and -1 included, is reset to 1, on a card (`Params::set`)
    /// and in this field alike.
    pub permod: i32 = 1,
    /// `rbodymod`: the substrate-resistance network (8.3.2); 0, 1 (the
    /// five resistances of the card) or 2 (the scalable network). A card's
    /// value is read as the oracle reads it, and any other integer is reset
    /// to 0, on a card (`Params::set`) and in this field alike.
    pub rbodymod: i32 = 0,

    // Process parameters (Appendix A.3).
    /// Electrical gate-oxide thickness in metres, before resolving an omitted
    /// value from `toxp` and `dtox`. See [`Params::toxe()`].
    pub toxe: f64 = 3.0e-9,
    /// Physical gate-oxide thickness in metres. See [`Params::toxp()`].
    pub toxp: f64 = 3.0e-9,
    /// Oxide thickness at extraction of `k1` and `k2` (2.5.6). See [`Params::toxm()`].
    pub toxm: f64 = 0.0,
    /// `dtox`: the difference between electrical and physical oxide thickness.
    pub dtox: f64 = 0.0,
    /// `epsrox`: the relative permittivity of the gate dielectric.
    pub epsrox: f64 = 3.9,
    /// `ndep`: channel doping at the depletion edge, in cm⁻³ as the card writes it.
    pub ndep: f64 = 1.7e17,
    /// `nsd`: source/drain doping, in cm⁻³.
    pub nsd: f64 = 1.0e20,
    /// `ngate`: poly-gate doping, in cm⁻³; the gate-depletion model is on above `1e18`.
    pub ngate: f64 = 0.0,
    /// `nsub`: substrate doping for the derived `k1` and `k2`, in cm⁻³.
    pub nsub: f64 = 6.0e16,
    /// `vbm`: the body bias at which the depletion width equals the doping profile depth, in
    /// volts; below the body-bias limit of (2.5.9) it takes that limit's place.
    pub vbm: f64 = -3.0,
    /// `xt`: the doping profile depth for the derived `k1` and `k2`, in metres.
    pub xt: f64 = 1.55e-7,
    /// `xj`: junction depth, in metres.
    pub xj: f64 = 1.5e-7,
    /// `tnom`: the temperature the parameters were extracted at, in °C.
    pub tnom: f64 = 27.0,

    // Threshold voltage (Chapter 2).
    /// `vth0`: threshold voltage at zero body bias, long and wide, in volts.
    pub vth0: f64 = 0.7,
    /// `vfb`: flat-band voltage, in volts.
    pub vfb: f64 = 0.0,
    /// `k1`: first body-effect coefficient, in V^½.
    pub k1: f64 = 0.0,
    /// `k2`: second body-effect coefficient, in V.
    pub k2: f64 = 0.0,
    /// `k3`: narrow-width coefficient.
    pub k3: f64 = 80.0,
    /// `k3b`: body bias dependence of the narrow-width effect, in 1/V.
    pub k3b: f64 = 0.0,
    /// `w0`: narrow-width reference width, in metres.
    pub w0: f64 = 2.5e-6,
    /// `lpe0`: pocket-implant coefficient of `Vth`, in metres.
    pub lpe0: f64 = 1.74e-7,
    /// `lpeb`: pocket-implant coefficient of the body effect, in metres.
    pub lpeb: f64 = 0.0,
    /// `dvt0`: short-channel-effect coefficient.
    pub dvt0: f64 = 2.2,
    /// `dvt1`: short-channel-effect characteristic length coefficient.
    pub dvt1: f64 = 0.53,
    /// `dvt2`: body bias dependence of the short-channel effect, in 1/V.
    pub dvt2: f64 = -0.032,
    /// `dvt0w`: narrow-width-short-channel coefficient.
    pub dvt0w: f64 = 0.0,
    /// `dvt1w`: its characteristic length coefficient.
    pub dvt1w: f64 = 5.3e6,
    /// `dvt2w`: its body bias dependence, in 1/V.
    pub dvt2w: f64 = -0.032,
    /// `dvtp0`: drain-induced threshold shift coefficient, in metres.
    pub dvtp0: f64 = 0.0,
    /// `dvtp1`: its drain bias dependence, in 1/V.
    pub dvtp1: f64 = 0.0,
    /// `eta0`: DIBL coefficient.
    pub eta0: f64 = 0.08,
    /// `etab`: body bias dependence of DIBL, in 1/V.
    pub etab: f64 = -0.07,
    /// `dsub`: DIBL characteristic length coefficient.
    pub dsub: f64 = 0.56,
    /// `phin`: surface potential adjustment, in volts.
    pub phin: f64 = 0.0,
    /// `kt1`: temperature coefficient of `Vth`, in V.
    pub kt1: f64 = -0.11,
    /// `kt1l`: its channel-length dependence, in V·m.
    pub kt1l: f64 = 0.0,
    /// `kt2`: its body-bias dependence, in V.
    pub kt2: f64 = 0.022,

    // Channel charge and subthreshold swing (Chapter 3).
    /// `minv`: moderate-inversion parameter.
    pub minv: f64 = 0.0,
    /// `voff`: offset voltage in the subthreshold region, in volts.
    pub voff: f64 = -0.08,
    /// `voffl`: its channel-length dependence, in V·m.
    pub voffl: f64 = 0.0,
    /// `nfactor`: subthreshold swing factor.
    pub nfactor: f64 = 1.0,
    /// `cdsc`: drain/source-to-channel coupling capacitance, in F/m².
    pub cdsc: f64 = 2.4e-4,
    /// `cdscd`: its drain bias dependence, in F/(m²·V).
    pub cdscd: f64 = 0.0,
    /// `cdscb`: its body bias dependence, in F/(m²·V).
    pub cdscb: f64 = 0.0,
    /// `cit`: interface state capacitance, in F/m².
    pub cit: f64 = 0.0,

    // Bulk charge effect (Chapter 5.1).
    /// `a0`: bulk-charge effect coefficient.
    pub a0: f64 = 1.0,
    /// `ags`: gate bias dependence of `Abulk`, in 1/V.
    pub ags: f64 = 0.0,
    /// `b0`: bulk charge effect width coefficient, in metres.
    pub b0: f64 = 0.0,
    /// `b1`: bulk charge effect width offset, in metres.
    pub b1: f64 = 0.0,
    /// `keta`: body bias dependence of the bulk charge effect, in 1/V.
    pub keta: f64 = -0.047,

    // Mobility (Chapter 5.2).
    /// `u0`: low-field mobility in card units, converted to m²/(V·s) by `scaled`.
    pub u0: f64 = 0.067,
    /// `ua`: first mobility degradation coefficient, in m/V for `mobmod` 0 and 1.
    /// For `mobmod` 2 it multiplies `Eeff^eu`, so its units are `(m/V)^eu`
    /// and its default is `1e-15` (`ua_default`); for `mobmod` 3 they are
    /// `(MV/cm)^eu`, with the default of `mobmod` 0.
    pub ua: f64 = 1.0e-9,
    /// `ub`: second mobility degradation coefficient, in (m/V)² for `mobmod` 0 and 1.
    /// Inert at `mobmod` 2 and 3.
    pub ub: f64 = 1.0e-19,
    /// `uc`: body bias dependence of the mobility degradation, in m/V² for
    /// `mobmod` 0 and in 1/V for `mobmod` 1 (default `-0.0465`). For
    /// `mobmod` 2, `uc · Vbseff` has the units of `ua`, so `uc` is in `(m/V)^eu/V`,
    /// and at `mobmod` 3 in `(MV/cm)^eu/V`.
    pub uc: f64 = -4.65e-11,
    /// `ud`: mobility degradation at `mobmod` 0 and 1, also at 2 and 3
    /// on BSIM4.6. Defaults to zero on that line. At 3 the overdrive
    /// factor has a temperature-dependent exponent (`ucs`, `ucste`).
    pub ud: f64 = 1.0e14,
    /// `eu`: exponent of the effective field in the universal mobility model
    /// of `mobmod` 2 (5.2.6) and in the high-k model of `mobmod` 3. The
    /// p-channel default is 1.0. Geometry scales
    /// the exponent through `leu`, `weu` and `peu`. The oracle resets a
    /// negative scaled exponent to zero with a warning.
    pub eu: f64 = 1.67,
    /// `ud1`: temperature coefficient of `ud`. At `tempmod` 0 `ud` gains
    /// `ud1 (T/Tnom - 1)` (12.2.5), so `ud1` has the units of `ud`. At
    /// `tempmod` 1 and 2 `ud` is multiplied by `1 + ud1 (T - Tnom)`
    /// (12.2.10), so `ud1` is in 1/K; at `tempmod` 3 by `(T/Tnom)^ud1`.
    pub ud1: f64 = 0.0,
    /// `ucs`: nominal exponent of the overdrive factor of the `ud` term
    /// in the high-k model of `mobmod` 3. The p-channel default is 1.0.
    /// As for `eu`, negative values after geometry scaling become zero.
    pub ucs: f64 = 1.67,
    /// `ucste`: temperature exponent of `ucs` on the 4.6 line, for all
    /// temperature models (`docs/bsim4.md`, "The high-k mobility model").
    pub ucste: f64 = -0.004775,
    /// `up`: pocket-implant mobility degradation coefficient.
    pub up: f64 = 0.0,
    /// `lp`: its channel-length reference, in metres.
    pub lp: f64 = 1.0e-8,

    // Source/drain resistance (Chapter 5.3).
    /// `prwg`: gate bias dependence of the resistance, in 1/V.
    pub prwg: f64 = 1.0,
    /// `prwb`: body bias dependence of the resistance; it multiplies
    /// `√(Φs − Vbseff) − √Φs`, in 1/√V.
    pub prwb: f64 = 0.0,
    /// `rdswmin`: minimum source/drain resistance per unit width, in
    /// ohm·µm^`wr` (ohm·µm at `wr` 1). The junction width of one finger in
    /// micrometres, raised to `wr`, divides it to give ohms (see `wr`).
    pub rdswmin: f64 = 0.0,
    /// `rdsw`: source/drain resistance per unit width, in ohm·µm^`wr`,
    /// divided as `rdswmin` is.
    pub rdsw: f64 = 200.0,
    /// `rdwmin`: minimum drain resistance per unit width for `rdsmod` 1, in
    /// ohm·µm^`wr` (ohm·µm at `wr` 1). The junction width of one finger in
    /// micrometres, raised to `wr`, and the number of fingers divide it to
    /// give ohms (see `wr`).
    pub rdwmin: f64 = 0.0,
    /// `rswmin`: minimum source resistance per unit width for `rdsmod` 1,
    /// in ohm·µm^`wr`, divided as `rdwmin` is.
    pub rswmin: f64 = 0.0,
    /// `rdw`: drain resistance per unit width for `rdsmod` 1, in
    /// ohm·µm^`wr`, divided as `rdwmin` is.
    pub rdw: f64 = 100.0,
    /// `rsw`: source resistance per unit width for `rdsmod` 1, in
    /// ohm·µm^`wr`, divided as `rdwmin` is.
    pub rsw: f64 = 100.0,
    /// `prt`: temperature coefficient of the series resistances. At
    /// `tempmod` 0 each one the card gives gains `prt (T/Tnom - 1)` in its
    /// own unit, so the coefficient is in ohm·µm^`wr` (12.4.1 to 12.4.6). At
    /// `tempmod` 1, 2 and 3 each is multiplied by `1 + prt (T - Tnom)`
    /// instead, so `prt` is in 1/K (12.4.7 to 12.4.12).
    pub prt: f64 = 0.0,
    /// `wr`: exponent of the width in the source/drain resistance (5.3.1).
    /// The width it raises is the junction width of one finger in
    /// micrometres, `1e6 · Weffcj` with `Weffcj` in metres. `rdsw` and
    /// `rdswmin` are divided by `(1e6 · Weffcj)^wr` to give the ohms in
    /// series with the channel of one finger. `rsw`, `rdw`, `rswmin` and
    /// `rdwmin` are divided by that and by the number of fingers to give
    /// the ohms at their terminal. So `wr` also sets the unit of those six
    /// values, and of `prt` at `tempmod` 0: ohm·µm^`wr`, which is ohm·µm at
    /// the default of 1. At that default a minimum of 100 is 50 Ω on one
    /// finger with a junction width of 2 µm, and 10 Ω at 10 µm.
    pub wr: f64 = 1.0,

    // Substrate resistance network (Chapter 8.3).
    /// `rbpb`: resistance between the intrinsic body and the external bulk
    /// node, in ohms per device.
    pub rbpb: f64 = 50.0,
    /// `rbps`: resistance between the intrinsic body and the source-side
    /// body node, in ohms.
    pub rbps: f64 = 50.0,
    /// `rbpd`: resistance between the intrinsic body and the drain-side body
    /// node, in ohms.
    pub rbpd: f64 = 50.0,
    /// `rbsb`: resistance between the source-side body node and the external
    /// bulk node, in ohms.
    pub rbsb: f64 = 50.0,
    /// `rbdb`: resistance between the drain-side body node and the external
    /// bulk node, in ohms.
    pub rbdb: f64 = 50.0,
    /// `gbmin`: conductance in parallel with each of the five resistances,
    /// in siemens.
    pub gbmin: f64 = 1.0e-12,

    // The scalable substrate-resistance network (`rbodymod = 2`, 8.3.2).
    // Each resistance is its prefactor times `Leff`, the effective width of
    // one finger and the number of fingers, each relative to 1 µm and to one
    // finger, to its own exponent.
    /// `rbps0`: prefactor of `rbps`, in ohms.
    pub rbps0: f64 = 50.0,
    /// `rbpsl`, `rbpsw`, `rbpsnf`: the exponents of `Leff`, of the width of
    /// one finger and of the number of fingers in `rbps`.
    pub rbpsl: f64 = 0.0,
    pub rbpsw: f64 = 0.0,
    pub rbpsnf: f64 = 0.0,
    /// `rbpd0`: prefactor of `rbpd`, in ohms.
    pub rbpd0: f64 = 50.0,
    /// `rbpdl`, `rbpdw`, `rbpdnf`: the exponents of `Leff`, of the width of
    /// one finger and of the number of fingers in `rbpd`.
    pub rbpdl: f64 = 0.0,
    pub rbpdw: f64 = 0.0,
    pub rbpdnf: f64 = 0.0,
    /// `rbpbx0`, `rbpby0`: the prefactors of the two paths of `rbpb` in
    /// parallel, in ohms.
    pub rbpbx0: f64 = 100.0,
    pub rbpby0: f64 = 100.0,
    /// `rbpbxl`, `rbpbxw`, `rbpbxnf`: the exponents of `Leff`, of the width
    /// of one finger and of the number of fingers in the first path of `rbpb`.
    pub rbpbxl: f64 = 0.0,
    pub rbpbxw: f64 = 0.0,
    pub rbpbxnf: f64 = 0.0,
    /// `rbpbyl`, `rbpbyw`, `rbpbynf`: the same exponents in the second path
    /// of `rbpb`.
    pub rbpbyl: f64 = 0.0,
    pub rbpbyw: f64 = 0.0,
    pub rbpbynf: f64 = 0.0,
    /// `rbsbx0`, `rbsby0`, `rbdbx0`, `rbdby0`: the prefactors of the two
    /// paths in parallel of `rbsb` and of `rbdb`, in ohms.
    pub rbsbx0: f64 = 100.0,
    pub rbsby0: f64 = 100.0,
    pub rbdbx0: f64 = 100.0,
    pub rbdby0: f64 = 100.0,
    /// `rbsdbxl`, `rbsdbxw`, `rbsdbxnf`: the exponents of `Leff`, of the
    /// width of one finger and of the number of fingers in the first paths of
    /// `rbsb` and `rbdb`.
    pub rbsdbxl: f64 = 0.0,
    pub rbsdbxw: f64 = 0.0,
    pub rbsdbxnf: f64 = 0.0,
    /// `rbsdbyl`, `rbsdbyw`, `rbsdbynf`: the same exponents in the second
    /// paths of `rbsb` and `rbdb`.
    pub rbsdbyl: f64 = 0.0,
    pub rbsdbyw: f64 = 0.0,
    pub rbsdbynf: f64 = 0.0,

    // Drain current and output conductance (Chapters 5.4 to 5.8).
    /// `a1`, `a2`: the non-saturation coefficients of λ (5.6.2e).
    pub a1: f64 = 0.0,
    pub a2: f64 = 1.0,
    /// `vfbsd`: flat-band voltage of the source/drain diffusion, for `rdsmod` 1.
    pub vfbsd: f64 = 0.0,
    /// `vsat`: saturation velocity, in m/s.
    pub vsat: f64 = 8.0e4,
    /// `delta`: `Vdseff` smoothing parameter, in volts.
    pub delta: f64 = 0.01,
    /// `lambda`: velocity overshoot coefficient (5.9.3), in m³/(V s); the
    /// term is off at or below zero.
    pub lambda_: f64 = 0.0,
    /// `vtl`: source-end thermal velocity, in m/s (5.9.5).
    pub vtl: f64 = 2.0e5,
    /// `xn`: dimensionless backscattering coefficient (5.9.6).
    pub xn: f64 = 3.0,
    /// `lc`: backscattering length in metres (5.9.6).
    pub lc: f64 = 5.0e-9,
    /// `pclm`: channel-length modulation coefficient.
    pub pclm: f64 = 1.3,
    /// `pdiblc1`: DIBL output-conductance coefficient, first.
    pub pdiblc1: f64 = 0.39,
    /// `pdiblc2`: DIBL output-conductance coefficient, second.
    pub pdiblc2: f64 = 0.0086,
    /// `pdiblcb`: body bias dependence of the DIBL output conductance, in 1/V.
    pub pdiblcb: f64 = 0.0,
    /// `drout`: DIBL output-conductance characteristic length coefficient.
    pub drout: f64 = 0.56,
    /// `pvag`: gate bias dependence of the output conductance, in 1/V.
    pub pvag: f64 = 0.0,
    /// `fprout`: the pocket-implant coefficient of the channel-length-modulation
    /// output conductance (5.7.6).
    pub fprout: f64 = 0.0,
    /// `pdits`: DITS output-conductance coefficient.
    pub pdits: f64 = 0.0,
    /// `pditsd`: its drain bias dependence, in 1/V.
    pub pditsd: f64 = 0.0,
    /// `pditsl`: its channel-length dependence, in m.
    pub pditsl: f64 = 0.0,
    /// `pscbe1`: SCBE output-conductance coefficient, first.
    pub pscbe1: f64 = 4.24e8,
    /// `pscbe2`: SCBE output-conductance coefficient, second.
    pub pscbe2: f64 = 1.0e-5,

    // Impact ionisation (Chapter 6.1).
    /// `alpha0`: impact ionisation coefficient, in m/V.
    pub alpha0: f64 = 0.0,
    /// `alpha1`: its channel-length dependence, in m/V... see the manual: `α1·Leff/Leff`.
    pub alpha1: f64 = 0.0,
    /// `beta0`: impact ionisation exponent coefficient, in V/m.
    pub beta0: f64 = 0.0,
    /// `beta1`: its channel-length dependence.
    pub beta1: f64 = 0.0,

    // Gate-induced drain leakage (Chapter 6.2).
    /// `agidl`: GIDL pre-exponential coefficient, in ohm⁻¹·metre... per the manual, A/V³... see Appendix A.
    pub agidl: f64 = 0.0,
    /// `bgidl`: GIDL exponential coefficient, in eV·(m³/V)...
    pub bgidl: f64 = 2.3e9,
    /// `cgidl`: GIDL body-bias coefficient, in 1/V.
    pub cgidl: f64 = 0.5,
    /// `egidl`: GIDL band-bending parameter, in volts.
    pub egidl: f64 = 0.8,
    /// `agisl`: the source-side counterpart of `agidl`. Negative infinity
    /// denotes omission here and for the other three source coefficients.
    pub agisl: f64 = f64::NEG_INFINITY,
    /// `bgisl`: the source-side counterpart of `bgidl`.
    pub bgisl: f64 = f64::NEG_INFINITY,
    /// `cgisl`: the source-side counterpart of `cgidl`.
    pub cgisl: f64 = f64::NEG_INFINITY,
    /// `egisl`: the source-side counterpart of `egidl`.
    pub egisl: f64 = f64::NEG_INFINITY,

    // Junction diode (Chapter 10.1).
    /// `jss`: source-side junction saturation current per area, in A/m².
    pub jss: f64 = 1.0e-4,
    /// `jsws`: source-side sidewall saturation current per length, in A/m.
    pub jsws: f64 = 0.0,
    /// `jswgs`: source-side gate-edge sidewall saturation current per length, in A/m.
    pub jswgs: f64 = 0.0,
    /// `jsd`: drain-side junction saturation current per area, in A/m².
    /// Negative infinity inherits `jss`.
    pub jsd: f64 = f64::NEG_INFINITY,
    /// `jswd`: drain-side sidewall saturation current per length, in A/m.
    /// Negative infinity inherits `jsws`.
    pub jswd: f64 = f64::NEG_INFINITY,
    /// `jswgd`: drain-side gate-edge sidewall saturation current per length, in A/m.
    /// Negative infinity inherits `jswgs`.
    pub jswgd: f64 = f64::NEG_INFINITY,
    /// `njs`: emission coefficient of the source junction area.
    pub njs: f64 = 1.0,
    /// `njsws`: emission coefficient of the source junction sidewall.
    pub njsws: f64 = 1.0,
    /// `njswgs`: emission coefficient of the source junction gate-edge sidewall.
    pub njswgs: f64 = 1.0,
    /// Drain junction emission coefficient override. Negative infinity means
    /// omitted. [`Params::drain_emission_coefficient`] resolves it to `njs`.
    pub njd: f64 = f64::NEG_INFINITY,
    /// Source and drain exponents in the temperature scaling of junction
    /// saturation current (BSIM4 manual, 12.7).
    pub xtis: f64 = 3.0,
    /// Negative infinity inherits `xtis`.
    pub xtid: f64 = f64::NEG_INFINITY,
    /// `njswd`: emission coefficient of the drain junction sidewall.
    pub njswd: f64 = 1.0,
    /// `njswgd`: emission coefficient of the drain junction gate-edge sidewall.
    pub njswgd: f64 = 1.0,
    /// `bvs`: breakdown voltage of the source junction, in volts.
    pub bvs: f64 = 10.0,
    /// `bvd`: drain breakdown voltage; omission inherits `bvs`.
    pub bvd: f64 = f64::NEG_INFINITY,
    /// `xjbvs`: source junction breakdown fitting coefficient.
    pub xjbvs: f64 = 1.0,
    /// `xjbvd`: drain breakdown coefficient; omission inherits `xjbvs`.
    pub xjbvd: f64 = f64::NEG_INFINITY,
    /// `ijthdfwd`: forward limiting current of the drain junction, in A.
    /// Negative infinity inherits `ijthsfwd`.
    pub ijthdfwd: f64 = f64::NEG_INFINITY,
    /// `ijthsfwd`: forward limiting current of the source junction, in A.
    pub ijthsfwd: f64 = 0.1,
    /// `ijthdrev`: reverse limiting current of the drain junction, in A.
    /// Negative infinity inherits `ijthsrev`.
    pub ijthdrev: f64 = f64::NEG_INFINITY,
    /// `ijthsrev`: reverse limiting current of the source junction, in A.
    pub ijthsrev: f64 = 0.1,
    /// `jtss`: trap-assisted tunnelling current of the source junction, in A/m².
    pub jtss: f64 = 0.0,
    /// Drain junction tunnelling density; omission inherits `jtss`.
    pub jtsd: f64 = f64::NEG_INFINITY,
    /// Source and drain isolation-sidewall tunnelling densities, in A/m.
    pub jtssws: f64 = 0.0,
    pub jtsswd: f64 = f64::NEG_INFINITY,
    /// Source and drain gate-edge tunnelling densities, in A/m.
    pub jtsswgs: f64 = 0.0,
    pub jtsswgd: f64 = f64::NEG_INFINITY,
    /// `jtsw`: ... its sidewall counterpart, in A/m.
    pub jtsw: f64 = 0.0,
    /// `njts`: its emission coefficient.
    pub njts: f64 = 20.0,
    /// `njtsd`: the drain's, which the 4.6 path reads; omission inherits
    /// `njts`, and so for the other drain emission coefficients here.
    pub njtsd: f64 = f64::NEG_INFINITY,
    /// The isolation-sidewall and gate-edge tunnelling emission coefficients.
    pub njtssw: f64 = 20.0,
    pub njtsswd: f64 = f64::NEG_INFINITY,
    pub njtsswg: f64 = 20.0,
    pub njtsswgd: f64 = f64::NEG_INFINITY,
    /// Their linear temperature coefficients.
    pub tnjts: f64 = 0.0,
    pub tnjtsd: f64 = f64::NEG_INFINITY,
    pub tnjtssw: f64 = 0.0,
    pub tnjtsswd: f64 = f64::NEG_INFINITY,
    pub tnjtsswg: f64 = 0.0,
    pub tnjtsswgd: f64 = f64::NEG_INFINITY,
    /// The voltage dependence of the tunnelling currents, in volts; a drain
    /// omission inherits the source value.
    pub vtss: f64 = 10.0,
    pub vtsd: f64 = f64::NEG_INFINITY,
    pub vtssws: f64 = 10.0,
    pub vtsswd: f64 = f64::NEG_INFINITY,
    pub vtsswgs: f64 = 10.0,
    pub vtsswgd: f64 = f64::NEG_INFINITY,
    /// `jtweff`: the width dependence of the gate-edge tunnelling current on
    /// the 4.6 line, in metres.
    pub jtweff: f64 = 0.0,

    // Layout (Chapter 11 and Appendix A.11, A.14).
    /// Diffusion distances used when the layout supplies an area or perimeter.
    pub dmcg: f64 = 0.0,
    /// Negative infinity inherits `dmcg`.
    pub dmci: f64 = f64::NEG_INFINITY,
    pub dmdg: f64 = 0.0,
    pub dmcgt: f64 = 0.0,
    /// `xl`: channel length offset, in metres.
    pub xl: f64 = 0.0,
    /// `xw`: channel width offset, in metres.
    pub xw: f64 = 0.0,
    /// `lint`: channel length reduction of the DC model, in metres.
    pub lint: f64 = 0.0,
    /// `wint`: channel width reduction of the DC model, in metres.
    pub wint: f64 = 0.0,
    /// `dlc`: channel length reduction, in metres.
    pub dlc: f64 = 0.0,
    /// `dwc`: channel width reduction, in metres.
    pub dwc: f64 = 0.0,
    /// `dwg`, `dwb`: gate- and body-bias dependence of the width (1.3.4).
    pub dwg: f64 = 0.0,
    pub dwb: f64 = 0.0,
    /// `wlc`, `wwc`, `wwlc`: width reductions with length and width of the
    /// source/drain diffusion width (1.3.9); a card that omits them uses the
    /// DC counterparts `wl`, `ww` and `wwl`.
    pub wlc: f64 = 0.0,
    pub wwc: f64 = 0.0,
    pub wwlc: f64 = 0.0,
    /// `dwcj`: ... see `dwj`.
    pub dwj: f64 = 0.0,
    /// `dwpc`: channel width reduction for the charge model, in metres.
    pub dwpc: f64 = 0.0,
    /// `ll`, `lw`, `lwl`, `lln`, `lwn`: length reduction coefficients and
    /// the exponents of `L` and `W` they are divided by.
    pub ll: f64 = 0.0,
    pub lw: f64 = 0.0,
    pub lwl: f64 = 0.0,
    pub lln: f64 = 1.0,
    pub lwn: f64 = 1.0,
    /// `wl`, `ww`, `wwl`, `wln`, `wwn`: width reduction coefficients and
    /// their exponents.
    pub wl: f64 = 0.0,
    pub ww: f64 = 0.0,
    pub wwl: f64 = 0.0,
    pub wln: f64 = 1.0,
    pub wwn: f64 = 1.0,
    /// `dwjc`: ... the junction width reduction.
    pub dwjc: f64 = 0.0,
    /// `rshg`, `rsh`: sheet resistances, recorded.
    pub rsh: f64 = 0.0,
    pub rshg: f64 = 0.1,
    /// `rgatemod`: the gate-resistance model. Only the two elements of 3 are
    /// evaluated (`Dc::gate_network`); none carries direct current.
    pub rgatemod: i32 = 0,
    /// `xgw`, `xgl`, `ngcon`: the distance from the gate contact to the
    /// channel edge, the offset of the gate length, both in metres, and the
    /// number of gate contacts, of the gate electrode resistance (8.1).
    pub xgw: f64 = 0.0,
    pub xgl: f64 = 0.0,
    pub ngcon: f64 = 1.0,
    /// `xrcrg1`, `xrcrg2`: the channel-reflected gate resistance (8.1).
    pub xrcrg1: f64 = 12.0,
    pub xrcrg2: f64 = 1.0,
    /// `nj`: junction depth... recorded.
    pub nj: f64 = 0.0,

    // Stress effect (Chapter 13).
    /// `ku0`: mobility degradation due to stress.
    pub ku0: f64 = 0.0,
    /// `kvsat`: saturation velocity degradation due to stress.
    pub kvsat: f64 = 0.0,
    /// `kvth0`: threshold voltage shift due to stress, in volts.
    pub kvth0: f64 = 0.0,
    /// `stk2`: `K2` shift due to stress.
    pub stk2: f64 = 0.0,
    /// `steta0`: `ETA0` shift due to stress.
    pub steta0: f64 = 0.0,
    /// `tku0`: temperature dependence of the mobility stress effect, in 1/K.
    pub tku0: f64 = 0.0,
    /// `lku0`, `wku0`, `pku0`: length, width and area coefficients of the mobility stress effect.
    pub lku0: f64 = 0.0,
    pub wku0: f64 = 0.0,
    pub pku0: f64 = 0.0,
    /// `lkvth0`, `wkvth0`, `pkvth0`: the threshold voltage counterparts.
    pub lkvth0: f64 = 0.0,
    pub wkvth0: f64 = 0.0,
    pub pkvth0: f64 = 0.0,
    /// `saref`, `sbref`: the reference distances of the stress effect, in metres.
    pub saref: f64 = 1.0e-6,
    pub sbref: f64 = 1.0e-6,
    /// `wlod`: width of the stress-free region, in metres.
    pub wlod: f64 = 0.0,
    /// `llodku0`, `wlodku0`: the length and width parameters of `Kstress_u0` (13.1.3).
    pub llodku0: f64 = 0.0,
    pub wlodku0: f64 = 0.0,
    /// `llodvth`, `wlodvth`: the length and width parameters of `Kstress_vth0`.
    pub llodvth: f64 = 0.0,
    pub wlodvth: f64 = 0.0,
    /// `lodk2`, `lodeta0`: the exponents the base of the threshold stress
    /// shifts takes for the `stk2` and `steta0` shifts; 1 when omitted.
    pub lodk2: f64 = 1.0,
    pub lodeta0: f64 = 1.0,

    // Temperature (Chapter 12, `tempmod` 0 and 1).
    /// `ute`: temperature exponent of mobility.
    pub ute: f64 = -1.5,
    /// `ua1`: temperature coefficient of `ua`. At `tempmod` 0 `ua` gains
    /// `ua1 (T/Tnom - 1)`, so `ua1` has the units of `ua`: m/V for `mobmod` 0
    /// and 1, `(m/V)^eu` for `mobmod` 2 and `(MV/cm)^eu` for `mobmod` 3. At `tempmod` 1 and 2 `ua` is multiplied
    /// by `1 + ua1 (T - Tnom)`, so `ua1` is in 1/K for every `mobmod`; at
    /// `tempmod` 3 by `(T/Tnom)^ua1`, an exponent without a unit.
    pub ua1: f64 = 1.0e-9,
    /// `ub1`: temperature coefficient of `ub`. At `tempmod` 0 `ub` gains
    /// `ub1 (T/Tnom - 1)`, so `ub1` has the units of `ub`: (m/V)² for `mobmod`
    /// 0 and 1. At `tempmod` 1 and 2 `ub` is multiplied by
    /// `1 + ub1 (T - Tnom)`, so `ub1` is in 1/K; at `tempmod` 3 by
    /// `(T/Tnom)^ub1`. `mobmod` 2 and 3 have no `ub` term, so `ub1` has no
    /// effect there.
    pub ub1: f64 = -1.0e-18,
    /// `uc1`: temperature coefficient of `uc`. At `tempmod` 0 `uc` gains
    /// `uc1 (T/Tnom - 1)`, so `uc1` has the units of `uc`: m/V² for `mobmod` 0,
    /// 1/V for `mobmod` 1 (default `-0.056`), `(m/V)^eu/V` for `mobmod` 2
    /// and `(MV/cm)^eu/V` for `mobmod` 3.
    /// At `tempmod` 1 and 2 `uc` is multiplied by `1 + uc1 (T - Tnom)`, so
    /// `uc1` is in 1/K for every `mobmod`; at `tempmod` 3 by `(T/Tnom)^uc1`.
    pub uc1: f64 = -5.6e-11,
    /// `at`: temperature coefficient of the saturation velocity. At `tempmod`
    /// 0 `vsat` loses `at (T/Tnom - 1)`, so `at` is in m/s. At `tempmod` 1,
    /// 2 and 3 `vsat` is multiplied by `1 - at (T - Tnom)`, so `at` is in
    /// 1/K. The default is a `tempmod` 0 value: at `tempmod` 1 it turns
    /// that factor negative above `tnom`.
    pub at_: f64 = 3.3e4,
    /// `tvoff`: temperature coefficient of `voff` in inverse kelvin. The
    /// oracle scales `voff` by `1 + tvoff (T - Tnom)` using temperatures in kelvin.
    pub tvoff: f64 = 0.0,
    /// `kt1`... above. `tnom` above.
    // Junction capacitance (Chapter 10.2). The oracle's clamps of `mj*` and
    // `pb*` are applied where they are used.
    /// `cjs`: source bottom junction capacitance at zero bias, in F/m².
    pub cjs: f64 = 5.0e-4,
    /// `mjs`: its grading coefficient.
    pub mjs: f64 = 0.5,
    /// `pbs`: its built-in potential, in volts.
    pub pbs: f64 = 1.0,
    /// `cjsws`, `mjsws`, `pbsws`: the same of the isolation-edge sidewall,
    /// the capacitance in F/m.
    pub cjsws: f64 = 5.0e-10,
    pub mjsws: f64 = 0.33,
    pub pbsws: f64 = 1.0,
    /// `cjswgs`, `mjswgs`, `pbswgs`: the same of the gate-edge sidewall.
    /// Negative infinity inherits the isolation-edge value of the source.
    pub cjswgs: f64 = f64::NEG_INFINITY,
    pub mjswgs: f64 = f64::NEG_INFINITY,
    pub pbswgs: f64 = f64::NEG_INFINITY,
    /// The drain junction. Negative infinity inherits the source's value of
    /// the same component.
    pub cjd: f64 = f64::NEG_INFINITY,
    pub mjd: f64 = f64::NEG_INFINITY,
    pub pbd: f64 = f64::NEG_INFINITY,
    pub cjswd: f64 = f64::NEG_INFINITY,
    pub mjswd: f64 = f64::NEG_INFINITY,
    pub pbswd: f64 = f64::NEG_INFINITY,
    pub cjswgd: f64 = f64::NEG_INFINITY,
    pub mjswgd: f64 = f64::NEG_INFINITY,
    pub pbswgd: f64 = f64::NEG_INFINITY,
    /// `tpb`, `tpbsw`, `tpbswg`: temperature coefficients of the built-in
    /// potentials, in V/K (12.6).
    pub tpb: f64 = 0.0,
    pub tpbsw: f64 = 0.0,
    pub tpbswg: f64 = 0.0,
    /// `tcj`, `tcjsw`, `tcjswg`: junction capacitance temperature coefficients,
    /// in 1/K (12.6).
    pub tcj: f64 = 0.0,
    pub tcjsw: f64 = 0.0,
    pub tcjswg: f64 = 0.0,
    /// `tjs`, `tjsw`, `tjswg`: junction current temperature coefficients, in 1/K.
    pub tjs: f64 = 0.0,
    pub tjsw: f64 = 0.0,
    pub tjswg: f64 = 0.0,
    /// `xtss`, ...: recorded.
    pub xtss: f64 = 0.02,
    pub xtsd: f64 = f64::NEG_INFINITY,
    pub xtssws: f64 = 0.02,
    pub xtsswd: f64 = f64::NEG_INFINITY,
    pub xtsswgs: f64 = 0.02,
    pub xtsswgd: f64 = f64::NEG_INFINITY,
    /// `tnj`, `tnjsw`, `tnjswg`: junction emission-coefficient temperature dependences.
    pub tnj: f64 = 0.0,
    pub tnjsw: f64 = 0.0,
    pub tnjswg: f64 = 0.0,

    // The flags of explicit presence: each card spelling and the flag it sets.
    given {
        /// An explicit positive `vtl` enables the source-end velocity limit.
        "vtl" => vtl_given,
        /// Whether the card wrote `vfb`: without it the flat-band
        /// voltage follows from `vth0` (2.1.4), or is `-1 V` where the card
        /// omits `vth0` too (`Dc::size`).
        "vfb" => vfb_given,
        /// Whether the card wrote `vth0`; with both given `vth0` wins.
        "vth0" => vth0_given,
        /// Whether the card wrote `k1` and `k2`: without one the default
        /// of the manual stands, without both the pair follows from `ndep`,
        /// `nsub`, `xt` and `vbm` (2.2.8 to 2.2.12), unscaled by the
        /// geometry terms of the coefficient (`Dc::body_coefficients`).
        "k1" => k1_given,
        "k2" => k2_given,
        /// Whether the card wrote `dsub`: without it `dsub` takes the
        /// value of `drout`.
        "dsub" => dsub_given,
        /// Whether the card wrote `toxe` or `toxp`: with only `toxp` the
        /// electrical thickness follows from it and `dtox`.
        "toxe" => toxe_given,
        "toxp" => toxp_given,
        /// An explicit zero is fatal, unlike an omitted extraction thickness.
        "toxm" => toxm_given,
        /// Whether the card wrote `wlc`, `wwc` or `wwlc`; each falls back
        /// to its DC counterpart on its own.
        "wlc" => wlc_given,
        "wwc" => wwc_given,
        "wwlc" => wwlc_given,
        /// Whether the card wrote `dwc` or `dwj`: `dwc` defaults to
        /// `wint` and `dwj` to the effective `dwc`.
        "dwc" => dwc_given,
        "dwj" => dwj_given,
        /// Whether the card wrote `dlc`, `llc`, `lwc` or `lwlc`: `dlc`
        /// defaults to `lint`, the others to their DC counterparts.
        "dlc" => dlc_given,
        "llc" => llc_given,
        "lwc" => lwc_given,
        "lwlc" => lwlc_given,
        /// Whether the card wrote `cgso`, `cgdo`, `cgbo`, `cf` or `ckappad`.
        "cgso" => cgso_given,
        "cgdo" => cgdo_given,
        "cgbo" => cgbo_given,
        "cf" => cf_given,
        "ckappad" => ckappad_given,
        /// Whether the card wrote `ud`: an omitted value takes the
        /// default of its [`Release`].
        "ud" => ud_given,
        /// Whether the card wrote `ua`: an omitted value takes the default
        /// of the card's `mobmod` (`ua_default`).
        "ua" => ua_given,
        /// Whether the card wrote `uc` or `uc1`: an omitted value takes
        /// the default of the card's `mobmod`.
        "uc" => uc_given,
        "uc1" => uc1_given,
        /// Whether the card wrote the prefactors `rbps0`, `rbpd0`,
        /// `rbsbx0`, `rbsby0`, `rbdbx0` and `rbdby0`: the scalable
        /// substrate network (`rbodymod = 2`) keeps the resistances whose
        /// prefactor the card wrote (8.3.2).
        "rbps0" => rbps0_given,
        "rbpd0" => rbpd0_given,
        "rbsbx0" => rbsbx0_given,
        "rbsby0" => rbsby0_given,
        "rbdbx0" => rbdbx0_given,
        "rbdby0" => rbdby0_given,
    }
}

impl Params {
    /// The integer the oracle reads the card value of an integer selector
    /// as, before its parameter check sees it: the nearest integer, a half
    /// taken upward. ngspice-47 prints `mobmod = 2.4` as model 2, `1.5` as
    /// 2, `0.5` as 1 and, on the 4.6 line, `2.5` as the high-k model 3;
    /// `rdsmod = 1.1` and `0.5` as 1 and `0.4` as 0; `paramchk = 0.5` and
    /// `1.4` as the checked card of 1 and `0.4` and `1.5` as the unchecked
    /// ones of 0 and 2; `binunit = 0.5` as 1 and `1.5` as 2; `tempmod`,
    /// `diomod`, `rbodymod` of `0.5` as 1 and of `1.5` as 2; `permod = 0.5`
    /// as 1 and of `1.5`, read as 2, reset to 1; and the decimal
    /// `0.49999999999999994`, the double next below a half, as 1, which is
    /// what adding a half in double precision before taking the floor
    /// gives (`selector_fraction.sp`, `selector_fraction_unit.sp`,
    /// `selector_fraction_tempmod.sp`, `selector_fraction_body.sp`,
    /// `docs/bsim4.md`). A value beyond the range of an `i32` saturates,
    /// and is reset like any other integer without a model; a NaN is 0.
    fn integer_selector(value: f64) -> i32 {
        (value + 0.5).floor() as i32
    }

    /// The selector the oracle's parameter check leaves: the integer it
    /// read, `selector`, where it has a model for it, one of `held`, and
    /// the selector's `default` where it has none, with a warning.
    fn reset_selector(selector: i32, held: std::ops::RangeInclusive<i32>, default: i32) -> i32 {
        if held.contains(&selector) {
            selector
        } else {
            default
        }
    }

    /// The mobility model the card is left with on the line it declares:
    /// its `mobmod`, except that the oracle's parameter check resets
    /// `mobmod = 3`, the high-k model of the 4.6 line, to 0 with a warning
    /// on the 4.5 line (`selector_reset.sp`). The reset is taken here and
    /// not when the card is read, so that it holds whichever of `mobmod`
    /// and `version` the card writes first. 3 is the high-k model itself,
    /// on the 4.6 line alone. Any other value without a model, which `set`
    /// never leaves on a card and a write to the field can, is 0 on
    /// either line, as the oracle resets a card that writes it.
    pub fn mobility_model(&self) -> i32 {
        match self.mobmod {
            model @ 0..=2 => model,
            3 if self.release == Release::Bsim46 => 3,
            _ => 0,
        }
    }

    /// The temperature model the card is left with on the line it declares:
    /// its `tempmod`, except that the oracle's parameter check resets
    /// `tempmod = 3`, which the 4.6 line alone has a model for, to 0 with
    /// a warning on the 4.5 line. Like `mobility_model`, the reset is taken
    /// when the card is scaled and not when it is read, so that it holds
    /// whichever of `tempmod` and `version` the card writes first. The 2 of
    /// either line and the 3 of the 4.6 line are the models the later
    /// manuals define, which the core holds. Any other value, which `set`
    /// never leaves on a card and a write to the field can, is 0, as the
    /// oracle resets a card that writes it.
    pub fn temperature_model(&self) -> i32 {
        match self.tempmod {
            model @ 0..=2 => model,
            3 if self.release == Release::Bsim46 => 3,
            _ => 0,
        }
    }

    /// Gives an omitted `ua`, `uc` and `uc1` the defaults of the mobility
    /// model `model` (`ua_default`, `uc_defaults`); a value the card wrote
    /// is kept.
    fn take_mobility_defaults(&mut self, model: i32) {
        if let Some(ua) = Self::ua_default(model) {
            if !self.ua_given {
                self.ua = ua;
            }
        }
        if let Some((uc, uc1)) = Self::uc_defaults(model) {
            if !self.uc_given {
                self.uc = uc;
            }
            if !self.uc1_given {
                self.uc1 = uc1;
            }
        }
    }

    /// What the oracle's parameter check leaves of a selector it has no
    /// model for, on the copy of the card that is scaled for an instance:
    /// `mobmod` is the model of the card's line (`mobility_model`), with
    /// the defaults of `mobmod = 0` for an omitted `ua`, `uc` and `uc1`
    /// where the check resets it; `tempmod` is the model of the card's line
    /// (`temperature_model`); `rdsmod` is 0 unless it is 1. Outside 0 to 2,
    /// `capmod` resets to 2, `diomod` to 1 and `rbodymod` to 0. Outside 0
    /// and 1, `permod` resets to 1 (`set_selector`). A card read through `set` carries
    /// all of this already, except the `mobmod` of 3 and the `tempmod` of 3
    /// it keeps for its line to decide. A selector written to the public
    /// field does not, and the values of the model selected before it stay
    /// on the card: the field is taken as the value a card writes last, so
    /// that `mobmod = 2` and then a field of 3 is the card that writes
    /// `mobmod = 2 mobmod = 3` (`mmt` of `selector_reset.sp`), with the
    /// `ua` of `mobmod = 0`. A `mobmod` the check does not reset is left
    /// with the values the card holds.
    fn reset_selectors(&mut self) {
        let model = self.mobility_model();
        if model != self.mobmod {
            self.take_mobility_defaults(model);
            self.mobmod = model;
        }
        if self.rdsmod != 1 {
            self.rdsmod = 0;
        }
        self.capmod = Self::reset_selector(self.capmod, 0..=2, 2);
        self.tempmod = self.temperature_model();
        self.diomod = Self::reset_selector(self.diomod, 0..=2, 1);
        self.permod = Self::reset_selector(self.permod, 0..=1, 1);
        self.rbodymod = Self::reset_selector(self.rbodymod, 0..=2, 0);
    }

    /// The 4.5 oracle uses the drain coefficients for source leakage and
    /// ignores the source parameters. On 4.6 each omitted coefficient,
    /// including each geometry term, inherits its drain counterpart.
    fn inherit_source_leakage(&mut self) {
        let inherit = |source, drain| {
            if self.release == Release::Bsim45 {
                drain
            } else {
                given(source).unwrap_or(drain)
            }
        };
        for (source, drain, source_terms, drain_terms) in [
            (
                &mut self.agisl,
                self.agidl,
                &mut self.geometry.agisl,
                self.geometry.agidl,
            ),
            (
                &mut self.bgisl,
                self.bgidl,
                &mut self.geometry.bgisl,
                self.geometry.bgidl,
            ),
            (
                &mut self.cgisl,
                self.cgidl,
                &mut self.geometry.cgisl,
                self.geometry.cgidl,
            ),
            (
                &mut self.egisl,
                self.egidl,
                &mut self.geometry.egisl,
                self.geometry.egidl,
            ),
        ] {
            *source = inherit(*source, drain);
            for (source_term, drain_term) in source_terms.iter_mut().zip(drain_terms) {
                *source_term = inherit(*source_term, drain_term);
            }
        }
    }

    /// The drain junction inherits the source coefficient only while no
    /// override is present. Card input and public field writes share it.
    pub fn drain_emission_coefficient(&self) -> f64 {
        given(self.njd).unwrap_or(self.njs)
    }

    /// Bottom, isolation-sidewall and gate-edge current densities of the drain.
    pub fn drain_current_densities(&self) -> [f64; 3] {
        [
            given(self.jsd).unwrap_or(self.jss),
            given(self.jswd).unwrap_or(self.jsws),
            given(self.jswgd).unwrap_or(self.jswgs),
        ]
    }

    /// Zero-bias capacitance, grading coefficient and built-in potential of
    /// the bottom, isolation-sidewall and gate-edge components of the source
    /// junction, or of the drain's, with the omitted values resolved.
    pub fn junction_capacitances(&self, drain: bool) -> [[f64; 3]; 3] {
        let gate = |value: f64, sidewall: f64| given(value).unwrap_or(sidewall);
        let source = [
            [self.cjs, self.mjs, self.pbs],
            [self.cjsws, self.mjsws, self.pbsws],
            [
                gate(self.cjswgs, self.cjsws),
                gate(self.mjswgs, self.mjsws),
                gate(self.pbswgs, self.pbsws),
            ],
        ];
        if !drain {
            return source;
        }
        let written = [
            [self.cjd, self.mjd, self.pbd],
            [self.cjswd, self.mjswd, self.pbswd],
            [self.cjswgd, self.mjswgd, self.pbswgd],
        ];
        std::array::from_fn(|i| {
            std::array::from_fn(|j| given(written[i][j]).unwrap_or(source[i][j]))
        })
    }

    /// The temperature exponent of the drain junction saturation current.
    pub fn drain_temperature_exponent(&self) -> f64 {
        given(self.xtid).unwrap_or(self.xtis)
    }
}

/// The parameters of one instance: what a device card carries.
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub w: f64,
    pub l: f64,
    /// `nf`: finite finger count of at least one.
    pub nf: f64,
    /// `m`: positive finite parallel multiplicity.
    pub m: f64,
    /// `sa`, `sb`, `sd`: the stress distances, in metres.
    pub sa: f64,
    pub sb: f64,
    pub sd: f64,
    /// `nrd`, `nrs`: numbers of squares of the drain and source diffusions.
    /// The oracle gives an unwritten value no diffusion resistance, so the
    /// default is zero rather than the manual's one square.
    pub nrd: f64,
    pub nrs: f64,
    /// `ad`, `as`: junction areas in m². Negative infinity means the
    /// instance omits the area and the layout determines it.
    pub ad: f64,
    pub as_: f64,
    /// Junction perimeters in metres. Negative infinity means the card
    /// omitted the perimeter and the layout determines it.
    pub pd: f64,
    pub ps: f64,
    /// `delvto`, in volts, adds to the card's signed `vth0` for either
    /// polarity. Add it to a given NMOS `vfb` and subtract it from a
    /// given PMOS `vfb`. An omitted `vfb` follows from the shifted
    /// `vth0` before the stress shift.
    pub delvto: f64,
    /// `dtemp`, in °C: the oracle's BSIM4 reads it on an instance and it
    /// moves no operating-point quantity.
    pub dtemp: f64,
    /// `mulu0`: the multiplier of the mobility the oracle applies to the
    /// `u0` of the card after its geometry scaling.
    pub mulu0: f64,
    /// The circuit temperature, in °C.
    pub temp: f64,
}

impl Default for Instance {
    fn default() -> Self {
        Self {
            w: 1.0e-5,
            l: 1.0e-6,
            nf: 1.0,
            m: 1.0,
            sa: 0.0,
            sb: 0.0,
            sd: 0.0,
            nrd: 0.0,
            nrs: 0.0,
            ad: f64::NEG_INFINITY,
            as_: f64::NEG_INFINITY,
            pd: f64::NEG_INFINITY,
            ps: f64::NEG_INFINITY,
            delvto: 0.0,
            dtemp: 0.0,
            mulu0: 1.0,
            temp: 27.0,
        }
    }
}

impl Instance {
    /// Sets an instance parameter from a device card. Widths and lengths
    /// on a card are in metres; the names are the manual's.
    pub fn set(&mut self, name: &str, value: f64) -> bool {
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "w" => self.w = value,
            "l" => self.l = value,
            "nf" => self.nf = value,
            "m" => self.m = value,
            "sa" => self.sa = value,
            "sb" => self.sb = value,
            "sd" => self.sd = value,
            "nrd" => self.nrd = value,
            "nrs" => self.nrs = value,
            "ad" => self.ad = value,
            "as" => self.as_ = value,
            "pd" => self.pd = value,
            "ps" => self.ps = value,
            "delvto" => self.delvto = value,
            "dtemp" => self.dtemp = value,
            "mulu0" => self.mulu0 = value,
            "temp" => self.temp = value,
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_the_manuals_and_case_insensitive() {
        let mut p = Params::default();
        assert!(p.set("TOXE", 4e-9));
        assert!(p.set("Vth0", 0.3));
        assert!(!p.set("cvchargemod", 1.0));
        assert!(p.set("at", 1.0) && p.set("lambda", 2.0) && p.set("lint", 1e-8));
        assert!(!p.set("at_", 1.0) && !p.set("lambda_", 1.0));
        assert_eq!((p.at_, p.lambda_, p.lint), (1.0, 2.0, 1e-8));
        assert_eq!((p.toxe, p.vth0), (4e-9, 0.3));
        // The external resistances of `rdsmod = 1` are set like any other
        // parameter, to the value the card gives.
        assert!(p.set("RSW", 150.0) && p.set("Rdw", 250.0));
        assert!(p.set("rswMIN", 5.0) && p.set("RdwMin", 7.5));
        assert_eq!((p.rsw, p.rdw, p.rswmin, p.rdwmin), (150.0, 250.0, 5.0, 7.5));
    }

    #[test]
    fn geometry_terms_are_available_by_card_name() {
        let mut p = Params::default();
        assert!(p.set("lK1", 1.0) && p.set("wvbm", -2.0) && p.set("pat", 3.0));
        assert_eq!(p.geometry.term("K1"), Some([1.0, 0.0, 0.0]));
        assert_eq!(p.geometry.term("vbm"), Some([0.0, -2.0, 0.0]));
        assert_eq!(p.geometry.term("AT"), Some([0.0, 0.0, 3.0]));
        assert_eq!(p.geometry.term("at_"), None);
        assert_eq!(p.geometry.term("toxe"), None);
        let no_unheld_terms: &[&str] = &[];
        assert_eq!(Geometry::UNHELD.as_slice(), no_unheld_terms);
        assert_eq!(p.geometry.unheld(), None);
    }

    #[test]
    fn the_card_s_own_lambda_switches_the_scaled_coefficient() {
        // ngspice-47 (`tests/bsim4_decks/velocity_overshoot.sp`): the
        // geometry terms scale `lambda` like any other parameter, and the
        // card's own value decides whether velocity overshoot is on.
        let scaled = |extra: &[(&str, f64)]| {
            let mut p = Params::default();
            for (name, value) in extra {
                assert!(p.set(name, *value), "{name}");
            }
            p.scaled(1e-7, 1e-5).unwrap().lambda_
        };
        let near = |got: f64, want: f64| (got - want).abs() <= 1e-21;
        assert_eq!(scaled(&[]), 0.0);
        assert_eq!(scaled(&[("lambda", 1e-9)]), 1e-9);
        // 1e-9 + 1e-10 / 0.1 + 2e-8 / 10 + 1e-9 / (0.1 * 10), in µm.
        assert!(near(
            scaled(&[
                ("lambda", 1e-9),
                ("llambda", 1e-10),
                ("wlambda", 2e-8),
                ("plambda", 1e-9),
            ]),
            5e-9
        ));
        // In metres at `binunit = 2`.
        assert!(near(
            scaled(&[("binunit", 2.0), ("lambda", 1e-9), ("llambda", 1e-16)]),
            2e-9
        ));
        // Above zero on the card, the scaled value keeps its sign.
        assert!(near(
            scaled(&[("lambda", 1e-9), ("llambda", -2e-10)]),
            -1e-9
        ));
        // Omitted, zero or negative on the card, the term is off whatever
        // the geometry makes of it.
        assert_eq!(scaled(&[("llambda", 1e-10)]), 0.0);
        assert_eq!(scaled(&[("lambda", 0.0), ("llambda", 1e-10)]), 0.0);
        assert_eq!(scaled(&[("lambda", -1e-9), ("llambda", 4e-10)]), 0.0);
        assert_eq!(scaled(&[("lambda", -1e-9)]), 0.0);
    }

    #[test]
    fn source_leakage_terms_inherit_individually_until_overridden() {
        let mut params = Params::default();
        // At 1 um by 10 um the 4.62 oracle inherits the drain length
        // term even with a written zero agisl; only a written lagisl=0
        // switches the geometry-induced source leakage off.
        params.set("version", 4.62);
        params.set("agidl", 0.0);
        params.set("lagidl", 1e-7);
        params.set("agisl", 0.0);
        let scaled = params.scaled(1e-6, 10e-6).unwrap();
        assert_eq!(scaled.agisl, scaled.agidl);
        assert_eq!(scaled.agisl, 1e-7);
        params.set("lagisl", 0.0);
        assert_eq!(params.scaled(1e-6, 10e-6).unwrap().agisl, 0.0);
        params.set("version", 4.5);
        assert_eq!(params.scaled(1e-6, 10e-6).unwrap().agisl, 1e-7);
    }

    #[test]
    fn a_card_entry_sets_its_presence_flag_and_no_other_name_does() {
        type Flag = fn(&Params) -> bool;
        let flags: [(&str, Flag); 23] = [
            ("vtl", |p| p.vtl_given),
            ("vfb", |p| p.vfb_given),
            ("vth0", |p| p.vth0_given),
            ("k1", |p| p.k1_given),
            ("k2", |p| p.k2_given),
            ("dsub", |p| p.dsub_given),
            ("toxe", |p| p.toxe_given),
            ("toxp", |p| p.toxp_given),
            ("toxm", |p| p.toxm_given),
            ("wlc", |p| p.wlc_given),
            ("wwc", |p| p.wwc_given),
            ("wwlc", |p| p.wwlc_given),
            ("dwc", |p| p.dwc_given),
            ("dwj", |p| p.dwj_given),
            ("ud", |p| p.ud_given),
            ("uc", |p| p.uc_given),
            ("uc1", |p| p.uc1_given),
            ("rbps0", |p| p.rbps0_given),
            ("rbpd0", |p| p.rbpd0_given),
            ("rbsbx0", |p| p.rbsbx0_given),
            ("rbsby0", |p| p.rbsby0_given),
            ("rbdbx0", |p| p.rbdbx0_given),
            ("rbdby0", |p| p.rbdby0_given),
        ];
        for name in Params::names() {
            let mut p = Params::with_polarity(Polarity::Nmos);
            assert!(p.set(&name.to_ascii_uppercase(), 1.0), "{name}");
            let written: Vec<&str> = flags
                .iter()
                .filter(|(_, flag)| flag(&p))
                .map(|(card, _)| *card)
                .collect();
            if flags.iter().any(|(card, _)| *card == name) {
                assert_eq!(written, [name]);
            } else {
                assert!(written.is_empty(), "{name} sets {written:?}");
            }
        }
    }

    #[test]
    fn the_drain_inherits_changes_to_the_source_until_overridden() {
        let mut params = Params::default();
        params.set("NJS", 1.1);
        params.set("njs", 1.2);
        assert_eq!(params.drain_emission_coefficient(), 1.2);

        // A written drain coefficient wins even when it equals the default
        // and comes before the source coefficient on the card.
        let mut written = Params::default();
        written.set("NJD", 1.0);
        written.set("njs", 1.2);
        assert_eq!(written.drain_emission_coefficient(), 1.0);

        params.njd = 0.9;
        params.set("njs", 0.9);
        params.set("njs", 1.3);
        assert_eq!(params.drain_emission_coefficient(), 0.9);
    }

    #[test]
    fn drain_densities_and_temperature_exponent_inherit_until_written() {
        let mut params = Params::default();
        params.set("jss", 0.1);
        params.set("jsws", 1e-6);
        params.set("jswgs", 2e-6);
        params.set("xtis", 5.0);
        assert_eq!(params.drain_current_densities(), [0.1, 1e-6, 2e-6]);
        assert_eq!(params.drain_temperature_exponent(), 5.0);

        params.set("JSD", 0.0);
        params.jswd = 0.0;
        params.set("JSWGD", 1e-8);
        params.xtid = 3.0;
        params.set("jss", 0.2);
        params.set("jsws", 2e-6);
        params.set("jswgs", 4e-6);
        params.set("xtis", 6.0);
        assert_eq!(params.drain_current_densities(), [0.0, 0.0, 1e-8]);
        assert_eq!(params.drain_temperature_exponent(), 3.0);
    }

    #[test]
    fn polarity_selects_the_default_it_changes() {
        let n = Params::with_polarity(Polarity::Nmos);
        let p = Params::with_polarity(Polarity::Pmos);
        assert_eq!(n, Params::default());
        assert_eq!(
            p,
            Params {
                vth0: -0.7,
                u0: 0.025,
                eu: 1.0,
                ucs: 1.0,
                ..Params::default()
            }
        );
        assert_eq!(n.vth0, 0.7);
        assert_eq!(p.vth0, -0.7);
        assert_eq!(p.u0, 0.025);
        // The manual gives `eu` 1.67 on an n-channel card and 1.0 on a
        // p-channel one, the exponent of `mobmod` 2.
        assert_eq!((n.eu, p.eu), (1.67, 1.0));
        assert_eq!((n.ucs, p.ucs), (1.67, 1.0));
        // The oracle gives both polarities the same `vsat` and `uc` (#179 review).
        assert_eq!((p.vsat, p.uc), (8.0e4, -4.65e-11));
        assert_eq!((n.vsat, n.uc), (8.0e4, -4.65e-11));
    }

    #[test]
    fn the_release_selects_the_defaults_of_an_omitted_parameter() {
        assert_eq!(Release::of(4.5), Some(Release::Bsim45));
        for version in [4.6, 4.62, 4.65] {
            assert_eq!(Release::of(version), Some(Release::Bsim46));
        }
        for version in [4.55, 4.7, 4.8, 4.0] {
            assert_eq!(Release::of(version), None);
        }
        let mut omitted = Params::with_polarity(Polarity::Nmos);
        assert!(omitted.set("version", 4.62) && !omitted.set("version", 4.8));
        assert_eq!(
            (omitted.ud, omitted.vfb, omitted.release),
            (0.0, -1.0, Release::Bsim46)
        );
        // A written value is kept, whichever of it and `version` the card
        // writes first.
        let mut version_first = Params::with_polarity(Polarity::Nmos);
        assert!(version_first.set("version", 4.6));
        assert!(version_first.set("ud", 1.0e14) && version_first.set("vfb", 0.5));
        let mut value_first = Params::with_polarity(Polarity::Nmos);
        assert!(value_first.set("ud", 1.0e14) && value_first.set("vfb", 0.5));
        assert!(value_first.set("version", 4.6));
        assert_eq!(value_first, version_first);
        assert_eq!((value_first.ud, value_first.vfb), (1.0e14, 0.5));
    }

    #[test]
    fn the_mobility_model_selects_the_defaults_of_an_omitted_uc() {
        let mut omitted = Params::with_polarity(Polarity::Nmos);
        assert_eq!((omitted.uc, omitted.uc1), (-4.65e-11, -5.6e-11));
        assert!(omitted.set("mobmod", 1.0));
        assert_eq!((omitted.uc, omitted.uc1), (-0.0465, -0.056));
        // A written value is kept, whichever of it and `mobmod` the card
        // writes first.
        let mut selector_first = Params::with_polarity(Polarity::Nmos);
        assert!(selector_first.set("mobmod", 1.0));
        assert!(selector_first.set("uc", -0.05) && selector_first.set("uc1", 0.0));
        let mut value_first = Params::with_polarity(Polarity::Nmos);
        assert!(value_first.set("uc", -0.05) && value_first.set("uc1", 0.0));
        assert!(value_first.set("mobmod", 1.0));
        assert_eq!(value_first, selector_first);
        // Selecting `mobmod` 0 again restores its defaults where nothing
        // was written, and a selector the DC core refuses sets neither.
        let mut again = Params::with_polarity(Polarity::Nmos);
        assert!(again.set("mobmod", 1.0) && again.set("mobmod", 0.0));
        assert_eq!((again.uc, again.uc1), (-4.65e-11, -5.6e-11));
        let mut refused = Params::with_polarity(Polarity::Nmos);
        assert!(refused.set("mobmod", 3.0));
        assert_eq!(
            (refused.uc, refused.uc1, refused.ua),
            (-4.65e-11, -5.6e-11, 1.0e-9)
        );
    }

    #[test]
    fn mobmod_2_selects_the_defaults_of_the_universal_mobility_model() {
        // ngspice-47 prints a `mobmod` 2 card that omits `ua`, `uc` and `uc1`
        // like one that writes `1e-15`, `-4.65e-11` and `-5.6e-11`
        // (`mobility_universal*.sp`): the manual's `uc` and `uc1` are those
        // of `mobmod` 0, and `ua` is three orders below the others, for a
        // field in V/m raised to `eu`.
        let mut omitted = Params::with_polarity(Polarity::Nmos);
        assert!(omitted.set("mobmod", 2.0));
        assert_eq!(
            (omitted.ua, omitted.uc, omitted.uc1),
            (1.0e-15, -4.65e-11, -5.6e-11)
        );
        assert_eq!(omitted.eu, 1.67);
        // A written value is kept, whichever of it and `mobmod` the card
        // writes first.
        let mut selector_first = Params::with_polarity(Polarity::Nmos);
        assert!(selector_first.set("mobmod", 2.0));
        assert!(selector_first.set("ua", 2.0e-15) && selector_first.set("uc", 0.0));
        let mut value_first = Params::with_polarity(Polarity::Nmos);
        assert!(value_first.set("ua", 2.0e-15) && value_first.set("uc", 0.0));
        assert!(value_first.set("mobmod", 2.0));
        assert_eq!(value_first, selector_first);
        // Selecting `mobmod` 0 or 1 again restores the `ua` of those models
        // where nothing was written.
        let mut again = Params::with_polarity(Polarity::Nmos);
        assert!(again.set("mobmod", 2.0) && again.set("mobmod", 1.0));
        assert_eq!((again.ua, again.uc), (1.0e-9, -0.0465));
        assert!(again.set("mobmod", 0.0));
        assert_eq!((again.ua, again.uc), (1.0e-9, -4.65e-11));
        // `eu` is a card parameter in any case, like the others.
        let mut p = Params::with_polarity(Polarity::Pmos);
        assert!(p.set("EU", 1.62));
        assert_eq!(p.eu, 1.62);
        assert!(Params::names().any(|n| n == "eu"));
        assert!(p.set("LEU", 0.25));
        assert_eq!(p.scaled(1e-6, 10e-6).unwrap().eu, p.eu + 0.25);
        assert!(p.set("LEU", f64::MAX));
        assert!(p.scaled(0.5e-6, 10e-6).is_none());
    }
}
