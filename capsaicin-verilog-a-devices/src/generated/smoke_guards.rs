//! The device `smoke_guards`, generated from `capsaicin-verilog-a/tests/fixtures/smoke/guards.va` by the `emit` example of
//! `capsaicin-verilog-a`. Do not edit it: `tests/generated.rs` of this crate
//! regenerates the file and fails on a difference. From the repository root:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- --module smoke_guards capsaicin-verilog-a/tests/fixtures/smoke/guards.va \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_guards.rs
//! ```
#![allow(clippy::all)]

use crate::support;
use capsaicin::newton::{Block, Linearized};

/// The device `smoke_guards` as a block: one lane per instance, with the parameters
/// and the temperature of each bound per instance in `columns`.
/// Its terminals are the 6 ports, then the internal nodes "idt#0", "idt#1", "idt#2", "idt#3", "idt#4", "idt#5", "idt#6".
/// Its last 3 terminals are the branch flows the circuit solves for: each is
/// connected to an unknown of its own, whose value is the flow.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeGuards {
    columns: SmokeGuardsColumns,
    /// The `k` and `q` of `$vt` (LRM 9.15). The default is the LRM's selection,
    /// NIST 1998 (Annex D.2); the pinned oracle agrees with `CODATA_2014`.
    pub constants: support::Constants,
    /// The simulation parameters `$simparam` reads (LRM 9.15), by name; none until
    /// the circuit supplies them. A call naming one that is absent takes its fallback,
    /// or marks the lane invalid when it writes none.
    pub simparams: Vec<support::Simparam>,
}

/// One instance of `smoke_guards`: the value of each parameter it takes, and its
/// temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeGuardsInstance {
    /// Parameter `on`, integer.
    pub on: i32,
    /// Parameter `eps`, real.
    pub eps: f64,
    /// `$temperature`, in kelvin.
    pub temperature: f64,
    /// `$mfactor`, the multiplier of the instance (LRM 9.18): 1.0 for one.
    pub mfactor: f64,
}

/// The per-instance columns of a block of `smoke_guards`: one entry per lane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmokeGuardsColumns {
    /// The values of parameter `on`, integer.
    pub on: Vec<i32>,
    /// The values of parameter `eps`, real.
    pub eps: Vec<f64>,
    /// `$temperature` of each lane, in kelvin.
    pub temperature: Vec<f64>,
    /// `$mfactor` of each lane, the multiplier of the instance.
    pub mfactor: Vec<f64>,
}

impl SmokeGuardsInstance {
    /// The instance at `temperature`, in kelvin, with `overrides` giving the
    /// value of a parameter by name; a parameter none of them names keeps its
    /// default. Each default is evaluated with the parameters declared before it
    /// (LRM 3.4), and every value is checked against the ranges of its parameter
    /// (LRM 3.4.2) and for finiteness, so no invalid value reaches `evaluate`.
    pub fn bind(
        temperature: f64,
        overrides: &[(&str, support::Argument)],
    ) -> Result<Self, support::BindError> {
        let module = "smoke_guards";
        support::check_names(
            module,
            overrides,
            &SmokeGuards::PARAMETERS,
            &SmokeGuards::NOT_OVERRIDABLE,
            &SmokeGuards::MULTIPLIER_NAMES,
        )?;
        let mfactor = support::multiplier(module, overrides, &SmokeGuards::MULTIPLIER_NAMES)?;
        let p0 = support::override_of(overrides, "on")
            .map(|value| value.integer(module, "on"))
            .transpose()?;
        let p1 = support::override_of(overrides, "eps")
            .map(|value| value.real(module, "eps"))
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
        let module = "smoke_guards";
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
            None => 1e-9,
        };
        if !p1.is_finite() {
            return Err(support::BindError::not_finite(module, "eps"));
        }
        Ok(Self {
            on: p0,
            eps: p1,
            temperature,
            mfactor,
        })
    }
}

impl SmokeGuards {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 16;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 16] = [
        "ctl",
        "rst",
        "chain",
        "off",
        "tol",
        "rel",
        "idt#0",
        "idt#1",
        "idt#2",
        "idt#3",
        "idt#4",
        "idt#5",
        "idt#6",
        "flow(chain)",
        "flow(tol)",
        "flow(rel)",
    ];
    /// The number of leading terminals that are ports, which other devices
    /// connect to. The rest are internal nodes: the circuit solves for their
    /// potentials, and no other device connects to them.
    pub const PORTS: usize = 6;
    /// The number of trailing terminals that are branch flows, in amperes.
    pub const FLOWS: usize = 3;
    /// The parameters an instance binds by name, in the order the module declares them.
    pub const PARAMETERS: [&'static str; 2] = ["on", "eps"];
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
    pub fn new(columns: SmokeGuardsColumns) -> Result<Self, support::BindError> {
        let module = "smoke_guards";
        let lanes = columns.temperature.len();
        if columns.mfactor.len() != lanes {
            return Err(support::BindError::length(
                module,
                "$mfactor",
                lanes,
                columns.mfactor.len(),
            ));
        }
        if columns.on.len() != lanes {
            return Err(support::BindError::length(
                module,
                "on",
                lanes,
                columns.on.len(),
            ));
        }
        if columns.eps.len() != lanes {
            return Err(support::BindError::length(
                module,
                "eps",
                lanes,
                columns.eps.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeGuardsInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.on[lane]),
                Some(columns.eps[lane]),
            )?;
        }
        Ok(Self {
            columns,
            constants: support::Constants::default(),
            simparams: Vec::new(),
        })
    }

    /// A block with one lane per instance, bound by the values of each.
    pub fn from_instances(instances: &[SmokeGuardsInstance]) -> Result<Self, support::BindError> {
        let mut columns = SmokeGuardsColumns::default();
        for instance in instances {
            columns.on.push(instance.on);
            columns.eps.push(instance.eps);
            columns.temperature.push(instance.temperature);
            columns.mfactor.push(instance.mfactor);
        }
        Self::new(columns)
    }
}

impl Block for SmokeGuards {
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

    /// The instances carry a charge, which `evaluate_charge` writes.
    fn has_charge(&self) -> bool {
        true
    }

    #[allow(unused_variables)]
    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        let lanes = out.lanes();
        if lanes > self.lanes() {
            panic!(
                "{}: {lanes} instances, {} lanes bound",
                "smoke_guards",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: i32 = self.columns.on[lane];
            let n4: f64 = v[2 * lanes + lane];
            let d2_n4 = 1.0;
            let n5: f64 = 0.0;
            let n6: f64 = 0.0;
            let n7: f64 = 1.0;
            let n8: f64 = v[6 * lanes + lane];
            let d6_n8 = 1.0;
            let n9: f64 = v[7 * lanes + lane];
            let d7_n9 = 1.0;
            let n10: f64 = v[3 * lanes + lane];
            let d3_n10 = 1.0;
            let n11: f64 = self.columns.mfactor[lane];
            let n12: f64 = n11 * n10;
            let d3_n12 = d3_n10 * n11;
            let n13: i32 = 0;
            let n14: i32 = i32::from(n1 != n13);
            let n15: f64 = 0.0;
            let n16: f64 = 1.0;
            let n17: f64 = 1.0;
            let n18: f64 = n10 - n17;
            let n19: f64 = n18.sqrt();
            let bad_n19 = support::Domain::Nonnegative.excludes(f64::from(n18), 0.0);
            let n20: f64 = v[8 * lanes + lane];
            let d8_n20 = 1.0;
            let n21: f64 = n11 * n20;
            let d8_n21 = d8_n20 * n11;
            let n23: f64 = n12 + n21;
            let d3_n23 = d3_n12;
            let d8_n23 = d8_n21;
            let n27: f64 = support::choose(n14 == 0, n23, n12);
            let d3_n27 = support::choose(n14 == 0, d3_n23, d3_n12);
            let d8_n27 = support::choose(n14 == 0, d8_n23, 0.0);
            let n29: f64 = v[4 * lanes + lane];
            let d4_n29 = 1.0;
            let n30: f64 = 0.0;
            let n31: f64 = 1.0;
            let n32: i32 = 0;
            let n33: f64 = f64::from(n32);
            let n34: f64 = v[9 * lanes + lane];
            let d9_n34 = 1.0;
            let n35: f64 = 0.0;
            let n36: f64 = 0.0;
            let n37: i32 = 0;
            let n38: f64 = f64::from(n37);
            let n42: f64 = v[10 * lanes + lane];
            let d10_n42 = 1.0;
            let n43: f64 = n34 + n42;
            let d9_n43 = d9_n34;
            let d10_n43 = d10_n42;
            let n44: f64 = 0.0;
            let n45: f64 = 0.0;
            let n46: i32 = 0;
            let n47: f64 = f64::from(n46);
            let n50: f64 = v[0 * lanes + lane];
            let d0_n50 = 1.0;
            let n54: f64 = v[11 * lanes + lane];
            let d11_n54 = 1.0;
            let n55: f64 = n43 + n54;
            let d9_n55 = d9_n43;
            let d10_n55 = d10_n43;
            let d11_n55 = d11_n54;
            let n56: f64 = v[5 * lanes + lane];
            let d5_n56 = 1.0;
            let n57: f64 = 0.0;
            let n58: f64 = v[1 * lanes + lane];
            let n59: f64 = 0.5;
            let n60: i32 = i32::from(n58 > n59);
            let n61: f64 = f64::from(n60);
            let n62: f64 = v[12 * lanes + lane];
            let d12_n62 = 1.0;
            let n63: f64 = v[13 * lanes + lane];
            let d13_n63 = 1.0;
            let n64: f64 = n4 - n9;
            let d2_n64 = d2_n4;
            let d7_n64 = -d7_n9;
            let n65: f64 = n11 * n63;
            let d13_n65 = d13_n63 * n11;
            let n66: f64 = v[14 * lanes + lane];
            let d14_n66 = 1.0;
            let n67: f64 = n29 - n55;
            let d4_n67 = d4_n29;
            let d9_n67 = -d9_n55;
            let d10_n67 = -d10_n55;
            let d11_n67 = -d11_n55;
            let n68: f64 = n11 * n66;
            let d14_n68 = d14_n66 * n11;
            let n69: f64 = v[15 * lanes + lane];
            let d15_n69 = 1.0;
            let n70: f64 = n56 - n62;
            let d5_n70 = d5_n56;
            let d12_n70 = -d12_n62;
            let n71: f64 = n11 * n69;
            let d15_n71 = d15_n69 * n11;
            let n72: f64 = -n6;
            let n73: f64 = n8 - n7;
            let d6_n73 = d6_n8;
            let n74: i32 = 0;
            let n75: f64 = support::choose(n74 == 0, n72, n73);
            let d6_n75 = support::choose(n74 == 0, 0.0, d6_n73);
            let n76: f64 = 0.0;
            let n77: f64 = n75 + n76;
            let n78: f64 = -n5;
            let n79: f64 = n9 - n8;
            let d6_n79 = -d6_n8;
            let d7_n79 = d7_n9;
            let n80: i32 = 0;
            let n81: f64 = support::choose(n80 == 0, n78, n79);
            let d6_n81 = support::choose(n80 == 0, 0.0, d6_n79);
            let d7_n81 = support::choose(n80 == 0, 0.0, d7_n79);
            let n82: f64 = 0.0;
            let n83: f64 = n81 + n82;
            let n84: f64 = -n15;
            let n85: f64 = n20 - n16;
            let d8_n85 = d8_n20;
            let n86: i32 = 0;
            let n87: f64 = 0.0;
            let n88: i32 = i32::from(n19 != n87);
            let bad_n88 = bad_n19;
            let n89: i32 = 1;
            let n90: i32 = support::choose_i32(n86 == 0, n88, n89);
            let bad_n90 = if n86 != 0 { bad_n88 } else { false };
            let n91: f64 = support::choose(n90 == 0, n85, n84);
            let bad_n91 = bad_n90;
            let d8_n91 = support::choose(n90 == 0, d8_n85, 0.0);
            let n92: f64 = 0.0;
            let n93: f64 = n91 + n92;
            let bad_n93 = bad_n91;
            let n94: f64 = support::choose(n14 == 0, n93, n20);
            let bad_n94 = if n14 != 0 { bad_n93 } else { false };
            let n95: f64 = -n30;
            let n96: f64 = n34 - n31;
            let d9_n96 = d9_n34;
            let n97: i32 = 0;
            let n98: f64 = 0.0;
            let n99: i32 = i32::from(n33 != n98);
            let n100: i32 = 1;
            let n101: i32 = support::choose_i32(n97 == 0, n99, n100);
            let n102: f64 = support::choose(n101 == 0, n96, n95);
            let d9_n102 = support::choose(n101 == 0, d9_n96, 0.0);
            let n103: f64 = 0.0;
            let n104: f64 = n102 + n103;
            let n105: f64 = -n35;
            let n106: f64 = n42 - n36;
            let d10_n106 = d10_n42;
            let n107: i32 = 0;
            let n108: f64 = 0.0;
            let n109: i32 = i32::from(n38 != n108);
            let n110: i32 = 1;
            let n111: i32 = support::choose_i32(n107 == 0, n109, n110);
            let n112: f64 = support::choose(n111 == 0, n106, n105);
            let d10_n112 = support::choose(n111 == 0, d10_n106, 0.0);
            let n113: f64 = 0.0;
            let n114: f64 = n112 + n113;
            let n115: f64 = -n44;
            let n116: f64 = n54 - n45;
            let d11_n116 = d11_n54;
            let n117: i32 = 0;
            let n118: f64 = 0.0;
            let n119: i32 = i32::from(n47 != n118);
            let n120: i32 = 1;
            let n121: i32 = support::choose_i32(n117 == 0, n119, n120);
            let n122: f64 = support::choose(n121 == 0, n116, n115);
            let d11_n122 = support::choose(n121 == 0, d11_n116, 0.0);
            let n123: f64 = 0.0;
            let n124: f64 = n122 + n123;
            let n125: f64 = -n57;
            let n126: f64 = n62 - n50;
            let d0_n126 = -d0_n50;
            let d12_n126 = d12_n62;
            let n127: i32 = 0;
            let n128: f64 = 0.0;
            let n129: i32 = i32::from(n61 != n128);
            let n130: i32 = 1;
            let n131: i32 = support::choose_i32(n127 == 0, n129, n130);
            let n132: f64 = support::choose(n131 == 0, n126, n125);
            let d0_n132 = support::choose(n131 == 0, d0_n126, 0.0);
            let d12_n132 = support::choose(n131 == 0, d12_n126, 0.0);
            let n133: f64 = 0.0;
            let n134: f64 = n132 + n133;
            let n138: f64 = support::choose(n14 == 0, n91, n20);
            let bad_n138 = if n14 != 0 { bad_n91 } else { false };
            let d8_n138 = support::choose(n14 == 0, d8_n91, d8_n20);
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_conductance(0, 4, lane, 0.0);
            out.set_conductance(0, 5, lane, 0.0);
            out.set_conductance(0, 6, lane, 0.0);
            out.set_conductance(0, 7, lane, 0.0);
            out.set_conductance(0, 8, lane, 0.0);
            out.set_conductance(0, 9, lane, 0.0);
            out.set_conductance(0, 10, lane, 0.0);
            out.set_conductance(0, 11, lane, 0.0);
            out.set_conductance(0, 12, lane, 0.0);
            out.set_conductance(0, 13, lane, 0.0);
            out.set_conductance(0, 14, lane, 0.0);
            out.set_conductance(0, 15, lane, 0.0);
            out.set_current(1, lane, 0.0);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_conductance(1, 4, lane, 0.0);
            out.set_conductance(1, 5, lane, 0.0);
            out.set_conductance(1, 6, lane, 0.0);
            out.set_conductance(1, 7, lane, 0.0);
            out.set_conductance(1, 8, lane, 0.0);
            out.set_conductance(1, 9, lane, 0.0);
            out.set_conductance(1, 10, lane, 0.0);
            out.set_conductance(1, 11, lane, 0.0);
            out.set_conductance(1, 12, lane, 0.0);
            out.set_conductance(1, 13, lane, 0.0);
            out.set_conductance(1, 14, lane, 0.0);
            out.set_conductance(1, 15, lane, 0.0);
            out.set_current(2, lane, n65);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, 0.0);
            out.set_conductance(2, 3, lane, 0.0);
            out.set_conductance(2, 4, lane, 0.0);
            out.set_conductance(2, 5, lane, 0.0);
            out.set_conductance(2, 6, lane, 0.0);
            out.set_conductance(2, 7, lane, 0.0);
            out.set_conductance(2, 8, lane, 0.0);
            out.set_conductance(2, 9, lane, 0.0);
            out.set_conductance(2, 10, lane, 0.0);
            out.set_conductance(2, 11, lane, 0.0);
            out.set_conductance(2, 12, lane, 0.0);
            out.set_conductance(2, 13, lane, d13_n65);
            out.set_conductance(2, 14, lane, 0.0);
            out.set_conductance(2, 15, lane, 0.0);
            out.set_current(3, lane, n27 + gmin * n11 * n10);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n27 + gmin * n11);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_conductance(3, 5, lane, 0.0);
            out.set_conductance(3, 6, lane, 0.0);
            out.set_conductance(3, 7, lane, 0.0);
            out.set_conductance(3, 8, lane, d8_n27);
            out.set_conductance(3, 9, lane, 0.0);
            out.set_conductance(3, 10, lane, 0.0);
            out.set_conductance(3, 11, lane, 0.0);
            out.set_conductance(3, 12, lane, 0.0);
            out.set_conductance(3, 13, lane, 0.0);
            out.set_conductance(3, 14, lane, 0.0);
            out.set_conductance(3, 15, lane, 0.0);
            out.set_current(4, lane, n68);
            out.set_conductance(4, 0, lane, 0.0);
            out.set_conductance(4, 1, lane, 0.0);
            out.set_conductance(4, 2, lane, 0.0);
            out.set_conductance(4, 3, lane, 0.0);
            out.set_conductance(4, 4, lane, 0.0);
            out.set_conductance(4, 5, lane, 0.0);
            out.set_conductance(4, 6, lane, 0.0);
            out.set_conductance(4, 7, lane, 0.0);
            out.set_conductance(4, 8, lane, 0.0);
            out.set_conductance(4, 9, lane, 0.0);
            out.set_conductance(4, 10, lane, 0.0);
            out.set_conductance(4, 11, lane, 0.0);
            out.set_conductance(4, 12, lane, 0.0);
            out.set_conductance(4, 13, lane, 0.0);
            out.set_conductance(4, 14, lane, d14_n68);
            out.set_conductance(4, 15, lane, 0.0);
            out.set_current(5, lane, n71);
            out.set_conductance(5, 0, lane, 0.0);
            out.set_conductance(5, 1, lane, 0.0);
            out.set_conductance(5, 2, lane, 0.0);
            out.set_conductance(5, 3, lane, 0.0);
            out.set_conductance(5, 4, lane, 0.0);
            out.set_conductance(5, 5, lane, 0.0);
            out.set_conductance(5, 6, lane, 0.0);
            out.set_conductance(5, 7, lane, 0.0);
            out.set_conductance(5, 8, lane, 0.0);
            out.set_conductance(5, 9, lane, 0.0);
            out.set_conductance(5, 10, lane, 0.0);
            out.set_conductance(5, 11, lane, 0.0);
            out.set_conductance(5, 12, lane, 0.0);
            out.set_conductance(5, 13, lane, 0.0);
            out.set_conductance(5, 14, lane, 0.0);
            out.set_conductance(5, 15, lane, d15_n71);
            out.set_current(6, lane, n75);
            out.set_conductance(6, 0, lane, 0.0);
            out.set_conductance(6, 1, lane, 0.0);
            out.set_conductance(6, 2, lane, 0.0);
            out.set_conductance(6, 3, lane, 0.0);
            out.set_conductance(6, 4, lane, 0.0);
            out.set_conductance(6, 5, lane, 0.0);
            out.set_conductance(6, 6, lane, d6_n75);
            out.set_conductance(6, 7, lane, 0.0);
            out.set_conductance(6, 8, lane, 0.0);
            out.set_conductance(6, 9, lane, 0.0);
            out.set_conductance(6, 10, lane, 0.0);
            out.set_conductance(6, 11, lane, 0.0);
            out.set_conductance(6, 12, lane, 0.0);
            out.set_conductance(6, 13, lane, 0.0);
            out.set_conductance(6, 14, lane, 0.0);
            out.set_conductance(6, 15, lane, 0.0);
            out.set_current(7, lane, n81);
            out.set_conductance(7, 0, lane, 0.0);
            out.set_conductance(7, 1, lane, 0.0);
            out.set_conductance(7, 2, lane, 0.0);
            out.set_conductance(7, 3, lane, 0.0);
            out.set_conductance(7, 4, lane, 0.0);
            out.set_conductance(7, 5, lane, 0.0);
            out.set_conductance(7, 6, lane, d6_n81);
            out.set_conductance(7, 7, lane, d7_n81);
            out.set_conductance(7, 8, lane, 0.0);
            out.set_conductance(7, 9, lane, 0.0);
            out.set_conductance(7, 10, lane, 0.0);
            out.set_conductance(7, 11, lane, 0.0);
            out.set_conductance(7, 12, lane, 0.0);
            out.set_conductance(7, 13, lane, 0.0);
            out.set_conductance(7, 14, lane, 0.0);
            out.set_conductance(7, 15, lane, 0.0);
            out.set_current(8, lane, n138);
            out.set_conductance(8, 0, lane, 0.0);
            out.set_conductance(8, 1, lane, 0.0);
            out.set_conductance(8, 2, lane, 0.0);
            out.set_conductance(8, 3, lane, 0.0);
            out.set_conductance(8, 4, lane, 0.0);
            out.set_conductance(8, 5, lane, 0.0);
            out.set_conductance(8, 6, lane, 0.0);
            out.set_conductance(8, 7, lane, 0.0);
            out.set_conductance(8, 8, lane, d8_n138);
            out.set_conductance(8, 9, lane, 0.0);
            out.set_conductance(8, 10, lane, 0.0);
            out.set_conductance(8, 11, lane, 0.0);
            out.set_conductance(8, 12, lane, 0.0);
            out.set_conductance(8, 13, lane, 0.0);
            out.set_conductance(8, 14, lane, 0.0);
            out.set_conductance(8, 15, lane, 0.0);
            out.set_current(9, lane, n102);
            out.set_conductance(9, 0, lane, 0.0);
            out.set_conductance(9, 1, lane, 0.0);
            out.set_conductance(9, 2, lane, 0.0);
            out.set_conductance(9, 3, lane, 0.0);
            out.set_conductance(9, 4, lane, 0.0);
            out.set_conductance(9, 5, lane, 0.0);
            out.set_conductance(9, 6, lane, 0.0);
            out.set_conductance(9, 7, lane, 0.0);
            out.set_conductance(9, 8, lane, 0.0);
            out.set_conductance(9, 9, lane, d9_n102);
            out.set_conductance(9, 10, lane, 0.0);
            out.set_conductance(9, 11, lane, 0.0);
            out.set_conductance(9, 12, lane, 0.0);
            out.set_conductance(9, 13, lane, 0.0);
            out.set_conductance(9, 14, lane, 0.0);
            out.set_conductance(9, 15, lane, 0.0);
            out.set_current(10, lane, n112);
            out.set_conductance(10, 0, lane, 0.0);
            out.set_conductance(10, 1, lane, 0.0);
            out.set_conductance(10, 2, lane, 0.0);
            out.set_conductance(10, 3, lane, 0.0);
            out.set_conductance(10, 4, lane, 0.0);
            out.set_conductance(10, 5, lane, 0.0);
            out.set_conductance(10, 6, lane, 0.0);
            out.set_conductance(10, 7, lane, 0.0);
            out.set_conductance(10, 8, lane, 0.0);
            out.set_conductance(10, 9, lane, 0.0);
            out.set_conductance(10, 10, lane, d10_n112);
            out.set_conductance(10, 11, lane, 0.0);
            out.set_conductance(10, 12, lane, 0.0);
            out.set_conductance(10, 13, lane, 0.0);
            out.set_conductance(10, 14, lane, 0.0);
            out.set_conductance(10, 15, lane, 0.0);
            out.set_current(11, lane, n122);
            out.set_conductance(11, 0, lane, 0.0);
            out.set_conductance(11, 1, lane, 0.0);
            out.set_conductance(11, 2, lane, 0.0);
            out.set_conductance(11, 3, lane, 0.0);
            out.set_conductance(11, 4, lane, 0.0);
            out.set_conductance(11, 5, lane, 0.0);
            out.set_conductance(11, 6, lane, 0.0);
            out.set_conductance(11, 7, lane, 0.0);
            out.set_conductance(11, 8, lane, 0.0);
            out.set_conductance(11, 9, lane, 0.0);
            out.set_conductance(11, 10, lane, 0.0);
            out.set_conductance(11, 11, lane, d11_n122);
            out.set_conductance(11, 12, lane, 0.0);
            out.set_conductance(11, 13, lane, 0.0);
            out.set_conductance(11, 14, lane, 0.0);
            out.set_conductance(11, 15, lane, 0.0);
            out.set_current(12, lane, n132);
            out.set_conductance(12, 0, lane, d0_n132);
            out.set_conductance(12, 1, lane, 0.0);
            out.set_conductance(12, 2, lane, 0.0);
            out.set_conductance(12, 3, lane, 0.0);
            out.set_conductance(12, 4, lane, 0.0);
            out.set_conductance(12, 5, lane, 0.0);
            out.set_conductance(12, 6, lane, 0.0);
            out.set_conductance(12, 7, lane, 0.0);
            out.set_conductance(12, 8, lane, 0.0);
            out.set_conductance(12, 9, lane, 0.0);
            out.set_conductance(12, 10, lane, 0.0);
            out.set_conductance(12, 11, lane, 0.0);
            out.set_conductance(12, 12, lane, d12_n132);
            out.set_conductance(12, 13, lane, 0.0);
            out.set_conductance(12, 14, lane, 0.0);
            out.set_conductance(12, 15, lane, 0.0);
            out.set_current(13, lane, n64);
            out.set_conductance(13, 0, lane, 0.0);
            out.set_conductance(13, 1, lane, 0.0);
            out.set_conductance(13, 2, lane, d2_n64);
            out.set_conductance(13, 3, lane, 0.0);
            out.set_conductance(13, 4, lane, 0.0);
            out.set_conductance(13, 5, lane, 0.0);
            out.set_conductance(13, 6, lane, 0.0);
            out.set_conductance(13, 7, lane, d7_n64);
            out.set_conductance(13, 8, lane, 0.0);
            out.set_conductance(13, 9, lane, 0.0);
            out.set_conductance(13, 10, lane, 0.0);
            out.set_conductance(13, 11, lane, 0.0);
            out.set_conductance(13, 12, lane, 0.0);
            out.set_conductance(13, 13, lane, 0.0);
            out.set_conductance(13, 14, lane, 0.0);
            out.set_conductance(13, 15, lane, 0.0);
            out.set_current(14, lane, n67);
            out.set_conductance(14, 0, lane, 0.0);
            out.set_conductance(14, 1, lane, 0.0);
            out.set_conductance(14, 2, lane, 0.0);
            out.set_conductance(14, 3, lane, 0.0);
            out.set_conductance(14, 4, lane, d4_n67);
            out.set_conductance(14, 5, lane, 0.0);
            out.set_conductance(14, 6, lane, 0.0);
            out.set_conductance(14, 7, lane, 0.0);
            out.set_conductance(14, 8, lane, 0.0);
            out.set_conductance(14, 9, lane, d9_n67);
            out.set_conductance(14, 10, lane, d10_n67);
            out.set_conductance(14, 11, lane, d11_n67);
            out.set_conductance(14, 12, lane, 0.0);
            out.set_conductance(14, 13, lane, 0.0);
            out.set_conductance(14, 14, lane, 0.0);
            out.set_conductance(14, 15, lane, 0.0);
            out.set_current(15, lane, n70);
            out.set_conductance(15, 0, lane, 0.0);
            out.set_conductance(15, 1, lane, 0.0);
            out.set_conductance(15, 2, lane, 0.0);
            out.set_conductance(15, 3, lane, 0.0);
            out.set_conductance(15, 4, lane, 0.0);
            out.set_conductance(15, 5, lane, d5_n70);
            out.set_conductance(15, 6, lane, 0.0);
            out.set_conductance(15, 7, lane, 0.0);
            out.set_conductance(15, 8, lane, 0.0);
            out.set_conductance(15, 9, lane, 0.0);
            out.set_conductance(15, 10, lane, 0.0);
            out.set_conductance(15, 11, lane, 0.0);
            out.set_conductance(15, 12, lane, d12_n70);
            out.set_conductance(15, 13, lane, 0.0);
            out.set_conductance(15, 14, lane, 0.0);
            out.set_conductance(15, 15, lane, 0.0);
            if !n104.is_finite()
                || !n114.is_finite()
                || !n12.is_finite()
                || !n124.is_finite()
                || !n134.is_finite()
                || !n55.is_finite()
                || !n62.is_finite()
                || !n77.is_finite()
                || !n83.is_finite()
                || !n9.is_finite()
                || !n94.is_finite()
                || bad_n138
                || bad_n94
                || n14 != 0 && !n23.is_finite()
            {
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
                "smoke_guards",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: i32 = self.columns.on[lane];
            let n4: f64 = v[2 * lanes + lane];
            let d2_n4 = 1.0;
            let n5: f64 = 0.0;
            let n6: f64 = 0.0;
            let n7: f64 = 1.0;
            let n8: f64 = v[6 * lanes + lane];
            let d6_n8 = 1.0;
            let n9: f64 = v[7 * lanes + lane];
            let d7_n9 = 1.0;
            let n10: f64 = v[3 * lanes + lane];
            let d3_n10 = 1.0;
            let n11: f64 = self.columns.mfactor[lane];
            let n12: f64 = n11 * n10;
            let d3_n12 = d3_n10 * n11;
            let n13: i32 = 0;
            let n14: i32 = i32::from(n1 != n13);
            let n15: f64 = 0.0;
            let n16: f64 = 1.0;
            let n17: f64 = 1.0;
            let n18: f64 = n10 - n17;
            let n19: f64 = n18.sqrt();
            let bad_n19 = support::Domain::Nonnegative.excludes(f64::from(n18), 0.0);
            let n20: f64 = v[8 * lanes + lane];
            let d8_n20 = 1.0;
            let n21: f64 = n11 * n20;
            let d8_n21 = d8_n20 * n11;
            let n23: f64 = n12 + n21;
            let d3_n23 = d3_n12;
            let d8_n23 = d8_n21;
            let n27: f64 = support::choose(n14 == 0, n23, n12);
            let d3_n27 = support::choose(n14 == 0, d3_n23, d3_n12);
            let d8_n27 = support::choose(n14 == 0, d8_n23, 0.0);
            let n29: f64 = v[4 * lanes + lane];
            let d4_n29 = 1.0;
            let n30: f64 = 0.0;
            let n31: f64 = 1.0;
            let n32: i32 = 0;
            let n33: f64 = f64::from(n32);
            let n34: f64 = v[9 * lanes + lane];
            let d9_n34 = 1.0;
            let n35: f64 = 0.0;
            let n36: f64 = 0.0;
            let n37: i32 = 0;
            let n38: f64 = f64::from(n37);
            let n42: f64 = v[10 * lanes + lane];
            let d10_n42 = 1.0;
            let n43: f64 = n34 + n42;
            let d9_n43 = d9_n34;
            let d10_n43 = d10_n42;
            let n44: f64 = 0.0;
            let n45: f64 = 0.0;
            let n46: i32 = 0;
            let n47: f64 = f64::from(n46);
            let n50: f64 = v[0 * lanes + lane];
            let d0_n50 = 1.0;
            let n54: f64 = v[11 * lanes + lane];
            let d11_n54 = 1.0;
            let n55: f64 = n43 + n54;
            let d9_n55 = d9_n43;
            let d10_n55 = d10_n43;
            let d11_n55 = d11_n54;
            let n56: f64 = v[5 * lanes + lane];
            let d5_n56 = 1.0;
            let n57: f64 = 0.0;
            let n58: f64 = v[1 * lanes + lane];
            let n59: f64 = 0.5;
            let n60: i32 = i32::from(n58 > n59);
            let n61: f64 = f64::from(n60);
            let n62: f64 = v[12 * lanes + lane];
            let d12_n62 = 1.0;
            let n63: f64 = v[13 * lanes + lane];
            let d13_n63 = 1.0;
            let n64: f64 = n4 - n9;
            let d2_n64 = d2_n4;
            let d7_n64 = -d7_n9;
            let n65: f64 = n11 * n63;
            let d13_n65 = d13_n63 * n11;
            let n66: f64 = v[14 * lanes + lane];
            let d14_n66 = 1.0;
            let n67: f64 = n29 - n55;
            let d4_n67 = d4_n29;
            let d9_n67 = -d9_n55;
            let d10_n67 = -d10_n55;
            let d11_n67 = -d11_n55;
            let n68: f64 = n11 * n66;
            let d14_n68 = d14_n66 * n11;
            let n69: f64 = v[15 * lanes + lane];
            let d15_n69 = 1.0;
            let n70: f64 = n56 - n62;
            let d5_n70 = d5_n56;
            let d12_n70 = -d12_n62;
            let n71: f64 = n11 * n69;
            let d15_n71 = d15_n69 * n11;
            let n72: f64 = -n6;
            let n73: f64 = n8 - n7;
            let d6_n73 = d6_n8;
            let n74: i32 = 1;
            let n75: f64 = support::choose(n74 == 0, n72, n73);
            let d6_n75 = support::choose(n74 == 0, 0.0, d6_n73);
            let n76: f64 = 0.0;
            let n77: f64 = n75 + n76;
            let n78: f64 = -n5;
            let n79: f64 = n9 - n8;
            let d6_n79 = -d6_n8;
            let d7_n79 = d7_n9;
            let n80: i32 = 1;
            let n81: f64 = support::choose(n80 == 0, n78, n79);
            let d6_n81 = support::choose(n80 == 0, 0.0, d6_n79);
            let d7_n81 = support::choose(n80 == 0, 0.0, d7_n79);
            let n82: f64 = 0.0;
            let n83: f64 = n81 + n82;
            let n84: f64 = -n15;
            let n85: f64 = n20 - n16;
            let d8_n85 = d8_n20;
            let n86: i32 = 1;
            let n87: f64 = 0.0;
            let n88: i32 = i32::from(n19 != n87);
            let bad_n88 = bad_n19;
            let n89: i32 = 1;
            let n90: i32 = support::choose_i32(n86 == 0, n88, n89);
            let bad_n90 = if n86 != 0 { bad_n88 } else { false };
            let n91: f64 = support::choose(n90 == 0, n85, n84);
            let bad_n91 = bad_n90;
            let d8_n91 = support::choose(n90 == 0, d8_n85, 0.0);
            let n92: f64 = 0.0;
            let n93: f64 = n91 + n92;
            let bad_n93 = bad_n91;
            let n94: f64 = support::choose(n14 == 0, n93, n20);
            let bad_n94 = if n14 != 0 { bad_n93 } else { false };
            let n95: f64 = -n30;
            let n96: f64 = n34 - n31;
            let d9_n96 = d9_n34;
            let n97: i32 = 1;
            let n98: f64 = 0.0;
            let n99: i32 = i32::from(n33 != n98);
            let n100: i32 = 1;
            let n101: i32 = support::choose_i32(n97 == 0, n99, n100);
            let n102: f64 = support::choose(n101 == 0, n96, n95);
            let d9_n102 = support::choose(n101 == 0, d9_n96, 0.0);
            let n103: f64 = 0.0;
            let n104: f64 = n102 + n103;
            let n105: f64 = -n35;
            let n106: f64 = n42 - n36;
            let d10_n106 = d10_n42;
            let n107: i32 = 1;
            let n108: f64 = 0.0;
            let n109: i32 = i32::from(n38 != n108);
            let n110: i32 = 1;
            let n111: i32 = support::choose_i32(n107 == 0, n109, n110);
            let n112: f64 = support::choose(n111 == 0, n106, n105);
            let d10_n112 = support::choose(n111 == 0, d10_n106, 0.0);
            let n113: f64 = 0.0;
            let n114: f64 = n112 + n113;
            let n115: f64 = -n44;
            let n116: f64 = n54 - n45;
            let d11_n116 = d11_n54;
            let n117: i32 = 1;
            let n118: f64 = 0.0;
            let n119: i32 = i32::from(n47 != n118);
            let n120: i32 = 1;
            let n121: i32 = support::choose_i32(n117 == 0, n119, n120);
            let n122: f64 = support::choose(n121 == 0, n116, n115);
            let d11_n122 = support::choose(n121 == 0, d11_n116, 0.0);
            let n123: f64 = 0.0;
            let n124: f64 = n122 + n123;
            let n125: f64 = -n57;
            let n126: f64 = n62 - n50;
            let d0_n126 = -d0_n50;
            let d12_n126 = d12_n62;
            let n127: i32 = 1;
            let n128: f64 = 0.0;
            let n129: i32 = i32::from(n61 != n128);
            let n130: i32 = 1;
            let n131: i32 = support::choose_i32(n127 == 0, n129, n130);
            let n132: f64 = support::choose(n131 == 0, n126, n125);
            let d0_n132 = support::choose(n131 == 0, d0_n126, 0.0);
            let d12_n132 = support::choose(n131 == 0, d12_n126, 0.0);
            let n133: f64 = 0.0;
            let n134: f64 = n132 + n133;
            let n138: f64 = support::choose(n14 == 0, n91, n20);
            let bad_n138 = if n14 != 0 { bad_n91 } else { false };
            let d8_n138 = support::choose(n14 == 0, d8_n91, d8_n20);
            out.set_current(0, lane, 0.0);
            out.set_conductance(0, 0, lane, 0.0);
            out.set_conductance(0, 1, lane, 0.0);
            out.set_conductance(0, 2, lane, 0.0);
            out.set_conductance(0, 3, lane, 0.0);
            out.set_conductance(0, 4, lane, 0.0);
            out.set_conductance(0, 5, lane, 0.0);
            out.set_conductance(0, 6, lane, 0.0);
            out.set_conductance(0, 7, lane, 0.0);
            out.set_conductance(0, 8, lane, 0.0);
            out.set_conductance(0, 9, lane, 0.0);
            out.set_conductance(0, 10, lane, 0.0);
            out.set_conductance(0, 11, lane, 0.0);
            out.set_conductance(0, 12, lane, 0.0);
            out.set_conductance(0, 13, lane, 0.0);
            out.set_conductance(0, 14, lane, 0.0);
            out.set_conductance(0, 15, lane, 0.0);
            out.set_current(1, lane, 0.0);
            out.set_conductance(1, 0, lane, 0.0);
            out.set_conductance(1, 1, lane, 0.0);
            out.set_conductance(1, 2, lane, 0.0);
            out.set_conductance(1, 3, lane, 0.0);
            out.set_conductance(1, 4, lane, 0.0);
            out.set_conductance(1, 5, lane, 0.0);
            out.set_conductance(1, 6, lane, 0.0);
            out.set_conductance(1, 7, lane, 0.0);
            out.set_conductance(1, 8, lane, 0.0);
            out.set_conductance(1, 9, lane, 0.0);
            out.set_conductance(1, 10, lane, 0.0);
            out.set_conductance(1, 11, lane, 0.0);
            out.set_conductance(1, 12, lane, 0.0);
            out.set_conductance(1, 13, lane, 0.0);
            out.set_conductance(1, 14, lane, 0.0);
            out.set_conductance(1, 15, lane, 0.0);
            out.set_current(2, lane, n65);
            out.set_conductance(2, 0, lane, 0.0);
            out.set_conductance(2, 1, lane, 0.0);
            out.set_conductance(2, 2, lane, 0.0);
            out.set_conductance(2, 3, lane, 0.0);
            out.set_conductance(2, 4, lane, 0.0);
            out.set_conductance(2, 5, lane, 0.0);
            out.set_conductance(2, 6, lane, 0.0);
            out.set_conductance(2, 7, lane, 0.0);
            out.set_conductance(2, 8, lane, 0.0);
            out.set_conductance(2, 9, lane, 0.0);
            out.set_conductance(2, 10, lane, 0.0);
            out.set_conductance(2, 11, lane, 0.0);
            out.set_conductance(2, 12, lane, 0.0);
            out.set_conductance(2, 13, lane, d13_n65);
            out.set_conductance(2, 14, lane, 0.0);
            out.set_conductance(2, 15, lane, 0.0);
            out.set_current(3, lane, n27 + gmin * n11 * n10);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n27 + gmin * n11);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_conductance(3, 5, lane, 0.0);
            out.set_conductance(3, 6, lane, 0.0);
            out.set_conductance(3, 7, lane, 0.0);
            out.set_conductance(3, 8, lane, d8_n27);
            out.set_conductance(3, 9, lane, 0.0);
            out.set_conductance(3, 10, lane, 0.0);
            out.set_conductance(3, 11, lane, 0.0);
            out.set_conductance(3, 12, lane, 0.0);
            out.set_conductance(3, 13, lane, 0.0);
            out.set_conductance(3, 14, lane, 0.0);
            out.set_conductance(3, 15, lane, 0.0);
            out.set_current(4, lane, n68);
            out.set_conductance(4, 0, lane, 0.0);
            out.set_conductance(4, 1, lane, 0.0);
            out.set_conductance(4, 2, lane, 0.0);
            out.set_conductance(4, 3, lane, 0.0);
            out.set_conductance(4, 4, lane, 0.0);
            out.set_conductance(4, 5, lane, 0.0);
            out.set_conductance(4, 6, lane, 0.0);
            out.set_conductance(4, 7, lane, 0.0);
            out.set_conductance(4, 8, lane, 0.0);
            out.set_conductance(4, 9, lane, 0.0);
            out.set_conductance(4, 10, lane, 0.0);
            out.set_conductance(4, 11, lane, 0.0);
            out.set_conductance(4, 12, lane, 0.0);
            out.set_conductance(4, 13, lane, 0.0);
            out.set_conductance(4, 14, lane, d14_n68);
            out.set_conductance(4, 15, lane, 0.0);
            out.set_current(5, lane, n71);
            out.set_conductance(5, 0, lane, 0.0);
            out.set_conductance(5, 1, lane, 0.0);
            out.set_conductance(5, 2, lane, 0.0);
            out.set_conductance(5, 3, lane, 0.0);
            out.set_conductance(5, 4, lane, 0.0);
            out.set_conductance(5, 5, lane, 0.0);
            out.set_conductance(5, 6, lane, 0.0);
            out.set_conductance(5, 7, lane, 0.0);
            out.set_conductance(5, 8, lane, 0.0);
            out.set_conductance(5, 9, lane, 0.0);
            out.set_conductance(5, 10, lane, 0.0);
            out.set_conductance(5, 11, lane, 0.0);
            out.set_conductance(5, 12, lane, 0.0);
            out.set_conductance(5, 13, lane, 0.0);
            out.set_conductance(5, 14, lane, 0.0);
            out.set_conductance(5, 15, lane, d15_n71);
            out.set_current(6, lane, n75);
            out.set_conductance(6, 0, lane, 0.0);
            out.set_conductance(6, 1, lane, 0.0);
            out.set_conductance(6, 2, lane, 0.0);
            out.set_conductance(6, 3, lane, 0.0);
            out.set_conductance(6, 4, lane, 0.0);
            out.set_conductance(6, 5, lane, 0.0);
            out.set_conductance(6, 6, lane, d6_n75);
            out.set_conductance(6, 7, lane, 0.0);
            out.set_conductance(6, 8, lane, 0.0);
            out.set_conductance(6, 9, lane, 0.0);
            out.set_conductance(6, 10, lane, 0.0);
            out.set_conductance(6, 11, lane, 0.0);
            out.set_conductance(6, 12, lane, 0.0);
            out.set_conductance(6, 13, lane, 0.0);
            out.set_conductance(6, 14, lane, 0.0);
            out.set_conductance(6, 15, lane, 0.0);
            out.set_current(7, lane, n81);
            out.set_conductance(7, 0, lane, 0.0);
            out.set_conductance(7, 1, lane, 0.0);
            out.set_conductance(7, 2, lane, 0.0);
            out.set_conductance(7, 3, lane, 0.0);
            out.set_conductance(7, 4, lane, 0.0);
            out.set_conductance(7, 5, lane, 0.0);
            out.set_conductance(7, 6, lane, d6_n81);
            out.set_conductance(7, 7, lane, d7_n81);
            out.set_conductance(7, 8, lane, 0.0);
            out.set_conductance(7, 9, lane, 0.0);
            out.set_conductance(7, 10, lane, 0.0);
            out.set_conductance(7, 11, lane, 0.0);
            out.set_conductance(7, 12, lane, 0.0);
            out.set_conductance(7, 13, lane, 0.0);
            out.set_conductance(7, 14, lane, 0.0);
            out.set_conductance(7, 15, lane, 0.0);
            out.set_current(8, lane, n138);
            out.set_conductance(8, 0, lane, 0.0);
            out.set_conductance(8, 1, lane, 0.0);
            out.set_conductance(8, 2, lane, 0.0);
            out.set_conductance(8, 3, lane, 0.0);
            out.set_conductance(8, 4, lane, 0.0);
            out.set_conductance(8, 5, lane, 0.0);
            out.set_conductance(8, 6, lane, 0.0);
            out.set_conductance(8, 7, lane, 0.0);
            out.set_conductance(8, 8, lane, d8_n138);
            out.set_conductance(8, 9, lane, 0.0);
            out.set_conductance(8, 10, lane, 0.0);
            out.set_conductance(8, 11, lane, 0.0);
            out.set_conductance(8, 12, lane, 0.0);
            out.set_conductance(8, 13, lane, 0.0);
            out.set_conductance(8, 14, lane, 0.0);
            out.set_conductance(8, 15, lane, 0.0);
            out.set_current(9, lane, n102);
            out.set_conductance(9, 0, lane, 0.0);
            out.set_conductance(9, 1, lane, 0.0);
            out.set_conductance(9, 2, lane, 0.0);
            out.set_conductance(9, 3, lane, 0.0);
            out.set_conductance(9, 4, lane, 0.0);
            out.set_conductance(9, 5, lane, 0.0);
            out.set_conductance(9, 6, lane, 0.0);
            out.set_conductance(9, 7, lane, 0.0);
            out.set_conductance(9, 8, lane, 0.0);
            out.set_conductance(9, 9, lane, d9_n102);
            out.set_conductance(9, 10, lane, 0.0);
            out.set_conductance(9, 11, lane, 0.0);
            out.set_conductance(9, 12, lane, 0.0);
            out.set_conductance(9, 13, lane, 0.0);
            out.set_conductance(9, 14, lane, 0.0);
            out.set_conductance(9, 15, lane, 0.0);
            out.set_current(10, lane, n112);
            out.set_conductance(10, 0, lane, 0.0);
            out.set_conductance(10, 1, lane, 0.0);
            out.set_conductance(10, 2, lane, 0.0);
            out.set_conductance(10, 3, lane, 0.0);
            out.set_conductance(10, 4, lane, 0.0);
            out.set_conductance(10, 5, lane, 0.0);
            out.set_conductance(10, 6, lane, 0.0);
            out.set_conductance(10, 7, lane, 0.0);
            out.set_conductance(10, 8, lane, 0.0);
            out.set_conductance(10, 9, lane, 0.0);
            out.set_conductance(10, 10, lane, d10_n112);
            out.set_conductance(10, 11, lane, 0.0);
            out.set_conductance(10, 12, lane, 0.0);
            out.set_conductance(10, 13, lane, 0.0);
            out.set_conductance(10, 14, lane, 0.0);
            out.set_conductance(10, 15, lane, 0.0);
            out.set_current(11, lane, n122);
            out.set_conductance(11, 0, lane, 0.0);
            out.set_conductance(11, 1, lane, 0.0);
            out.set_conductance(11, 2, lane, 0.0);
            out.set_conductance(11, 3, lane, 0.0);
            out.set_conductance(11, 4, lane, 0.0);
            out.set_conductance(11, 5, lane, 0.0);
            out.set_conductance(11, 6, lane, 0.0);
            out.set_conductance(11, 7, lane, 0.0);
            out.set_conductance(11, 8, lane, 0.0);
            out.set_conductance(11, 9, lane, 0.0);
            out.set_conductance(11, 10, lane, 0.0);
            out.set_conductance(11, 11, lane, d11_n122);
            out.set_conductance(11, 12, lane, 0.0);
            out.set_conductance(11, 13, lane, 0.0);
            out.set_conductance(11, 14, lane, 0.0);
            out.set_conductance(11, 15, lane, 0.0);
            out.set_current(12, lane, n132);
            out.set_conductance(12, 0, lane, d0_n132);
            out.set_conductance(12, 1, lane, 0.0);
            out.set_conductance(12, 2, lane, 0.0);
            out.set_conductance(12, 3, lane, 0.0);
            out.set_conductance(12, 4, lane, 0.0);
            out.set_conductance(12, 5, lane, 0.0);
            out.set_conductance(12, 6, lane, 0.0);
            out.set_conductance(12, 7, lane, 0.0);
            out.set_conductance(12, 8, lane, 0.0);
            out.set_conductance(12, 9, lane, 0.0);
            out.set_conductance(12, 10, lane, 0.0);
            out.set_conductance(12, 11, lane, 0.0);
            out.set_conductance(12, 12, lane, d12_n132);
            out.set_conductance(12, 13, lane, 0.0);
            out.set_conductance(12, 14, lane, 0.0);
            out.set_conductance(12, 15, lane, 0.0);
            out.set_current(13, lane, n64);
            out.set_conductance(13, 0, lane, 0.0);
            out.set_conductance(13, 1, lane, 0.0);
            out.set_conductance(13, 2, lane, d2_n64);
            out.set_conductance(13, 3, lane, 0.0);
            out.set_conductance(13, 4, lane, 0.0);
            out.set_conductance(13, 5, lane, 0.0);
            out.set_conductance(13, 6, lane, 0.0);
            out.set_conductance(13, 7, lane, d7_n64);
            out.set_conductance(13, 8, lane, 0.0);
            out.set_conductance(13, 9, lane, 0.0);
            out.set_conductance(13, 10, lane, 0.0);
            out.set_conductance(13, 11, lane, 0.0);
            out.set_conductance(13, 12, lane, 0.0);
            out.set_conductance(13, 13, lane, 0.0);
            out.set_conductance(13, 14, lane, 0.0);
            out.set_conductance(13, 15, lane, 0.0);
            out.set_current(14, lane, n67);
            out.set_conductance(14, 0, lane, 0.0);
            out.set_conductance(14, 1, lane, 0.0);
            out.set_conductance(14, 2, lane, 0.0);
            out.set_conductance(14, 3, lane, 0.0);
            out.set_conductance(14, 4, lane, d4_n67);
            out.set_conductance(14, 5, lane, 0.0);
            out.set_conductance(14, 6, lane, 0.0);
            out.set_conductance(14, 7, lane, 0.0);
            out.set_conductance(14, 8, lane, 0.0);
            out.set_conductance(14, 9, lane, d9_n67);
            out.set_conductance(14, 10, lane, d10_n67);
            out.set_conductance(14, 11, lane, d11_n67);
            out.set_conductance(14, 12, lane, 0.0);
            out.set_conductance(14, 13, lane, 0.0);
            out.set_conductance(14, 14, lane, 0.0);
            out.set_conductance(14, 15, lane, 0.0);
            out.set_current(15, lane, n70);
            out.set_conductance(15, 0, lane, 0.0);
            out.set_conductance(15, 1, lane, 0.0);
            out.set_conductance(15, 2, lane, 0.0);
            out.set_conductance(15, 3, lane, 0.0);
            out.set_conductance(15, 4, lane, 0.0);
            out.set_conductance(15, 5, lane, d5_n70);
            out.set_conductance(15, 6, lane, 0.0);
            out.set_conductance(15, 7, lane, 0.0);
            out.set_conductance(15, 8, lane, 0.0);
            out.set_conductance(15, 9, lane, 0.0);
            out.set_conductance(15, 10, lane, 0.0);
            out.set_conductance(15, 11, lane, 0.0);
            out.set_conductance(15, 12, lane, d12_n70);
            out.set_conductance(15, 13, lane, 0.0);
            out.set_conductance(15, 14, lane, 0.0);
            out.set_conductance(15, 15, lane, 0.0);
            if !n104.is_finite()
                || !n114.is_finite()
                || !n12.is_finite()
                || !n124.is_finite()
                || !n134.is_finite()
                || !n55.is_finite()
                || !n62.is_finite()
                || !n77.is_finite()
                || !n83.is_finite()
                || !n9.is_finite()
                || !n94.is_finite()
                || bad_n138
                || bad_n94
                || n14 != 0 && !n23.is_finite()
            {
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
                "smoke_guards",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: i32 = self.columns.on[lane];
            let n3: f64 = self.columns.eps[lane];
            let n8: f64 = v[6 * lanes + lane];
            let d6_n8 = 1.0;
            let n9: f64 = v[7 * lanes + lane];
            let d7_n9 = 1.0;
            let n10: f64 = v[3 * lanes + lane];
            let n13: i32 = 0;
            let n14: i32 = i32::from(n1 != n13);
            let n17: f64 = 1.0;
            let n18: f64 = n10 - n17;
            let n19: f64 = n18.sqrt();
            let bad_n19 = support::Domain::Nonnegative.excludes(f64::from(n18), 0.0);
            let n20: f64 = v[8 * lanes + lane];
            let d8_n20 = 1.0;
            let n32: i32 = 0;
            let n33: f64 = f64::from(n32);
            let n34: f64 = v[9 * lanes + lane];
            let d9_n34 = 1.0;
            let n37: i32 = 0;
            let n38: f64 = f64::from(n37);
            let n39: f64 = self.columns.temperature[lane];
            let n40: f64 = 1e-12;
            let n41: f64 = n39 * n40;
            let n42: f64 = v[10 * lanes + lane];
            let d10_n42 = 1.0;
            let n46: i32 = 0;
            let n47: f64 = f64::from(n46);
            let n48: f64 = 1e-12;
            let n49: f64 = 1.0;
            let n50: f64 = v[0 * lanes + lane];
            let n51: f64 = n50 * n50;
            let n52: f64 = n49 + n51;
            let n53: f64 = n48 * n52;
            let n54: f64 = v[11 * lanes + lane];
            let d11_n54 = 1.0;
            let n58: f64 = v[1 * lanes + lane];
            let n59: f64 = 0.5;
            let n60: i32 = i32::from(n58 > n59);
            let n61: f64 = f64::from(n60);
            let n62: f64 = v[12 * lanes + lane];
            let d12_n62 = 1.0;
            let n135: f64 = 0.0;
            let n136: f64 = support::choose(n14 == 0, n20, n135);
            let d8_n136 = support::choose(n14 == 0, d8_n20, 0.0);
            out.set_charge(0, lane, 0.0);
            out.set_capacitance(0, 0, lane, 0.0);
            out.set_capacitance(0, 1, lane, 0.0);
            out.set_capacitance(0, 2, lane, 0.0);
            out.set_capacitance(0, 3, lane, 0.0);
            out.set_capacitance(0, 4, lane, 0.0);
            out.set_capacitance(0, 5, lane, 0.0);
            out.set_capacitance(0, 6, lane, 0.0);
            out.set_capacitance(0, 7, lane, 0.0);
            out.set_capacitance(0, 8, lane, 0.0);
            out.set_capacitance(0, 9, lane, 0.0);
            out.set_capacitance(0, 10, lane, 0.0);
            out.set_capacitance(0, 11, lane, 0.0);
            out.set_capacitance(0, 12, lane, 0.0);
            out.set_capacitance(0, 13, lane, 0.0);
            out.set_capacitance(0, 14, lane, 0.0);
            out.set_capacitance(0, 15, lane, 0.0);
            out.set_charge(1, lane, 0.0);
            out.set_capacitance(1, 0, lane, 0.0);
            out.set_capacitance(1, 1, lane, 0.0);
            out.set_capacitance(1, 2, lane, 0.0);
            out.set_capacitance(1, 3, lane, 0.0);
            out.set_capacitance(1, 4, lane, 0.0);
            out.set_capacitance(1, 5, lane, 0.0);
            out.set_capacitance(1, 6, lane, 0.0);
            out.set_capacitance(1, 7, lane, 0.0);
            out.set_capacitance(1, 8, lane, 0.0);
            out.set_capacitance(1, 9, lane, 0.0);
            out.set_capacitance(1, 10, lane, 0.0);
            out.set_capacitance(1, 11, lane, 0.0);
            out.set_capacitance(1, 12, lane, 0.0);
            out.set_capacitance(1, 13, lane, 0.0);
            out.set_capacitance(1, 14, lane, 0.0);
            out.set_capacitance(1, 15, lane, 0.0);
            out.set_charge(2, lane, 0.0);
            out.set_capacitance(2, 0, lane, 0.0);
            out.set_capacitance(2, 1, lane, 0.0);
            out.set_capacitance(2, 2, lane, 0.0);
            out.set_capacitance(2, 3, lane, 0.0);
            out.set_capacitance(2, 4, lane, 0.0);
            out.set_capacitance(2, 5, lane, 0.0);
            out.set_capacitance(2, 6, lane, 0.0);
            out.set_capacitance(2, 7, lane, 0.0);
            out.set_capacitance(2, 8, lane, 0.0);
            out.set_capacitance(2, 9, lane, 0.0);
            out.set_capacitance(2, 10, lane, 0.0);
            out.set_capacitance(2, 11, lane, 0.0);
            out.set_capacitance(2, 12, lane, 0.0);
            out.set_capacitance(2, 13, lane, 0.0);
            out.set_capacitance(2, 14, lane, 0.0);
            out.set_capacitance(2, 15, lane, 0.0);
            out.set_charge(3, lane, 0.0);
            out.set_capacitance(3, 0, lane, 0.0);
            out.set_capacitance(3, 1, lane, 0.0);
            out.set_capacitance(3, 2, lane, 0.0);
            out.set_capacitance(3, 3, lane, 0.0);
            out.set_capacitance(3, 4, lane, 0.0);
            out.set_capacitance(3, 5, lane, 0.0);
            out.set_capacitance(3, 6, lane, 0.0);
            out.set_capacitance(3, 7, lane, 0.0);
            out.set_capacitance(3, 8, lane, 0.0);
            out.set_capacitance(3, 9, lane, 0.0);
            out.set_capacitance(3, 10, lane, 0.0);
            out.set_capacitance(3, 11, lane, 0.0);
            out.set_capacitance(3, 12, lane, 0.0);
            out.set_capacitance(3, 13, lane, 0.0);
            out.set_capacitance(3, 14, lane, 0.0);
            out.set_capacitance(3, 15, lane, 0.0);
            out.set_charge(4, lane, 0.0);
            out.set_capacitance(4, 0, lane, 0.0);
            out.set_capacitance(4, 1, lane, 0.0);
            out.set_capacitance(4, 2, lane, 0.0);
            out.set_capacitance(4, 3, lane, 0.0);
            out.set_capacitance(4, 4, lane, 0.0);
            out.set_capacitance(4, 5, lane, 0.0);
            out.set_capacitance(4, 6, lane, 0.0);
            out.set_capacitance(4, 7, lane, 0.0);
            out.set_capacitance(4, 8, lane, 0.0);
            out.set_capacitance(4, 9, lane, 0.0);
            out.set_capacitance(4, 10, lane, 0.0);
            out.set_capacitance(4, 11, lane, 0.0);
            out.set_capacitance(4, 12, lane, 0.0);
            out.set_capacitance(4, 13, lane, 0.0);
            out.set_capacitance(4, 14, lane, 0.0);
            out.set_capacitance(4, 15, lane, 0.0);
            out.set_charge(5, lane, 0.0);
            out.set_capacitance(5, 0, lane, 0.0);
            out.set_capacitance(5, 1, lane, 0.0);
            out.set_capacitance(5, 2, lane, 0.0);
            out.set_capacitance(5, 3, lane, 0.0);
            out.set_capacitance(5, 4, lane, 0.0);
            out.set_capacitance(5, 5, lane, 0.0);
            out.set_capacitance(5, 6, lane, 0.0);
            out.set_capacitance(5, 7, lane, 0.0);
            out.set_capacitance(5, 8, lane, 0.0);
            out.set_capacitance(5, 9, lane, 0.0);
            out.set_capacitance(5, 10, lane, 0.0);
            out.set_capacitance(5, 11, lane, 0.0);
            out.set_capacitance(5, 12, lane, 0.0);
            out.set_capacitance(5, 13, lane, 0.0);
            out.set_capacitance(5, 14, lane, 0.0);
            out.set_capacitance(5, 15, lane, 0.0);
            out.set_charge(6, lane, n8);
            out.set_capacitance(6, 0, lane, 0.0);
            out.set_capacitance(6, 1, lane, 0.0);
            out.set_capacitance(6, 2, lane, 0.0);
            out.set_capacitance(6, 3, lane, 0.0);
            out.set_capacitance(6, 4, lane, 0.0);
            out.set_capacitance(6, 5, lane, 0.0);
            out.set_capacitance(6, 6, lane, d6_n8);
            out.set_capacitance(6, 7, lane, 0.0);
            out.set_capacitance(6, 8, lane, 0.0);
            out.set_capacitance(6, 9, lane, 0.0);
            out.set_capacitance(6, 10, lane, 0.0);
            out.set_capacitance(6, 11, lane, 0.0);
            out.set_capacitance(6, 12, lane, 0.0);
            out.set_capacitance(6, 13, lane, 0.0);
            out.set_capacitance(6, 14, lane, 0.0);
            out.set_capacitance(6, 15, lane, 0.0);
            out.set_charge(7, lane, n9);
            out.set_capacitance(7, 0, lane, 0.0);
            out.set_capacitance(7, 1, lane, 0.0);
            out.set_capacitance(7, 2, lane, 0.0);
            out.set_capacitance(7, 3, lane, 0.0);
            out.set_capacitance(7, 4, lane, 0.0);
            out.set_capacitance(7, 5, lane, 0.0);
            out.set_capacitance(7, 6, lane, 0.0);
            out.set_capacitance(7, 7, lane, d7_n9);
            out.set_capacitance(7, 8, lane, 0.0);
            out.set_capacitance(7, 9, lane, 0.0);
            out.set_capacitance(7, 10, lane, 0.0);
            out.set_capacitance(7, 11, lane, 0.0);
            out.set_capacitance(7, 12, lane, 0.0);
            out.set_capacitance(7, 13, lane, 0.0);
            out.set_capacitance(7, 14, lane, 0.0);
            out.set_capacitance(7, 15, lane, 0.0);
            out.set_charge(8, lane, n136);
            out.set_capacitance(8, 0, lane, 0.0);
            out.set_capacitance(8, 1, lane, 0.0);
            out.set_capacitance(8, 2, lane, 0.0);
            out.set_capacitance(8, 3, lane, 0.0);
            out.set_capacitance(8, 4, lane, 0.0);
            out.set_capacitance(8, 5, lane, 0.0);
            out.set_capacitance(8, 6, lane, 0.0);
            out.set_capacitance(8, 7, lane, 0.0);
            out.set_capacitance(8, 8, lane, d8_n136);
            out.set_capacitance(8, 9, lane, 0.0);
            out.set_capacitance(8, 10, lane, 0.0);
            out.set_capacitance(8, 11, lane, 0.0);
            out.set_capacitance(8, 12, lane, 0.0);
            out.set_capacitance(8, 13, lane, 0.0);
            out.set_capacitance(8, 14, lane, 0.0);
            out.set_capacitance(8, 15, lane, 0.0);
            out.set_charge(9, lane, n34);
            out.set_capacitance(9, 0, lane, 0.0);
            out.set_capacitance(9, 1, lane, 0.0);
            out.set_capacitance(9, 2, lane, 0.0);
            out.set_capacitance(9, 3, lane, 0.0);
            out.set_capacitance(9, 4, lane, 0.0);
            out.set_capacitance(9, 5, lane, 0.0);
            out.set_capacitance(9, 6, lane, 0.0);
            out.set_capacitance(9, 7, lane, 0.0);
            out.set_capacitance(9, 8, lane, 0.0);
            out.set_capacitance(9, 9, lane, d9_n34);
            out.set_capacitance(9, 10, lane, 0.0);
            out.set_capacitance(9, 11, lane, 0.0);
            out.set_capacitance(9, 12, lane, 0.0);
            out.set_capacitance(9, 13, lane, 0.0);
            out.set_capacitance(9, 14, lane, 0.0);
            out.set_capacitance(9, 15, lane, 0.0);
            out.set_charge(10, lane, n42);
            out.set_capacitance(10, 0, lane, 0.0);
            out.set_capacitance(10, 1, lane, 0.0);
            out.set_capacitance(10, 2, lane, 0.0);
            out.set_capacitance(10, 3, lane, 0.0);
            out.set_capacitance(10, 4, lane, 0.0);
            out.set_capacitance(10, 5, lane, 0.0);
            out.set_capacitance(10, 6, lane, 0.0);
            out.set_capacitance(10, 7, lane, 0.0);
            out.set_capacitance(10, 8, lane, 0.0);
            out.set_capacitance(10, 9, lane, 0.0);
            out.set_capacitance(10, 10, lane, d10_n42);
            out.set_capacitance(10, 11, lane, 0.0);
            out.set_capacitance(10, 12, lane, 0.0);
            out.set_capacitance(10, 13, lane, 0.0);
            out.set_capacitance(10, 14, lane, 0.0);
            out.set_capacitance(10, 15, lane, 0.0);
            out.set_charge(11, lane, n54);
            out.set_capacitance(11, 0, lane, 0.0);
            out.set_capacitance(11, 1, lane, 0.0);
            out.set_capacitance(11, 2, lane, 0.0);
            out.set_capacitance(11, 3, lane, 0.0);
            out.set_capacitance(11, 4, lane, 0.0);
            out.set_capacitance(11, 5, lane, 0.0);
            out.set_capacitance(11, 6, lane, 0.0);
            out.set_capacitance(11, 7, lane, 0.0);
            out.set_capacitance(11, 8, lane, 0.0);
            out.set_capacitance(11, 9, lane, 0.0);
            out.set_capacitance(11, 10, lane, 0.0);
            out.set_capacitance(11, 11, lane, d11_n54);
            out.set_capacitance(11, 12, lane, 0.0);
            out.set_capacitance(11, 13, lane, 0.0);
            out.set_capacitance(11, 14, lane, 0.0);
            out.set_capacitance(11, 15, lane, 0.0);
            out.set_charge(12, lane, n62);
            out.set_capacitance(12, 0, lane, 0.0);
            out.set_capacitance(12, 1, lane, 0.0);
            out.set_capacitance(12, 2, lane, 0.0);
            out.set_capacitance(12, 3, lane, 0.0);
            out.set_capacitance(12, 4, lane, 0.0);
            out.set_capacitance(12, 5, lane, 0.0);
            out.set_capacitance(12, 6, lane, 0.0);
            out.set_capacitance(12, 7, lane, 0.0);
            out.set_capacitance(12, 8, lane, 0.0);
            out.set_capacitance(12, 9, lane, 0.0);
            out.set_capacitance(12, 10, lane, 0.0);
            out.set_capacitance(12, 11, lane, 0.0);
            out.set_capacitance(12, 12, lane, d12_n62);
            out.set_capacitance(12, 13, lane, 0.0);
            out.set_capacitance(12, 14, lane, 0.0);
            out.set_capacitance(12, 15, lane, 0.0);
            out.set_charge(13, lane, 0.0);
            out.set_capacitance(13, 0, lane, 0.0);
            out.set_capacitance(13, 1, lane, 0.0);
            out.set_capacitance(13, 2, lane, 0.0);
            out.set_capacitance(13, 3, lane, 0.0);
            out.set_capacitance(13, 4, lane, 0.0);
            out.set_capacitance(13, 5, lane, 0.0);
            out.set_capacitance(13, 6, lane, 0.0);
            out.set_capacitance(13, 7, lane, 0.0);
            out.set_capacitance(13, 8, lane, 0.0);
            out.set_capacitance(13, 9, lane, 0.0);
            out.set_capacitance(13, 10, lane, 0.0);
            out.set_capacitance(13, 11, lane, 0.0);
            out.set_capacitance(13, 12, lane, 0.0);
            out.set_capacitance(13, 13, lane, 0.0);
            out.set_capacitance(13, 14, lane, 0.0);
            out.set_capacitance(13, 15, lane, 0.0);
            out.set_charge(14, lane, 0.0);
            out.set_capacitance(14, 0, lane, 0.0);
            out.set_capacitance(14, 1, lane, 0.0);
            out.set_capacitance(14, 2, lane, 0.0);
            out.set_capacitance(14, 3, lane, 0.0);
            out.set_capacitance(14, 4, lane, 0.0);
            out.set_capacitance(14, 5, lane, 0.0);
            out.set_capacitance(14, 6, lane, 0.0);
            out.set_capacitance(14, 7, lane, 0.0);
            out.set_capacitance(14, 8, lane, 0.0);
            out.set_capacitance(14, 9, lane, 0.0);
            out.set_capacitance(14, 10, lane, 0.0);
            out.set_capacitance(14, 11, lane, 0.0);
            out.set_capacitance(14, 12, lane, 0.0);
            out.set_capacitance(14, 13, lane, 0.0);
            out.set_capacitance(14, 14, lane, 0.0);
            out.set_capacitance(14, 15, lane, 0.0);
            out.set_charge(15, lane, 0.0);
            out.set_capacitance(15, 0, lane, 0.0);
            out.set_capacitance(15, 1, lane, 0.0);
            out.set_capacitance(15, 2, lane, 0.0);
            out.set_capacitance(15, 3, lane, 0.0);
            out.set_capacitance(15, 4, lane, 0.0);
            out.set_capacitance(15, 5, lane, 0.0);
            out.set_capacitance(15, 6, lane, 0.0);
            out.set_capacitance(15, 7, lane, 0.0);
            out.set_capacitance(15, 8, lane, 0.0);
            out.set_capacitance(15, 9, lane, 0.0);
            out.set_capacitance(15, 10, lane, 0.0);
            out.set_capacitance(15, 11, lane, 0.0);
            out.set_capacitance(15, 12, lane, 0.0);
            out.set_capacitance(15, 13, lane, 0.0);
            out.set_capacitance(15, 14, lane, 0.0);
            out.set_capacitance(15, 15, lane, 0.0);
            out.set_integral(
                6,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: false,
                    tolerance: None,
                },
            );
            out.set_integral(
                7,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: false,
                    tolerance: None,
                },
            );
            out.set_integral(
                8,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: (n14 != 0),
                    held: (n14 != 0) && (n19 != 0.0),
                    tolerance: if n14 != 0 { Some(n3) } else { None },
                },
            );
            out.set_integral(
                9,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n33 != 0.0),
                    tolerance: Some(n3),
                },
            );
            out.set_integral(
                10,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n38 != 0.0),
                    tolerance: Some(n41),
                },
            );
            out.set_integral(
                11,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n47 != 0.0),
                    tolerance: Some(n53),
                },
            );
            out.set_integral(
                12,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n61 != 0.0),
                    tolerance: None,
                },
            );
            if !n136.is_finite()
                || !n34.is_finite()
                || !n42.is_finite()
                || !n54.is_finite()
                || !n62.is_finite()
                || !n8.is_finite()
                || !n9.is_finite()
                || (n14 != 0) && bad_n19
            {
                support::invalidate_charge(out, lane);
            }
        }
    }
}
