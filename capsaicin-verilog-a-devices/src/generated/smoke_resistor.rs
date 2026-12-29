//! The device `smoke_resistor`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/resistor.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_resistor capsaicin-verilog-a/tests/fixtures/smoke/resistor.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_resistor.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_resistor` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeResistor {
    columns: SmokeResistorColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_resistor`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeResistorInstance {
    /// Parameter `r`, real.
    pub r: f64,
    /// Parameter `tc1`, real.
    pub tc1: f64,
    /// Parameter `count`, integer.
    pub count: i32,
    /// Parameter `model_name`, string.
    pub model_name: String,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_resistor`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeResistorColumns {
    /// The values of parameter `r`, real.
    pub r: Vec<f64>,
    /// The values of parameter `tc1`, real.
    pub tc1: Vec<f64>,
    /// The values of parameter `count`, integer.
    pub count: Vec<i32>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeResistorInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_resistor";
        support::check_names(
            module,
            overrides,
            &SmokeResistor::PARAMETERS,
            &SmokeResistor::NOT_OVERRIDABLE,
            &SmokeResistor::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeResistor::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "r")
            .map(|value| value.real(module, "r"))
            .transpose()?;
        let p1 = support::override_of(overrides, "tc1")
            .map(|value| value.real(module, "tc1"))
            .transpose()?;
        let p2 = support::override_of(overrides, "count")
            .map(|value| value.integer(module, "count"))
            .transpose()?;
        let p3 = support::override_of(overrides, "model_name")
            .map(|value| value.text(module, "model_name"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0, p1, p2, p3)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<f64>,
        p1: Option<f64>,
        p2: Option<i32>,
        p3: Option<String>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_resistor";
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
            return Err(support::BindError::not_finite(module, "r"));
        }
        let value = p0;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "r"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "r", p0.into()));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 0.0,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "tc1"));
        }
        let value = p1;
        let mut allowed = false;
        let excluded = false;
        let n6: f64 = 0.1;
        let n7: f64 = -n6;
        let low: f64 = n7;
        let high: f64 = 0.1;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "tc1"));
        }
        if low <= value && value <= high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "tc1", p1.into()));
        }
        let p2: i32 = match p2 {
            Some(value) => value,
            None => 1,
        };
        let value = f64::from(p2);
        let mut allowed = false;
        let mut excluded = false;
        let low: f64 = 1.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "count"));
        }
        if low <= value && value < high {
            allowed = true;
        }
        if 2.0 == value {
            excluded = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "count", p2.into()));
        }
        let p3: String = match p3 {
            Some(value) => value,
            None => String::from("smoke_resistor"),
        };
        Ok(Self {
            r: p0,
            tc1: p1,
            count: p2,
            model_name: p3,
            temperature,
            mfactor,
        })
    }
}

impl SmokeResistor {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 2;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 2] = ["p", "n"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 2;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 4] = ["r", "tc1", "count", "model_name"];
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
    pub fn new(columns: SmokeResistorColumns) -> Result<Self, support::BindError> {
        let module = "smoke_resistor";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.r.len() != lanes {
            return Err(support::BindError::length(
                module,
                "r",
                lanes,
                columns.r.len(),
            ));
        }
        if columns.tc1.len() != lanes {
            return Err(support::BindError::length(
                module,
                "tc1",
                lanes,
                columns.tc1.len(),
            ));
        }
        if columns.count.len() != lanes {
            return Err(support::BindError::length(
                module,
                "count",
                lanes,
                columns.count.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeResistorInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.r[lane]),
                Some(columns.tc1[lane]),
                Some(columns.count[lane]),
                None,
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeResistorInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeResistorColumns::default();
        for instance in instances {
            columns.r.push(instance.r);
            columns.tc1.push(instance.tc1);
            columns.count.push(instance.count);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeResistor {
    fn terminals(&self) -> usize {
        Self::TERMINALS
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
                "smoke_resistor",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n0: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n0 = 1.0;
            let d1_n0 = -1.0;
            let n2: f64 = self.columns.r[lane];
            let n5: f64 = self.columns.tc1[lane];
            let n10: i32 = self.columns.count[lane];
            let n14: f64 = f64::from(n10);
            let n15: f64 = n14 * n2;
            let n16: f64 = 1.0;
            let n17: f64 = self.columns.temperature[lane];
            let n18: f64 = 273.15;
            let n19: f64 = n17 - n18;
            let n20: f64 = n5 * n19;
            let n21: f64 = n16 + n20;
            let n22: f64 = n15 * n21;
            let n23: f64 = n0 / n22;
            let d0_n23 = support::over(d0_n0, n22);
            let d1_n23 = support::over(d1_n0, n22);
            let n24: f64 = self.columns.mfactor[lane];
            let n25: f64 = n24 * n23;
            let d0_n25 = d0_n23 * n24;
            let d1_n25 = d1_n23 * n24;
            let n26: f64 = -n25;
            let d0_n26 = -d0_n25;
            let d1_n26 = -d1_n25;
            out.set_current(0, lane, n25 + gmin * n24 * n0);
            out.set_conductance(0, 0, lane, d0_n25 + gmin * n24);
            out.set_conductance(0, 1, lane, d1_n25 - gmin * n24);
            out.set_current(1, lane, n26 - gmin * n24 * n0);
            out.set_conductance(1, 0, lane, d0_n26 - gmin * n24);
            out.set_conductance(1, 1, lane, d1_n26 + gmin * n24);
            if !n25.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }
}
