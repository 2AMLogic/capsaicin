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
/// Its terminals are the 6 ports, then the internal nodes "idt#0", "idt#1", "idt#2", "idt#3", "idt#4", "idt#5", "idt#6", "idt#7", "idt#8", "idt#9".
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
    /// Parameter `gain`, real.
    pub gain: f64,
    /// Parameter `lim`, real.
    pub lim: f64,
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
    /// The values of parameter `gain`, real.
    pub gain: Vec<f64>,
    /// The values of parameter `lim`, real.
    pub lim: Vec<f64>,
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
        let p2 = support::override_of(overrides, "gain")
            .map(|value| value.real(module, "gain"))
            .transpose()?;
        let p3 = support::override_of(overrides, "lim")
            .map(|value| value.real(module, "lim"))
            .transpose()?;
        Self::resolve(mfactor, temperature, p0, p1, p2, p3)
    }

    #[allow(unused_variables)]
    fn resolve(
        mfactor: f64,
        temperature: f64,
        p0: Option<i32>,
        p1: Option<f64>,
        p2: Option<f64>,
        p3: Option<f64>,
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
        let p2: f64 = match p2 {
            Some(value) => value,
            None => 1.0,
        };
        if !p2.is_finite() {
            return Err(support::BindError::not_finite(module, "gain"));
        }
        let p3: f64 = match p3 {
            Some(value) => value,
            None => 1.0,
        };
        if !p3.is_finite() {
            return Err(support::BindError::not_finite(module, "lim"));
        }
        Ok(Self {
            on: p0,
            eps: p1,
            gain: p2,
            lim: p3,
            temperature,
            mfactor,
        })
    }
}

impl SmokeGuards {
    /// The terminals of an instance: one per port of the module, in its order,
    /// then one per internal node the equations touch, in the order the module
    /// declares them.
    pub const TERMINALS: usize = 19;
    /// The name of each terminal: the port or the internal node whose potential
    /// it reads.
    pub const TERMINAL_NAMES: [&'static str; 19] = [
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
        "idt#7",
        "idt#8",
        "idt#9",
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
    pub const PARAMETERS: [&'static str; 4] = ["on", "eps", "gain", "lim"];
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
        if columns.gain.len() != lanes {
            return Err(support::BindError::length(
                module,
                "gain",
                lanes,
                columns.gain.len(),
            ));
        }
        if columns.lim.len() != lanes {
            return Err(support::BindError::length(
                module,
                "lim",
                lanes,
                columns.lim.len(),
            ));
        }
        for lane in 0..lanes {
            SmokeGuardsInstance::resolve(
                columns.mfactor[lane],
                columns.temperature[lane],
                Some(columns.on[lane]),
                Some(columns.eps[lane]),
                Some(columns.gain[lane]),
                Some(columns.lim[lane]),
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
            columns.gain.push(instance.gain);
            columns.lim.push(instance.lim);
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
                "smoke_guards",
                self.lanes()
            );
        }
        for lane in 0..lanes {
            let n1: i32 = self.columns.on[lane];
            let n5: f64 = self.columns.gain[lane];
            let n8: f64 = v[2 * lanes + lane];
            let d2_n8 = 1.0;
            let n9: f64 = 0.0;
            let n10: f64 = 0.0;
            let n11: f64 = 1.0;
            let n12: f64 = n11 / n5;
            let n13: f64 = v[6 * lanes + lane];
            let d6_n13 = 1.0;
            let n14: f64 = n5 * n13;
            let d6_n14 = d6_n13 * n5;
            let n15: f64 = v[7 * lanes + lane];
            let d7_n15 = 1.0;
            let n16: f64 = v[3 * lanes + lane];
            let d3_n16 = 1.0;
            let n17: f64 = self.columns.mfactor[lane];
            let n18: f64 = n17 * n16;
            let d3_n18 = d3_n16 * n17;
            let n19: i32 = 0;
            let n20: i32 = i32::from(n1 != n19);
            let n21: f64 = 0.0;
            let n22: f64 = 1.0;
            let n23: f64 = 1.0;
            let n24: f64 = n16 - n23;
            let n25: f64 = n24.sqrt();
            let bad_n25 = support::Domain::Nonnegative.excludes(f64::from(n24), 0.0);
            let n26: f64 = v[8 * lanes + lane];
            let d8_n26 = 1.0;
            let n27: f64 = n17 * n26;
            let d8_n27 = d8_n26 * n17;
            let n29: f64 = n18 + n27;
            let d3_n29 = d3_n18;
            let d8_n29 = d8_n27;
            let n33: f64 = support::choose(n20 == 0, n29, n18);
            let d3_n33 = support::choose(n20 == 0, d3_n29, d3_n18);
            let d8_n33 = support::choose(n20 == 0, d8_n29, 0.0);
            let n35: i32 = 0;
            let n36: f64 = 0.0;
            let n37: f64 = 1.0;
            let n38: i32 = 0;
            let n39: f64 = f64::from(n38);
            let n43: f64 = v[9 * lanes + lane];
            let d9_n43 = 1.0;
            let n44: f64 = n17 * n43;
            let d9_n44 = d9_n43 * n17;
            let n46: f64 = n33 + n44;
            let d3_n46 = d3_n33;
            let d8_n46 = d8_n33;
            let d9_n46 = d9_n44;
            let n50: f64 = support::choose(n35 == 0, n46, n33);
            let d3_n50 = support::choose(n35 == 0, d3_n46, d3_n33);
            let d8_n50 = support::choose(n35 == 0, d8_n46, d8_n33);
            let d9_n50 = support::choose(n35 == 0, d9_n46, 0.0);
            let n52: f64 = v[4 * lanes + lane];
            let d4_n52 = 1.0;
            let n53: f64 = 0.0;
            let n54: f64 = 1.0;
            let n55: i32 = 0;
            let n56: f64 = f64::from(n55);
            let n57: f64 = v[10 * lanes + lane];
            let d10_n57 = 1.0;
            let n58: f64 = 0.0;
            let n59: f64 = 0.0;
            let n60: i32 = 0;
            let n61: f64 = f64::from(n60);
            let n65: f64 = v[11 * lanes + lane];
            let d11_n65 = 1.0;
            let n66: f64 = n57 + n65;
            let d10_n66 = d10_n57;
            let d11_n66 = d11_n65;
            let n67: f64 = 0.0;
            let n68: f64 = 0.0;
            let n69: i32 = 0;
            let n70: f64 = f64::from(n69);
            let n73: f64 = v[0 * lanes + lane];
            let d0_n73 = 1.0;
            let n77: f64 = v[12 * lanes + lane];
            let d12_n77 = 1.0;
            let n78: f64 = n66 + n77;
            let d10_n78 = d10_n66;
            let d11_n78 = d11_n66;
            let d12_n78 = d12_n77;
            let n79: f64 = 0.0;
            let n80: f64 = 0.0;
            let n81: i32 = 0;
            let n82: f64 = f64::from(n81);
            let n90: f64 = v[13 * lanes + lane];
            let d13_n90 = 1.0;
            let n91: f64 = n78 + n90;
            let d10_n91 = d10_n78;
            let d11_n91 = d11_n78;
            let d12_n91 = d12_n78;
            let d13_n91 = d13_n90;
            let n92: f64 = 0.0;
            let n93: f64 = 0.0;
            let n94: i32 = 0;
            let n95: f64 = f64::from(n94);
            let n101: f64 = v[14 * lanes + lane];
            let d14_n101 = 1.0;
            let n102: f64 = n91 + n101;
            let d10_n102 = d10_n91;
            let d11_n102 = d11_n91;
            let d12_n102 = d12_n91;
            let d13_n102 = d13_n91;
            let d14_n102 = d14_n101;
            let n103: f64 = v[5 * lanes + lane];
            let d5_n103 = 1.0;
            let n104: f64 = 0.0;
            let n105: f64 = v[1 * lanes + lane];
            let n106: f64 = 0.5;
            let n107: i32 = i32::from(n105 > n106);
            let n108: f64 = f64::from(n107);
            let n109: f64 = v[15 * lanes + lane];
            let d15_n109 = 1.0;
            let n110: f64 = v[16 * lanes + lane];
            let d16_n110 = 1.0;
            let n111: f64 = n8 - n15;
            let d2_n111 = d2_n8;
            let d7_n111 = -d7_n15;
            let n112: f64 = n17 * n110;
            let d16_n112 = d16_n110 * n17;
            let n113: f64 = v[17 * lanes + lane];
            let d17_n113 = 1.0;
            let n114: f64 = n52 - n102;
            let d4_n114 = d4_n52;
            let d10_n114 = -d10_n102;
            let d11_n114 = -d11_n102;
            let d12_n114 = -d12_n102;
            let d13_n114 = -d13_n102;
            let d14_n114 = -d14_n102;
            let n115: f64 = n17 * n113;
            let d17_n115 = d17_n113 * n17;
            let n116: f64 = v[18 * lanes + lane];
            let d18_n116 = 1.0;
            let n117: f64 = n103 - n109;
            let d5_n117 = d5_n103;
            let d15_n117 = -d15_n109;
            let n118: f64 = n17 * n116;
            let d18_n118 = d18_n116 * n17;
            let n119: f64 = -n10;
            let n120: f64 = n13 - n12;
            let d6_n120 = d6_n13;
            let n121: i32 = 0;
            let n122: f64 = support::choose(n121 == 0, n119, n120);
            let d6_n122 = support::choose(n121 == 0, 0.0, d6_n120);
            let n123: f64 = 0.0;
            let n124: f64 = n122 + n123;
            let n125: f64 = -n9;
            let n126: f64 = n15 - n14;
            let d6_n126 = -d6_n14;
            let d7_n126 = d7_n15;
            let n127: i32 = 0;
            let n128: f64 = support::choose(n127 == 0, n125, n126);
            let d6_n128 = support::choose(n127 == 0, 0.0, d6_n126);
            let d7_n128 = support::choose(n127 == 0, 0.0, d7_n126);
            let n129: f64 = 0.0;
            let n130: f64 = n128 + n129;
            let n131: f64 = -n21;
            let n132: f64 = n26 - n22;
            let d8_n132 = d8_n26;
            let n133: i32 = 0;
            let n134: f64 = 0.0;
            let n135: i32 = i32::from(n25 != n134);
            let bad_n135 = bad_n25;
            let n136: i32 = 1;
            let n137: i32 = support::choose_i32(n133 == 0, n135, n136);
            let bad_n137 = if n133 != 0 { bad_n135 } else { false };
            let n138: f64 = support::choose(n137 == 0, n132, n131);
            let bad_n138 = bad_n137;
            let d8_n138 = support::choose(n137 == 0, d8_n132, 0.0);
            let n139: f64 = 0.0;
            let n140: f64 = n138 + n139;
            let bad_n140 = bad_n138;
            let n141: f64 = support::choose(n20 == 0, n140, n26);
            let bad_n141 = if n20 != 0 { bad_n140 } else { false };
            let n142: f64 = -n36;
            let n143: f64 = n43 - n37;
            let d9_n143 = d9_n43;
            let n144: i32 = 0;
            let n145: f64 = 0.0;
            let n146: i32 = i32::from(n39 != n145);
            let n147: i32 = 1;
            let n148: i32 = support::choose_i32(n144 == 0, n146, n147);
            let n149: f64 = support::choose(n148 == 0, n143, n142);
            let d9_n149 = support::choose(n148 == 0, d9_n143, 0.0);
            let n150: f64 = 0.0;
            let n151: f64 = n149 + n150;
            let n152: f64 = support::choose(n35 == 0, n151, n43);
            let n153: f64 = -n53;
            let n154: f64 = n57 - n54;
            let d10_n154 = d10_n57;
            let n155: i32 = 0;
            let n156: f64 = 0.0;
            let n157: i32 = i32::from(n56 != n156);
            let n158: i32 = 1;
            let n159: i32 = support::choose_i32(n155 == 0, n157, n158);
            let n160: f64 = support::choose(n159 == 0, n154, n153);
            let d10_n160 = support::choose(n159 == 0, d10_n154, 0.0);
            let n161: f64 = 0.0;
            let n162: f64 = n160 + n161;
            let n163: f64 = -n58;
            let n164: f64 = n65 - n59;
            let d11_n164 = d11_n65;
            let n165: i32 = 0;
            let n166: f64 = 0.0;
            let n167: i32 = i32::from(n61 != n166);
            let n168: i32 = 1;
            let n169: i32 = support::choose_i32(n165 == 0, n167, n168);
            let n170: f64 = support::choose(n169 == 0, n164, n163);
            let d11_n170 = support::choose(n169 == 0, d11_n164, 0.0);
            let n171: f64 = 0.0;
            let n172: f64 = n170 + n171;
            let n173: f64 = -n67;
            let n174: f64 = n77 - n68;
            let d12_n174 = d12_n77;
            let n175: i32 = 0;
            let n176: f64 = 0.0;
            let n177: i32 = i32::from(n70 != n176);
            let n178: i32 = 1;
            let n179: i32 = support::choose_i32(n175 == 0, n177, n178);
            let n180: f64 = support::choose(n179 == 0, n174, n173);
            let d12_n180 = support::choose(n179 == 0, d12_n174, 0.0);
            let n181: f64 = 0.0;
            let n182: f64 = n180 + n181;
            let n183: f64 = -n79;
            let n184: f64 = n90 - n80;
            let d13_n184 = d13_n90;
            let n185: i32 = 0;
            let n186: f64 = 0.0;
            let n187: i32 = i32::from(n82 != n186);
            let n188: i32 = 1;
            let n189: i32 = support::choose_i32(n185 == 0, n187, n188);
            let n190: f64 = support::choose(n189 == 0, n184, n183);
            let d13_n190 = support::choose(n189 == 0, d13_n184, 0.0);
            let n191: f64 = 0.0;
            let n192: f64 = n190 + n191;
            let n193: f64 = -n92;
            let n194: f64 = n101 - n93;
            let d14_n194 = d14_n101;
            let n195: i32 = 0;
            let n196: f64 = 0.0;
            let n197: i32 = i32::from(n95 != n196);
            let n198: i32 = 1;
            let n199: i32 = support::choose_i32(n195 == 0, n197, n198);
            let n200: f64 = support::choose(n199 == 0, n194, n193);
            let d14_n200 = support::choose(n199 == 0, d14_n194, 0.0);
            let n201: f64 = 0.0;
            let n202: f64 = n200 + n201;
            let n203: f64 = -n104;
            let n204: f64 = n109 - n73;
            let d0_n204 = -d0_n73;
            let d15_n204 = d15_n109;
            let n205: i32 = 0;
            let n206: f64 = 0.0;
            let n207: i32 = i32::from(n108 != n206);
            let n208: i32 = 1;
            let n209: i32 = support::choose_i32(n205 == 0, n207, n208);
            let n210: f64 = support::choose(n209 == 0, n204, n203);
            let d0_n210 = support::choose(n209 == 0, d0_n204, 0.0);
            let d15_n210 = support::choose(n209 == 0, d15_n204, 0.0);
            let n211: f64 = 0.0;
            let n212: f64 = n210 + n211;
            let n216: f64 = support::choose(n20 == 0, n138, n26);
            let bad_n216 = if n20 != 0 { bad_n138 } else { false };
            let d8_n216 = support::choose(n20 == 0, d8_n138, d8_n26);
            let n220: f64 = support::choose(n35 == 0, n149, n43);
            let d9_n220 = support::choose(n35 == 0, d9_n149, d9_n43);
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
            out.set_conductance(0, 16, lane, 0.0);
            out.set_conductance(0, 17, lane, 0.0);
            out.set_conductance(0, 18, lane, 0.0);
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
            out.set_conductance(1, 16, lane, 0.0);
            out.set_conductance(1, 17, lane, 0.0);
            out.set_conductance(1, 18, lane, 0.0);
            out.set_current(2, lane, n112);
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
            out.set_conductance(2, 13, lane, 0.0);
            out.set_conductance(2, 14, lane, 0.0);
            out.set_conductance(2, 15, lane, 0.0);
            out.set_conductance(2, 16, lane, d16_n112);
            out.set_conductance(2, 17, lane, 0.0);
            out.set_conductance(2, 18, lane, 0.0);
            out.set_current(3, lane, n50 + gmin * n17 * n16);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n50 + gmin * n17);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_conductance(3, 5, lane, 0.0);
            out.set_conductance(3, 6, lane, 0.0);
            out.set_conductance(3, 7, lane, 0.0);
            out.set_conductance(3, 8, lane, d8_n50);
            out.set_conductance(3, 9, lane, d9_n50);
            out.set_conductance(3, 10, lane, 0.0);
            out.set_conductance(3, 11, lane, 0.0);
            out.set_conductance(3, 12, lane, 0.0);
            out.set_conductance(3, 13, lane, 0.0);
            out.set_conductance(3, 14, lane, 0.0);
            out.set_conductance(3, 15, lane, 0.0);
            out.set_conductance(3, 16, lane, 0.0);
            out.set_conductance(3, 17, lane, 0.0);
            out.set_conductance(3, 18, lane, 0.0);
            out.set_current(4, lane, n115);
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
            out.set_conductance(4, 14, lane, 0.0);
            out.set_conductance(4, 15, lane, 0.0);
            out.set_conductance(4, 16, lane, 0.0);
            out.set_conductance(4, 17, lane, d17_n115);
            out.set_conductance(4, 18, lane, 0.0);
            out.set_current(5, lane, n118);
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
            out.set_conductance(5, 15, lane, 0.0);
            out.set_conductance(5, 16, lane, 0.0);
            out.set_conductance(5, 17, lane, 0.0);
            out.set_conductance(5, 18, lane, d18_n118);
            out.set_current(6, lane, n122);
            out.set_conductance(6, 0, lane, 0.0);
            out.set_conductance(6, 1, lane, 0.0);
            out.set_conductance(6, 2, lane, 0.0);
            out.set_conductance(6, 3, lane, 0.0);
            out.set_conductance(6, 4, lane, 0.0);
            out.set_conductance(6, 5, lane, 0.0);
            out.set_conductance(6, 6, lane, d6_n122);
            out.set_conductance(6, 7, lane, 0.0);
            out.set_conductance(6, 8, lane, 0.0);
            out.set_conductance(6, 9, lane, 0.0);
            out.set_conductance(6, 10, lane, 0.0);
            out.set_conductance(6, 11, lane, 0.0);
            out.set_conductance(6, 12, lane, 0.0);
            out.set_conductance(6, 13, lane, 0.0);
            out.set_conductance(6, 14, lane, 0.0);
            out.set_conductance(6, 15, lane, 0.0);
            out.set_conductance(6, 16, lane, 0.0);
            out.set_conductance(6, 17, lane, 0.0);
            out.set_conductance(6, 18, lane, 0.0);
            out.set_current(7, lane, n128);
            out.set_conductance(7, 0, lane, 0.0);
            out.set_conductance(7, 1, lane, 0.0);
            out.set_conductance(7, 2, lane, 0.0);
            out.set_conductance(7, 3, lane, 0.0);
            out.set_conductance(7, 4, lane, 0.0);
            out.set_conductance(7, 5, lane, 0.0);
            out.set_conductance(7, 6, lane, d6_n128);
            out.set_conductance(7, 7, lane, d7_n128);
            out.set_conductance(7, 8, lane, 0.0);
            out.set_conductance(7, 9, lane, 0.0);
            out.set_conductance(7, 10, lane, 0.0);
            out.set_conductance(7, 11, lane, 0.0);
            out.set_conductance(7, 12, lane, 0.0);
            out.set_conductance(7, 13, lane, 0.0);
            out.set_conductance(7, 14, lane, 0.0);
            out.set_conductance(7, 15, lane, 0.0);
            out.set_conductance(7, 16, lane, 0.0);
            out.set_conductance(7, 17, lane, 0.0);
            out.set_conductance(7, 18, lane, 0.0);
            out.set_current(8, lane, n216);
            out.set_conductance(8, 0, lane, 0.0);
            out.set_conductance(8, 1, lane, 0.0);
            out.set_conductance(8, 2, lane, 0.0);
            out.set_conductance(8, 3, lane, 0.0);
            out.set_conductance(8, 4, lane, 0.0);
            out.set_conductance(8, 5, lane, 0.0);
            out.set_conductance(8, 6, lane, 0.0);
            out.set_conductance(8, 7, lane, 0.0);
            out.set_conductance(8, 8, lane, d8_n216);
            out.set_conductance(8, 9, lane, 0.0);
            out.set_conductance(8, 10, lane, 0.0);
            out.set_conductance(8, 11, lane, 0.0);
            out.set_conductance(8, 12, lane, 0.0);
            out.set_conductance(8, 13, lane, 0.0);
            out.set_conductance(8, 14, lane, 0.0);
            out.set_conductance(8, 15, lane, 0.0);
            out.set_conductance(8, 16, lane, 0.0);
            out.set_conductance(8, 17, lane, 0.0);
            out.set_conductance(8, 18, lane, 0.0);
            out.set_current(9, lane, n220);
            out.set_conductance(9, 0, lane, 0.0);
            out.set_conductance(9, 1, lane, 0.0);
            out.set_conductance(9, 2, lane, 0.0);
            out.set_conductance(9, 3, lane, 0.0);
            out.set_conductance(9, 4, lane, 0.0);
            out.set_conductance(9, 5, lane, 0.0);
            out.set_conductance(9, 6, lane, 0.0);
            out.set_conductance(9, 7, lane, 0.0);
            out.set_conductance(9, 8, lane, 0.0);
            out.set_conductance(9, 9, lane, d9_n220);
            out.set_conductance(9, 10, lane, 0.0);
            out.set_conductance(9, 11, lane, 0.0);
            out.set_conductance(9, 12, lane, 0.0);
            out.set_conductance(9, 13, lane, 0.0);
            out.set_conductance(9, 14, lane, 0.0);
            out.set_conductance(9, 15, lane, 0.0);
            out.set_conductance(9, 16, lane, 0.0);
            out.set_conductance(9, 17, lane, 0.0);
            out.set_conductance(9, 18, lane, 0.0);
            out.set_current(10, lane, n160);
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
            out.set_conductance(10, 10, lane, d10_n160);
            out.set_conductance(10, 11, lane, 0.0);
            out.set_conductance(10, 12, lane, 0.0);
            out.set_conductance(10, 13, lane, 0.0);
            out.set_conductance(10, 14, lane, 0.0);
            out.set_conductance(10, 15, lane, 0.0);
            out.set_conductance(10, 16, lane, 0.0);
            out.set_conductance(10, 17, lane, 0.0);
            out.set_conductance(10, 18, lane, 0.0);
            out.set_current(11, lane, n170);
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
            out.set_conductance(11, 11, lane, d11_n170);
            out.set_conductance(11, 12, lane, 0.0);
            out.set_conductance(11, 13, lane, 0.0);
            out.set_conductance(11, 14, lane, 0.0);
            out.set_conductance(11, 15, lane, 0.0);
            out.set_conductance(11, 16, lane, 0.0);
            out.set_conductance(11, 17, lane, 0.0);
            out.set_conductance(11, 18, lane, 0.0);
            out.set_current(12, lane, n180);
            out.set_conductance(12, 0, lane, 0.0);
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
            out.set_conductance(12, 12, lane, d12_n180);
            out.set_conductance(12, 13, lane, 0.0);
            out.set_conductance(12, 14, lane, 0.0);
            out.set_conductance(12, 15, lane, 0.0);
            out.set_conductance(12, 16, lane, 0.0);
            out.set_conductance(12, 17, lane, 0.0);
            out.set_conductance(12, 18, lane, 0.0);
            out.set_current(13, lane, n190);
            out.set_conductance(13, 0, lane, 0.0);
            out.set_conductance(13, 1, lane, 0.0);
            out.set_conductance(13, 2, lane, 0.0);
            out.set_conductance(13, 3, lane, 0.0);
            out.set_conductance(13, 4, lane, 0.0);
            out.set_conductance(13, 5, lane, 0.0);
            out.set_conductance(13, 6, lane, 0.0);
            out.set_conductance(13, 7, lane, 0.0);
            out.set_conductance(13, 8, lane, 0.0);
            out.set_conductance(13, 9, lane, 0.0);
            out.set_conductance(13, 10, lane, 0.0);
            out.set_conductance(13, 11, lane, 0.0);
            out.set_conductance(13, 12, lane, 0.0);
            out.set_conductance(13, 13, lane, d13_n190);
            out.set_conductance(13, 14, lane, 0.0);
            out.set_conductance(13, 15, lane, 0.0);
            out.set_conductance(13, 16, lane, 0.0);
            out.set_conductance(13, 17, lane, 0.0);
            out.set_conductance(13, 18, lane, 0.0);
            out.set_current(14, lane, n200);
            out.set_conductance(14, 0, lane, 0.0);
            out.set_conductance(14, 1, lane, 0.0);
            out.set_conductance(14, 2, lane, 0.0);
            out.set_conductance(14, 3, lane, 0.0);
            out.set_conductance(14, 4, lane, 0.0);
            out.set_conductance(14, 5, lane, 0.0);
            out.set_conductance(14, 6, lane, 0.0);
            out.set_conductance(14, 7, lane, 0.0);
            out.set_conductance(14, 8, lane, 0.0);
            out.set_conductance(14, 9, lane, 0.0);
            out.set_conductance(14, 10, lane, 0.0);
            out.set_conductance(14, 11, lane, 0.0);
            out.set_conductance(14, 12, lane, 0.0);
            out.set_conductance(14, 13, lane, 0.0);
            out.set_conductance(14, 14, lane, d14_n200);
            out.set_conductance(14, 15, lane, 0.0);
            out.set_conductance(14, 16, lane, 0.0);
            out.set_conductance(14, 17, lane, 0.0);
            out.set_conductance(14, 18, lane, 0.0);
            out.set_current(15, lane, n210);
            out.set_conductance(15, 0, lane, d0_n210);
            out.set_conductance(15, 1, lane, 0.0);
            out.set_conductance(15, 2, lane, 0.0);
            out.set_conductance(15, 3, lane, 0.0);
            out.set_conductance(15, 4, lane, 0.0);
            out.set_conductance(15, 5, lane, 0.0);
            out.set_conductance(15, 6, lane, 0.0);
            out.set_conductance(15, 7, lane, 0.0);
            out.set_conductance(15, 8, lane, 0.0);
            out.set_conductance(15, 9, lane, 0.0);
            out.set_conductance(15, 10, lane, 0.0);
            out.set_conductance(15, 11, lane, 0.0);
            out.set_conductance(15, 12, lane, 0.0);
            out.set_conductance(15, 13, lane, 0.0);
            out.set_conductance(15, 14, lane, 0.0);
            out.set_conductance(15, 15, lane, d15_n210);
            out.set_conductance(15, 16, lane, 0.0);
            out.set_conductance(15, 17, lane, 0.0);
            out.set_conductance(15, 18, lane, 0.0);
            out.set_current(16, lane, n111);
            out.set_conductance(16, 0, lane, 0.0);
            out.set_conductance(16, 1, lane, 0.0);
            out.set_conductance(16, 2, lane, d2_n111);
            out.set_conductance(16, 3, lane, 0.0);
            out.set_conductance(16, 4, lane, 0.0);
            out.set_conductance(16, 5, lane, 0.0);
            out.set_conductance(16, 6, lane, 0.0);
            out.set_conductance(16, 7, lane, d7_n111);
            out.set_conductance(16, 8, lane, 0.0);
            out.set_conductance(16, 9, lane, 0.0);
            out.set_conductance(16, 10, lane, 0.0);
            out.set_conductance(16, 11, lane, 0.0);
            out.set_conductance(16, 12, lane, 0.0);
            out.set_conductance(16, 13, lane, 0.0);
            out.set_conductance(16, 14, lane, 0.0);
            out.set_conductance(16, 15, lane, 0.0);
            out.set_conductance(16, 16, lane, 0.0);
            out.set_conductance(16, 17, lane, 0.0);
            out.set_conductance(16, 18, lane, 0.0);
            out.set_current(17, lane, n114);
            out.set_conductance(17, 0, lane, 0.0);
            out.set_conductance(17, 1, lane, 0.0);
            out.set_conductance(17, 2, lane, 0.0);
            out.set_conductance(17, 3, lane, 0.0);
            out.set_conductance(17, 4, lane, d4_n114);
            out.set_conductance(17, 5, lane, 0.0);
            out.set_conductance(17, 6, lane, 0.0);
            out.set_conductance(17, 7, lane, 0.0);
            out.set_conductance(17, 8, lane, 0.0);
            out.set_conductance(17, 9, lane, 0.0);
            out.set_conductance(17, 10, lane, d10_n114);
            out.set_conductance(17, 11, lane, d11_n114);
            out.set_conductance(17, 12, lane, d12_n114);
            out.set_conductance(17, 13, lane, d13_n114);
            out.set_conductance(17, 14, lane, d14_n114);
            out.set_conductance(17, 15, lane, 0.0);
            out.set_conductance(17, 16, lane, 0.0);
            out.set_conductance(17, 17, lane, 0.0);
            out.set_conductance(17, 18, lane, 0.0);
            out.set_current(18, lane, n117);
            out.set_conductance(18, 0, lane, 0.0);
            out.set_conductance(18, 1, lane, 0.0);
            out.set_conductance(18, 2, lane, 0.0);
            out.set_conductance(18, 3, lane, 0.0);
            out.set_conductance(18, 4, lane, 0.0);
            out.set_conductance(18, 5, lane, d5_n117);
            out.set_conductance(18, 6, lane, 0.0);
            out.set_conductance(18, 7, lane, 0.0);
            out.set_conductance(18, 8, lane, 0.0);
            out.set_conductance(18, 9, lane, 0.0);
            out.set_conductance(18, 10, lane, 0.0);
            out.set_conductance(18, 11, lane, 0.0);
            out.set_conductance(18, 12, lane, 0.0);
            out.set_conductance(18, 13, lane, 0.0);
            out.set_conductance(18, 14, lane, 0.0);
            out.set_conductance(18, 15, lane, d15_n117);
            out.set_conductance(18, 16, lane, 0.0);
            out.set_conductance(18, 17, lane, 0.0);
            out.set_conductance(18, 18, lane, 0.0);
            if !n102.is_finite()
                || !n109.is_finite()
                || !n124.is_finite()
                || !n130.is_finite()
                || !n141.is_finite()
                || !n15.is_finite()
                || !n152.is_finite()
                || !n162.is_finite()
                || !n172.is_finite()
                || !n18.is_finite()
                || !n182.is_finite()
                || !n192.is_finite()
                || !n202.is_finite()
                || !n212.is_finite()
                || bad_n141
                || bad_n216
                || n20 != 0 && !n29.is_finite()
                || n35 != 0 && !n46.is_finite()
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
            let n5: f64 = self.columns.gain[lane];
            let n8: f64 = v[2 * lanes + lane];
            let d2_n8 = 1.0;
            let n9: f64 = 0.0;
            let n10: f64 = 0.0;
            let n11: f64 = 1.0;
            let n12: f64 = n11 / n5;
            let n13: f64 = v[6 * lanes + lane];
            let d6_n13 = 1.0;
            let n14: f64 = n5 * n13;
            let d6_n14 = d6_n13 * n5;
            let n15: f64 = v[7 * lanes + lane];
            let d7_n15 = 1.0;
            let n16: f64 = v[3 * lanes + lane];
            let d3_n16 = 1.0;
            let n17: f64 = self.columns.mfactor[lane];
            let n18: f64 = n17 * n16;
            let d3_n18 = d3_n16 * n17;
            let n19: i32 = 0;
            let n20: i32 = i32::from(n1 != n19);
            let n21: f64 = 0.0;
            let n22: f64 = 1.0;
            let n23: f64 = 1.0;
            let n24: f64 = n16 - n23;
            let n25: f64 = n24.sqrt();
            let bad_n25 = support::Domain::Nonnegative.excludes(f64::from(n24), 0.0);
            let n26: f64 = v[8 * lanes + lane];
            let d8_n26 = 1.0;
            let n27: f64 = n17 * n26;
            let d8_n27 = d8_n26 * n17;
            let n29: f64 = n18 + n27;
            let d3_n29 = d3_n18;
            let d8_n29 = d8_n27;
            let n33: f64 = support::choose(n20 == 0, n29, n18);
            let d3_n33 = support::choose(n20 == 0, d3_n29, d3_n18);
            let d8_n33 = support::choose(n20 == 0, d8_n29, 0.0);
            let n35: i32 = 0;
            let n36: f64 = 0.0;
            let n37: f64 = 1.0;
            let n38: i32 = 0;
            let n39: f64 = f64::from(n38);
            let n43: f64 = v[9 * lanes + lane];
            let d9_n43 = 1.0;
            let n44: f64 = n17 * n43;
            let d9_n44 = d9_n43 * n17;
            let n46: f64 = n33 + n44;
            let d3_n46 = d3_n33;
            let d8_n46 = d8_n33;
            let d9_n46 = d9_n44;
            let n50: f64 = support::choose(n35 == 0, n46, n33);
            let d3_n50 = support::choose(n35 == 0, d3_n46, d3_n33);
            let d8_n50 = support::choose(n35 == 0, d8_n46, d8_n33);
            let d9_n50 = support::choose(n35 == 0, d9_n46, 0.0);
            let n52: f64 = v[4 * lanes + lane];
            let d4_n52 = 1.0;
            let n53: f64 = 0.0;
            let n54: f64 = 1.0;
            let n55: i32 = 0;
            let n56: f64 = f64::from(n55);
            let n57: f64 = v[10 * lanes + lane];
            let d10_n57 = 1.0;
            let n58: f64 = 0.0;
            let n59: f64 = 0.0;
            let n60: i32 = 0;
            let n61: f64 = f64::from(n60);
            let n65: f64 = v[11 * lanes + lane];
            let d11_n65 = 1.0;
            let n66: f64 = n57 + n65;
            let d10_n66 = d10_n57;
            let d11_n66 = d11_n65;
            let n67: f64 = 0.0;
            let n68: f64 = 0.0;
            let n69: i32 = 0;
            let n70: f64 = f64::from(n69);
            let n73: f64 = v[0 * lanes + lane];
            let d0_n73 = 1.0;
            let n77: f64 = v[12 * lanes + lane];
            let d12_n77 = 1.0;
            let n78: f64 = n66 + n77;
            let d10_n78 = d10_n66;
            let d11_n78 = d11_n66;
            let d12_n78 = d12_n77;
            let n79: f64 = 0.0;
            let n80: f64 = 0.0;
            let n81: i32 = 0;
            let n82: f64 = f64::from(n81);
            let n90: f64 = v[13 * lanes + lane];
            let d13_n90 = 1.0;
            let n91: f64 = n78 + n90;
            let d10_n91 = d10_n78;
            let d11_n91 = d11_n78;
            let d12_n91 = d12_n78;
            let d13_n91 = d13_n90;
            let n92: f64 = 0.0;
            let n93: f64 = 0.0;
            let n94: i32 = 0;
            let n95: f64 = f64::from(n94);
            let n101: f64 = v[14 * lanes + lane];
            let d14_n101 = 1.0;
            let n102: f64 = n91 + n101;
            let d10_n102 = d10_n91;
            let d11_n102 = d11_n91;
            let d12_n102 = d12_n91;
            let d13_n102 = d13_n91;
            let d14_n102 = d14_n101;
            let n103: f64 = v[5 * lanes + lane];
            let d5_n103 = 1.0;
            let n104: f64 = 0.0;
            let n105: f64 = v[1 * lanes + lane];
            let n106: f64 = 0.5;
            let n107: i32 = i32::from(n105 > n106);
            let n108: f64 = f64::from(n107);
            let n109: f64 = v[15 * lanes + lane];
            let d15_n109 = 1.0;
            let n110: f64 = v[16 * lanes + lane];
            let d16_n110 = 1.0;
            let n111: f64 = n8 - n15;
            let d2_n111 = d2_n8;
            let d7_n111 = -d7_n15;
            let n112: f64 = n17 * n110;
            let d16_n112 = d16_n110 * n17;
            let n113: f64 = v[17 * lanes + lane];
            let d17_n113 = 1.0;
            let n114: f64 = n52 - n102;
            let d4_n114 = d4_n52;
            let d10_n114 = -d10_n102;
            let d11_n114 = -d11_n102;
            let d12_n114 = -d12_n102;
            let d13_n114 = -d13_n102;
            let d14_n114 = -d14_n102;
            let n115: f64 = n17 * n113;
            let d17_n115 = d17_n113 * n17;
            let n116: f64 = v[18 * lanes + lane];
            let d18_n116 = 1.0;
            let n117: f64 = n103 - n109;
            let d5_n117 = d5_n103;
            let d15_n117 = -d15_n109;
            let n118: f64 = n17 * n116;
            let d18_n118 = d18_n116 * n17;
            let n119: f64 = -n10;
            let n120: f64 = n13 - n12;
            let d6_n120 = d6_n13;
            let n121: i32 = 1;
            let n122: f64 = support::choose(n121 == 0, n119, n120);
            let d6_n122 = support::choose(n121 == 0, 0.0, d6_n120);
            let n123: f64 = 0.0;
            let n124: f64 = n122 + n123;
            let n125: f64 = -n9;
            let n126: f64 = n15 - n14;
            let d6_n126 = -d6_n14;
            let d7_n126 = d7_n15;
            let n127: i32 = 1;
            let n128: f64 = support::choose(n127 == 0, n125, n126);
            let d6_n128 = support::choose(n127 == 0, 0.0, d6_n126);
            let d7_n128 = support::choose(n127 == 0, 0.0, d7_n126);
            let n129: f64 = 0.0;
            let n130: f64 = n128 + n129;
            let n131: f64 = -n21;
            let n132: f64 = n26 - n22;
            let d8_n132 = d8_n26;
            let n133: i32 = 1;
            let n134: f64 = 0.0;
            let n135: i32 = i32::from(n25 != n134);
            let bad_n135 = bad_n25;
            let n136: i32 = 1;
            let n137: i32 = support::choose_i32(n133 == 0, n135, n136);
            let bad_n137 = if n133 != 0 { bad_n135 } else { false };
            let n138: f64 = support::choose(n137 == 0, n132, n131);
            let bad_n138 = bad_n137;
            let d8_n138 = support::choose(n137 == 0, d8_n132, 0.0);
            let n139: f64 = 0.0;
            let n140: f64 = n138 + n139;
            let bad_n140 = bad_n138;
            let n141: f64 = support::choose(n20 == 0, n140, n26);
            let bad_n141 = if n20 != 0 { bad_n140 } else { false };
            let n142: f64 = -n36;
            let n143: f64 = n43 - n37;
            let d9_n143 = d9_n43;
            let n144: i32 = 1;
            let n145: f64 = 0.0;
            let n146: i32 = i32::from(n39 != n145);
            let n147: i32 = 1;
            let n148: i32 = support::choose_i32(n144 == 0, n146, n147);
            let n149: f64 = support::choose(n148 == 0, n143, n142);
            let d9_n149 = support::choose(n148 == 0, d9_n143, 0.0);
            let n150: f64 = 0.0;
            let n151: f64 = n149 + n150;
            let n152: f64 = support::choose(n35 == 0, n151, n43);
            let n153: f64 = -n53;
            let n154: f64 = n57 - n54;
            let d10_n154 = d10_n57;
            let n155: i32 = 1;
            let n156: f64 = 0.0;
            let n157: i32 = i32::from(n56 != n156);
            let n158: i32 = 1;
            let n159: i32 = support::choose_i32(n155 == 0, n157, n158);
            let n160: f64 = support::choose(n159 == 0, n154, n153);
            let d10_n160 = support::choose(n159 == 0, d10_n154, 0.0);
            let n161: f64 = 0.0;
            let n162: f64 = n160 + n161;
            let n163: f64 = -n58;
            let n164: f64 = n65 - n59;
            let d11_n164 = d11_n65;
            let n165: i32 = 1;
            let n166: f64 = 0.0;
            let n167: i32 = i32::from(n61 != n166);
            let n168: i32 = 1;
            let n169: i32 = support::choose_i32(n165 == 0, n167, n168);
            let n170: f64 = support::choose(n169 == 0, n164, n163);
            let d11_n170 = support::choose(n169 == 0, d11_n164, 0.0);
            let n171: f64 = 0.0;
            let n172: f64 = n170 + n171;
            let n173: f64 = -n67;
            let n174: f64 = n77 - n68;
            let d12_n174 = d12_n77;
            let n175: i32 = 1;
            let n176: f64 = 0.0;
            let n177: i32 = i32::from(n70 != n176);
            let n178: i32 = 1;
            let n179: i32 = support::choose_i32(n175 == 0, n177, n178);
            let n180: f64 = support::choose(n179 == 0, n174, n173);
            let d12_n180 = support::choose(n179 == 0, d12_n174, 0.0);
            let n181: f64 = 0.0;
            let n182: f64 = n180 + n181;
            let n183: f64 = -n79;
            let n184: f64 = n90 - n80;
            let d13_n184 = d13_n90;
            let n185: i32 = 1;
            let n186: f64 = 0.0;
            let n187: i32 = i32::from(n82 != n186);
            let n188: i32 = 1;
            let n189: i32 = support::choose_i32(n185 == 0, n187, n188);
            let n190: f64 = support::choose(n189 == 0, n184, n183);
            let d13_n190 = support::choose(n189 == 0, d13_n184, 0.0);
            let n191: f64 = 0.0;
            let n192: f64 = n190 + n191;
            let n193: f64 = -n92;
            let n194: f64 = n101 - n93;
            let d14_n194 = d14_n101;
            let n195: i32 = 1;
            let n196: f64 = 0.0;
            let n197: i32 = i32::from(n95 != n196);
            let n198: i32 = 1;
            let n199: i32 = support::choose_i32(n195 == 0, n197, n198);
            let n200: f64 = support::choose(n199 == 0, n194, n193);
            let d14_n200 = support::choose(n199 == 0, d14_n194, 0.0);
            let n201: f64 = 0.0;
            let n202: f64 = n200 + n201;
            let n203: f64 = -n104;
            let n204: f64 = n109 - n73;
            let d0_n204 = -d0_n73;
            let d15_n204 = d15_n109;
            let n205: i32 = 1;
            let n206: f64 = 0.0;
            let n207: i32 = i32::from(n108 != n206);
            let n208: i32 = 1;
            let n209: i32 = support::choose_i32(n205 == 0, n207, n208);
            let n210: f64 = support::choose(n209 == 0, n204, n203);
            let d0_n210 = support::choose(n209 == 0, d0_n204, 0.0);
            let d15_n210 = support::choose(n209 == 0, d15_n204, 0.0);
            let n211: f64 = 0.0;
            let n212: f64 = n210 + n211;
            let n216: f64 = support::choose(n20 == 0, n138, n26);
            let bad_n216 = if n20 != 0 { bad_n138 } else { false };
            let d8_n216 = support::choose(n20 == 0, d8_n138, d8_n26);
            let n220: f64 = support::choose(n35 == 0, n149, n43);
            let d9_n220 = support::choose(n35 == 0, d9_n149, d9_n43);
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
            out.set_conductance(0, 16, lane, 0.0);
            out.set_conductance(0, 17, lane, 0.0);
            out.set_conductance(0, 18, lane, 0.0);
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
            out.set_conductance(1, 16, lane, 0.0);
            out.set_conductance(1, 17, lane, 0.0);
            out.set_conductance(1, 18, lane, 0.0);
            out.set_current(2, lane, n112);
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
            out.set_conductance(2, 13, lane, 0.0);
            out.set_conductance(2, 14, lane, 0.0);
            out.set_conductance(2, 15, lane, 0.0);
            out.set_conductance(2, 16, lane, d16_n112);
            out.set_conductance(2, 17, lane, 0.0);
            out.set_conductance(2, 18, lane, 0.0);
            out.set_current(3, lane, n50 + gmin * n17 * n16);
            out.set_conductance(3, 0, lane, 0.0);
            out.set_conductance(3, 1, lane, 0.0);
            out.set_conductance(3, 2, lane, 0.0);
            out.set_conductance(3, 3, lane, d3_n50 + gmin * n17);
            out.set_conductance(3, 4, lane, 0.0);
            out.set_conductance(3, 5, lane, 0.0);
            out.set_conductance(3, 6, lane, 0.0);
            out.set_conductance(3, 7, lane, 0.0);
            out.set_conductance(3, 8, lane, d8_n50);
            out.set_conductance(3, 9, lane, d9_n50);
            out.set_conductance(3, 10, lane, 0.0);
            out.set_conductance(3, 11, lane, 0.0);
            out.set_conductance(3, 12, lane, 0.0);
            out.set_conductance(3, 13, lane, 0.0);
            out.set_conductance(3, 14, lane, 0.0);
            out.set_conductance(3, 15, lane, 0.0);
            out.set_conductance(3, 16, lane, 0.0);
            out.set_conductance(3, 17, lane, 0.0);
            out.set_conductance(3, 18, lane, 0.0);
            out.set_current(4, lane, n115);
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
            out.set_conductance(4, 14, lane, 0.0);
            out.set_conductance(4, 15, lane, 0.0);
            out.set_conductance(4, 16, lane, 0.0);
            out.set_conductance(4, 17, lane, d17_n115);
            out.set_conductance(4, 18, lane, 0.0);
            out.set_current(5, lane, n118);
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
            out.set_conductance(5, 15, lane, 0.0);
            out.set_conductance(5, 16, lane, 0.0);
            out.set_conductance(5, 17, lane, 0.0);
            out.set_conductance(5, 18, lane, d18_n118);
            out.set_current(6, lane, n122);
            out.set_conductance(6, 0, lane, 0.0);
            out.set_conductance(6, 1, lane, 0.0);
            out.set_conductance(6, 2, lane, 0.0);
            out.set_conductance(6, 3, lane, 0.0);
            out.set_conductance(6, 4, lane, 0.0);
            out.set_conductance(6, 5, lane, 0.0);
            out.set_conductance(6, 6, lane, d6_n122);
            out.set_conductance(6, 7, lane, 0.0);
            out.set_conductance(6, 8, lane, 0.0);
            out.set_conductance(6, 9, lane, 0.0);
            out.set_conductance(6, 10, lane, 0.0);
            out.set_conductance(6, 11, lane, 0.0);
            out.set_conductance(6, 12, lane, 0.0);
            out.set_conductance(6, 13, lane, 0.0);
            out.set_conductance(6, 14, lane, 0.0);
            out.set_conductance(6, 15, lane, 0.0);
            out.set_conductance(6, 16, lane, 0.0);
            out.set_conductance(6, 17, lane, 0.0);
            out.set_conductance(6, 18, lane, 0.0);
            out.set_current(7, lane, n128);
            out.set_conductance(7, 0, lane, 0.0);
            out.set_conductance(7, 1, lane, 0.0);
            out.set_conductance(7, 2, lane, 0.0);
            out.set_conductance(7, 3, lane, 0.0);
            out.set_conductance(7, 4, lane, 0.0);
            out.set_conductance(7, 5, lane, 0.0);
            out.set_conductance(7, 6, lane, d6_n128);
            out.set_conductance(7, 7, lane, d7_n128);
            out.set_conductance(7, 8, lane, 0.0);
            out.set_conductance(7, 9, lane, 0.0);
            out.set_conductance(7, 10, lane, 0.0);
            out.set_conductance(7, 11, lane, 0.0);
            out.set_conductance(7, 12, lane, 0.0);
            out.set_conductance(7, 13, lane, 0.0);
            out.set_conductance(7, 14, lane, 0.0);
            out.set_conductance(7, 15, lane, 0.0);
            out.set_conductance(7, 16, lane, 0.0);
            out.set_conductance(7, 17, lane, 0.0);
            out.set_conductance(7, 18, lane, 0.0);
            out.set_current(8, lane, n216);
            out.set_conductance(8, 0, lane, 0.0);
            out.set_conductance(8, 1, lane, 0.0);
            out.set_conductance(8, 2, lane, 0.0);
            out.set_conductance(8, 3, lane, 0.0);
            out.set_conductance(8, 4, lane, 0.0);
            out.set_conductance(8, 5, lane, 0.0);
            out.set_conductance(8, 6, lane, 0.0);
            out.set_conductance(8, 7, lane, 0.0);
            out.set_conductance(8, 8, lane, d8_n216);
            out.set_conductance(8, 9, lane, 0.0);
            out.set_conductance(8, 10, lane, 0.0);
            out.set_conductance(8, 11, lane, 0.0);
            out.set_conductance(8, 12, lane, 0.0);
            out.set_conductance(8, 13, lane, 0.0);
            out.set_conductance(8, 14, lane, 0.0);
            out.set_conductance(8, 15, lane, 0.0);
            out.set_conductance(8, 16, lane, 0.0);
            out.set_conductance(8, 17, lane, 0.0);
            out.set_conductance(8, 18, lane, 0.0);
            out.set_current(9, lane, n220);
            out.set_conductance(9, 0, lane, 0.0);
            out.set_conductance(9, 1, lane, 0.0);
            out.set_conductance(9, 2, lane, 0.0);
            out.set_conductance(9, 3, lane, 0.0);
            out.set_conductance(9, 4, lane, 0.0);
            out.set_conductance(9, 5, lane, 0.0);
            out.set_conductance(9, 6, lane, 0.0);
            out.set_conductance(9, 7, lane, 0.0);
            out.set_conductance(9, 8, lane, 0.0);
            out.set_conductance(9, 9, lane, d9_n220);
            out.set_conductance(9, 10, lane, 0.0);
            out.set_conductance(9, 11, lane, 0.0);
            out.set_conductance(9, 12, lane, 0.0);
            out.set_conductance(9, 13, lane, 0.0);
            out.set_conductance(9, 14, lane, 0.0);
            out.set_conductance(9, 15, lane, 0.0);
            out.set_conductance(9, 16, lane, 0.0);
            out.set_conductance(9, 17, lane, 0.0);
            out.set_conductance(9, 18, lane, 0.0);
            out.set_current(10, lane, n160);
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
            out.set_conductance(10, 10, lane, d10_n160);
            out.set_conductance(10, 11, lane, 0.0);
            out.set_conductance(10, 12, lane, 0.0);
            out.set_conductance(10, 13, lane, 0.0);
            out.set_conductance(10, 14, lane, 0.0);
            out.set_conductance(10, 15, lane, 0.0);
            out.set_conductance(10, 16, lane, 0.0);
            out.set_conductance(10, 17, lane, 0.0);
            out.set_conductance(10, 18, lane, 0.0);
            out.set_current(11, lane, n170);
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
            out.set_conductance(11, 11, lane, d11_n170);
            out.set_conductance(11, 12, lane, 0.0);
            out.set_conductance(11, 13, lane, 0.0);
            out.set_conductance(11, 14, lane, 0.0);
            out.set_conductance(11, 15, lane, 0.0);
            out.set_conductance(11, 16, lane, 0.0);
            out.set_conductance(11, 17, lane, 0.0);
            out.set_conductance(11, 18, lane, 0.0);
            out.set_current(12, lane, n180);
            out.set_conductance(12, 0, lane, 0.0);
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
            out.set_conductance(12, 12, lane, d12_n180);
            out.set_conductance(12, 13, lane, 0.0);
            out.set_conductance(12, 14, lane, 0.0);
            out.set_conductance(12, 15, lane, 0.0);
            out.set_conductance(12, 16, lane, 0.0);
            out.set_conductance(12, 17, lane, 0.0);
            out.set_conductance(12, 18, lane, 0.0);
            out.set_current(13, lane, n190);
            out.set_conductance(13, 0, lane, 0.0);
            out.set_conductance(13, 1, lane, 0.0);
            out.set_conductance(13, 2, lane, 0.0);
            out.set_conductance(13, 3, lane, 0.0);
            out.set_conductance(13, 4, lane, 0.0);
            out.set_conductance(13, 5, lane, 0.0);
            out.set_conductance(13, 6, lane, 0.0);
            out.set_conductance(13, 7, lane, 0.0);
            out.set_conductance(13, 8, lane, 0.0);
            out.set_conductance(13, 9, lane, 0.0);
            out.set_conductance(13, 10, lane, 0.0);
            out.set_conductance(13, 11, lane, 0.0);
            out.set_conductance(13, 12, lane, 0.0);
            out.set_conductance(13, 13, lane, d13_n190);
            out.set_conductance(13, 14, lane, 0.0);
            out.set_conductance(13, 15, lane, 0.0);
            out.set_conductance(13, 16, lane, 0.0);
            out.set_conductance(13, 17, lane, 0.0);
            out.set_conductance(13, 18, lane, 0.0);
            out.set_current(14, lane, n200);
            out.set_conductance(14, 0, lane, 0.0);
            out.set_conductance(14, 1, lane, 0.0);
            out.set_conductance(14, 2, lane, 0.0);
            out.set_conductance(14, 3, lane, 0.0);
            out.set_conductance(14, 4, lane, 0.0);
            out.set_conductance(14, 5, lane, 0.0);
            out.set_conductance(14, 6, lane, 0.0);
            out.set_conductance(14, 7, lane, 0.0);
            out.set_conductance(14, 8, lane, 0.0);
            out.set_conductance(14, 9, lane, 0.0);
            out.set_conductance(14, 10, lane, 0.0);
            out.set_conductance(14, 11, lane, 0.0);
            out.set_conductance(14, 12, lane, 0.0);
            out.set_conductance(14, 13, lane, 0.0);
            out.set_conductance(14, 14, lane, d14_n200);
            out.set_conductance(14, 15, lane, 0.0);
            out.set_conductance(14, 16, lane, 0.0);
            out.set_conductance(14, 17, lane, 0.0);
            out.set_conductance(14, 18, lane, 0.0);
            out.set_current(15, lane, n210);
            out.set_conductance(15, 0, lane, d0_n210);
            out.set_conductance(15, 1, lane, 0.0);
            out.set_conductance(15, 2, lane, 0.0);
            out.set_conductance(15, 3, lane, 0.0);
            out.set_conductance(15, 4, lane, 0.0);
            out.set_conductance(15, 5, lane, 0.0);
            out.set_conductance(15, 6, lane, 0.0);
            out.set_conductance(15, 7, lane, 0.0);
            out.set_conductance(15, 8, lane, 0.0);
            out.set_conductance(15, 9, lane, 0.0);
            out.set_conductance(15, 10, lane, 0.0);
            out.set_conductance(15, 11, lane, 0.0);
            out.set_conductance(15, 12, lane, 0.0);
            out.set_conductance(15, 13, lane, 0.0);
            out.set_conductance(15, 14, lane, 0.0);
            out.set_conductance(15, 15, lane, d15_n210);
            out.set_conductance(15, 16, lane, 0.0);
            out.set_conductance(15, 17, lane, 0.0);
            out.set_conductance(15, 18, lane, 0.0);
            out.set_current(16, lane, n111);
            out.set_conductance(16, 0, lane, 0.0);
            out.set_conductance(16, 1, lane, 0.0);
            out.set_conductance(16, 2, lane, d2_n111);
            out.set_conductance(16, 3, lane, 0.0);
            out.set_conductance(16, 4, lane, 0.0);
            out.set_conductance(16, 5, lane, 0.0);
            out.set_conductance(16, 6, lane, 0.0);
            out.set_conductance(16, 7, lane, d7_n111);
            out.set_conductance(16, 8, lane, 0.0);
            out.set_conductance(16, 9, lane, 0.0);
            out.set_conductance(16, 10, lane, 0.0);
            out.set_conductance(16, 11, lane, 0.0);
            out.set_conductance(16, 12, lane, 0.0);
            out.set_conductance(16, 13, lane, 0.0);
            out.set_conductance(16, 14, lane, 0.0);
            out.set_conductance(16, 15, lane, 0.0);
            out.set_conductance(16, 16, lane, 0.0);
            out.set_conductance(16, 17, lane, 0.0);
            out.set_conductance(16, 18, lane, 0.0);
            out.set_current(17, lane, n114);
            out.set_conductance(17, 0, lane, 0.0);
            out.set_conductance(17, 1, lane, 0.0);
            out.set_conductance(17, 2, lane, 0.0);
            out.set_conductance(17, 3, lane, 0.0);
            out.set_conductance(17, 4, lane, d4_n114);
            out.set_conductance(17, 5, lane, 0.0);
            out.set_conductance(17, 6, lane, 0.0);
            out.set_conductance(17, 7, lane, 0.0);
            out.set_conductance(17, 8, lane, 0.0);
            out.set_conductance(17, 9, lane, 0.0);
            out.set_conductance(17, 10, lane, d10_n114);
            out.set_conductance(17, 11, lane, d11_n114);
            out.set_conductance(17, 12, lane, d12_n114);
            out.set_conductance(17, 13, lane, d13_n114);
            out.set_conductance(17, 14, lane, d14_n114);
            out.set_conductance(17, 15, lane, 0.0);
            out.set_conductance(17, 16, lane, 0.0);
            out.set_conductance(17, 17, lane, 0.0);
            out.set_conductance(17, 18, lane, 0.0);
            out.set_current(18, lane, n117);
            out.set_conductance(18, 0, lane, 0.0);
            out.set_conductance(18, 1, lane, 0.0);
            out.set_conductance(18, 2, lane, 0.0);
            out.set_conductance(18, 3, lane, 0.0);
            out.set_conductance(18, 4, lane, 0.0);
            out.set_conductance(18, 5, lane, d5_n117);
            out.set_conductance(18, 6, lane, 0.0);
            out.set_conductance(18, 7, lane, 0.0);
            out.set_conductance(18, 8, lane, 0.0);
            out.set_conductance(18, 9, lane, 0.0);
            out.set_conductance(18, 10, lane, 0.0);
            out.set_conductance(18, 11, lane, 0.0);
            out.set_conductance(18, 12, lane, 0.0);
            out.set_conductance(18, 13, lane, 0.0);
            out.set_conductance(18, 14, lane, 0.0);
            out.set_conductance(18, 15, lane, d15_n117);
            out.set_conductance(18, 16, lane, 0.0);
            out.set_conductance(18, 17, lane, 0.0);
            out.set_conductance(18, 18, lane, 0.0);
            if !n102.is_finite()
                || !n109.is_finite()
                || !n124.is_finite()
                || !n130.is_finite()
                || !n141.is_finite()
                || !n15.is_finite()
                || !n152.is_finite()
                || !n162.is_finite()
                || !n172.is_finite()
                || !n18.is_finite()
                || !n182.is_finite()
                || !n192.is_finite()
                || !n202.is_finite()
                || !n212.is_finite()
                || bad_n141
                || bad_n216
                || n20 != 0 && !n29.is_finite()
                || n35 != 0 && !n46.is_finite()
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
            let n7: f64 = self.columns.lim[lane];
            let n13: f64 = v[6 * lanes + lane];
            let d6_n13 = 1.0;
            let n15: f64 = v[7 * lanes + lane];
            let d7_n15 = 1.0;
            let n16: f64 = v[3 * lanes + lane];
            let n19: i32 = 0;
            let n20: i32 = i32::from(n1 != n19);
            let n23: f64 = 1.0;
            let n24: f64 = n16 - n23;
            let n25: f64 = n24.sqrt();
            let bad_n25 = support::Domain::Nonnegative.excludes(f64::from(n24), 0.0);
            let n26: f64 = v[8 * lanes + lane];
            let d8_n26 = 1.0;
            let n35: i32 = 0;
            let n38: i32 = 0;
            let n39: f64 = f64::from(n38);
            let n40: f64 = 1.0;
            let n41: f64 = -n40;
            let n42: f64 = n41.sqrt();
            let bad_n42 = support::Domain::Nonnegative.excludes(f64::from(n41), 0.0);
            let n43: f64 = v[9 * lanes + lane];
            let d9_n43 = 1.0;
            let n55: i32 = 0;
            let n56: f64 = f64::from(n55);
            let n57: f64 = v[10 * lanes + lane];
            let d10_n57 = 1.0;
            let n60: i32 = 0;
            let n61: f64 = f64::from(n60);
            let n62: f64 = self.columns.temperature[lane];
            let n63: f64 = 1e-12;
            let n64: f64 = n62 * n63;
            let n65: f64 = v[11 * lanes + lane];
            let d11_n65 = 1.0;
            let n69: i32 = 0;
            let n70: f64 = f64::from(n69);
            let n71: f64 = 1e-12;
            let n72: f64 = 1.0;
            let n73: f64 = v[0 * lanes + lane];
            let n74: f64 = n73 * n73;
            let n75: f64 = n72 + n74;
            let n76: f64 = n71 * n75;
            let n77: f64 = v[12 * lanes + lane];
            let d12_n77 = 1.0;
            let n81: i32 = 0;
            let n82: f64 = f64::from(n81);
            let n83: f64 = n7 - n73;
            let n84: f64 = n83.sqrt();
            let bad_n84 = support::Domain::Nonnegative.excludes(f64::from(n83), 0.0);
            let n85: f64 = 0.0;
            let n86: i32 = i32::from(n84 == n85);
            let bad_n86 = bad_n84;
            let n87: f64 = 2e-12;
            let n88: f64 = 1e-12;
            let n89: f64 = support::choose(n86 == 0, n87, n88);
            let bad_n89 = bad_n86;
            let n90: f64 = v[13 * lanes + lane];
            let d13_n90 = 1.0;
            let n94: i32 = 0;
            let n95: f64 = f64::from(n94);
            let n97: f64 = 1e-12;
            let n98: f64 = n7 - n73;
            let n99: f64 = n98.sqrt();
            let bad_n99 = support::Domain::Nonnegative.excludes(f64::from(n98), 0.0);
            let n100: f64 = n97 * n99;
            let bad_n100 = bad_n99;
            let n101: f64 = v[14 * lanes + lane];
            let d14_n101 = 1.0;
            let n105: f64 = v[1 * lanes + lane];
            let n106: f64 = 0.5;
            let n107: i32 = i32::from(n105 > n106);
            let n108: f64 = f64::from(n107);
            let n109: f64 = v[15 * lanes + lane];
            let d15_n109 = 1.0;
            let n213: f64 = 0.0;
            let n214: f64 = support::choose(n20 == 0, n26, n213);
            let d8_n214 = support::choose(n20 == 0, d8_n26, 0.0);
            let n217: f64 = 0.0;
            let n218: f64 = support::choose(n35 == 0, n43, n217);
            let d9_n218 = support::choose(n35 == 0, d9_n43, 0.0);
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
            out.set_capacitance(0, 16, lane, 0.0);
            out.set_capacitance(0, 17, lane, 0.0);
            out.set_capacitance(0, 18, lane, 0.0);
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
            out.set_capacitance(1, 16, lane, 0.0);
            out.set_capacitance(1, 17, lane, 0.0);
            out.set_capacitance(1, 18, lane, 0.0);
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
            out.set_capacitance(2, 16, lane, 0.0);
            out.set_capacitance(2, 17, lane, 0.0);
            out.set_capacitance(2, 18, lane, 0.0);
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
            out.set_capacitance(3, 16, lane, 0.0);
            out.set_capacitance(3, 17, lane, 0.0);
            out.set_capacitance(3, 18, lane, 0.0);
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
            out.set_capacitance(4, 16, lane, 0.0);
            out.set_capacitance(4, 17, lane, 0.0);
            out.set_capacitance(4, 18, lane, 0.0);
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
            out.set_capacitance(5, 16, lane, 0.0);
            out.set_capacitance(5, 17, lane, 0.0);
            out.set_capacitance(5, 18, lane, 0.0);
            out.set_charge(6, lane, n13);
            out.set_capacitance(6, 0, lane, 0.0);
            out.set_capacitance(6, 1, lane, 0.0);
            out.set_capacitance(6, 2, lane, 0.0);
            out.set_capacitance(6, 3, lane, 0.0);
            out.set_capacitance(6, 4, lane, 0.0);
            out.set_capacitance(6, 5, lane, 0.0);
            out.set_capacitance(6, 6, lane, d6_n13);
            out.set_capacitance(6, 7, lane, 0.0);
            out.set_capacitance(6, 8, lane, 0.0);
            out.set_capacitance(6, 9, lane, 0.0);
            out.set_capacitance(6, 10, lane, 0.0);
            out.set_capacitance(6, 11, lane, 0.0);
            out.set_capacitance(6, 12, lane, 0.0);
            out.set_capacitance(6, 13, lane, 0.0);
            out.set_capacitance(6, 14, lane, 0.0);
            out.set_capacitance(6, 15, lane, 0.0);
            out.set_capacitance(6, 16, lane, 0.0);
            out.set_capacitance(6, 17, lane, 0.0);
            out.set_capacitance(6, 18, lane, 0.0);
            out.set_charge(7, lane, n15);
            out.set_capacitance(7, 0, lane, 0.0);
            out.set_capacitance(7, 1, lane, 0.0);
            out.set_capacitance(7, 2, lane, 0.0);
            out.set_capacitance(7, 3, lane, 0.0);
            out.set_capacitance(7, 4, lane, 0.0);
            out.set_capacitance(7, 5, lane, 0.0);
            out.set_capacitance(7, 6, lane, 0.0);
            out.set_capacitance(7, 7, lane, d7_n15);
            out.set_capacitance(7, 8, lane, 0.0);
            out.set_capacitance(7, 9, lane, 0.0);
            out.set_capacitance(7, 10, lane, 0.0);
            out.set_capacitance(7, 11, lane, 0.0);
            out.set_capacitance(7, 12, lane, 0.0);
            out.set_capacitance(7, 13, lane, 0.0);
            out.set_capacitance(7, 14, lane, 0.0);
            out.set_capacitance(7, 15, lane, 0.0);
            out.set_capacitance(7, 16, lane, 0.0);
            out.set_capacitance(7, 17, lane, 0.0);
            out.set_capacitance(7, 18, lane, 0.0);
            out.set_charge(8, lane, n214);
            out.set_capacitance(8, 0, lane, 0.0);
            out.set_capacitance(8, 1, lane, 0.0);
            out.set_capacitance(8, 2, lane, 0.0);
            out.set_capacitance(8, 3, lane, 0.0);
            out.set_capacitance(8, 4, lane, 0.0);
            out.set_capacitance(8, 5, lane, 0.0);
            out.set_capacitance(8, 6, lane, 0.0);
            out.set_capacitance(8, 7, lane, 0.0);
            out.set_capacitance(8, 8, lane, d8_n214);
            out.set_capacitance(8, 9, lane, 0.0);
            out.set_capacitance(8, 10, lane, 0.0);
            out.set_capacitance(8, 11, lane, 0.0);
            out.set_capacitance(8, 12, lane, 0.0);
            out.set_capacitance(8, 13, lane, 0.0);
            out.set_capacitance(8, 14, lane, 0.0);
            out.set_capacitance(8, 15, lane, 0.0);
            out.set_capacitance(8, 16, lane, 0.0);
            out.set_capacitance(8, 17, lane, 0.0);
            out.set_capacitance(8, 18, lane, 0.0);
            out.set_charge(9, lane, n218);
            out.set_capacitance(9, 0, lane, 0.0);
            out.set_capacitance(9, 1, lane, 0.0);
            out.set_capacitance(9, 2, lane, 0.0);
            out.set_capacitance(9, 3, lane, 0.0);
            out.set_capacitance(9, 4, lane, 0.0);
            out.set_capacitance(9, 5, lane, 0.0);
            out.set_capacitance(9, 6, lane, 0.0);
            out.set_capacitance(9, 7, lane, 0.0);
            out.set_capacitance(9, 8, lane, 0.0);
            out.set_capacitance(9, 9, lane, d9_n218);
            out.set_capacitance(9, 10, lane, 0.0);
            out.set_capacitance(9, 11, lane, 0.0);
            out.set_capacitance(9, 12, lane, 0.0);
            out.set_capacitance(9, 13, lane, 0.0);
            out.set_capacitance(9, 14, lane, 0.0);
            out.set_capacitance(9, 15, lane, 0.0);
            out.set_capacitance(9, 16, lane, 0.0);
            out.set_capacitance(9, 17, lane, 0.0);
            out.set_capacitance(9, 18, lane, 0.0);
            out.set_charge(10, lane, n57);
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
            out.set_capacitance(10, 10, lane, d10_n57);
            out.set_capacitance(10, 11, lane, 0.0);
            out.set_capacitance(10, 12, lane, 0.0);
            out.set_capacitance(10, 13, lane, 0.0);
            out.set_capacitance(10, 14, lane, 0.0);
            out.set_capacitance(10, 15, lane, 0.0);
            out.set_capacitance(10, 16, lane, 0.0);
            out.set_capacitance(10, 17, lane, 0.0);
            out.set_capacitance(10, 18, lane, 0.0);
            out.set_charge(11, lane, n65);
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
            out.set_capacitance(11, 11, lane, d11_n65);
            out.set_capacitance(11, 12, lane, 0.0);
            out.set_capacitance(11, 13, lane, 0.0);
            out.set_capacitance(11, 14, lane, 0.0);
            out.set_capacitance(11, 15, lane, 0.0);
            out.set_capacitance(11, 16, lane, 0.0);
            out.set_capacitance(11, 17, lane, 0.0);
            out.set_capacitance(11, 18, lane, 0.0);
            out.set_charge(12, lane, n77);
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
            out.set_capacitance(12, 12, lane, d12_n77);
            out.set_capacitance(12, 13, lane, 0.0);
            out.set_capacitance(12, 14, lane, 0.0);
            out.set_capacitance(12, 15, lane, 0.0);
            out.set_capacitance(12, 16, lane, 0.0);
            out.set_capacitance(12, 17, lane, 0.0);
            out.set_capacitance(12, 18, lane, 0.0);
            out.set_charge(13, lane, n90);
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
            out.set_capacitance(13, 13, lane, d13_n90);
            out.set_capacitance(13, 14, lane, 0.0);
            out.set_capacitance(13, 15, lane, 0.0);
            out.set_capacitance(13, 16, lane, 0.0);
            out.set_capacitance(13, 17, lane, 0.0);
            out.set_capacitance(13, 18, lane, 0.0);
            out.set_charge(14, lane, n101);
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
            out.set_capacitance(14, 14, lane, d14_n101);
            out.set_capacitance(14, 15, lane, 0.0);
            out.set_capacitance(14, 16, lane, 0.0);
            out.set_capacitance(14, 17, lane, 0.0);
            out.set_capacitance(14, 18, lane, 0.0);
            out.set_charge(15, lane, n109);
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
            out.set_capacitance(15, 15, lane, d15_n109);
            out.set_capacitance(15, 16, lane, 0.0);
            out.set_capacitance(15, 17, lane, 0.0);
            out.set_capacitance(15, 18, lane, 0.0);
            out.set_charge(16, lane, 0.0);
            out.set_capacitance(16, 0, lane, 0.0);
            out.set_capacitance(16, 1, lane, 0.0);
            out.set_capacitance(16, 2, lane, 0.0);
            out.set_capacitance(16, 3, lane, 0.0);
            out.set_capacitance(16, 4, lane, 0.0);
            out.set_capacitance(16, 5, lane, 0.0);
            out.set_capacitance(16, 6, lane, 0.0);
            out.set_capacitance(16, 7, lane, 0.0);
            out.set_capacitance(16, 8, lane, 0.0);
            out.set_capacitance(16, 9, lane, 0.0);
            out.set_capacitance(16, 10, lane, 0.0);
            out.set_capacitance(16, 11, lane, 0.0);
            out.set_capacitance(16, 12, lane, 0.0);
            out.set_capacitance(16, 13, lane, 0.0);
            out.set_capacitance(16, 14, lane, 0.0);
            out.set_capacitance(16, 15, lane, 0.0);
            out.set_capacitance(16, 16, lane, 0.0);
            out.set_capacitance(16, 17, lane, 0.0);
            out.set_capacitance(16, 18, lane, 0.0);
            out.set_charge(17, lane, 0.0);
            out.set_capacitance(17, 0, lane, 0.0);
            out.set_capacitance(17, 1, lane, 0.0);
            out.set_capacitance(17, 2, lane, 0.0);
            out.set_capacitance(17, 3, lane, 0.0);
            out.set_capacitance(17, 4, lane, 0.0);
            out.set_capacitance(17, 5, lane, 0.0);
            out.set_capacitance(17, 6, lane, 0.0);
            out.set_capacitance(17, 7, lane, 0.0);
            out.set_capacitance(17, 8, lane, 0.0);
            out.set_capacitance(17, 9, lane, 0.0);
            out.set_capacitance(17, 10, lane, 0.0);
            out.set_capacitance(17, 11, lane, 0.0);
            out.set_capacitance(17, 12, lane, 0.0);
            out.set_capacitance(17, 13, lane, 0.0);
            out.set_capacitance(17, 14, lane, 0.0);
            out.set_capacitance(17, 15, lane, 0.0);
            out.set_capacitance(17, 16, lane, 0.0);
            out.set_capacitance(17, 17, lane, 0.0);
            out.set_capacitance(17, 18, lane, 0.0);
            out.set_charge(18, lane, 0.0);
            out.set_capacitance(18, 0, lane, 0.0);
            out.set_capacitance(18, 1, lane, 0.0);
            out.set_capacitance(18, 2, lane, 0.0);
            out.set_capacitance(18, 3, lane, 0.0);
            out.set_capacitance(18, 4, lane, 0.0);
            out.set_capacitance(18, 5, lane, 0.0);
            out.set_capacitance(18, 6, lane, 0.0);
            out.set_capacitance(18, 7, lane, 0.0);
            out.set_capacitance(18, 8, lane, 0.0);
            out.set_capacitance(18, 9, lane, 0.0);
            out.set_capacitance(18, 10, lane, 0.0);
            out.set_capacitance(18, 11, lane, 0.0);
            out.set_capacitance(18, 12, lane, 0.0);
            out.set_capacitance(18, 13, lane, 0.0);
            out.set_capacitance(18, 14, lane, 0.0);
            out.set_capacitance(18, 15, lane, 0.0);
            out.set_capacitance(18, 16, lane, 0.0);
            out.set_capacitance(18, 17, lane, 0.0);
            out.set_capacitance(18, 18, lane, 0.0);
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
                    initialized: (n20 != 0),
                    held: (n20 != 0) && (n25 != 0.0),
                    tolerance: if n20 != 0 { Some(n3) } else { None },
                },
            );
            out.set_integral(
                9,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: (n35 != 0),
                    held: (n35 != 0) && (n39 != 0.0),
                    tolerance: if n35 != 0 {
                        Some(if bad_n42 { f64::NAN } else { n42 })
                    } else {
                        None
                    },
                },
            );
            out.set_integral(
                10,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n56 != 0.0),
                    tolerance: Some(n3),
                },
            );
            out.set_integral(
                11,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n61 != 0.0),
                    tolerance: Some(n64),
                },
            );
            out.set_integral(
                12,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n70 != 0.0),
                    tolerance: Some(n76),
                },
            );
            out.set_integral(
                13,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n82 != 0.0),
                    tolerance: Some(if bad_n89 { f64::NAN } else { n89 }),
                },
            );
            out.set_integral(
                14,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n95 != 0.0),
                    tolerance: Some(if bad_n100 { f64::NAN } else { n100 }),
                },
            );
            out.set_integral(
                15,
                lane,
                capsaicin::newton::IntegralState {
                    initialized: true,
                    held: (n108 != 0.0),
                    tolerance: None,
                },
            );
            if !n101.is_finite()
                || !n109.is_finite()
                || !n13.is_finite()
                || !n15.is_finite()
                || !n214.is_finite()
                || !n218.is_finite()
                || !n57.is_finite()
                || !n65.is_finite()
                || !n77.is_finite()
                || !n90.is_finite()
                || (n20 != 0) && bad_n25
            {
                support::invalidate_charge(out, lane);
            }
        }
    }
}
