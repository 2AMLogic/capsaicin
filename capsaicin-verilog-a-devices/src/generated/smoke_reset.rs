//! The device `smoke_reset`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/reset.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_reset capsaicin-verilog-a/tests/fixtures/smoke/reset.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_reset.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_reset` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its terminals are the 3 ports, then the internal nodes "idt#0".
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeReset {
    columns: SmokeResetColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_reset`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeResetInstance {
    /// Parameter `k`, real.
    pub k: f64,
    /// Parameter `leak`, real.
    pub leak: f64,
    /// Parameter `start`, real.
    pub start: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_reset`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeResetColumns {
    /// The values of parameter `k`, real.
    pub k: Vec<f64>,
    /// The values of parameter `leak`, real.
    pub leak: Vec<f64>,
    /// The values of parameter `start`, real.
    pub start: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeResetInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_reset";
        support::check_names(
            module,
            overrides,
            &SmokeReset::PARAMETERS,
            &SmokeReset::NOT_OVERRIDABLE,
            &SmokeReset::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeReset::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "k")
            .map(|value| value.real(module, "k"))
            .transpose()?;
        let p1 = support::override_of(overrides, "leak")
            .map(|value| value.real(module, "leak"))
            .transpose()?;
        let p2 = support::override_of(overrides, "start")
            .map(|value| value.real(module, "start"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0, p1, p2)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<f64>,
        p1: Option<f64>,
        p2: Option<f64>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_reset";
        if !mfactor.is_finite() {
            return Err(support::BindError::not_finite(module, "$mfactor"));
        }
        if mfactor <= 0.0 {
            return Err(support::BindError::out_of_range(
                module,
                "$mfactor",
                mfactor.into(),
            ));
        }
        if !temperature.is_finite() {
            return Err(support::BindError::not_finite(module, "$temperature"));
        }
        let p0: f64 = match p0 {
            Some(value) => value,
            None => 1000.0,
        };
        if !p0.is_finite() {
            return Err(support::BindError::not_finite(module, "k"));
        }
        let value = p0;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "k"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "k", p0.into()));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 0.5,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "leak"));
        }
        let p2: f64 = match p2 {
            Some(value) => value,
            None => 0.25,
        };
        if !p2.is_finite() {
            return Err(support::BindError::not_finite(module, "start"));
        }
        Ok(Self {
            k: p0,
            leak: p1,
            start: p2,
            temperature,
            mfactor,
        })
    }
}

impl SmokeReset {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 4;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 4] = ["in", "rst", "out", "idt#0"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 3;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 3] = ["k", "leak", "start"];
    /// The parameters that are `localparam`, which an instance cannot override.
    pub const NOT_OVERRIDABLE: [&'static str; 0] = [];
    /// The names that override the multiplier of the instance (LRM 6.3.6, 9.18): the
    /// system parameter and each alias of it declared in the module.
    pub const MULTIPLIER_NAMES: [&'static str; 1] = ["$mfactor"];

    /// The instances the block holds a column for.
    pub fn lanes(&self) -> usize {
        self.columns.temperature.len()
    }

    /// A block with one lane per entry of `columns`, after checking that every
    /// column has the length of `temperature` and every value is in range.
    pub fn new(columns: SmokeResetColumns) -> Result<Self, support::BindError> {
        let module = "smoke_reset";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.k.len() != lanes {
            return Err(support::BindError::length(
                module,
                "k",
                lanes,
                columns.k.len(),
            ));
        }
        if columns.leak.len() != lanes {
            return Err(support::BindError::length(
                module,
                "leak",
                lanes,
                columns.leak.len(),
            ));
        }
        if columns.start.len() != lanes {
            return Err(support::BindError::length(
                module,
                "start",
                lanes,
                columns.start.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeResetInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.k[lane]),
                Some(columns.leak[lane]),
                Some(columns.start[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeResetInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeResetColumns::default();
        for instance in instances {
            columns.k.push(instance.k);
            columns.leak.push(instance.leak);
            columns.start.push(instance.start);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeReset {
    fn terminals(&self) -> usize {
        Self::TERMINALS
    }

    /// The ports come first; the terminals after them are internal nodes.
    fn ports(&self) -> usize {
        Self::PORTS
    }

    /// The instances carry a charge, which `evaluate_charge` writes.
    fn has_charge(&self) -> bool {
        true
    }

    /// The oracle adds no gmin to a compiled model's branches.
    fn gmin_only_while_stepping(&self) -> bool {
        true
    }

    #[allow(unused_variables)]
    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if lanes > self.lanes() {
            panic!(
                "{}: {lanes} instances, {} lanes bound",
                "smoke_reset",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.k[lane];
            let n4: f64 = self.columns.leak[lane];
            let n6: f64 = self.columns.start[lane];
            let n7: f64 = v[2 * lanes + lane];
            let d2_n7 = 1.0;
            let n8: f64 = v[0 * lanes + lane];
            let d0_n8 = 1.0;
            let n9: f64 = n4 * n7;
            let d2_n9 = d2_n7 * n4;
            let n10: f64 = n9 * n7;
            let d2_n10 = support::product_slope(n9, n7, d2_n9, d2_n7);
            let n11: f64 = n8 - n10;
            let d0_n11 = d0_n8;
            let d2_n11 = -d2_n10;
            let n12: f64 = n1 * n11;
            let d0_n12 = d0_n11 * n1;
            let d2_n12 = d2_n11 * n1;
            let n13: f64 = 0.25;
            let n14: f64 = n13 * n8;
            let d0_n14 = d0_n8 * n13;
            let n15: f64 = n6 + n14;
            let d0_n15 = d0_n14;
            let n16: f64 = v[1 * lanes + lane];
            let n17: f64 = 0.5;
            let n18: i32 = i32::from(n16 > n17);
            let n19: f64 = f64::from(n18);
            let n20: f64 = v[3 * lanes + lane];
            let d3_n20 = 1.0;
            let n21: f64 = n7 - n20;
            let d2_n21 = d2_n7;
            let d3_n21 = -d3_n20;
            let n22: f64 = self.columns.mfactor[lane];
            let n23: f64 = n22 * n21;
            let d2_n23 = d2_n21 * n22;
            let d3_n23 = d3_n21 * n22;
            let n24: f64 = -n12;
            let d0_n24 = -d0_n12;
            let d2_n24 = -d2_n12;
            let n25: f64 = n20 - n15;
            let d0_n25 = -d0_n15;
            let d3_n25 = d3_n20;
            let n26: i32 = 0;
            let n27: f64 = 0.0;
            let n28: i32 = i32::from(n19 != n27);
            let n29: i32 = 1;
            let n30: i32 = support::choose_i32(n26 == 0, n28, n29);
            let n31: f64 = support::choose(n30 == 0, n25, n24);
            let d0_n31 = support::choose(n30 == 0, d0_n25, d0_n24);
            let d2_n31 = support::choose(n30 == 0, 0.0, d2_n24);
            let d3_n31 = support::choose(n30 == 0, d3_n25, 0.0);
            let n32: f64 = 0.0;
            let n33: f64 = n31 + n32;
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_current(1, lane, 0.0);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_current(2, lane, n23 + gmin * n22 * n7);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, d2_n23 + gmin * n22);
            out.set_conductance(2, 3, lane, d3_n23);
            out.set_current(3, lane, n31);
            out.set_conductance(3, 0, lane, d0_n31);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, d2_n31);
            out.set_conductance(3, 3, lane, d3_n31);
            if !n23.is_finite() || !n33.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }

    #[allow(unused_variables)]
    fn evaluate_dynamic(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if lanes > self.lanes() {
            panic!(
                "{}: {lanes} instances, {} lanes bound",
                "smoke_reset",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.k[lane];
            let n4: f64 = self.columns.leak[lane];
            let n6: f64 = self.columns.start[lane];
            let n7: f64 = v[2 * lanes + lane];
            let d2_n7 = 1.0;
            let n8: f64 = v[0 * lanes + lane];
            let d0_n8 = 1.0;
            let n9: f64 = n4 * n7;
            let d2_n9 = d2_n7 * n4;
            let n10: f64 = n9 * n7;
            let d2_n10 = support::product_slope(n9, n7, d2_n9, d2_n7);
            let n11: f64 = n8 - n10;
            let d0_n11 = d0_n8;
            let d2_n11 = -d2_n10;
            let n12: f64 = n1 * n11;
            let d0_n12 = d0_n11 * n1;
            let d2_n12 = d2_n11 * n1;
            let n13: f64 = 0.25;
            let n14: f64 = n13 * n8;
            let d0_n14 = d0_n8 * n13;
            let n15: f64 = n6 + n14;
            let d0_n15 = d0_n14;
            let n16: f64 = v[1 * lanes + lane];
            let n17: f64 = 0.5;
            let n18: i32 = i32::from(n16 > n17);
            let n19: f64 = f64::from(n18);
            let n20: f64 = v[3 * lanes + lane];
            let d3_n20 = 1.0;
            let n21: f64 = n7 - n20;
            let d2_n21 = d2_n7;
            let d3_n21 = -d3_n20;
            let n22: f64 = self.columns.mfactor[lane];
            let n23: f64 = n22 * n21;
            let d2_n23 = d2_n21 * n22;
            let d3_n23 = d3_n21 * n22;
            let n24: f64 = -n12;
            let d0_n24 = -d0_n12;
            let d2_n24 = -d2_n12;
            let n25: f64 = n20 - n15;
            let d0_n25 = -d0_n15;
            let d3_n25 = d3_n20;
            let n26: i32 = 1;
            let n27: f64 = 0.0;
            let n28: i32 = i32::from(n19 != n27);
            let n29: i32 = 1;
            let n30: i32 = support::choose_i32(n26 == 0, n28, n29);
            let n31: f64 = support::choose(n30 == 0, n25, n24);
            let d0_n31 = support::choose(n30 == 0, d0_n25, d0_n24);
            let d2_n31 = support::choose(n30 == 0, 0.0, d2_n24);
            let d3_n31 = support::choose(n30 == 0, d3_n25, 0.0);
            let n32: f64 = 0.0;
            let n33: f64 = n31 + n32;
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_current(1, lane, 0.0);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_current(2, lane, n23 + gmin * n22 * n7);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, d2_n23 + gmin * n22);
            out.set_conductance(2, 3, lane, d3_n23);
            out.set_current(3, lane, n31);
            out.set_conductance(3, 0, lane, d0_n31);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, d2_n31);
            out.set_conductance(3, 3, lane, d3_n31);
            if !n23.is_finite() || !n33.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }

    #[allow(unused_variables)]
    fn evaluate_charge(&self, v: &[f64], out: &mut capsaicin::newton::Charges) {
        let lanes = out.lanes();
        if lanes > self.lanes() {
            panic!(
                "{}: {lanes} instances, {} lanes bound",
                "smoke_reset",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n16: f64 = v[1 * lanes + lane];
            let n17: f64 = 0.5;
            let n18: i32 = i32::from(n16 > n17);
            let n19: f64 = f64::from(n18);
            let n20: f64 = v[3 * lanes + lane];
            let d3_n20 = 1.0;
            out.set_charge(0, lane, 0.0);
            out.set_capacitance(0, 0, lane, 0.0);
            out.set_capacitance(0, 1, lane, 0.0);
            out.set_capacitance(0, 2, lane, 0.0);
            out.set_capacitance(0, 3, lane, 0.0);
            out.set_charge(1, lane, 0.0);
            out.set_capacitance(1, 0, lane, 0.0);
            out.set_capacitance(1, 1, lane, 0.0);
            out.set_capacitance(1, 2, lane, 0.0);
            out.set_capacitance(1, 3, lane, 0.0);
            out.set_charge(2, lane, 0.0);
            out.set_capacitance(2, 0, lane, 0.0);
            out.set_capacitance(2, 1, lane, 0.0);
            out.set_capacitance(2, 2, lane, 0.0);
            out.set_capacitance(2, 3, lane, 0.0);
            out.set_charge(3, lane, n20);
            out.set_capacitance(3, 0, lane, 0.0);
            out.set_capacitance(3, 1, lane, 0.0);
            out.set_capacitance(3, 2, lane, 0.0);
            out.set_capacitance(3, 3, lane, d3_n20);
            out.set_integral(
                3,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n19 != 0.0),
                    tolerance: None,
                },
            );
            if !n20.is_finite() {
                support::invalidate_charge(out, lane);
            }
        }
    }
}
