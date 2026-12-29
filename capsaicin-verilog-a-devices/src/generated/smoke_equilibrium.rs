//! The device `smoke_equilibrium`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/equilibrium.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_equilibrium capsaicin-verilog-a/tests/fixtures/smoke/equilibrium.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_equilibrium.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_equilibrium` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its terminals are the 2 ports, then the internal nodes "idt#0".
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeEquilibrium {
    columns: SmokeEquilibriumColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_equilibrium`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeEquilibriumInstance {
    /// Parameter `k`, real.
    pub k: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_equilibrium`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeEquilibriumColumns {
    /// The values of parameter `k`, real.
    pub k: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeEquilibriumInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_equilibrium";
        support::check_names(
            module,
            overrides,
            &SmokeEquilibrium::PARAMETERS,
            &SmokeEquilibrium::NOT_OVERRIDABLE,
            &SmokeEquilibrium::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeEquilibrium::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "k")
            .map(|value| value.real(module, "k"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<f64>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_equilibrium";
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
        Ok(Self {
            k: p0,
            temperature,
            mfactor,
        })
    }
}

impl SmokeEquilibrium {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 3;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 3] = ["in", "out", "idt#0"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 2;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 1] = ["k"];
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
    pub fn new(columns: SmokeEquilibriumColumns) -> Result<Self, support::BindError> {
        let module = "smoke_equilibrium";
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
        for lane in 0..lanes {
            SmokeEquilibriumInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.k[lane]),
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
        instances: &[SmokeEquilibriumInstance],
    ) -> Result<Self, support::BindError> {
        let mut columns = SmokeEquilibriumColumns::default();
        for instance in instances {
            columns.k.push(instance.k);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeEquilibrium {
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
                "smoke_equilibrium",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.k[lane];
            let n3: f64 = v[1 * lanes + lane];
            let d1_n3 = 1.0;
            let n4: f64 = v[0 * lanes + lane];
            let d0_n4 = 1.0;
            let n5: f64 = n4 - n3;
            let d0_n5 = d0_n4;
            let d1_n5 = -d1_n3;
            let n6: f64 = n3 * n3;
            let d1_n6 = support::product_slope(n3, n3, d1_n3, d1_n3);
            let n7: f64 = n6 * n3;
            let d1_n7 = support::product_slope(n6, n3, d1_n6, d1_n3);
            let n8: f64 = n5 - n7;
            let d0_n8 = d0_n5;
            let d1_n8 = d1_n5 - d1_n7;
            let n9: f64 = n1 * n8;
            let d0_n9 = d0_n8 * n1;
            let d1_n9 = d1_n8 * n1;
            let n10: f64 = v[2 * lanes + lane];
            let d2_n10 = 1.0;
            let n11: f64 = n3 - n10;
            let d1_n11 = d1_n3;
            let d2_n11 = -d2_n10;
            let n12: f64 = self.columns.mfactor[lane];
            let n13: f64 = n12 * n11;
            let d1_n13 = d1_n11 * n12;
            let d2_n13 = d2_n11 * n12;
            let n14: f64 = -n9;
            let d0_n14 = -d0_n9;
            let d1_n14 = -d1_n9;
            let n15: f64 = 0.0;
            let n16: f64 = n14 + n15;
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_current(1, lane, n13 + gmin * n12 * n3);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, d1_n13 + gmin * n12);
            out.set_conductance(1, 2, lane, d2_n13);
            out.set_current(2, lane, n14);
            out.set_conductance(2, 0, lane, d0_n14);
            out.set_conductance(2, 1, lane, d1_n14);
            out.set_conductance(2, 2, lane, 0.0);
            if !n13.is_finite() || !n16.is_finite() {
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
                "smoke_equilibrium",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.k[lane];
            let n3: f64 = v[1 * lanes + lane];
            let d1_n3 = 1.0;
            let n4: f64 = v[0 * lanes + lane];
            let d0_n4 = 1.0;
            let n5: f64 = n4 - n3;
            let d0_n5 = d0_n4;
            let d1_n5 = -d1_n3;
            let n6: f64 = n3 * n3;
            let d1_n6 = support::product_slope(n3, n3, d1_n3, d1_n3);
            let n7: f64 = n6 * n3;
            let d1_n7 = support::product_slope(n6, n3, d1_n6, d1_n3);
            let n8: f64 = n5 - n7;
            let d0_n8 = d0_n5;
            let d1_n8 = d1_n5 - d1_n7;
            let n9: f64 = n1 * n8;
            let d0_n9 = d0_n8 * n1;
            let d1_n9 = d1_n8 * n1;
            let n10: f64 = v[2 * lanes + lane];
            let d2_n10 = 1.0;
            let n11: f64 = n3 - n10;
            let d1_n11 = d1_n3;
            let d2_n11 = -d2_n10;
            let n12: f64 = self.columns.mfactor[lane];
            let n13: f64 = n12 * n11;
            let d1_n13 = d1_n11 * n12;
            let d2_n13 = d2_n11 * n12;
            let n14: f64 = -n9;
            let d0_n14 = -d0_n9;
            let d1_n14 = -d1_n9;
            let n15: f64 = 0.0;
            let n16: f64 = n14 + n15;
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_current(1, lane, n13 + gmin * n12 * n3);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, d1_n13 + gmin * n12);
            out.set_conductance(1, 2, lane, d2_n13);
            out.set_current(2, lane, n14);
            out.set_conductance(2, 0, lane, d0_n14);
            out.set_conductance(2, 1, lane, d1_n14);
            out.set_conductance(2, 2, lane, 0.0);
            if !n13.is_finite() || !n16.is_finite() {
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
                "smoke_equilibrium",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n10: f64 = v[2 * lanes + lane];
            let d2_n10 = 1.0;
            out.set_charge(0, lane, 0.0);
            out.set_capacitance(0, 0, lane, 0.0);
            out.set_capacitance(0, 1, lane, 0.0);
            out.set_capacitance(0, 2, lane, 0.0);
            out.set_charge(1, lane, 0.0);
            out.set_capacitance(1, 0, lane, 0.0);
            out.set_capacitance(1, 1, lane, 0.0);
            out.set_capacitance(1, 2, lane, 0.0);
            out.set_charge(2, lane, n10);
            out.set_capacitance(2, 0, lane, 0.0);
            out.set_capacitance(2, 1, lane, 0.0);
            out.set_capacitance(2, 2, lane, d2_n10);
            out.set_integral(
                2,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: false,
                    held: false,
                    tolerance: None,
                },
            );
            if !n10.is_finite() {
                support::invalidate_charge(out, lane);
            }
        }
    }
}
