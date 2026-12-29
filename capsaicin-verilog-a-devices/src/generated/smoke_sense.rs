//! The device `smoke_sense`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/potential.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_sense capsaicin-verilog-a/tests/fixtures/smoke/potential.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_sense.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_sense` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its terminals are the 3 ports, then the internal nodes "m".
/// Its last 1 terminals are the branch flows the circuit solves for: each is
/// connected to an unknown of its own, whose value is the flow.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeSense {
    columns: SmokeSenseColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_sense`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeSenseInstance {
    /// Parameter `resistive`, integer.
    pub resistive: i32,
    /// Parameter `r`, real.
    pub r: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_sense`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeSenseColumns {
    /// The values of parameter `resistive`, integer.
    pub resistive: Vec<i32>,
    /// The values of parameter `r`, real.
    pub r: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeSenseInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_sense";
        support::check_names(
            module,
            overrides,
            &SmokeSense::PARAMETERS,
            &SmokeSense::NOT_OVERRIDABLE,
            &SmokeSense::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeSense::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "resistive")
            .map(|value| value.integer(module, "resistive"))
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
        let module = "smoke_sense";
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
            resistive: p0,
            r: p1,
            temperature,
            mfactor,
        })
    }
}

impl SmokeSense {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 5;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 5] = ["p", "n", "s", "m", "flow(sense)"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 3;
    /// The number of trailing terminals that are branch flows, in amperes.
    pub const FLOWS: usize = 1;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 2] = ["resistive", "r"];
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
    pub fn new(columns: SmokeSenseColumns) -> Result<Self, support::BindError> {
        let module = "smoke_sense";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.resistive.len() != lanes {
            return Err(support::BindError::length(
                module,
                "resistive",
                lanes,
                columns.resistive.len(),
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
            SmokeSenseInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.resistive[lane]),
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
    pub fn from_instances(instances: &[SmokeSenseInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeSenseColumns::default();
        for instance in instances {
            columns.resistive.push(instance.resistive);
            columns.r.push(instance.r);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeSense {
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
                "smoke_sense",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n0: f64 = v[0 * lanes + lane] - v[3 * lanes + lane];
            let d0_n0 = 1.0;
            let d3_n0 = -1.0;
            let n2: i32 = self.columns.resistive[lane];
            let n4: f64 = self.columns.r[lane];
            let n7: f64 = 0.0;
            let n8: f64 = n0 / n4;
            let d0_n8 = support::over(d0_n0, n4);
            let d3_n8 = support::over(d3_n0, n4);
            let n9: f64 = self.columns.mfactor[lane];
            let n10: f64 = n9 * n8;
            let n15: i32 = i32::from(n2 == 0);
            let n18: f64 = 0.0;
            let n19: f64 = support::choose(n2 == 0, n8, n18);
            let d0_n19 = support::choose(n2 == 0, d0_n8, 0.0);
            let d3_n19 = support::choose(n2 == 0, d3_n8, 0.0);
            let n20: f64 = v[3 * lanes + lane] - v[1 * lanes + lane];
            let d1_n20 = -1.0;
            let d3_n20 = 1.0;
            let n21: f64 = n20 / n4;
            let d1_n21 = support::over(d1_n20, n4);
            let d3_n21 = support::over(d3_n20, n4);
            let n22: f64 = n9 * n21;
            let d1_n22 = d1_n21 * n9;
            let d3_n22 = d3_n21 * n9;
            let n23: i32 = i32::from(n2 == 0);
            let n24: f64 = v[4 * lanes + lane];
            let d4_n24 = 1.0;
            let n26: f64 = support::choose(n23 == 0, n24, n7);
            let d4_n26 = support::choose(n23 == 0, d4_n24, 0.0);
            let n27: f64 = v[2 * lanes + lane];
            let d2_n27 = 1.0;
            let n28: f64 = 1000.0;
            let n29: f64 = n27 / n28;
            let d2_n29 = support::over(d2_n27, n28);
            let n30: f64 = n29 - n26;
            let d2_n30 = d2_n29;
            let d4_n30 = -d4_n26;
            let n31: f64 = n9 * n30;
            let d2_n31 = d2_n30 * n9;
            let d4_n31 = d4_n30 * n9;
            let n32: f64 = n24 - n19;
            let d0_n32 = -d0_n19;
            let d3_n32 = -d3_n19;
            let d4_n32 = d4_n24;
            let n33: f64 = support::choose(n15 == 0, n0, n32);
            let d0_n33 = support::choose(n15 == 0, d0_n0, d0_n32);
            let d3_n33 = support::choose(n15 == 0, d3_n0, d3_n32);
            let d4_n33 = support::choose(n15 == 0, 0.0, d4_n32);
            let n34: f64 = n9 * n24;
            let d4_n34 = d4_n24 * n9;
            let n35: f64 = -n34;
            let d4_n35 = -d4_n34;
            let n36: f64 = -n22;
            let d1_n36 = -d1_n22;
            let d3_n36 = -d3_n22;
            let n37: f64 = n35 + n22;
            let d1_n37 = d1_n22;
            let d3_n37 = d3_n22;
            let d4_n37 = d4_n35;
            out.set_current(0, lane, n34 + (if n15 != 0 { 0.0 } else { gmin * n9 }) * n0);
            out.set_conductance(0, 0, lane, 0.0 + (if n15 != 0 { 0.0 } else { gmin * n9 }));
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0 - (if n15 != 0 { 0.0 } else { gmin * n9 }));
            out.set_conductance(0, 4, lane, d4_n34);
            out.set_current(1, lane, n36 - gmin * n9 * n20);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, d1_n36 + gmin * n9);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, d3_n36 - gmin * n9);
            out.set_conductance(1, 4, lane, 0.0);
            out.set_current(2, lane, n31 + gmin * n9 * n27);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, d2_n31 + gmin * n9);
            out.set_conductance(2, 3, lane, 0.0);
            out.set_conductance(2, 4, lane, d4_n31);
            out.set_current(
                3,
                lane,
                support::terminal_sum(
                    [
                        n37,
                        -(if n15 != 0 { 0.0 } else { gmin * n9 }) * n0,
                        gmin * n9 * n20,
                    ]
                    .into_iter(),
                ),
            );
            out.set_conductance(3, 0, lane, 0.0 - (if n15 != 0 { 0.0 } else { gmin * n9 }));
            out.set_conductance(3, 1, lane, d1_n37 - gmin * n9);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(
                3,
                3,
                lane,
                support::terminal_sum(
                    [d3_n37, (if n15 != 0 { 0.0 } else { gmin * n9 }), gmin * n9].into_iter(),
                ),
            );
            out.set_conductance(3, 4, lane, d4_n37);
            out.set_current(4, lane, n33);
            out.set_conductance(4, 0, lane, d0_n33);
            out.set_conductance(4, 1, lane, 0.0);
            out.set_conductance(4, 2, lane, 0.0);
            out.set_conductance(4, 3, lane, d3_n33);
            out.set_conductance(4, 4, lane, d4_n33);
            if !n22.is_finite() || !n31.is_finite() || n2 != 0 && !n10.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }
}
