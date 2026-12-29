//! The device `smoke_switched`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/potential.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_switched capsaicin-verilog-a/tests/fixtures/smoke/potential.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_switched.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_switched` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its last 1 terminals are the branch flows the circuit solves for: each is
/// connected to an unknown of its own, whose value is the flow.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeSwitched {
    columns: SmokeSwitchedColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_switched`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeSwitchedInstance {
    /// Parameter `r`, real.
    pub r: f64,
    /// Parameter `rthresh`, real.
    pub rthresh: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_switched`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeSwitchedColumns {
    /// The values of parameter `r`, real.
    pub r: Vec<f64>,
    /// The values of parameter `rthresh`, real.
    pub rthresh: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeSwitchedInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_switched";
        support::check_names(
            module,
            overrides,
            &SmokeSwitched::PARAMETERS,
            &SmokeSwitched::NOT_OVERRIDABLE,
            &SmokeSwitched::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeSwitched::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "r")
            .map(|value| value.real(module, "r"))
            .transpose()?;
        let p1 = support::override_of(overrides, "rthresh")
            .map(|value| value.real(module, "rthresh"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0, p1)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<f64>,
        p1: Option<f64>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_switched";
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
        if low <= value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "r", p0.into()));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 0.001,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "rthresh"));
        }
        Ok(Self {
            r: p0,
            rthresh: p1,
            temperature,
            mfactor,
        })
    }
}

impl SmokeSwitched {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 4;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 4] = ["p", "n", "s", "flow(b)"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 3;
    /// The number of trailing terminals that are branch flows, in amperes.
    pub const FLOWS: usize = 1;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 2] = ["r", "rthresh"];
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
    pub fn new(columns: SmokeSwitchedColumns) -> Result<Self, support::BindError> {
        let module = "smoke_switched";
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
        if columns.rthresh.len() != lanes {
            return Err(support::BindError::length(
                module,
                "rthresh",
                lanes,
                columns.rthresh.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeSwitchedInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.r[lane]),
                Some(columns.rthresh[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeSwitchedInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeSwitchedColumns::default();
        for instance in instances {
            columns.r.push(instance.r);
            columns.rthresh.push(instance.rthresh);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeSwitched {
    fn terminals(&self) -> usize {
        Self::TERMINALS
    }

    /// The ports come first; the terminals after them are internal nodes.
    fn ports(&self) -> usize {
        Self::PORTS
    }

    /// The trailing terminals are branch flows.
    fn flows(&self) -> usize {
        Self::FLOWS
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
                "smoke_switched",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n0: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n0 = 1.0;
            let d1_n0 = -1.0;
            let n2: f64 = self.columns.r[lane];
            let n5: f64 = self.columns.rthresh[lane];
            let n6: i32 = i32::from(n2 <= n5);
            let n7: f64 = v[3 * lanes + lane];
            let d3_n7 = 1.0;
            let n8: f64 = n7 * n2;
            let d3_n8 = d3_n7 * n2;
            let n9: i32 = i32::from(n6 == 0);
            let n10: f64 = n0 / n2;
            let d0_n10 = support::over(d0_n0, n2);
            let d1_n10 = support::over(d1_n0, n2);
            let n11: f64 = self.columns.mfactor[lane];
            let n12: f64 = n11 * n10;
            let n13: f64 = 0.0;
            let n14: f64 = support::choose(n6 == 0, n8, n13);
            let d3_n14 = support::choose(n6 == 0, d3_n8, 0.0);
            let n19: f64 = 0.0;
            let n20: f64 = support::choose(n6 == 0, n19, n10);
            let d0_n20 = support::choose(n6 == 0, 0.0, d0_n10);
            let d1_n20 = support::choose(n6 == 0, 0.0, d1_n10);
            let n21: f64 = v[2 * lanes + lane];
            let d2_n21 = 1.0;
            let n22: f64 = 1000.0;
            let n23: f64 = n21 / n22;
            let d2_n23 = support::over(d2_n21, n22);
            let n24: f64 = n23 - n7;
            let d2_n24 = d2_n23;
            let d3_n24 = -d3_n7;
            let n25: f64 = n11 * n24;
            let d2_n25 = d2_n24 * n11;
            let d3_n25 = d3_n24 * n11;
            let n26: f64 = n0 - n14;
            let d0_n26 = d0_n0;
            let d1_n26 = d1_n0;
            let d3_n26 = -d3_n14;
            let n27: f64 = n7 - n20;
            let d0_n27 = -d0_n20;
            let d1_n27 = -d1_n20;
            let d3_n27 = d3_n7;
            let n28: f64 = support::choose(n6 == 0, n26, n27);
            let d0_n28 = support::choose(n6 == 0, d0_n26, d0_n27);
            let d1_n28 = support::choose(n6 == 0, d1_n26, d1_n27);
            let d3_n28 = support::choose(n6 == 0, d3_n26, d3_n27);
            let n29: f64 = n11 * n7;
            let d3_n29 = d3_n7 * n11;
            let n30: f64 = -n29;
            let d3_n30 = -d3_n29;
            out.set_current(0, lane, n29 + (if n6 != 0 { 0.0 } else { gmin * n11 }) * n0);
            out.set_conductance(0, 0, lane, 0.0 + (if n6 != 0 { 0.0 } else { gmin * n11 }));
            out.set_conductance(0, 1, lane, 0.0 - (if n6 != 0 { 0.0 } else { gmin * n11 }));
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, d3_n29);
            out.set_current(1, lane, n30 - (if n6 != 0 { 0.0 } else { gmin * n11 }) * n0);
            out.set_conductance(1, 0, lane, 0.0 - (if n6 != 0 { 0.0 } else { gmin * n11 }));
            out.set_conductance(1, 1, lane, 0.0 + (if n6 != 0 { 0.0 } else { gmin * n11 }));
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, d3_n30);
            out.set_current(2, lane, n25 + gmin * n11 * n21);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, d2_n25 + gmin * n11);
            out.set_conductance(2, 3, lane, d3_n25);
            out.set_current(3, lane, n28);
            out.set_conductance(3, 0, lane, d0_n28);
            out.set_conductance(3, 1, lane, d1_n28);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n28);
            if !n25.is_finite() || n6 != 0 && !n8.is_finite() || n9 != 0 && !n12.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }
}
