/* capsaicin.2amlogic.com interactive BSIM4 DC, sparse MNA, Newton & Monte Carlo workbench.
 * Drives capsaicin_wasm.wasm (wasm32-wasip1) inside workbench-worker.js using a zero-dependency
 * JSON stdin/stdout protocol and renders live SVG curve-tracer plots, CSC sparsity matrices,
 * damped Newton convergence traces, and Philox 4x64 Monte Carlo distributions.
 */
"use strict";

const SVG_NS = "http://www.w3.org/2000/svg";

const PALETTE = {
  night950: "#0b0e13",
  night900: "#10141b",
  night800: "#161b24",
  night700: "#232a36",
  fog400: "#8d97a5",
  fog200: "#c6cdd6",
  orange: "#ffa028",
  orangeDim: "#cc7d1a",
  cyan: "#3ee0e8",
  cyanDim: "#2aa8b0",
  red: "#ff4d4d"
};

const MONO_FONT = "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

const BSIM4_PRESETS = {
  nmos_180nm: {
    label: "nch_1v8",
    polarity: "nmos",
    vdd: 1.8,
    w_um: 2.0,
    l_um: 0.18,
    nf: 1,
    vgs: 1.1,
    vds: 1.2,
    vbs: 0.0,
    temp_c: 27,
    version: 4.5,
    mobmod: 0,
    vth0: 0.42,
    toxe_nm: 3.2,
    u0: 0.042,
    rdsw: 180,
    pclm: 1.15,
    eta0: 0.065,
    nfactor: 1.15,
    vsat: 105000,
    card: `* 180 nm 1.8 V logic nMOS: BSIM4.5.0 card for capsaicin::bsim4
.model nch_1v8 nmos (
+ level=54 version=4.5 mobmod=0 rdsmod=0
+ vth0=0.42 k1=0.52 k2=-0.015 toxe=3.2n
+ u0=0.042 ua=1.1e-9 ub=2.2e-19 uc=-4.65e-11 ud=0
+ vsat=1.05e5 rdsw=180 prwg=0.5
+ nfactor=1.15 voff=-0.085 cdsc=2.4e-4
+ dvt0=2.1 dvt1=0.54 dvt2=-0.032 lpe0=1.2e-7
+ eta0=0.065 etab=-0.05 dsub=0.56
+ pclm=1.15 pdiblc1=0.32 pdiblc2=0.0086 drout=0.56
+ pscbe1=4.2e8 pscbe2=1.0e-5
+ alpha0=2.5e-7 beta0=28.0
+ kt1=-0.11 kt2=0.022 ute=-1.5 at=3.3e4
+ )`
  },

  nmos_hv_46: {
    label: "nch_io_3v3",
    polarity: "nmos",
    vdd: 3.3,
    w_um: 10.0,
    l_um: 0.5,
    nf: 2,
    vgs: 1.9,
    vds: 2.4,
    vbs: -0.4,
    temp_c: 27,
    version: 4.62,
    mobmod: 2,
    vth0: 0.62,
    toxe_nm: 6.8,
    u0: 0.052,
    rdsw: 260,
    pclm: 0.95,
    eta0: 0.035,
    nfactor: 1.08,
    vsat: 95000,
    card: `* 3.3 V thick-oxide analog I/O nMOS: BSIM4.62 universal mobility + rdsmod=1
.model nch_io_3v3 nmos (
+ level=54 version=4.62 mobmod=2 rdsmod=1
+ vth0=0.62 k1=0.68 k2=-0.022 toxe=6.8n
+ u0=0.052 ua=1.4e-15 uc=-4.65e-17 ud=0 eu=1.67
+ vsat=9.5e4 rdsw=260 rdw=130 rsw=130
+ nfactor=1.08 voff=-0.09
+ dvt0=1.8 dvt1=0.48 dvt2=-0.025
+ eta0=0.035 etab=-0.04 dsub=0.56
+ pclm=0.95 pdiblc1=0.22 pdiblc2=0.006 drout=0.56
+ pscbe1=4.8e8 pscbe2=8.0e-6
+ alpha0=1.8e-7 beta0=30.0
+ kt1=-0.13 ute=-1.5 at=3.3e4
+ )`
  },

  nmos_rf_body: {
    label: "nch_rf_4f",
    polarity: "nmos",
    vdd: 1.8,
    w_um: 16.0,
    l_um: 0.15,
    nf: 4,
    vgs: 1.15,
    vds: 1.6,
    vbs: 0.0,
    temp_c: 27,
    version: 4.5,
    mobmod: 0,
    vth0: 0.37,
    toxe_nm: 2.9,
    u0: 0.046,
    rdsw: 150,
    pclm: 1.25,
    eta0: 0.075,
    nfactor: 1.18,
    vsat: 115000,
    card: `* Multi-finger RF nMOS: BSIM4.5 5-resistor substrate network (rbodymod=1, tempmod=1)
.model nch_rf_4f nmos (
+ level=54 version=4.5 mobmod=0 rdsmod=0
+ rbodymod=1 rbpb=45 rbps=55 rbpd=55 rbsb=90 rbdb=90 gbmin=1e-12
+ tempmod=1 at=1.2e-3 prt=1.5e-3 ua1=1.0e-3 ub1=0 uc1=0 ud1=0
+ vth0=0.37 k1=0.48 k2=-0.012 toxe=2.9n
+ u0=0.046 ua=1.0e-9 ub=2.0e-19 uc=-4.65e-11 ud=0
+ vsat=1.15e5 rdsw=150
+ nfactor=1.18 voff=-0.08
+ eta0=0.075 dsub=0.56
+ pclm=1.25 pdiblc1=0.35 pdiblc2=0.009 drout=0.56
+ pscbe1=3.9e8 pscbe2=1.2e-5
+ alpha0=3.5e-7 beta0=26.0
+ )`
  },

  pmos_180nm: {
    label: "pch_1v8",
    polarity: "pmos",
    vdd: 1.8,
    w_um: 4.0,
    l_um: 0.18,
    nf: 1,
    vgs: -1.1,
    vds: -1.2,
    vbs: 0.0,
    temp_c: 27,
    version: 4.5,
    mobmod: 0,
    vth0: -0.44,
    toxe_nm: 3.4,
    u0: 0.018,
    rdsw: 320,
    pclm: 1.3,
    eta0: 0.07,
    nfactor: 1.18,
    vsat: 85000,
    card: `* 180 nm 1.8 V logic pMOS: BSIM4.5.0 p-channel card (mirrored negative biases)
.model pch_1v8 pmos (
+ level=54 version=4.5 mobmod=0 rdsmod=0
+ vth0=-0.44 k1=0.55 k2=0.012 toxe=3.4n
+ u0=0.018 ua=1.3e-9 ub=1.8e-19 uc=-4.65e-11 ud=0
+ vsat=8.5e4 rdsw=320 prwg=0.4
+ nfactor=1.18 voff=-0.09
+ dvt0=2.0 dvt1=0.52 dvt2=-0.03
+ eta0=0.070 etab=-0.05 dsub=0.56
+ pclm=1.30 pdiblc1=0.28 pdiblc2=0.008 drout=0.56
+ pscbe1=4.5e8 pscbe2=8.0e-6
+ alpha0=1.2e-7 beta0=30.0
+ kt1=-0.11 kt2=0.022 ute=-1.3 at=3.3e4
+ )`
  }
};

const NEWTON_PRESETS = {
  hard_diode_ladder: {
    label: "hard_diode_ladder",
    limiting: true,
    supply_scale: 1.0,
    mc_sigma_pct: 6.0,
    mc_samples: 256,
    mc_target: "v(n1)",
    deck: `Hard-driven 30 V 3-stage Shockley diode ladder
* Plain Newton proposes ~30 V across d1 on step 1 -> exp(1160) NonFinite overflow.
* SPICE pnjlim logarithmic junction limiting clamps step 1 to ~0.18 V and converges in 11 solves.
.param v_sup=30 r_drive=10 r_link=470 r_bleed=4.7k

Vsup in 0 {v_sup}
R1 in n1 {r_drive}
R2 n1 n2 {r_link}
R3 n2 n3 {r_link}
Rbleed n3 0 {r_bleed}

* @block diode d1 n1 n2 is=1e-14 n=1.0
* @block diode d2 n2 0  is=1.5e-14 n=1.04
* @block diode d3 n3 0  is=8e-15 n=1.02
.op`
  },

  fet_bulk_stage: {
    label: "fet_bulk_stage",
    limiting: true,
    supply_scale: 1.0,
    mc_sigma_pct: 5.0,
    mc_samples: 256,
    mc_target: "v(drain)",
    deck: `4-terminal FET stage with co-limited dual bulk junctions and CCVS current monitor
* Exercises capsaicin-netlist .subckt expansion + structurally asymmetric 10x10 CSC MNA matrix.
* Toggle Limit OFF in toolbar to watch Direct Newton stall (100 iters) and GminStepping rescue it.
.subckt bias_divider vhi tap vlo params: r_top=1k r_bot=100k
Rtop vhi tap {r_top}
Rbot tap vlo {r_bot}
.ends

Vdd dd 0 5.0
Vsense dd d_sup 0
Vg gate 0 3.0
Xbulk dd bulk 0 bias_divider r_top=1k r_bot=120k
Rd d_sup drain 1.0k
Hmon v_mon 0 Vsense 500.0
Rmon v_mon 0 10k

* @block fet_bulk m1 drain gate 0 bulk beta=1.0e-3 vth=1.0 lambda=0.02 is=1e-14 n=1.0
.op`
  },

  tunnel_cubic_cycle: {
    label: "tunnel_cubic_cycle",
    limiting: true,
    supply_scale: 1.0,
    mc_sigma_pct: 5.0,
    mc_samples: 256,
    mc_target: "v(a)",
    deck: `Negative-differential-resistance cubic Newton limit cycle (i = v^3 - 2v)
* From v(a) = 0 V, slope -2 S jumps to +1 V, whose tangent jumps back to 0 V: an exact period-2 cycle.
* Both Direct Newton and gmin Stepping oscillate for 100 solves; Source Stepping crosses the 0.544x fold to -1.769 V.
.param i_drive=2.0

Idrive a 0 {i_drive}
Ebuf mon 0 a 0 1.0
Rload mon tap 2.0k
Rtap tap 0 2.0k

* @block cubic ndr1 a 0 g=-2.0 b=1.0 gmin=1
.op`
  },

  diff_pair_mismatch: {
    label: "diff_pair_mismatch",
    limiting: true,
    supply_scale: 1.0,
    mc_sigma_pct: 5.0,
    mc_samples: 256,
    mc_target: "v(out_diff)",
    deck: `Matched 2-lane SoA FET differential pair with Pelgrom threshold mismatch
* 15x15 asymmetric CSC MNA matrix; Philox streams 1..4 inject independent per-FET Vth & beta mismatch.
.subckt load_pair vdd op on params: r_load=2.5k
Rlp vdd op {r_load}
Rln vdd on {r_load}
.ends

Vdd dd 0 3.3
Vsense dd sup_s 0
Vin_p inp 0 1.65
Vin_n inn 0 1.65
Xloads sup_s out_p out_n load_pair r_load=2.4k
Itail tail 0 1.2m
Rtail tail 0 50k
Ediff out_diff 0 out_p out_n 1.0
Hcurr cur_mon 0 Vsense 1000.0
Rmon cur_mon 0 10k

* @block fet m_left  out_p inp tail beta=2.2e-3 vth=0.65 lambda=0.03
* @block fet m_right out_n inn tail beta=2.2e-3 vth=0.65 lambda=0.03
* @block diode d_clamp tail 0 is=1e-15 n=1.05
.op`
  }
};

const state = {
  mode: "bsim4",
  worker: null,
  wasmBytes: 0,
  reqCounter: 0,
  inFlightId: null,
  queuedJob: null,

  bsim4: {
    presetKey: "nmos_180nm",
    activeTab: "bias",
    polarity: "nmos",
    vdd: 1.8,
    w_um: 2.0,
    l_um: 0.18,
    nf: 1,
    vgs: 1.1,
    vds: 1.2,
    vbs: 0.0,
    temp_c: 27,
    version: 4.5,
    mobmod: 0,
    vth0: 0.42,
    toxe_nm: 3.2,
    u0: 0.042,
    rdsw: 180,
    pclm: 1.15,
    eta0: 0.065,
    nfactor: 1.15,
    vsat: 105000,
    useOverrides: true,
    lastResponse: null
  },

  newton: {
    presetKey: "hard_diode_ladder",
    activeTab: "tables",
    limiting: true,
    supply_scale: 1.0,
    reltol: 1e-9,
    mc_samples: 256,
    mc_sigma_pct: 6.0,
    mc_seed: 20260204,
    mc_target: "v(n1)",
    selectedMnaSlot: null,
    lastResponse: null
  }
};

const dom = {};

function el(id) {
  return document.getElementById(id);
}

function svgEl(tag, attrs = {}, text = null) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) {
      node.setAttribute(k, String(v));
    }
  }
  if (text !== null) {
    node.textContent = text;
  }
  return node;
}

function fmtEng(val, unit = "", digits = 3) {
  if (val === null || val === undefined || !Number.isFinite(val)) return "--";
  const abs = Math.abs(val);
  if (abs === 0) return `0 ${unit}`.trim();
  const prefixes = [
    { scale: 1e9, sym: "G" },
    { scale: 1e6, sym: "M" },
    { scale: 1e3, sym: "k" },
    { scale: 1, sym: "" },
    { scale: 1e-3, sym: "m" },
    { scale: 1e-6, sym: "\u00b5" },
    { scale: 1e-9, sym: "n" },
    { scale: 1e-12, sym: "p" },
    { scale: 1e-15, sym: "f" }
  ];
  for (const p of prefixes) {
    if (abs >= p.scale * 0.9995) {
      const scaled = val / p.scale;
      const prec = Math.abs(scaled) >= 100 ? Math.max(1, digits - 2) : Math.abs(scaled) >= 10 ? Math.max(1, digits - 1) : digits;
      return `${scaled.toFixed(prec)} ${p.sym}${unit}`.trim();
    }
  }
  return `${val.toExponential(2)} ${unit}`.trim();
}

function fmtSci(val, digits = 2) {
  if (val === null || val === undefined || !Number.isFinite(val)) return "--";
  if (val === 0) return "0";
  return val.toExponential(digits);
}

function bindDom() {
  dom.engineStatus = el("engine-status");
  dom.statusText = el("status-text");
  dom.statusMeta = el("status-meta");
  dom.errorBanner = el("error-banner");
  dom.wasmReadouts = Array.from(document.querySelectorAll(".wasm-readout"));

  dom.modeTabBsim4 = el("mode-tab-bsim4");
  dom.modeTabNewton = el("mode-tab-newton");
  dom.viewBsim4 = el("view-bsim4");
  dom.viewNewton = el("view-newton");

  dom.bTabBtns = Array.from(document.querySelectorAll("[data-btab]"));
  dom.bTabPanes = {
    bias: el("btab-pane-bias"),
    params: el("btab-pane-params"),
    card: el("btab-pane-card")
  };

  dom.nTabBtns = Array.from(document.querySelectorAll("[data-ntab]"));
  dom.nTabPanes = {
    tables: el("ntab-pane-tables"),
    deck: el("ntab-pane-deck")
  };

  dom.bCardBadge = el("bsim4-card-badge");
  dom.bPresetBtns = Array.from(document.querySelectorAll("[data-bpreset]"));
  dom.bResetBtn = el("bsim4-reset-btn");
  dom.bCardEditor = el("bsim4-card-editor");
  dom.bEvalBtn = el("bsim4-eval-btn");
  dom.bCopyJsonBtn = el("bsim4-copy-json-btn");
  dom.bCopyJsonTop = el("bsim4-copy-json-top");
  dom.bMobmodBtns = Array.from(document.querySelectorAll("[data-mobmod]"));
  dom.bVerBtns = Array.from(document.querySelectorAll("[data-bver]"));

  dom.bPairs = {
    w_um: [el("b-w-slider"), el("b-w-num")],
    l_um: [el("b-l-slider"), el("b-l-num")],
    vgs: [el("b-vgs-slider"), el("b-vgs-num")],
    vds: [el("b-vds-slider"), el("b-vds-num")],
    vbs: [el("b-vbs-slider"), el("b-vbs-num")],
    temp_c: [el("b-temp-slider"), el("b-temp-num")],
    vth0: [el("b-vth0-slider"), el("b-vth0-num")],
    toxe_nm: [el("b-toxe-slider"), el("b-toxe-num")],
    u0: [el("b-u0-slider"), el("b-u0-num")],
    rdsw: [el("b-rdsw-slider"), el("b-rdsw-num")],
    pclm: [el("b-pclm-slider"), el("b-pclm-num")],
    eta0: [el("b-eta0-slider"), el("b-eta0-num")],
    nfactor: [el("b-nfactor-slider"), el("b-nfactor-num")],
    vsat: [el("b-vsat-slider"), el("b-vsat-num")]
  };
  dom.bNfNum = el("b-nf-num");

  dom.bkpiRegionCard = el("bkpi-region-card");
  dom.bkpiId = el("bkpi-id");
  dom.bkpiRegion = el("bkpi-region");
  dom.bkpiVth = el("bkpi-vth");
  dom.bkpiVgsteff = el("bkpi-vgsteff");
  dom.bkpiGm = el("bkpi-gm");
  dom.bkpiGmb = el("bkpi-gmb");
  dom.bkpiGds = el("bkpi-gds");
  dom.bkpiRo = el("bkpi-ro");
  dom.bkpiGmid = el("bkpi-gmid");
  dom.bkpiGain = el("bkpi-gain");
  dom.bkpiVdsat = el("bkpi-vdsat");
  dom.bkpiSs = el("bkpi-ss");

  dom.svgOutputFamily = el("svg-output-family");
  dom.svgTransfer = el("svg-transfer");
  dom.svgConductance = el("svg-conductance");
  dom.svgGmid = el("svg-gmid");
  dom.inspOutput = el("insp-output");
  dom.inspTransfer = el("insp-transfer");
  dom.inspConductance = el("insp-conductance");
  dom.inspGmid = el("insp-gmid");

  dom.nCircuitBadge = el("newton-circuit-badge");
  dom.nPresetBtns = Array.from(document.querySelectorAll("[data-npreset]"));
  dom.nResetBtn = el("newton-reset-btn");
  dom.nScaleSlider = el("n-scale-slider");
  dom.nScaleNum = el("n-scale-num");
  dom.nSigmaSlider = el("n-sigma-slider");
  dom.nSigmaNum = el("n-sigma-num");
  dom.nLimitOn = el("n-limit-on");
  dom.nLimitOff = el("n-limit-off");
  dom.nReltolSelect = el("n-reltol-select");
  dom.nMcSamplesSelect = el("n-mcsamples-select");
  dom.nMcTargetSelect = el("n-mctarget-select");
  dom.nSeedNum = el("n-seed-num");
  dom.nReseedBtn = el("n-reseed-btn");
  dom.nDeckEditor = el("newton-deck-editor");
  dom.nEvalBtn = el("newton-eval-btn");
  dom.nCopyJsonBtn = el("newton-copy-json-btn");
  dom.nTestM1Btn = el("newton-test-m1-btn");

  dom.nkpiStatusCard = el("nkpi-status-card");
  dom.nkpiStatus = el("nkpi-status");
  dom.nkpiPath = el("nkpi-path");
  dom.nkpiIters = el("nkpi-iters");
  dom.nkpiRes = el("nkpi-res");
  dom.nkpiDim = el("nkpi-dim");
  dom.nkpiNnz = el("nkpi-nnz");
  dom.nkpiStrat = el("nkpi-strat");
  dom.nkpiStratSub = el("nkpi-strat-sub");
  dom.nkpiMcMean = el("nkpi-mc-mean");
  dom.nkpiMcStd = el("nkpi-mc-std");
  dom.nkpiAccCard = el("nkpi-acc-card");
  dom.nkpiAcc = el("nkpi-acc");
  dom.nkpiAccSub = el("nkpi-acc-sub");

  dom.svgNewtonTrace = el("svg-newton-trace");
  dom.strategyTbody = el("strategy-tbody");
  dom.svgMnaMatrix = el("svg-mna-matrix");
  dom.inspMna = el("insp-mna");
  dom.svgMcHist = el("svg-mc-hist");
  dom.mcHeaderBadge = el("mc-header-badge");
  dom.inspMc = el("insp-mc");
  dom.mcAuditCol = el("mc-audit-col");
  dom.mcAuditTbody = el("mc-audit-tbody");
  dom.solutionCountBadge = el("solution-count-badge");
  dom.unknownsTbody = el("unknowns-tbody");
}

function switchBsim4Tab(tabId) {
  if (!dom.bTabPanes[tabId]) return;
  state.bsim4.activeTab = tabId;
  for (const btn of dom.bTabBtns) {
    const active = btn.dataset.btab === tabId;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-selected", String(active));
  }
  for (const [k, pane] of Object.entries(dom.bTabPanes)) {
    pane.hidden = k !== tabId;
  }
}

function switchNewtonTab(tabId) {
  if (!dom.nTabPanes[tabId]) return;
  state.newton.activeTab = tabId;
  for (const btn of dom.nTabBtns) {
    const active = btn.dataset.ntab === tabId;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-selected", String(active));
  }
  for (const [k, pane] of Object.entries(dom.nTabPanes)) {
    pane.hidden = k !== tabId;
  }
}

function setStatus(stateKind, text, metaText) {
  dom.engineStatus.setAttribute("data-state", stateKind);
  dom.statusText.textContent = text;
  if (metaText !== undefined) {
    dom.statusMeta.textContent = metaText ? ` (${metaText})` : "";
  }
}

function showError(msg) {
  if (!msg) {
    dom.errorBanner.hidden = true;
    dom.errorBanner.textContent = "";
    return;
  }
  dom.errorBanner.textContent = msg;
  dom.errorBanner.hidden = false;
}

function configureBsim4SliderRanges(polarity, vdd) {
  const isPmos = polarity === "pmos";
  const [vgsS] = dom.bPairs.vgs;
  const [vdsS] = dom.bPairs.vds;
  const [vbsS] = dom.bPairs.vbs;
  const [vthS] = dom.bPairs.vth0;

  if (isPmos) {
    vgsS.min = String(-vdd);
    vgsS.max = "0";
    vdsS.min = String(-vdd);
    vdsS.max = "0";
    vbsS.min = "-0.35";
    vbsS.max = String(vdd);
    vthS.min = "-1.20";
    vthS.max = "-0.05";
  } else {
    vgsS.min = "0";
    vgsS.max = String(vdd);
    vdsS.min = "0";
    vdsS.max = String(vdd);
    vbsS.min = String(-vdd);
    vbsS.max = "0.35";
    vthS.min = "0.05";
    vthS.max = "1.20";
  }
}

function loadBsim4Preset(key) {
  const p = BSIM4_PRESETS[key];
  if (!p) return;
  const b = state.bsim4;
  b.presetKey = key;
  b.polarity = p.polarity;
  b.vdd = p.vdd;
  b.w_um = p.w_um;
  b.l_um = p.l_um;
  b.nf = p.nf;
  b.vgs = p.vgs;
  b.vds = p.vds;
  b.vbs = p.vbs;
  b.temp_c = p.temp_c;
  b.version = p.version;
  b.mobmod = p.mobmod;
  b.vth0 = p.vth0;
  b.toxe_nm = p.toxe_nm;
  b.u0 = p.u0;
  b.rdsw = p.rdsw;
  b.pclm = p.pclm;
  b.eta0 = p.eta0;
  b.nfactor = p.nfactor;
  b.vsat = p.vsat;
  b.useOverrides = true;

  configureBsim4SliderRanges(p.polarity, p.vdd);
  for (const [field, [slider, num]] of Object.entries(dom.bPairs)) {
    slider.value = String(b[field]);
    num.value = String(b[field]);
  }
  dom.bNfNum.value = String(b.nf);
  dom.bCardEditor.value = p.card;

  for (const btn of dom.bPresetBtns) {
    btn.classList.toggle("active", btn.dataset.bpreset === key);
  }
  syncBsim4SelectorButtons();
}

function syncBsim4SelectorButtons() {
  const b = state.bsim4;
  for (const btn of dom.bMobmodBtns) {
    btn.classList.toggle("active", Number(btn.dataset.mobmod) === b.mobmod);
  }
  for (const btn of dom.bVerBtns) {
    btn.classList.toggle("active", Number(btn.dataset.bver) === b.version);
  }
}

function loadNewtonPreset(key) {
  const p = NEWTON_PRESETS[key];
  if (!p) return;
  const n = state.newton;
  n.presetKey = key;
  n.limiting = p.limiting;
  n.supply_scale = p.supply_scale;
  n.mc_sigma_pct = p.mc_sigma_pct;
  n.mc_samples = p.mc_samples;
  n.mc_target = p.mc_target;
  n.selectedMnaSlot = null;

  dom.nDeckEditor.value = p.deck;
  dom.nScaleSlider.value = String(n.supply_scale);
  dom.nScaleNum.value = String(n.supply_scale);
  dom.nSigmaSlider.value = String(n.mc_sigma_pct);
  dom.nSigmaNum.value = String(n.mc_sigma_pct);
  dom.nMcSamplesSelect.value = String(n.mc_samples);
  dom.nLimitOn.classList.toggle("active", n.limiting);
  dom.nLimitOff.classList.toggle("active", !n.limiting);
  dom.nCircuitBadge.textContent = p.label;

  for (const btn of dom.nPresetBtns) {
    btn.classList.toggle("active", btn.dataset.npreset === key);
  }
}

function buildBsim4Payload() {
  const b = state.bsim4;
  const payload = {
    mode: "bsim4",
    model_card: dom.bCardEditor.value,
    w_um: b.w_um,
    l_um: b.l_um,
    nf: b.nf,
    vgs: b.vgs,
    vds: b.vds,
    vbs: b.vbs,
    temp_c: b.temp_c,
    vdd: b.vdd
  };
  if (b.useOverrides) {
    payload.overrides = {
      version: b.version,
      mobmod: b.mobmod,
      vth0: b.vth0,
      toxe: b.toxe_nm * 1.0e-9,
      u0: b.u0,
      rdsw: b.rdsw,
      pclm: b.pclm,
      eta0: b.eta0,
      nfactor: b.nfactor,
      vsat: b.vsat
    };
  }
  return payload;
}

function buildNewtonPayload() {
  const n = state.newton;
  const payload = {
    mode: "newton",
    deck: dom.nDeckEditor.value,
    limiting: n.limiting,
    supply_scale: n.supply_scale,
    reltol: n.reltol,
    mc_samples: n.mc_samples,
    mc_sigma_pct: n.mc_sigma_pct,
    mc_seed: n.mc_seed
  };
  if (n.mc_target) {
    payload.mc_target = n.mc_target;
  }
  return payload;
}

function scheduleRun(targetMode = state.mode) {
  const payload = targetMode === "bsim4" ? buildBsim4Payload() : buildNewtonPayload();
  if (state.inFlightId !== null) {
    state.queuedJob = { targetMode, payload };
    return;
  }
  dispatchJob(targetMode, payload);
}

function dispatchJob(targetMode, payload) {
  if (!state.worker) return;
  const id = ++state.reqCounter;
  state.inFlightId = id;
  state.worker.postMessage({ id, type: "run", payload });
  state.inFlightMode = targetMode;
}

function updateWasmFooter(wallMs) {
  const kb = state.wasmBytes > 0 ? `${Math.round(state.wasmBytes / 1024)} KB` : "";
  const timeStr = Number.isFinite(wallMs) ? `${wallMs.toFixed(1)} ms` : "";
  const meta = [kb, timeStr].filter(Boolean).join(" \u00b7 ");
  setStatus("ready", "WASM \u00b7 READY", meta);
  for (const node of dom.wasmReadouts) {
    node.textContent = meta ? `capsaicin_wasm.wasm (${meta})` : "capsaicin_wasm.wasm";
  }
}

/* ========================================================================= */
/* MODE 01 RENDERERS: BSIM4 CURVE TRACER                                     */
/* ========================================================================= */

function renderBsim4Response(res) {
  state.bsim4.lastResponse = res;
  const op = res.operating_point;
  const mp = res.model_params;
  const isPmos = res.polarity === "pmos";

  if (state.bsim4.polarity !== res.polarity) {
    state.bsim4.polarity = res.polarity;
    configureBsim4SliderRanges(res.polarity, res.vdd_sweep);
  }

  dom.bCardBadge.textContent = `${res.model_name} (${res.release} \u00b7 ${res.polarity} \u00b7 mobmod=${mp.mobmod})`;

  dom.bkpiRegion.textContent = op.region;
  dom.bkpiId.textContent = fmtEng(op.id_a, "A", 3);
  dom.bkpiVth.textContent = `${op.signed_vth_v.toFixed(3)} V`;
  dom.bkpiVgsteff.textContent = `(Vgsteff ${fmtEng(op.vgsteff_v, "V", 2)})`;
  dom.bkpiGm.textContent = fmtEng(op.gm_s, "S", 3);
  dom.bkpiGmb.textContent = `(gmb ${fmtEng(op.gmb_s, "S", 2)})`;
  dom.bkpiGds.textContent = fmtEng(op.gds_s, "S", 3);
  dom.bkpiRo.textContent = op.ro_ohm !== null ? `(ro ${fmtEng(op.ro_ohm, "\u03a9", 2)})` : "";
  dom.bkpiGmid.textContent = op.gm_over_id_per_v !== null ? `${op.gm_over_id_per_v.toFixed(2)} V\u207b\u00b9` : "--";
  dom.bkpiGain.textContent = op.intrinsic_gain !== null ? `(Av0 ${op.intrinsic_gain.toFixed(1)})` : "";
  dom.bkpiVdsat.textContent = `${op.signed_vdsat_v.toFixed(3)} V`;
  const ssStr = op.subthreshold_swing_mv_dec !== null ? `${op.subthreshold_swing_mv_dec.toFixed(1)} mV/dec` : "--";
  dom.bkpiSs.textContent = `(SS ${ssStr})`;

  renderOutputFamilySvg(res, isPmos);
  renderTransferSvg(res, isPmos);
  renderConductanceSvg(res, isPmos);
  renderGmidSvg(res, isPmos);
}

function drawPlotFrame(svg, W, H, pad, xTicks, yLeftTicks, yRightTicks, xTitle, yLeftTitle, yRightTitle) {
  svg.replaceChildren();
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;

  svg.appendChild(
    svgEl("rect", {
      x: pad.l,
      y: pad.t,
      width: plotW,
      height: plotH,
      fill: PALETTE.night950,
      stroke: PALETTE.night700,
      "stroke-width": 1
    })
  );

  for (const t of xTicks) {
    const x = pad.l + t.norm * plotW;
    svg.appendChild(
      svgEl("line", {
        x1: x.toFixed(1),
        y1: pad.t,
        x2: x.toFixed(1),
        y2: pad.t + plotH,
        stroke: PALETTE.night700,
        "stroke-width": 1,
        "stroke-dasharray": "2,3"
      })
    );
    svg.appendChild(
      svgEl(
        "text",
        {
          x: x.toFixed(1),
          y: pad.t + plotH + 14,
          fill: PALETTE.fog400,
          "font-family": MONO_FONT,
          "font-size": 10,
          "text-anchor":
            t.norm >= 0.99 && pad.r < 32 && String(t.label).length > 5
              ? "end"
              : "middle"
        },
        t.label
      )
    );
  }

  for (const t of yLeftTicks) {
    const y = pad.t + (1 - t.norm) * plotH;
    svg.appendChild(
      svgEl("line", {
        x1: pad.l,
        y1: y.toFixed(1),
        x2: pad.l + plotW,
        y2: y.toFixed(1),
        stroke: PALETTE.night700,
        "stroke-width": 1,
        "stroke-dasharray": "2,3"
      })
    );
    svg.appendChild(
      svgEl(
        "text",
        {
          x: pad.l - 6,
          y: (y + 3.5).toFixed(1),
          fill: PALETTE.fog400,
          "font-family": MONO_FONT,
          "font-size": 10,
          "text-anchor": "end"
        },
        t.label
      )
    );
  }

  if (yRightTicks) {
    for (const t of yRightTicks) {
      const y = pad.t + (1 - t.norm) * plotH;
      svg.appendChild(
        svgEl(
          "text",
          {
            x: pad.l + plotW + 6,
            y: (y + 3.5).toFixed(1),
            fill: PALETTE.cyan,
            "font-family": MONO_FONT,
            "font-size": 10,
            "text-anchor": "start"
          },
          t.label
        )
      );
    }
  }

  svg.appendChild(
    svgEl(
      "text",
      {
        x: pad.l + plotW / 2,
        y: H - 4,
        fill: PALETTE.fog400,
        "font-family": MONO_FONT,
        "font-size": 10,
        "text-anchor": "middle"
      },
      xTitle
    )
  );

  const titleY = Math.max(11, pad.t - 10);

  svg.appendChild(
    svgEl(
      "text",
      {
        x: pad.l,
        y: titleY,
        fill: PALETTE.orange,
        "font-family": MONO_FONT,
        "font-size": 10,
        "text-anchor": "start",
        "paint-order": "stroke",
        stroke: PALETTE.night950,
        "stroke-width": "3px",
        "stroke-linejoin": "round"
      },
      yLeftTitle
    )
  );

  if (yRightTitle) {
    svg.appendChild(
      svgEl(
        "text",
        {
          x: pad.l + plotW,
          y: titleY,
          fill: PALETTE.cyan,
          "font-family": MONO_FONT,
          "font-size": 10,
          "text-anchor": "end",
          "paint-order": "stroke",
          stroke: PALETTE.night950,
          "stroke-width": "3px",
          "stroke-linejoin": "round"
        },
        yRightTitle
      )
    );
  }
}

function renderOutputFamilySvg(res, isPmos) {
  const svg = dom.svgOutputFamily;
  const W = 600;
  const H = 245;
  const pad = { l: 62, r: 20, t: 20, b: 30 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;
  const sign = isPmos ? -1 : 1;
  const vMax = res.vdd_sweep;

  let maxAbsId = Math.abs(res.operating_point.id_a);
  for (const c of res.output_family) {
    for (const pt of c.points) maxAbsId = Math.max(maxAbsId, Math.abs(pt.id));
  }
  for (const pt of res.active_output_curve.points) {
    maxAbsId = Math.max(maxAbsId, Math.abs(pt.id));
  }
  maxAbsId = Math.max(maxAbsId * 1.08, 1e-12);

  const xTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: `${(sign * n * vMax).toFixed(2)}`
  }));
  const yTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: fmtEng(sign * n * maxAbsId, "A", 2)
  }));

  drawPlotFrame(
    svg,
    W,
    H,
    pad,
    xTicks,
    yTicks,
    null,
    isPmos ? "Vds (V, pMOS)" : "Vds (V)",
    "Ids (A)",
    null
  );

  const xOf = (vds) => pad.l + (Math.min(Math.abs(vds), vMax) / vMax) * plotW;
  const yOf = (id) => pad.t + (1 - Math.min(Math.abs(id), maxAbsId) / maxAbsId) * plotH;

  const locusPts = [];
  for (const curve of res.output_family) {
    if (!curve.points.length) continue;
    const d = curve.points
      .map((p, idx) => `${idx === 0 ? "M" : "L"}${xOf(p.vds).toFixed(1)},${yOf(p.id).toFixed(1)}`)
      .join(" ");
    svg.appendChild(
      svgEl("path", {
        d,
        fill: "none",
        stroke: PALETTE.fog400,
        "stroke-width": 1.3,
        opacity: "0.55"
      })
    );
    const last = curve.points[curve.points.length - 1];
    svg.appendChild(
      svgEl(
        "text",
        {
          x: (xOf(last.vds) - 4).toFixed(1),
          y: (yOf(last.id) - 4).toFixed(1),
          fill: PALETTE.fog400,
          "font-family": MONO_FONT,
          "font-size": 9,
          "text-anchor": "end"
        },
        `Vgs=${curve.vgs.toFixed(2)}V`
      )
    );
    if (curve.vdsat_point) {
      locusPts.push(curve.vdsat_point);
    }
  }

  if (locusPts.length >= 2) {
    const ld = locusPts
      .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vds).toFixed(1)},${yOf(p.id).toFixed(1)}`)
      .join(" ");
    svg.appendChild(
      svgEl("path", {
        d: ld,
        fill: "none",
        stroke: PALETTE.cyan,
        "stroke-width": 1.5,
        "stroke-dasharray": "4,3"
      })
    );
    for (const p of locusPts) {
      svg.appendChild(
        svgEl("circle", {
          cx: xOf(p.vds).toFixed(1),
          cy: yOf(p.id).toFixed(1),
          r: 2.5,
          fill: PALETTE.cyan
        })
      );
    }
  }

  if (res.active_output_curve.points.length) {
    const ad = res.active_output_curve.points
      .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vds).toFixed(1)},${yOf(p.id).toFixed(1)}`)
      .join(" ");
    svg.appendChild(
      svgEl("path", {
        d: ad,
        fill: "none",
        stroke: PALETTE.orange,
        "stroke-width": 2.3
      })
    );
  }

  const opX = xOf(res.bias.vds);
  const opY = yOf(res.operating_point.id_a);
  svg.appendChild(
    svgEl("line", {
      x1: opX.toFixed(1),
      y1: pad.t,
      x2: opX.toFixed(1),
      y2: pad.t + plotH,
      stroke: PALETTE.orangeDim,
      "stroke-width": 1,
      "stroke-dasharray": "3,3"
    })
  );
  svg.appendChild(
    svgEl("circle", {
      cx: opX.toFixed(1),
      cy: opY.toFixed(1),
      r: 4.6,
      fill: PALETTE.night950,
      stroke: PALETTE.orange,
      "stroke-width": 2.1
    })
  );

  svg.onmousemove = (ev) => {
    const rect = svg.getBoundingClientRect();
    const sx = ((ev.clientX - rect.left) / rect.width) * W;
    const norm = Math.max(0, Math.min(1, (sx - pad.l) / plotW));
    const pts = res.active_output_curve.points;
    if (!pts.length) return;
    const idx = Math.min(pts.length - 1, Math.round(norm * (pts.length - 1)));
    const pt = pts[idx];
    dom.inspOutput.textContent = `Vgs=${res.bias.vgs.toFixed(2)}V | Vds=${pt.vds.toFixed(3)}V -> Ids=${fmtEng(pt.id, "A", 3)}, gds=${pt.gds !== null ? fmtEng(pt.gds, "S", 3) : "--"}, Vdsat=${(sign * pt.vdsat).toFixed(3)}V`;
  };
  svg.onclick = (ev) => {
    const rect = svg.getBoundingClientRect();
    const sx = ((ev.clientX - rect.left) / rect.width) * W;
    const norm = Math.max(0, Math.min(1, (sx - pad.l) / plotW));
    const snapped = Number((sign * norm * vMax).toFixed(2));
    state.bsim4.vds = snapped;
    dom.bPairs.vds[0].value = String(snapped);
    dom.bPairs.vds[1].value = String(snapped);
    scheduleRun("bsim4");
  };
}

function renderTransferSvg(res, isPmos) {
  const svg = dom.svgTransfer;
  const W = 600;
  const H = 245;
  const pad = { l: 60, r: 56, t: 20, b: 30 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;
  const sign = isPmos ? -1 : 1;
  const vMax = res.vdd_sweep;

  const pts = res.transfer.points;
  const lowPts = res.transfer_low_vds.points;
  if (!pts.length) return;

  let maxAbsId = 1e-12;
  let minLog = -13;
  let maxLog = -3;
  for (const p of pts) {
    maxAbsId = Math.max(maxAbsId, Math.abs(p.id));
    minLog = Math.min(minLog, p.log10_abs_id);
    maxLog = Math.max(maxLog, p.log10_abs_id);
  }
  maxAbsId *= 1.08;
  minLog = Math.max(-15, Math.floor(minLog));
  maxLog = Math.ceil(maxLog);
  if (maxLog - minLog < 3) maxLog = minLog + 3;

  const xTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: `${(sign * n * vMax).toFixed(2)}`
  }));
  const yLeftTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: fmtEng(sign * n * maxAbsId, "A", 2)
  }));
  const yRightTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: `1e${(minLog + n * (maxLog - minLog)).toFixed(0)}`
  }));

  drawPlotFrame(
    svg,
    W,
    H,
    pad,
    xTicks,
    yLeftTicks,
    yRightTicks,
    isPmos ? "Vgs (V, pMOS)" : "Vgs (V)",
    "Ids (A)",
    "log10 |Ids|"
  );

  const xOf = (vgs) => pad.l + (Math.min(Math.abs(vgs), vMax) / vMax) * plotW;
  const yLin = (id) => pad.t + (1 - Math.min(Math.abs(id), maxAbsId) / maxAbsId) * plotH;
  const yLog = (lg) => {
    const clamped = Math.max(minLog, Math.min(maxLog, lg));
    return pad.t + (1 - (clamped - minLog) / (maxLog - minLog)) * plotH;
  };

  const vthX = xOf(res.operating_point.signed_vth_v);
  svg.appendChild(
    svgEl("line", {
      x1: vthX.toFixed(1),
      y1: pad.t,
      x2: vthX.toFixed(1),
      y2: pad.t + plotH,
      stroke: PALETTE.cyan,
      "stroke-width": 1.1,
      "stroke-dasharray": "4,3",
      opacity: "0.7"
    })
  );
  svg.appendChild(
    svgEl(
      "text",
      {
        x: (vthX + 4).toFixed(1),
        y: pad.t + 12,
        fill: PALETTE.cyan,
        "font-family": MONO_FONT,
        "font-size": 9
      },
      `Vth=${res.operating_point.signed_vth_v.toFixed(2)}V`
    )
  );

  if (lowPts.length) {
    const dLowLog = lowPts
      .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yLog(p.log10_abs_id).toFixed(1)}`)
      .join(" ");
    svg.appendChild(
      svgEl("path", {
        d: dLowLog,
        fill: "none",
        stroke: PALETTE.cyanDim,
        "stroke-width": 1.25,
        "stroke-dasharray": "3,3"
      })
    );
    const dLowLin = lowPts
      .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yLin(p.id).toFixed(1)}`)
      .join(" ");
    svg.appendChild(
      svgEl("path", {
        d: dLowLin,
        fill: "none",
        stroke: PALETTE.orangeDim,
        "stroke-width": 1.35,
        "stroke-dasharray": "4,3"
      })
    );
  }

  const dLog = pts
    .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yLog(p.log10_abs_id).toFixed(1)}`)
    .join(" ");
  svg.appendChild(
    svgEl("path", {
      d: dLog,
      fill: "none",
      stroke: PALETTE.cyan,
      "stroke-width": 1.9
    })
  );

  const dLin = pts
    .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yLin(p.id).toFixed(1)}`)
    .join(" ");
  svg.appendChild(
    svgEl("path", {
      d: dLin,
      fill: "none",
      stroke: PALETTE.orange,
      "stroke-width": 2.2
    })
  );

  const gx = xOf(res.bias.vgs);
  const opAbsLog = Math.log10(Math.max(Math.abs(res.operating_point.id_a), 1e-18));
  svg.appendChild(
    svgEl("circle", {
      cx: gx.toFixed(1),
      cy: yLin(res.operating_point.id_a).toFixed(1),
      r: 4.3,
      fill: PALETTE.night950,
      stroke: PALETTE.orange,
      "stroke-width": 2
    })
  );
  svg.appendChild(
    svgEl("circle", {
      cx: gx.toFixed(1),
      cy: yLog(opAbsLog).toFixed(1),
      r: 4.0,
      fill: PALETTE.night950,
      stroke: PALETTE.cyan,
      "stroke-width": 2
    })
  );

  svg.onmousemove = (ev) => {
    const rect = svg.getBoundingClientRect();
    const sx = ((ev.clientX - rect.left) / rect.width) * W;
    const norm = Math.max(0, Math.min(1, (sx - pad.l) / plotW));
    const idx = Math.min(pts.length - 1, Math.round(norm * (pts.length - 1)));
    const pt = pts[idx];
    dom.inspTransfer.textContent = `Vgs=${pt.vgs.toFixed(3)}V | Ids=${fmtEng(pt.id, "A", 3)} (log10=${pt.log10_abs_id.toFixed(2)}) | Vth=${(sign * pt.vth).toFixed(3)}V`;
  };
  svg.onclick = (ev) => {
    const rect = svg.getBoundingClientRect();
    const sx = ((ev.clientX - rect.left) / rect.width) * W;
    const norm = Math.max(0, Math.min(1, (sx - pad.l) / plotW));
    const snapped = Number((sign * norm * vMax).toFixed(2));
    state.bsim4.vgs = snapped;
    dom.bPairs.vgs[0].value = String(snapped);
    dom.bPairs.vgs[1].value = String(snapped);
    scheduleRun("bsim4");
  };
}

function renderConductanceSvg(res, isPmos) {
  const svg = dom.svgConductance;
  const W = 600;
  const H = 235;
  const pad = { l: 60, r: 60, t: 20, b: 30 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;
  const sign = isPmos ? -1 : 1;
  const vMax = res.vdd_sweep;
  const pts = res.transfer.points;
  if (!pts.length) return;

  let maxGm = Math.abs(res.operating_point.gm_s);
  let maxGds = Math.abs(res.operating_point.gds_s);
  for (const p of pts) {
    maxGm = Math.max(maxGm, Math.abs(p.gm));
    maxGds = Math.max(maxGds, Math.abs(p.gds));
  }
  maxGm = Math.max(maxGm * 1.1, 1e-12);
  maxGds = Math.max(maxGds * 1.1, 1e-12);

  const xTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: `${(sign * n * vMax).toFixed(2)}`
  }));
  const yLeftTicks = [0, 0.5, 1.0].map((n) => ({
    norm: n,
    label: fmtEng(n * maxGm, "S", 2)
  }));
  const yRightTicks = [0, 0.5, 1.0].map((n) => ({
    norm: n,
    label: fmtEng(n * maxGds, "S", 2)
  }));

  drawPlotFrame(svg, W, H, pad, xTicks, yLeftTicks, yRightTicks, "Vgs (V)", "gm (S)", "gds (S)");

  const xOf = (vgs) => pad.l + (Math.min(Math.abs(vgs), vMax) / vMax) * plotW;
  const yGm = (gm) => pad.t + (1 - Math.min(Math.abs(gm), maxGm) / maxGm) * plotH;
  const yGds = (gds) => pad.t + (1 - Math.min(Math.abs(gds), maxGds) / maxGds) * plotH;

  const dGds = pts
    .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yGds(p.gds).toFixed(1)}`)
    .join(" ");
  svg.appendChild(svgEl("path", { d: dGds, fill: "none", stroke: PALETTE.cyan, "stroke-width": 1.85 }));

  const dGm = pts
    .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yGm(p.gm).toFixed(1)}`)
    .join(" ");
  svg.appendChild(svgEl("path", { d: dGm, fill: "none", stroke: PALETTE.orange, "stroke-width": 2.15 }));

  const gx = xOf(res.bias.vgs);
  svg.appendChild(
    svgEl("circle", {
      cx: gx.toFixed(1),
      cy: yGm(res.operating_point.gm_s).toFixed(1),
      r: 4.3,
      fill: PALETTE.night950,
      stroke: PALETTE.orange,
      "stroke-width": 2
    })
  );
  svg.appendChild(
    svgEl("circle", {
      cx: gx.toFixed(1),
      cy: yGds(res.operating_point.gds_s).toFixed(1),
      r: 4.0,
      fill: PALETTE.night950,
      stroke: PALETTE.cyan,
      "stroke-width": 2
    })
  );

  svg.onmousemove = (ev) => {
    const rect = svg.getBoundingClientRect();
    const sx = ((ev.clientX - rect.left) / rect.width) * W;
    const norm = Math.max(0, Math.min(1, (sx - pad.l) / plotW));
    const idx = Math.min(pts.length - 1, Math.round(norm * (pts.length - 1)));
    const pt = pts[idx];
    dom.inspConductance.textContent = `Vgs=${pt.vgs.toFixed(3)}V -> gm=${fmtEng(pt.gm, "S", 3)}, gds=${fmtEng(pt.gds, "S", 3)}, gmb=${fmtEng(pt.gmb, "S", 2)}`;
  };
}

function renderGmidSvg(res, isPmos) {
  const svg = dom.svgGmid;
  const W = 600;
  const H = 235;
  const pad = { l: 54, r: 54, t: 20, b: 30 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;
  const sign = isPmos ? -1 : 1;
  const vMax = res.vdd_sweep;
  const pts = res.transfer.points.filter((p) => p.gm_over_id !== null);
  if (!pts.length) return;

  let maxGmid = 32;
  let maxGain = 20;
  for (const p of pts) {
    if (p.gm_over_id !== null) maxGmid = Math.max(maxGmid, Math.min(45, p.gm_over_id));
    if (p.intrinsic_gain !== null) maxGain = Math.max(maxGain, Math.min(500, p.intrinsic_gain));
  }
  maxGmid *= 1.06;
  maxGain *= 1.08;

  const xTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: `${(sign * n * vMax).toFixed(2)}`
  }));
  const yLeftTicks = [0, 0.5, 1.0].map((n) => ({
    norm: n,
    label: `${(n * maxGmid).toFixed(1)}`
  }));
  const yRightTicks = [0, 0.5, 1.0].map((n) => ({
    norm: n,
    label: `${(n * maxGain).toFixed(0)}`
  }));

  drawPlotFrame(
    svg,
    W,
    H,
    pad,
    xTicks,
    yLeftTicks,
    yRightTicks,
    "Vgs (V)",
    "gm / Id (V\u207b\u00b9)",
    "Av0 = gm/gds"
  );

  const xOf = (vgs) => pad.l + (Math.min(Math.abs(vgs), vMax) / vMax) * plotW;
  const yGmid = (v) => pad.t + (1 - Math.min(Math.max(0, v), maxGmid) / maxGmid) * plotH;
  const yGain = (v) => pad.t + (1 - Math.min(Math.max(0, v), maxGain) / maxGain) * plotH;

  const gainPts = pts.filter((p) => p.intrinsic_gain !== null);
  if (gainPts.length) {
    const dGain = gainPts
      .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yGain(p.intrinsic_gain).toFixed(1)}`)
      .join(" ");
    svg.appendChild(svgEl("path", { d: dGain, fill: "none", stroke: PALETTE.cyan, "stroke-width": 1.8 }));
  }

  const dGmid = pts
    .map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.vgs).toFixed(1)},${yGmid(p.gm_over_id).toFixed(1)}`)
    .join(" ");
  svg.appendChild(svgEl("path", { d: dGmid, fill: "none", stroke: PALETTE.orange, "stroke-width": 2.15 }));

  if (res.operating_point.gm_over_id_per_v !== null) {
    svg.appendChild(
      svgEl("circle", {
        cx: xOf(res.bias.vgs).toFixed(1),
        cy: yGmid(res.operating_point.gm_over_id_per_v).toFixed(1),
        r: 4.3,
        fill: PALETTE.night950,
        stroke: PALETTE.orange,
        "stroke-width": 2
      })
    );
  }

  svg.onmousemove = (ev) => {
    const rect = svg.getBoundingClientRect();
    const sx = ((ev.clientX - rect.left) / rect.width) * W;
    const norm = Math.max(0, Math.min(1, (sx - pad.l) / plotW));
    const idx = Math.min(pts.length - 1, Math.round(norm * (pts.length - 1)));
    const pt = pts[idx];
    const gStr = pt.intrinsic_gain !== null ? `${pt.intrinsic_gain.toFixed(1)} V/V` : "--";
    dom.inspGmid.textContent = `Vgs=${pt.vgs.toFixed(3)}V -> gm/Id=${pt.gm_over_id.toFixed(2)} V\u207b\u00b9, Av0=${gStr}, Vgsteff=${fmtEng(pt.vgsteff, "V", 2)}`;
  };
}

/* ========================================================================= */
/* MODE 02 RENDERERS: NEWTON, MNA SPARSITY & PHILOX MONTE CARLO              */
/* ========================================================================= */

function renderNewtonResponse(res) {
  state.newton.lastResponse = res;
  const p = res.primary;
  const mna = res.mna;
  const mc = res.monte_carlo;

  const prevTarget = mc.target_unknown;
  state.newton.mc_target = prevTarget;
  dom.nMcTargetSelect.replaceChildren();
  for (const u of res.unknowns) {
    const opt = document.createElement("option");
    opt.value = u.name;
    opt.textContent = u.name;
    if (u.name === prevTarget) opt.selected = true;
    dom.nMcTargetSelect.appendChild(opt);
  }

  const ok = p.status === "CONVERGED";
  dom.nkpiStatusCard.setAttribute("data-alert", ok ? "ok" : "err");
  dom.nkpiStatus.textContent = p.status;
  dom.nkpiStatus.className = `tele-val ${ok ? "val-cyan" : "val-red"}`;
  dom.nkpiPath.textContent = ok
    ? `(${p.path}${p.continuation_steps > 0 ? `, ${p.continuation_steps}st` : ""})`
    : `(${p.error || "failed"})`;

  dom.nkpiIters.textContent = ok ? String(p.iterations) : "--";
  dom.nkpiRes.textContent = `(||F|| ${fmtSci(p.final_residual_l2, 1)})`;

  dom.nkpiDim.textContent = `${mna.dimension}\u00d7${mna.dimension}`;
  const symStr = mna.is_structurally_symmetric ? "sym" : "asym";
  dom.nkpiNnz.textContent = `(${mna.nonzeros} nnz, ${symStr})`;

  const passCount = res.strategies.filter((s) => s.converged).length;
  dom.nkpiStrat.textContent = `${passCount}/4 pass`;

  const targetUnit = prevTarget.startsWith("i(") ? "A" : "V";
  if (mc.mean !== null && mc.std_dev !== null) {
    dom.nkpiMcMean.textContent = fmtEng(mc.mean, targetUnit, 3);
    dom.nkpiMcStd.textContent = `(\u00b1${fmtEng(mc.std_dev, targetUnit, 2)})`;
  } else {
    dom.nkpiMcMean.textContent = "--";
    dom.nkpiMcStd.textContent = `(${mc.converged_samples}N)`;
  }

  if (mc.acceptance) {
    const accOk = mc.acceptance.passes;
    dom.nkpiAccCard.setAttribute("data-alert", accOk ? "ok" : "err");
    dom.nkpiAcc.textContent = accOk ? "AGREES" : "DRIFT";
    dom.nkpiAcc.className = `tele-val ${accOk ? "val-cyan" : "val-red"}`;
    dom.nkpiAccSub.textContent = `(${mc.acceptance.shape_stat.toFixed(2)})`;
  } else {
    dom.nkpiAccCard.removeAttribute("data-alert");
    dom.nkpiAcc.textContent = "BIT-EXACT";
    dom.nkpiAccSub.textContent = "";
  }

  renderNewtonTraceSvg(res);
  renderStrategyTable(res);
  renderMnaSparsitySvg(res);
  renderMonteCarloSvg(res, targetUnit);
  renderUnknownsTable(res);
}

function renderNewtonTraceSvg(res) {
  const svg = dom.svgNewtonTrace;
  const W = 600;
  const H = 240;
  const pad = { l: 52, r: 20, t: 24, b: 30 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;

  let maxIter = 8;
  let minLog = -15;
  let maxFiniteLog = 2;
  let hasNonFinite = false;
  for (const st of res.strategies) {
    for (const pt of st.trace) {
      maxIter = Math.max(maxIter, pt.iter);
      minLog = Math.min(minLog, pt.log10_residual);
      maxFiniteLog = Math.max(maxFiniteLog, pt.log10_residual);
    }
    if (!st.converged && st.failure_kind === "NonFinite") {
      hasNonFinite = true;
      maxIter = Math.max(maxIter, st.trace.length + 1);
    }
  }
  minLog = Math.max(-18, Math.floor(minLog) - 1);
  let maxLog = hasNonFinite
    ? Math.ceil(Math.min(24, maxFiniteLog)) + 4
    : Math.min(12, Math.ceil(maxFiniteLog) + 1);
  if (maxLog - minLog < 6) maxLog = minLog + 6;

  const xStepCount = Math.min(6, maxIter);
  const xTicks = [];
  for (let i = 0; i <= xStepCount; i++) {
    const val = Math.round((i / xStepCount) * maxIter);
    xTicks.push({ norm: val / maxIter, label: String(val) });
  }
  const yTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: (minLog + n * (maxLog - minLog)).toFixed(0)
  }));

  drawPlotFrame(
    svg,
    W,
    H,
    pad,
    xTicks,
    yTicks,
    null,
    "Linear Solves",
    "log10 ||F(x)||\u2082",
    null
  );

  const xOf = (iter) => pad.l + (Math.min(iter, maxIter) / maxIter) * plotW;
  const yOf = (lg) => {
    const c = Math.max(minLog, Math.min(maxLog, lg));
    return pad.t + (1 - (c - minLog) / (maxLog - minLog)) * plotH;
  };

  const styles = {
    plain_direct: { color: PALETTE.red, width: 1.8, dash: "4,3" },
    gmin_stepping: { color: PALETTE.cyan, width: 1.8, dash: null },
    source_stepping: { color: PALETTE.fog200, width: 1.5, dash: "2,2" },
    limited_direct: { color: PALETTE.orange, width: 2.3, dash: null }
  };

  const overflowMarks = [];
  const traceSegs = [];
  const drawOrder = ["source_stepping", "gmin_stepping", "plain_direct", "limited_direct"];
  for (const id of drawOrder) {
    const st = res.strategies.find((s) => s.id === id);
    if (!st || !st.trace.length) continue;
    const sty = styles[id];
    for (let i = 0; i + 1 < st.trace.length; i++) {
      traceSegs.push([
        xOf(st.trace[i].iter),
        yOf(st.trace[i].log10_residual),
        xOf(st.trace[i + 1].iter),
        yOf(st.trace[i + 1].log10_residual)
      ]);
    }
    const d = st.trace
      .map((pt, i) => `${i === 0 ? "M" : "L"}${xOf(pt.iter).toFixed(1)},${yOf(pt.log10_residual).toFixed(1)}`)
      .join(" ");
    svg.appendChild(
      svgEl("path", {
        d,
        fill: "none",
        stroke: sty.color,
        "stroke-width": sty.width,
        "stroke-dasharray": sty.dash
      })
    );

    if (id === "limited_direct" && st.trace.length <= 45) {
      for (const pt of st.trace) {
        svg.appendChild(
          svgEl("circle", {
            cx: xOf(pt.iter).toFixed(1),
            cy: yOf(pt.log10_residual).toFixed(1),
            r: pt.limited ? 3.0 : 2.2,
            fill: pt.limited ? PALETTE.night950 : PALETTE.orange,
            stroke: PALETTE.orange,
            "stroke-width": 1.5
          })
        );
      }
    }

    if (!st.converged && st.failure_kind === "NonFinite") {
      const last = st.trace[st.trace.length - 1];
      overflowMarks.push({
        x0: xOf(last.iter),
        y0: yOf(last.log10_residual),
        failX: xOf(last.iter + 1),
        failY: pad.t + 9
      });
    }
  }

  const placedLabelXs = [];
  for (const mk of overflowMarks) {
    svg.appendChild(
      svgEl("line", {
        x1: mk.x0.toFixed(1),
        y1: mk.y0.toFixed(1),
        x2: mk.failX.toFixed(1),
        y2: mk.failY.toFixed(1),
        stroke: PALETTE.red,
        "stroke-width": 1.8,
        "stroke-dasharray": "3,2"
      })
    );

    const arm = 3.6;
    for (const [dx, dy] of [
      [-arm, -arm],
      [-arm, arm]
    ]) {
      svg.appendChild(
        svgEl("line", {
          x1: (mk.failX + dx).toFixed(1),
          y1: (mk.failY + dy).toFixed(1),
          x2: (mk.failX - dx).toFixed(1),
          y2: (mk.failY - dy).toFixed(1),
          stroke: PALETTE.night950,
          "stroke-width": 3.8,
          "stroke-linecap": "round"
        })
      );
      svg.appendChild(
        svgEl("line", {
          x1: (mk.failX + dx).toFixed(1),
          y1: (mk.failY + dy).toFixed(1),
          x2: (mk.failX - dx).toFixed(1),
          y2: (mk.failY - dy).toFixed(1),
          stroke: PALETTE.red,
          "stroke-width": 1.9,
          "stroke-linecap": "round"
        })
      );
    }

    const labelW = 118;
    const segRectClearance = (rx0, ry0, rx1, ry1) => {
      let best = 80;
      for (const [ax, ay, bx, by] of traceSegs) {
        for (let k = 0; k <= 6; k++) {
          const u = k / 6;
          const px = ax + (bx - ax) * u;
          const py = ay + (by - ay) * u;
          const dx = px < rx0 ? rx0 - px : px > rx1 ? px - rx1 : 0;
          const dy = py < ry0 ? ry0 - py : py > ry1 ? py - ry1 : 0;
          const d = Math.hypot(dx, dy);
          if (d < best) best = d;
        }
      }
      return best;
    };

    const ly = mk.failY + 3.5;
    let bestLx = Math.max(pad.l + 6, Math.min(W - pad.r - labelW - 4, mk.failX + 10));
    let bestScore = -Infinity;
    for (let candX = pad.l + 6; candX <= W - pad.r - labelW - 4; candX += 8) {
      if (candX + labelW >= mk.failX - 5 && candX <= mk.failX + 7) continue;
      const clr = segRectClearance(candX - 4, ly - 9.5, candX + labelW + 4, ly + 3.5);
      const distPen = Math.abs(candX - (mk.failX + 12)) * 0.06;
      const score = Math.min(clr, 18) - distPen;
      if (score > bestScore) {
        bestScore = score;
        bestLx = candX;
      }
    }

    if (placedLabelXs.some((px) => Math.abs(px - bestLx) < labelW + 6)) continue;
    placedLabelXs.push(bestLx);

    if (bestLx > mk.failX + 13) {
      svg.appendChild(
        svgEl("line", {
          x1: (mk.failX + 5.5).toFixed(1),
          y1: mk.failY.toFixed(1),
          x2: (bestLx - 3.5).toFixed(1),
          y2: mk.failY.toFixed(1),
          stroke: PALETTE.red,
          "stroke-width": 1.1,
          opacity: "0.75"
        })
      );
    }

    svg.appendChild(
      svgEl(
        "text",
        {
          x: bestLx.toFixed(1),
          y: ly.toFixed(1),
          fill: PALETTE.red,
          "font-family": MONO_FONT,
          "font-size": 9.5,
          "font-weight": "700",
          "paint-order": "stroke",
          stroke: PALETTE.night950,
          "stroke-width": "3.5px",
          "stroke-linejoin": "round"
        },
        "OVERFLOW (NonFinite)"
      )
    );
  }
}

function renderStrategyTable(res) {
  dom.strategyTbody.replaceChildren();
  for (const st of res.strategies) {
    const tr = document.createElement("tr");
    const tdName = document.createElement("td");
    tdName.textContent = st.label;

    const tdVerdict = document.createElement("td");
    const pill = document.createElement("span");
    pill.className = `tag-pill ${st.converged ? "accent-cyan" : "accent-red"}`;
    pill.textContent = st.converged ? "CONVERGED" : (st.failure_kind || "FAILED");
    tdVerdict.appendChild(pill);

    const tdIters = document.createElement("td");
    tdIters.className = "num";
    tdIters.textContent = String(st.iterations);

    const tdSteps = document.createElement("td");
    tdSteps.className = "num";
    tdSteps.textContent = String(st.continuation_steps);

    const tdFinal = document.createElement("td");
    if (st.converged && st.trace.length) {
      const last = st.trace[st.trace.length - 1];
      const limCount = st.trace.filter((p) => p.limited).length;
      tdFinal.textContent = `${fmtSci(last.residual_l2, 2)}${limCount > 0 ? ` (${limCount} damped)` : ""}`;
      tdFinal.style.color = "var(--neon-cyan)";
    } else {
      tdFinal.textContent = st.failure_reason || "did not converge";
      tdFinal.style.color = "var(--neon-red)";
    }

    tr.append(tdName, tdVerdict, tdIters, tdSteps, tdFinal);
    dom.strategyTbody.appendChild(tr);
  }
}

function renderMnaSparsitySvg(res) {
  const svg = dom.svgMnaMatrix;
  svg.replaceChildren();
  const W = 460;
  const mna = res.mna;
  const dim = mna.dimension;
  if (dim === 0) return;

  const padT = 56;
  const maxGrid = 230;
  const cell = Math.max(14, Math.min(40, Math.floor(maxGrid / dim)));
  const gridPx = cell * dim;
  const padL = Math.max(78, Math.floor((W - gridPx) / 2) + 18);
  const H = padT + gridPx + 14;
  svg.setAttribute("viewBox", `0 0 ${W} ${H}`);

  svg.appendChild(
    svgEl("rect", {
      x: padL,
      y: padT,
      width: gridPx,
      height: gridPx,
      fill: PALETTE.night950,
      stroke: PALETTE.night700,
      "stroke-width": 1
    })
  );

  if (mna.branch_count > 0 && mna.node_count > 0) {
    const splitX = padL + mna.node_count * cell;
    const splitY = padT + mna.node_count * cell;
    svg.appendChild(
      svgEl("line", {
        x1: splitX,
        y1: padT,
        x2: splitX,
        y2: padT + gridPx,
        stroke: PALETTE.cyan,
        "stroke-width": 1,
        "stroke-dasharray": "3,3",
        opacity: "0.45"
      })
    );
    svg.appendChild(
      svgEl("line", {
        x1: padL,
        y1: splitY,
        x2: padL + gridPx,
        y2: splitY,
        stroke: PALETTE.cyan,
        "stroke-width": 1,
        "stroke-dasharray": "3,3",
        opacity: "0.45"
      })
    );
  }

  for (let i = 0; i < dim; i++) {
    const uname = res.unknowns[i] ? res.unknowns[i].name : `x[${i}]`;
    const isBranch = i >= mna.node_count;
    const labelColor = isBranch ? PALETTE.cyan : PALETTE.fog400;

    svg.appendChild(
      svgEl(
        "text",
        {
          x: padL - 5,
          y: padT + i * cell + cell * 0.66,
          fill: labelColor,
          "font-family": MONO_FONT,
          "font-size": cell >= 18 ? 9.5 : 8,
          "text-anchor": "end"
        },
        uname
      )
    );

    const cx = padL + i * cell + cell * 0.5;
    const cy = padT - 5;
    svg.appendChild(
      svgEl(
        "text",
        {
          x: cx,
          y: cy,
          fill: labelColor,
          "font-family": MONO_FONT,
          "font-size": cell >= 18 ? 9 : 7.5,
          "text-anchor": "start",
          transform: `rotate(-45 ${cx} ${cy})`
        },
        uname
      )
    );

    if (i > 0) {
      svg.appendChild(
        svgEl("line", {
          x1: padL,
          y1: padT + i * cell,
          x2: padL + gridPx,
          y2: padT + i * cell,
          stroke: PALETTE.night800,
          "stroke-width": 1
        })
      );
      svg.appendChild(
        svgEl("line", {
          x1: padL + i * cell,
          y1: padT,
          x2: padL + i * cell,
          y2: padT + gridPx,
          stroke: PALETTE.night800,
          "stroke-width": 1
        })
      );
    }
  }

  for (const entry of mna.entries) {
    let fill = PALETTE.night700;
    let stroke = PALETTE.fog400;
    let textFill = PALETTE.fog200;
    if (entry.origin === "nonlinear") {
      fill = PALETTE.orange;
      stroke = PALETTE.orange;
      textFill = PALETTE.night950;
    } else if (entry.origin === "passive+nonlinear") {
      fill = PALETTE.orangeDim;
      stroke = PALETTE.cyan;
      textFill = PALETTE.night950;
    } else if (entry.origin === "branch" || entry.origin === "controlled") {
      fill = PALETTE.cyan;
      stroke = PALETTE.cyan;
      textFill = PALETTE.night950;
    }

    const g = svgEl("g", { style: "cursor: pointer;" });
    const rect = svgEl("rect", {
      x: padL + entry.col * cell + 1.5,
      y: padT + entry.row * cell + 1.5,
      width: Math.max(4, cell - 3),
      height: Math.max(4, cell - 3),
      fill,
      stroke,
      "stroke-width": state.newton.selectedMnaSlot === entry.slot ? 2 : 1
    });
    g.appendChild(rect);

    if (cell >= 20) {
      g.appendChild(
        svgEl(
          "text",
          {
            x: padL + entry.col * cell + cell / 2,
            y: padT + entry.row * cell + cell * 0.66,
            fill: textFill,
            "font-family": MONO_FONT,
            "font-size": 8,
            "font-weight": "700",
            "text-anchor": "middle"
          },
          String(entry.slot)
        )
      );
    }

    const inspect = () => {
      const rName = res.unknowns[entry.row]?.name || String(entry.row);
      const cName = res.unknowns[entry.col]?.name || String(entry.col);
      dom.inspMna.textContent = `slot #${entry.slot} | A[${entry.row},${entry.col}] (${rName} <- ${cName}) | ${entry.origin} | J=${fmtSci(entry.jacobian_value, 3)}`;
    };
    g.addEventListener("mouseenter", inspect);
    g.addEventListener("click", () => {
      state.newton.selectedMnaSlot = entry.slot;
      inspect();
    });
    svg.appendChild(g);
  }
}

function renderMonteCarloSvg(res, unit) {
  const svg = dom.svgMcHist;
  const mc = res.monte_carlo;
  dom.mcHeaderBadge.textContent = `${mc.converged_samples}/${mc.requested_samples} variants \u00b7 target ${mc.target_unknown}`;
  dom.mcAuditCol.textContent = mc.target_unknown;

  const W = 600;
  const H = 185;
  const pad = { l: 48, r: 20, t: 18, b: 28 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;

  if (!mc.bins || !mc.bins.length || mc.min === null || mc.max === null) {
    svg.replaceChildren();
    svg.appendChild(
      svgEl(
        "text",
        {
          x: W / 2,
          y: H / 2,
          fill: PALETTE.fog400,
          "font-family": MONO_FONT,
          "font-size": 11.5,
          "text-anchor": "middle"
        },
        "No statistical variation on selected unknown (select a non-rail node)."
      )
    );
    return;
  }

  let maxCount = 1;
  for (const b of mc.bins) maxCount = Math.max(maxCount, b.count);
  maxCount = Math.ceil(maxCount * 1.12);

  const minV = mc.min;
  const maxV = mc.max;
  const span = Math.max(maxV - minV, 1e-15);

  const xTicks = [0, 0.25, 0.5, 0.75, 1.0].map((n) => ({
    norm: n,
    label: fmtEng(minV + n * span, unit, 2)
  }));
  const yTicks = [0, 0.5, 1.0].map((n) => ({
    norm: n,
    label: String(Math.round(n * maxCount))
  }));

  drawPlotFrame(
    svg,
    W,
    H,
    pad,
    xTicks,
    yTicks,
    null,
    `${mc.target_unknown} (${mc.converged_samples} Philox draws)`,
    "Count",
    null
  );

  const xOf = (v) => pad.l + (Math.max(0, Math.min(span, v - minV)) / span) * plotW;
  const yOf = (c) => pad.t + (1 - Math.min(c, maxCount) / maxCount) * plotH;

  const barW = plotW / mc.bins.length;
  for (let i = 0; i < mc.bins.length; i++) {
    const b = mc.bins[i];
    if (b.count === 0) continue;
    const bx = pad.l + i * barW + 1;
    const by = yOf(b.count);
    svg.appendChild(
      svgEl("rect", {
        x: bx.toFixed(1),
        y: by.toFixed(1),
        width: Math.max(2, barW - 2).toFixed(1),
        height: (pad.t + plotH - by).toFixed(1),
        fill: PALETTE.orange,
        "fill-opacity": "0.38",
        stroke: PALETTE.orange,
        "stroke-width": 1
      })
    );
  }

  if (mc.mean !== null && mc.std_dev !== null && mc.std_dev > 1e-15) {
    const binWidth = span / mc.bins.length;
    const normFactor = (mc.converged_samples * binWidth) / (mc.std_dev * Math.sqrt(2 * Math.PI));
    const curvePts = [];
    for (let i = 0; i <= 60; i++) {
      const xv = minV + (i / 60) * span;
      const z = (xv - mc.mean) / mc.std_dev;
      const expectedCount = normFactor * Math.exp(-0.5 * z * z);
      curvePts.push(`${i === 0 ? "M" : "L"}${xOf(xv).toFixed(1)},${yOf(expectedCount).toFixed(1)}`);
    }
    svg.appendChild(
      svgEl("path", {
        d: curvePts.join(" "),
        fill: "none",
        stroke: PALETTE.cyan,
        "stroke-width": 1.85
      })
    );
  }

  if (mc.nominal !== null && mc.nominal >= minV && mc.nominal <= maxV) {
    const nx = xOf(mc.nominal);
    svg.appendChild(
      svgEl("line", {
        x1: nx.toFixed(1),
        y1: pad.t,
        x2: nx.toFixed(1),
        y2: pad.t + plotH,
        stroke: PALETTE.cyan,
        "stroke-width": 1.4,
        "stroke-dasharray": "4,3"
      })
    );
  }

  if (mc.p05 !== null && mc.p95 !== null) {
    dom.inspMc.textContent = `P05=${fmtEng(mc.p05, unit, 3)} | P50=${fmtEng(mc.p50, unit, 3)} | P95=${fmtEng(mc.p95, unit, 3)} | Out-of-order counter bit-identical: ${mc.reordered_bit_identical ? "VERIFIED" : "NO"}`;
  }

  dom.mcAuditTbody.replaceChildren();
  for (const row of mc.audit_samples) {
    const tr = document.createElement("tr");
    const tdK = document.createElement("td");
    tdK.textContent = `#${row.index}`;
    const tdHex = document.createElement("td");
    tdHex.textContent = row.philox_word0;
    tdHex.style.color = "var(--fog-400)";
    const tdZp = document.createElement("td");
    tdZp.className = "num";
    tdZp.textContent = (row.z_process >= 0 ? "+" : "") + row.z_process.toFixed(3);
    const tdZm = document.createElement("td");
    tdZm.className = "num";
    tdZm.textContent = (row.z_mismatch0 >= 0 ? "+" : "") + row.z_mismatch0.toFixed(3);
    const tdVal = document.createElement("td");
    tdVal.className = "num";
    tdVal.style.color = "var(--neon-orange)";
    tdVal.textContent = fmtEng(row.value, unit, 4);
    tr.append(tdK, tdHex, tdZp, tdZm, tdVal);
    dom.mcAuditTbody.appendChild(tr);
  }
}

function renderUnknownsTable(res) {
  dom.unknownsTbody.replaceChildren();
  dom.solutionCountBadge.textContent = `${res.mna.node_count} nodes \u00b7 ${res.mna.branch_count} branches`;

  for (const u of res.unknowns) {
    const tr = document.createElement("tr");
    tr.className = "row-clickable";
    if (u.name === res.monte_carlo.target_unknown) {
      tr.classList.add("row-active");
    }

    const tdIdx = document.createElement("td");
    tdIdx.textContent = String(u.index);
    tdIdx.style.color = "var(--fog-400)";

    const tdName = document.createElement("td");
    tdName.textContent = u.name;
    tdName.style.color = u.kind === "branch_current" ? "var(--neon-cyan)" : "var(--fog-200)";

    const tdKind = document.createElement("td");
    tdKind.textContent = u.kind === "branch_current" ? "branch I" : "node V";
    tdKind.style.color = "var(--fog-400)";

    const tdVal = document.createElement("td");
    tdVal.className = "num";
    tdVal.textContent = u.value !== null ? fmtEng(u.value, u.unit, 4) : "--";
    tdVal.style.color = "var(--neon-orange)";

    tr.append(tdIdx, tdName, tdKind, tdVal);
    tr.addEventListener("click", () => {
      state.newton.mc_target = u.name;
      dom.nMcTargetSelect.value = u.name;
      scheduleRun("newton");
    });
    dom.unknownsTbody.appendChild(tr);
  }
}

/* ========================================================================= */
/* EVENT WIRING & WORKER BOOTSTRAP                                           */
/* ========================================================================= */

function switchMode(newMode) {
  state.mode = newMode;
  const isBsim4 = newMode === "bsim4";
  dom.modeTabBsim4.classList.toggle("active", isBsim4);
  dom.modeTabBsim4.setAttribute("aria-selected", String(isBsim4));
  dom.modeTabNewton.classList.toggle("active", !isBsim4);
  dom.modeTabNewton.setAttribute("aria-selected", String(!isBsim4));
  dom.viewBsim4.hidden = !isBsim4;
  dom.viewNewton.hidden = isBsim4;
  showError(null);
  scheduleRun(newMode);
}

async function copyBsim4Json(btn) {
  if (!state.bsim4.lastResponse) return;
  try {
    await navigator.clipboard.writeText(JSON.stringify(state.bsim4.lastResponse, null, 2));
    const orig = btn.textContent;
    btn.textContent = "Copied";
    setTimeout(() => {
      btn.textContent = orig;
    }, 1100);
  } catch (_) {}
}

function wireEvents() {
  dom.modeTabBsim4.addEventListener("click", () => switchMode("bsim4"));
  dom.modeTabNewton.addEventListener("click", () => switchMode("newton"));

  for (const btn of dom.bTabBtns) {
    btn.addEventListener("click", () => switchBsim4Tab(btn.dataset.btab));
  }
  for (const btn of dom.nTabBtns) {
    btn.addEventListener("click", () => switchNewtonTab(btn.dataset.ntab));
  }

  for (const btn of dom.bPresetBtns) {
    btn.addEventListener("click", () => {
      loadBsim4Preset(btn.dataset.bpreset);
      showError(null);
      scheduleRun("bsim4");
    });
  }
  dom.bResetBtn.addEventListener("click", () => {
    loadBsim4Preset(state.bsim4.presetKey);
    showError(null);
    scheduleRun("bsim4");
  });

  const modelOverrideFields = new Set([
    "vth0",
    "toxe_nm",
    "u0",
    "rdsw",
    "pclm",
    "eta0",
    "nfactor",
    "vsat"
  ]);
  for (const [field, [slider, num]] of Object.entries(dom.bPairs)) {
    slider.addEventListener("input", () => {
      const v = Number(slider.value);
      if (!Number.isFinite(v)) return;
      num.value = slider.value;
      state.bsim4[field] = v;
      if (modelOverrideFields.has(field)) state.bsim4.useOverrides = true;
      scheduleRun("bsim4");
    });
    num.addEventListener("change", () => {
      const v = Number(num.value);
      if (!Number.isFinite(v)) return;
      slider.value = String(v);
      state.bsim4[field] = v;
      if (modelOverrideFields.has(field)) state.bsim4.useOverrides = true;
      scheduleRun("bsim4");
    });
  }

  dom.bNfNum.addEventListener("change", () => {
    const v = Math.max(1, Math.round(Number(dom.bNfNum.value) || 1));
    dom.bNfNum.value = String(v);
    state.bsim4.nf = v;
    scheduleRun("bsim4");
  });

  for (const btn of dom.bMobmodBtns) {
    btn.addEventListener("click", () => {
      state.bsim4.mobmod = Number(btn.dataset.mobmod);
      state.bsim4.useOverrides = true;
      syncBsim4SelectorButtons();
      scheduleRun("bsim4");
    });
  }
  for (const btn of dom.bVerBtns) {
    btn.addEventListener("click", () => {
      state.bsim4.version = Number(btn.dataset.bver);
      state.bsim4.useOverrides = true;
      syncBsim4SelectorButtons();
      scheduleRun("bsim4");
    });
  }

  dom.bEvalBtn.addEventListener("click", () => {
    state.bsim4.useOverrides = false;
    scheduleRun("bsim4");
  });
  dom.bCardEditor.addEventListener("keydown", (ev) => {
    if ((ev.metaKey || ev.ctrlKey) && ev.key === "Enter") {
      ev.preventDefault();
      state.bsim4.useOverrides = false;
      scheduleRun("bsim4");
    }
  });
  dom.bCopyJsonBtn.addEventListener("click", () => copyBsim4Json(dom.bCopyJsonBtn));
  dom.bCopyJsonTop.addEventListener("click", () => copyBsim4Json(dom.bCopyJsonTop));

  for (const btn of dom.nPresetBtns) {
    btn.addEventListener("click", () => {
      loadNewtonPreset(btn.dataset.npreset);
      showError(null);
      scheduleRun("newton");
    });
  }
  dom.nResetBtn.addEventListener("click", () => {
    loadNewtonPreset(state.newton.presetKey);
    showError(null);
    scheduleRun("newton");
  });

  dom.nScaleSlider.addEventListener("input", () => {
    const v = Number(dom.nScaleSlider.value);
    dom.nScaleNum.value = dom.nScaleSlider.value;
    state.newton.supply_scale = v;
    scheduleRun("newton");
  });
  dom.nScaleNum.addEventListener("change", () => {
    const v = Number(dom.nScaleNum.value);
    if (!Number.isFinite(v)) return;
    dom.nScaleSlider.value = String(v);
    state.newton.supply_scale = v;
    scheduleRun("newton");
  });

  dom.nSigmaSlider.addEventListener("input", () => {
    const v = Number(dom.nSigmaSlider.value);
    dom.nSigmaNum.value = dom.nSigmaSlider.value;
    state.newton.mc_sigma_pct = v;
    scheduleRun("newton");
  });
  dom.nSigmaNum.addEventListener("change", () => {
    const v = Number(dom.nSigmaNum.value);
    if (!Number.isFinite(v)) return;
    dom.nSigmaSlider.value = String(v);
    state.newton.mc_sigma_pct = v;
    scheduleRun("newton");
  });

  dom.nLimitOn.addEventListener("click", () => {
    state.newton.limiting = true;
    dom.nLimitOn.classList.add("active");
    dom.nLimitOff.classList.remove("active");
    scheduleRun("newton");
  });
  dom.nLimitOff.addEventListener("click", () => {
    state.newton.limiting = false;
    dom.nLimitOff.classList.add("active");
    dom.nLimitOn.classList.remove("active");
    scheduleRun("newton");
  });

  dom.nReltolSelect.addEventListener("change", () => {
    state.newton.reltol = Number(dom.nReltolSelect.value);
    scheduleRun("newton");
  });
  dom.nMcSamplesSelect.addEventListener("change", () => {
    state.newton.mc_samples = Number(dom.nMcSamplesSelect.value);
    scheduleRun("newton");
  });
  dom.nMcTargetSelect.addEventListener("change", () => {
    state.newton.mc_target = dom.nMcTargetSelect.value;
    scheduleRun("newton");
  });
  dom.nSeedNum.addEventListener("change", () => {
    state.newton.mc_seed = Math.max(1, Math.round(Number(dom.nSeedNum.value) || 1));
    dom.nSeedNum.value = String(state.newton.mc_seed);
    scheduleRun("newton");
  });
  dom.nReseedBtn.addEventListener("click", () => {
    state.newton.mc_seed += 137;
    dom.nSeedNum.value = String(state.newton.mc_seed);
    scheduleRun("newton");
  });

  dom.nEvalBtn.addEventListener("click", () => scheduleRun("newton"));
  dom.nDeckEditor.addEventListener("keydown", (ev) => {
    if ((ev.metaKey || ev.ctrlKey) && ev.key === "Enter") {
      ev.preventDefault();
      scheduleRun("newton");
    }
  });
  dom.nTestM1Btn.addEventListener("click", () => {
    if (!dom.nDeckEditor.value.includes("\nM1 ")) {
      dom.nDeckEditor.value = dom.nDeckEditor.value.replace(
        /\.op\s*$/,
        "M1 drain gate 0 0 nch_1v8 w=2u l=0.18u\n.op"
      );
    }
    scheduleRun("newton");
  });
  dom.nCopyJsonBtn.addEventListener("click", async () => {
    if (!state.newton.lastResponse) return;
    try {
      await navigator.clipboard.writeText(JSON.stringify(state.newton.lastResponse, null, 2));
      const orig = dom.nCopyJsonBtn.textContent;
      dom.nCopyJsonBtn.textContent = "Copied";
      setTimeout(() => {
        dom.nCopyJsonBtn.textContent = orig;
      }, 1100);
    } catch (_) {}
  });
}

function initWorker() {
  const workerUrl = new URL("./assets/workbench-worker.js", window.location.href);
  const wasmUrl = new URL("./assets/wasm/capsaicin_wasm.wasm", window.location.href).href;
  const worker = new Worker(workerUrl);
  state.worker = worker;

  worker.onmessage = (ev) => {
    const msg = ev.data || {};
    if (msg.wasmBytes) {
      state.wasmBytes = msg.wasmBytes;
    }

    if (msg.type === "ready") {
      updateWasmFooter();
      scheduleRun(state.mode);
      return;
    }

    if (msg.id === state.inFlightId) {
      state.inFlightId = null;
    }

    if (msg.type === "result") {
      showError(null);
      updateWasmFooter(msg.wallMs);
      if (msg.response && msg.response.mode === "bsim4") {
        renderBsim4Response(msg.response);
      } else if (msg.response && msg.response.mode === "newton") {
        renderNewtonResponse(msg.response);
      }
    } else if (msg.type === "error") {
      setStatus("error", "WASM \u00b7 REFUSED", "");
      showError(msg.error || "Unknown capsaicin WASM error");
    }

    if (state.queuedJob) {
      const next = state.queuedJob;
      state.queuedJob = null;
      dispatchJob(next.targetMode, next.payload);
    }
  };

  worker.onerror = (err) => {
    state.inFlightId = null;
    setStatus("error", "WASM \u00b7 ERROR", "");
    showError(err && err.message ? err.message : "Failed to load workbench-worker.js");
  };

  worker.postMessage({ id: 0, type: "init", wasmUrl });
}

document.addEventListener("DOMContentLoaded", () => {
  bindDom();
  const params = new URLSearchParams(window.location.search);
  loadBsim4Preset("nmos_180nm");
  loadNewtonPreset("hard_diode_ladder");
  wireEvents();
  if (params.get("mode") === "newton") {
    switchMode("newton");
  }
  initWorker();
});
