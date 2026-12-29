//! The device `smoke_capacitor`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/capacitor.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_capacitor capsaicin-verilog-a/tests/fixtures/smoke/capacitor.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_capacitor.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_capacitor` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeCapacitor {
    columns: SmokeCapacitorColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_capacitor`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeCapacitorInstance {
    /// Parameter `c`, real.
    pub c: f64,
    /// Parameter `leak`, real.
    pub leak: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_capacitor`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeCapacitorColumns {
    /// The values of parameter `c`, real.
    pub c: Vec<f64>,
    /// The values of parameter `leak`, real.
    pub leak: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeCapacitorInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_capacitor";
        support::check_names(
            module,
            overrides,
            &SmokeCapacitor::PARAMETERS,
            &SmokeCapacitor::NOT_OVERRIDABLE,
            &SmokeCapacitor::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeCapacitor::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "c")
            .map(|value| value.real(module, "c"))
            .transpose()?;
        let p1 = support::override_of(overrides, "leak")
            .map(|value| value.real(module, "leak"))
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
        let module = "smoke_capacitor";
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
            None => 1e-12,
        };
        if !p0.is_finite() {
            return Err(support::BindError::not_finite(module, "c"));
        }
        let value = p0;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "c"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "c", p0.into()));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 0.0,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "leak"));
        }
        let value = p1;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "leak"));
        }
        if low <= value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "leak", p1.into()));
        }
        Ok(Self {
            c: p0,
            leak: p1,
            temperature,
            mfactor,
        })
    }
}

impl SmokeCapacitor {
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
    pub const PARAMETERS: [&'static str; 2] = ["c", "leak"];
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
    pub fn new(columns: SmokeCapacitorColumns) -> Result<Self, support::BindError> {
        let module = "smoke_capacitor";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.c.len() != lanes {
            return Err(support::BindError::length(
                module,
                "c",
                lanes,
                columns.c.len(),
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
        for lane in 0..lanes {
            SmokeCapacitorInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.c[lane]),
                Some(columns.leak[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(
        instances: &[SmokeCapacitorInstance],
    ) -> Result<Self, support::BindError> {
        let mut columns = SmokeCapacitorColumns::default();
        for instance in instances {
            columns.c.push(instance.c);
            columns.leak.push(instance.leak);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeCapacitor {
    fn terminals(&self) -> usize {
        Self::TERMINALS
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
                "smoke_capacitor",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.c[lane];
            let n4: f64 = self.columns.leak[lane];
            let n6: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n6 = 1.0;
            let d1_n6 = -1.0;
            let n7: f64 = n1 * n6;
            let n8: f64 = 0.0;
            let n9: f64 = self.columns.mfactor[lane];
            let n10: f64 = n9 * n8;
            let n11: f64 = n4 * n6;
            let d0_n11 = d0_n6 * n4;
            let d1_n11 = d1_n6 * n4;
            let n12: f64 = n9 * n11;
            let d0_n12 = d0_n11 * n9;
            let d1_n12 = d1_n11 * n9;
            let n14: f64 = n10 + n12;
            let n15: f64 = -n14;
            let n17: f64 = -n12;
            let d0_n17 = -d0_n12;
            let d1_n17 = -d1_n12;
            out.set_current(0, lane, n12 + gmin * n9 * n6);
            out.set_conductance(0, 0, lane, d0_n12 + gmin * n9);
            out.set_conductance(0, 1, lane, d1_n12 - gmin * n9);
            out.set_current(1, lane, n17 - gmin * n9 * n6);
            out.set_conductance(1, 0, lane, d0_n17 - gmin * n9);
            out.set_conductance(1, 1, lane, d1_n17 + gmin * n9);
            if !n10.is_finite() || !n14.is_finite() || !n15.is_finite() {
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
                "smoke_capacitor",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.c[lane];
            let n6: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n6 = 1.0;
            let d1_n6 = -1.0;
            let n7: f64 = n1 * n6;
            let d0_n7 = d0_n6 * n1;
            let d1_n7 = d1_n6 * n1;
            let n9: f64 = self.columns.mfactor[lane];
            let n16: f64 = n9 * n7;
            let d0_n16 = d0_n7 * n9;
            let d1_n16 = d1_n7 * n9;
            let n18: f64 = -n16;
            let d0_n18 = -d0_n16;
            let d1_n18 = -d1_n16;
            out.set_charge(0, lane, n16);
            out.set_capacitance(0, 0, lane, d0_n16);
            out.set_capacitance(0, 1, lane, d1_n16);
            out.set_charge(1, lane, n18);
            out.set_capacitance(1, 0, lane, d0_n18);
            out.set_capacitance(1, 1, lane, d1_n18);
            if !n16.is_finite() || !n18.is_finite() {
                support::invalidate_charge(out, lane);
            }
        }
    }
}
