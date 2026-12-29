//! The device `smoke_dual`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/dual.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_dual capsaicin-verilog-a/tests/fixtures/smoke/dual.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_dual.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_dual` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its terminals are the 4 ports, then the internal nodes "idt#0", "idt#1".
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeDual {
    columns: SmokeDualColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_dual`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeDualInstance {
    /// Parameter `ka`, real.
    pub ka: f64,
    /// Parameter `kb`, real.
    pub kb: f64,
    /// Parameter `starta`, real.
    pub starta: f64,
    /// Parameter `startb`, real.
    pub startb: f64,
    /// Parameter `tol`, real.
    pub tol: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_dual`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeDualColumns {
    /// The values of parameter `ka`, real.
    pub ka: Vec<f64>,
    /// The values of parameter `kb`, real.
    pub kb: Vec<f64>,
    /// The values of parameter `starta`, real.
    pub starta: Vec<f64>,
    /// The values of parameter `startb`, real.
    pub startb: Vec<f64>,
    /// The values of parameter `tol`, real.
    pub tol: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeDualInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_dual";
        support::check_names(
            module,
            overrides,
            &SmokeDual::PARAMETERS,
            &SmokeDual::NOT_OVERRIDABLE,
            &SmokeDual::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeDual::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "ka")
            .map(|value| value.real(module, "ka"))
            .transpose()?;
        let p1 = support::override_of(overrides, "kb")
            .map(|value| value.real(module, "kb"))
            .transpose()?;
        let p2 = support::override_of(overrides, "starta")
            .map(|value| value.real(module, "starta"))
            .transpose()?;
        let p3 = support::override_of(overrides, "startb")
            .map(|value| value.real(module, "startb"))
            .transpose()?;
        let p4 = support::override_of(overrides, "tol")
            .map(|value| value.real(module, "tol"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0, p1, p2, p3, p4)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<f64>,
        p1: Option<f64>,
        p2: Option<f64>,
        p3: Option<f64>,
        p4: Option<f64>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_dual";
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
            return Err(support::BindError::not_finite(module, "ka"));
        }
        let value = p0;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "ka"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "ka", p0.into()));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 500.0,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "kb"));
        }
        let value = p1;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "kb"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "kb", p1.into()));
        }
        let p2: f64 = match p2 {
            Some(value) => value,
            None => 0.1,
        };
        if !p2.is_finite() {
            return Err(support::BindError::not_finite(module, "starta"));
        }
        let p3: f64 = match p3 {
            Some(value) => value,
            None => {
                let n8: f64 = 0.2;
                let n9: f64 = -n8;
                n9
            }
        };
        if !p3.is_finite() {
            return Err(support::BindError::not_finite(module, "startb"));
        }
        let p4: f64 = match p4 {
            Some(value) => value,
            None => 1e-9,
        };
        if !p4.is_finite() {
            return Err(support::BindError::not_finite(module, "tol"));
        }
        let value = p4;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "tol"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "tol", p4.into()));
        }
        Ok(Self {
            ka: p0,
            kb: p1,
            starta: p2,
            startb: p3,
            tol: p4,
            temperature,
            mfactor,
        })
    }
}

impl SmokeDual {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 6;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 6] = ["in", "rst", "a", "b", "idt#0", "idt#1"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 4;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 5] = ["ka", "kb", "starta", "startb", "tol"];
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
    pub fn new(columns: SmokeDualColumns) -> Result<Self, support::BindError> {
        let module = "smoke_dual";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.ka.len() != lanes {
            return Err(support::BindError::length(
                module,
                "ka",
                lanes,
                columns.ka.len(),
            ));
        }
        if columns.kb.len() != lanes {
            return Err(support::BindError::length(
                module,
                "kb",
                lanes,
                columns.kb.len(),
            ));
        }
        if columns.starta.len() != lanes {
            return Err(support::BindError::length(
                module,
                "starta",
                lanes,
                columns.starta.len(),
            ));
        }
        if columns.startb.len() != lanes {
            return Err(support::BindError::length(
                module,
                "startb",
                lanes,
                columns.startb.len(),
            ));
        }
        if columns.tol.len() != lanes {
            return Err(support::BindError::length(
                module,
                "tol",
                lanes,
                columns.tol.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeDualInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.ka[lane]),
                Some(columns.kb[lane]),
                Some(columns.starta[lane]),
                Some(columns.startb[lane]),
                Some(columns.tol[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeDualInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeDualColumns::default();
        for instance in instances {
            columns.ka.push(instance.ka);
            columns.kb.push(instance.kb);
            columns.starta.push(instance.starta);
            columns.startb.push(instance.startb);
            columns.tol.push(instance.tol);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeDual {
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
                "smoke_dual",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.ka[lane];
            let n4: f64 = self.columns.kb[lane];
            let n7: f64 = self.columns.starta[lane];
            let n10: f64 = self.columns.startb[lane];
            let n14: f64 = v[2 * lanes + lane];
            let d2_n14 = 1.0;
            let n15: f64 = v[0 * lanes + lane];
            let d0_n15 = 1.0;
            let n16: f64 = n1 * n15;
            let d0_n16 = d0_n15 * n1;
            let n17: f64 = n16 * n15;
            let d0_n17 = support::product_slope(n16, n15, d0_n16, d0_n15);
            let n18: f64 = v[1 * lanes + lane];
            let n19: f64 = 0.5;
            let n20: i32 = i32::from(n18 > n19);
            let n21: f64 = f64::from(n20);
            let n22: f64 = v[4 * lanes + lane];
            let d4_n22 = 1.0;
            let n23: f64 = n14 - n22;
            let d2_n23 = d2_n14;
            let d4_n23 = -d4_n22;
            let n24: f64 = self.columns.mfactor[lane];
            let n25: f64 = n24 * n23;
            let d2_n25 = d2_n23 * n24;
            let d4_n25 = d4_n23 * n24;
            let n26: f64 = v[3 * lanes + lane];
            let d3_n26 = 1.0;
            let n27: f64 = n4 * n15;
            let d0_n27 = d0_n15 * n4;
            let n28: i32 = 0;
            let n29: f64 = f64::from(n28);
            let n31: f64 = v[5 * lanes + lane];
            let d5_n31 = 1.0;
            let n32: f64 = n26 - n31;
            let d3_n32 = d3_n26;
            let d5_n32 = -d5_n31;
            let n33: f64 = n24 * n32;
            let d3_n33 = d3_n32 * n24;
            let d5_n33 = d5_n32 * n24;
            let n34: f64 = -n17;
            let d0_n34 = -d0_n17;
            let n35: f64 = n22 - n7;
            let d4_n35 = d4_n22;
            let n36: i32 = 0;
            let n37: f64 = 0.0;
            let n38: i32 = i32::from(n21 != n37);
            let n39: i32 = 1;
            let n40: i32 = support::choose_i32(n36 == 0, n38, n39);
            let n41: f64 = support::choose(n40 == 0, n35, n34);
            let d0_n41 = support::choose(n40 == 0, 0.0, d0_n34);
            let d4_n41 = support::choose(n40 == 0, d4_n35, 0.0);
            let n42: f64 = 0.0;
            let n43: f64 = n41 + n42;
            let n44: f64 = -n27;
            let d0_n44 = -d0_n27;
            let n45: f64 = n31 - n10;
            let d5_n45 = d5_n31;
            let n46: i32 = 0;
            let n47: f64 = 0.0;
            let n48: i32 = i32::from(n29 != n47);
            let n49: i32 = 1;
            let n50: i32 = support::choose_i32(n46 == 0, n48, n49);
            let n51: f64 = support::choose(n50 == 0, n45, n44);
            let d0_n51 = support::choose(n50 == 0, 0.0, d0_n44);
            let d5_n51 = support::choose(n50 == 0, d5_n45, 0.0);
            let n52: f64 = 0.0;
            let n53: f64 = n51 + n52;
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_conductance(0, 4, lane, 0.0);
            out.set_conductance(0, 5, lane, 0.0);
            out.set_current(1, lane, 0.0);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_conductance(1, 4, lane, 0.0);
            out.set_conductance(1, 5, lane, 0.0);
            out.set_current(2, lane, n25 + gmin * n24 * n14);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, d2_n25 + gmin * n24);
            out.set_conductance(2, 3, lane, 0.0);
            out.set_conductance(2, 4, lane, d4_n25);
            out.set_conductance(2, 5, lane, 0.0);
            out.set_current(3, lane, n33 + gmin * n24 * n26);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n33 + gmin * n24);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_conductance(3, 5, lane, d5_n33);
            out.set_current(4, lane, n41);
            out.set_conductance(4, 0, lane, d0_n41);
            out.set_conductance(4, 1, lane, 0.0);
            out.set_conductance(4, 2, lane, 0.0);
            out.set_conductance(4, 3, lane, 0.0);
            out.set_conductance(4, 4, lane, d4_n41);
            out.set_conductance(4, 5, lane, 0.0);
            out.set_current(5, lane, n51);
            out.set_conductance(5, 0, lane, d0_n51);
            out.set_conductance(5, 1, lane, 0.0);
            out.set_conductance(5, 2, lane, 0.0);
            out.set_conductance(5, 3, lane, 0.0);
            out.set_conductance(5, 4, lane, 0.0);
            out.set_conductance(5, 5, lane, d5_n51);
            if !n25.is_finite() || !n33.is_finite() || !n43.is_finite() || !n53.is_finite() {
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
                "smoke_dual",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.ka[lane];
            let n4: f64 = self.columns.kb[lane];
            let n7: f64 = self.columns.starta[lane];
            let n10: f64 = self.columns.startb[lane];
            let n14: f64 = v[2 * lanes + lane];
            let d2_n14 = 1.0;
            let n15: f64 = v[0 * lanes + lane];
            let d0_n15 = 1.0;
            let n16: f64 = n1 * n15;
            let d0_n16 = d0_n15 * n1;
            let n17: f64 = n16 * n15;
            let d0_n17 = support::product_slope(n16, n15, d0_n16, d0_n15);
            let n18: f64 = v[1 * lanes + lane];
            let n19: f64 = 0.5;
            let n20: i32 = i32::from(n18 > n19);
            let n21: f64 = f64::from(n20);
            let n22: f64 = v[4 * lanes + lane];
            let d4_n22 = 1.0;
            let n23: f64 = n14 - n22;
            let d2_n23 = d2_n14;
            let d4_n23 = -d4_n22;
            let n24: f64 = self.columns.mfactor[lane];
            let n25: f64 = n24 * n23;
            let d2_n25 = d2_n23 * n24;
            let d4_n25 = d4_n23 * n24;
            let n26: f64 = v[3 * lanes + lane];
            let d3_n26 = 1.0;
            let n27: f64 = n4 * n15;
            let d0_n27 = d0_n15 * n4;
            let n28: i32 = 0;
            let n29: f64 = f64::from(n28);
            let n31: f64 = v[5 * lanes + lane];
            let d5_n31 = 1.0;
            let n32: f64 = n26 - n31;
            let d3_n32 = d3_n26;
            let d5_n32 = -d5_n31;
            let n33: f64 = n24 * n32;
            let d3_n33 = d3_n32 * n24;
            let d5_n33 = d5_n32 * n24;
            let n34: f64 = -n17;
            let d0_n34 = -d0_n17;
            let n35: f64 = n22 - n7;
            let d4_n35 = d4_n22;
            let n36: i32 = 1;
            let n37: f64 = 0.0;
            let n38: i32 = i32::from(n21 != n37);
            let n39: i32 = 1;
            let n40: i32 = support::choose_i32(n36 == 0, n38, n39);
            let n41: f64 = support::choose(n40 == 0, n35, n34);
            let d0_n41 = support::choose(n40 == 0, 0.0, d0_n34);
            let d4_n41 = support::choose(n40 == 0, d4_n35, 0.0);
            let n42: f64 = 0.0;
            let n43: f64 = n41 + n42;
            let n44: f64 = -n27;
            let d0_n44 = -d0_n27;
            let n45: f64 = n31 - n10;
            let d5_n45 = d5_n31;
            let n46: i32 = 1;
            let n47: f64 = 0.0;
            let n48: i32 = i32::from(n29 != n47);
            let n49: i32 = 1;
            let n50: i32 = support::choose_i32(n46 == 0, n48, n49);
            let n51: f64 = support::choose(n50 == 0, n45, n44);
            let d0_n51 = support::choose(n50 == 0, 0.0, d0_n44);
            let d5_n51 = support::choose(n50 == 0, d5_n45, 0.0);
            let n52: f64 = 0.0;
            let n53: f64 = n51 + n52;
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_conductance(0, 4, lane, 0.0);
            out.set_conductance(0, 5, lane, 0.0);
            out.set_current(1, lane, 0.0);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_conductance(1, 4, lane, 0.0);
            out.set_conductance(1, 5, lane, 0.0);
            out.set_current(2, lane, n25 + gmin * n24 * n14);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, d2_n25 + gmin * n24);
            out.set_conductance(2, 3, lane, 0.0);
            out.set_conductance(2, 4, lane, d4_n25);
            out.set_conductance(2, 5, lane, 0.0);
            out.set_current(3, lane, n33 + gmin * n24 * n26);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n33 + gmin * n24);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_conductance(3, 5, lane, d5_n33);
            out.set_current(4, lane, n41);
            out.set_conductance(4, 0, lane, d0_n41);
            out.set_conductance(4, 1, lane, 0.0);
            out.set_conductance(4, 2, lane, 0.0);
            out.set_conductance(4, 3, lane, 0.0);
            out.set_conductance(4, 4, lane, d4_n41);
            out.set_conductance(4, 5, lane, 0.0);
            out.set_current(5, lane, n51);
            out.set_conductance(5, 0, lane, d0_n51);
            out.set_conductance(5, 1, lane, 0.0);
            out.set_conductance(5, 2, lane, 0.0);
            out.set_conductance(5, 3, lane, 0.0);
            out.set_conductance(5, 4, lane, 0.0);
            out.set_conductance(5, 5, lane, d5_n51);
            if !n25.is_finite() || !n33.is_finite() || !n43.is_finite() || !n53.is_finite() {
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
                "smoke_dual",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n12: f64 = self.columns.tol[lane];
            let n18: f64 = v[1 * lanes + lane];
            let n19: f64 = 0.5;
            let n20: i32 = i32::from(n18 > n19);
            let n21: f64 = f64::from(n20);
            let n22: f64 = v[4 * lanes + lane];
            let d4_n22 = 1.0;
            let n28: i32 = 0;
            let n29: f64 = f64::from(n28);
            let n30: f64 = 1e-15;
            let n31: f64 = v[5 * lanes + lane];
            let d5_n31 = 1.0;
            out.set_charge(0, lane, 0.0);
            out.set_capacitance(0, 0, lane, 0.0);
            out.set_capacitance(0, 1, lane, 0.0);
            out.set_capacitance(0, 2, lane, 0.0);
            out.set_capacitance(0, 3, lane, 0.0);
            out.set_capacitance(0, 4, lane, 0.0);
            out.set_capacitance(0, 5, lane, 0.0);
            out.set_charge(1, lane, 0.0);
            out.set_capacitance(1, 0, lane, 0.0);
            out.set_capacitance(1, 1, lane, 0.0);
            out.set_capacitance(1, 2, lane, 0.0);
            out.set_capacitance(1, 3, lane, 0.0);
            out.set_capacitance(1, 4, lane, 0.0);
            out.set_capacitance(1, 5, lane, 0.0);
            out.set_charge(2, lane, 0.0);
            out.set_capacitance(2, 0, lane, 0.0);
            out.set_capacitance(2, 1, lane, 0.0);
            out.set_capacitance(2, 2, lane, 0.0);
            out.set_capacitance(2, 3, lane, 0.0);
            out.set_capacitance(2, 4, lane, 0.0);
            out.set_capacitance(2, 5, lane, 0.0);
            out.set_charge(3, lane, 0.0);
            out.set_capacitance(3, 0, lane, 0.0);
            out.set_capacitance(3, 1, lane, 0.0);
            out.set_capacitance(3, 2, lane, 0.0);
            out.set_capacitance(3, 3, lane, 0.0);
            out.set_capacitance(3, 4, lane, 0.0);
            out.set_capacitance(3, 5, lane, 0.0);
            out.set_charge(4, lane, n22);
            out.set_capacitance(4, 0, lane, 0.0);
            out.set_capacitance(4, 1, lane, 0.0);
            out.set_capacitance(4, 2, lane, 0.0);
            out.set_capacitance(4, 3, lane, 0.0);
            out.set_capacitance(4, 4, lane, d4_n22);
            out.set_capacitance(4, 5, lane, 0.0);
            out.set_charge(5, lane, n31);
            out.set_capacitance(5, 0, lane, 0.0);
            out.set_capacitance(5, 1, lane, 0.0);
            out.set_capacitance(5, 2, lane, 0.0);
            out.set_capacitance(5, 3, lane, 0.0);
            out.set_capacitance(5, 4, lane, 0.0);
            out.set_capacitance(5, 5, lane, d5_n31);
            out.set_integral(
                4,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n21 != 0.0),
                    tolerance: Some(n12),
                },
            );
            out.set_integral(
                5,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n29 != 0.0),
                    tolerance: Some(n30),
                },
            );
            if !n22.is_finite() || !n31.is_finite() {
                support::invalidate_charge(out, lane);
            }
        }
    }
}
