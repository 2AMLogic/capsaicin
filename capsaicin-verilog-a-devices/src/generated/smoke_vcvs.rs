//! The device `smoke_vcvs`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/potential.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_vcvs capsaicin-verilog-a/tests/fixtures/smoke/potential.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_vcvs.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_vcvs` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its last 1 terminals are the branch flows the circuit solves for: each is
/// connected to an unknown of its own, whose value is the flow.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeVcvs {
    columns: SmokeVcvsColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_vcvs`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeVcvsInstance {
    /// Parameter `gain`, real.
    pub gain: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_vcvs`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeVcvsColumns {
    /// The values of parameter `gain`, real.
    pub gain: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeVcvsInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_vcvs";
        support::check_names(
            module,
            overrides,
            &SmokeVcvs::PARAMETERS,
            &SmokeVcvs::NOT_OVERRIDABLE,
            &SmokeVcvs::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeVcvs::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "gain")
            .map(|value| value.real(module, "gain"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<f64>,
    ) -> Result<Self, support::BindError> {
        let module = "smoke_vcvs";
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
            None => 2.0,
        };
        if !p0.is_finite() {
            return Err(support::BindError::not_finite(module, "gain"));
        }
        Ok(Self {
            gain: p0,
            temperature,
            mfactor,
        })
    }
}

impl SmokeVcvs {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 5;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 5] = ["p", "n", "cp", "cn", "flow(p, n)"];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 4;
    /// The number of trailing terminals that are branch flows, in amperes.
    pub const FLOWS: usize = 1;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 1] = ["gain"];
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
    pub fn new(columns: SmokeVcvsColumns) -> Result<Self, support::BindError> {
        let module = "smoke_vcvs";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.gain.len() != lanes {
            return Err(support::BindError::length(
                module,
                "gain",
                lanes,
                columns.gain.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeVcvsInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.gain[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeVcvsInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeVcvsColumns::default();
        for instance in instances {
            columns.gain.push(instance.gain);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeVcvs {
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

    #[allow(unused_variables)]
    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if lanes > self.lanes() {
            panic!(
                "{}: {lanes} instances, {} lanes bound",
                "smoke_vcvs",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: f64 = self.columns.gain[lane];
            let n2: f64 = v[0 * lanes + lane] - v[1 * lanes + lane];
            let d0_n2 = 1.0;
            let d1_n2 = -1.0;
            let n3: f64 = v[2 * lanes + lane] - v[3 * lanes + lane];
            let d2_n3 = 1.0;
            let d3_n3 = -1.0;
            let n4: f64 = n1 * n3;
            let d2_n4 = d2_n3 * n1;
            let d3_n4 = d3_n3 * n1;
            let n5: f64 = v[4 * lanes + lane];
            let d4_n5 = 1.0;
            let n6: f64 = n2 - n4;
            let d0_n6 = d0_n2;
            let d1_n6 = d1_n2;
            let d2_n6 = -d2_n4;
            let d3_n6 = -d3_n4;
            let n7: f64 = self.columns.mfactor[lane];
            let n8: f64 = n7 * n5;
            let d4_n8 = d4_n5 * n7;
            let n9: f64 = -n8;
            let d4_n9 = -d4_n8;
            out.set_current(0, lane, n8);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_conductance(0, 4, lane, d4_n8);
            out.set_current(1, lane, n9);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_conductance(1, 4, lane, d4_n9);
            out.set_current(2, lane, 0.0);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, 0.0);
            out.set_conductance(2, 3, lane, 0.0);
            out.set_conductance(2, 4, lane, 0.0);
            out.set_current(3, lane, 0.0);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, 0.0);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_current(4, lane, n6);
            out.set_conductance(4, 0, lane, d0_n6);
            out.set_conductance(4, 1, lane, d1_n6);
            out.set_conductance(4, 2, lane, d2_n6);
            out.set_conductance(4, 3, lane, d3_n6);
            out.set_conductance(4, 4, lane, 0.0);
            if !n4.is_finite() {
                support::invalidate_lane(out, lane);
            }
        }
    }
}
