//! The device `smoke_diode`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/diode.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_diode capsaicin-verilog-a/tests/fixtures/smoke/diode.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_diode.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_diode` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeDiode {
    columns: SmokeDiodeColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_diode`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeDiodeInstance {
    /// Parameter `is`, real.
    pub is: f64,
    /// Parameter `n`, real.
    pub n: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_diode`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeDiodeColumns {
    /// The values of parameter `is`, real.
    pub is: Vec<f64>,
    /// The values of parameter `n`, real.
    pub n: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeDiodeInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_diode";
        support::check_names(
            module,
            overrides,
            &SmokeDiode::PARAMETERS,
            &SmokeDiode::NOT_OVERRIDABLE,
            &SmokeDiode::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeDiode::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "is")
            .map(|value| value.real(module, "is"))
            .transpose()?;
        let p1 = support::override_of(overrides, "n")
            .map(|value| value.real(module, "n"))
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
        let module = "smoke_diode";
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
            None => 1e-14,
        };
        if !p0.is_finite() {
            return Err(support::BindError::not_finite(module, "is"));
        }
        let value = p0;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "is"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "is", p0.into()));
        }
        let p1: f64 = match p1 {
            Some(value) => value,
            None => 1.0,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "n"));
        }
        let value = p1;
        let mut allowed = false;
        let excluded = false;
        let low: f64 = 0.0;
        let high: f64 = f64::INFINITY;
        if low >= high || low.is_nan() || high.is_nan() {
            return Err(support::BindError::invalid_range(module, "n"));
        }
        if low < value && value < high {
            allowed = true;
        }
        if !(allowed && !excluded) {
            return Err(support::BindError::out_of_range(module, "n", p1.into()));
        }
        Ok(Self {
            is: p0,
            n: p1,
            temperature,
            mfactor,
        })
    }
}

impl SmokeDiode {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 2;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 2] = ["a", "c"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 2;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 2] = ["is", "n"];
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
    pub fn new(columns: SmokeDiodeColumns) -> Result<Self, support::BindError> {
        let module = "smoke_diode";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.is.len() != lanes {
            return Err(support::BindError::length(
                module,
                "is",
                lanes,
                columns.is.len(),
            ));
        }
        if columns.n.len() != lanes {
            return Err(support::BindError::length(
                module,
                "n",
                lanes,
                columns.n.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeDiodeInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.is[lane]),
                Some(columns.n[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeDiodeInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeDiodeColumns::default();
        for instance in instances {
            columns.is.push(instance.is);
            columns.n.push(instance.n);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeDiode {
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
                "smoke_diode",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n0: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n0 = 1.0;
            let d1_n0 = -1.0;
            let n2: f64 = self.columns.is[lane];
            let n5: f64 = self.columns.n[lane];
            let n9: f64 = self.columns.temperature[lane];
            let n10: f64 = self.constants.boltzmann * n9 / self.constants.charge;
            let n11: f64 = n5 * n10;
            let n12: f64 = n0 / n11;
            let d0_n12 = support::over(d0_n0, n11);
            let d1_n12 = support::over(d1_n0, n11);
            let n13: f64 = n12.exp();
            let d0_n13 = support::term(d0_n12, n13);
            let d1_n13 = support::term(d1_n12, n13);
            let n14: f64 = 1.0;
            let n15: f64 = n13 - n14;
            let d0_n15 = d0_n13;
            let d1_n15 = d1_n13;
            let n16: f64 = n2 * n15;
            let d0_n16 = d0_n15 * n2;
            let d1_n16 = d1_n15 * n2;
            let n17: f64 = self.columns.mfactor[lane];
            let n18: f64 = n17 * n16;
            let d0_n18 = d0_n16 * n17;
            let d1_n18 = d1_n16 * n17;
            let n19: f64 = -n18;
            let d0_n19 = -d0_n18;
            let d1_n19 = -d1_n18;
            out.set_current(0, lane, n18 + gmin * n17 * n0);
            out.set_conductance(0, 0, lane, d0_n18 + gmin * n17);
            out.set_conductance(0, 1, lane, d1_n18 - gmin * n17);
            out.set_current(1, lane, n19 - gmin * n17 * n0);
            out.set_conductance(1, 0, lane, d0_n19 - gmin * n17);
            out.set_conductance(1, 1, lane, d1_n19 + gmin * n17);
            if !n18.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }
}
