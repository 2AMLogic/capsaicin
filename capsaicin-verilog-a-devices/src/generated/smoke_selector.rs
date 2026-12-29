//! The device `smoke_selector`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/selector.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_selector capsaicin-verilog-a/tests/fixtures/smoke/selector.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_selector.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_selector` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeSelector {
    columns: SmokeSelectorColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_selector`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeSelectorInstance {
    /// Parameter `geometry`, integer.
    pub geometry: i32,
    /// Parameter `r`, real.
    pub r: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_selector`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeSelectorColumns {
    /// The values of parameter `geometry`, integer.
    pub geometry: Vec<i32>,
    /// The values of parameter `r`, real.
    pub r: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeSelectorInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_selector";
        support::check_names(
            module,
            overrides,
            &SmokeSelector::PARAMETERS,
            &SmokeSelector::NOT_OVERRIDABLE,
            &SmokeSelector::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeSelector::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "geometry")
            .map(|value| value.integer(module, "geometry"))
            .transpose()?;
        let p1 = support::override_of(overrides, "r")
            .map(|value| value.real(module, "r"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0, p1)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<i32>,
        p1: Option<f64>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_selector";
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
        let p0: i32 = match p0 {
            Some(value) => value,
            None => 0,
        };
        let value = f64::from(p0);
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "geometry"));
        }
        if low <= value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(
                module,
                "geometry",
                p0.into(),
            ));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 1000.0,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "r"));
        }
        let value = p1;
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
            return Err(support::BindError::out_of_range(module, "r", p1.into()));
        }
        Ok(Self {
            geometry: p0,
            r: p1,
            temperature,
            mfactor,
        })
    }
}

impl SmokeSelector {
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
    pub const PARAMETERS: [&'static str; 2] = ["geometry", "r"];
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
    pub fn new(columns: SmokeSelectorColumns) -> Result<Self, support::BindError> {
        let module = "smoke_selector";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.geometry.len() != lanes {
            return Err(support::BindError::length(
                module,
                "geometry",
                lanes,
                columns.geometry.len(),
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
        for lane in 0..lanes {
            SmokeSelectorInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.geometry[lane]),
                Some(columns.r[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeSelectorInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeSelectorColumns::default();
        for instance in instances {
            columns.geometry.push(instance.geometry);
            columns.r.push(instance.r);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeSelector {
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
                "smoke_selector",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: i32 = self.columns.geometry[lane];
            let n4: f64 = self.columns.r[lane];
            let n9: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n9 = 1.0;
            let d1_n9 = -1.0;
            let n10: i32 = 0;
            let n11: i32 = i32::from(n1 == n10);
            let n12: f64 = 1.0;
            let n13: f64 = n12 / n4;
            let n15: i32 = 1;
            let n16: i32 = i32::from(n1 == n15);
            let n17: i32 = 2;
            let n18: i32 = i32::from(n1 == n17);
            let n19: i32 = i32::from(n16 != 0 || n18 != 0);
            let n21: f64 = 2.0;
            let n22: f64 = n21 / n4;
            let n25: f64 = 4.0;
            let n26: f64 = n25 / n4;
            let n27: f64 = support::choose(n19 == 0, n22, n26);
            let n28: f64 = support::choose(n11 == 0, n13, n27);
            let n29: f64 = 0.0;
            let n30: i32 = i32::from(n9 > n29);
            let n31: i32 = 1;
            let n32: i32 = i32::from(n30 == n31);
            let n33: f64 = n28 * n9;
            let d0_n33 = d0_n9 * n28;
            let d1_n33 = d1_n9 * n28;
            let n34: f64 = 1.0;
            let n35: f64 = n34 + n9;
            let d0_n35 = d0_n9;
            let d1_n35 = d1_n9;
            let n36: f64 = n33 * n35;
            let d0_n36 = support::product_slope(n33, n35, d0_n33, d0_n35);
            let d1_n36 = support::product_slope(n33, n35, d1_n33, d1_n35);
            let n38: f64 = n28 * n9;
            let d0_n38 = d0_n9 * n28;
            let d1_n38 = d1_n9 * n28;
            let n39: f64 = support::choose(n32 == 0, n36, n38);
            let d0_n39 = support::choose(n32 == 0, d0_n36, d0_n38);
            let d1_n39 = support::choose(n32 == 0, d1_n36, d1_n38);
            let n40: f64 = self.columns.mfactor[lane];
            let n41: f64 = n40 * n39;
            let d0_n41 = d0_n39 * n40;
            let d1_n41 = d1_n39 * n40;
            let n42: f64 = -n41;
            let d0_n42 = -d0_n41;
            let d1_n42 = -d1_n41;
            out.set_current(0, lane, n41 + gmin * n40 * n9);
            out.set_conductance(0, 0, lane, d0_n41 + gmin * n40);
            out.set_conductance(0, 1, lane, d1_n41 - gmin * n40);
            out.set_current(1, lane, n42 - gmin * n40 * n9);
            out.set_conductance(1, 0, lane, d0_n42 - gmin * n40);
            out.set_conductance(1, 1, lane, d1_n42 + gmin * n40);
            if !n41.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }
}
