//! The sky130 RF cells that wire several FET wrappers directly to their own
//! ports. No node is inside such a cell, so its port matrix is the sum of its
//! wrappers' matrices, each mapped through the ports its terminals are wired
//! to; a terminal tied to another, as on the dummy devices, adds into the
//! same row and column.

use super::rf::{
    charge_keys, intrinsic_oracle, judge, misses, port_names, responses, rf_network, FetOracle,
    Judged, CONDUCTANCE_FLOOR,
};
use super::*;
use std::collections::BTreeMap;

/// Cell (without `sky130_fd_pr__`), the directory of its own file (empty for
/// a definition the library loads) and the roles of its ports in order.
const CELLS: [(&str, &str, &str); 171] = [
    ("rf_nfet_01v8_aM02W1p65L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W1p65L0p18", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W1p65L0p25", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W3p00L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W3p00L0p18", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W3p00L0p25", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W5p00L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W5p00L0p18", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM02W5p00L0p25", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W1p65L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W1p65L0p18", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W1p65L0p25", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W3p00L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W3p00L0p18", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W3p00L0p25", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W5p00L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W5p00L0p18", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_aM04W5p00L0p25", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_bM02W1p65L0p15", "", "dgsb"),
    ("rf_nfet_01v8_bM02W1p65L0p18", "", "dgsb"),
    ("rf_nfet_01v8_bM02W1p65L0p25", "", "dgsb"),
    ("rf_nfet_01v8_bM02W3p00L0p15", "", "dgsb"),
    ("rf_nfet_01v8_bM02W3p00L0p18", "", "dgsb"),
    ("rf_nfet_01v8_bM02W3p00L0p25", "", "dgsb"),
    ("rf_nfet_01v8_bM02W5p00L0p15", "", "dgsb"),
    ("rf_nfet_01v8_bM02W5p00L0p18", "", "dgsb"),
    ("rf_nfet_01v8_bM02W5p00L0p25", "", "dgsb"),
    ("rf_nfet_01v8_bM04W1p65L0p15", "", "dgsb"),
    ("rf_nfet_01v8_bM04W1p65L0p18", "", "dgsb"),
    ("rf_nfet_01v8_bM04W1p65L0p25", "", "dgsb"),
    ("rf_nfet_01v8_bM04W3p00L0p15", "", "dgsb"),
    ("rf_nfet_01v8_bM04W3p00L0p18", "", "dgsb"),
    ("rf_nfet_01v8_bM04W3p00L0p25", "", "dgsb"),
    ("rf_nfet_01v8_bM04W5p00L0p15", "", "dgsb"),
    ("rf_nfet_01v8_bM04W5p00L0p18", "", "dgsb"),
    ("rf_nfet_01v8_bM04W5p00L0p25", "", "dgsb"),
    ("rf_nfet_01v8_hcM04W3p00L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_hcM04W5p00L0p15", "rf_nfet_01v8", "dgsb"),
    (
        "rf_nfet_01v8_lvt_aF02W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF04W0p42L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF04W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF06W0p42L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF06W0p84L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF06W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF06W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF08W0p42L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aF08W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W1p65L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W1p65L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W3p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W3p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W5p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM02W5p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W1p65L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W1p65L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W3p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W3p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W5p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W5p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_aM04W5p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W1p65L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W1p65L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W3p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W3p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM02W5p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W1p65L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W1p65L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W3p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W3p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_bM04W5p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W1p65L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W1p65L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W3p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W3p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W5p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W5p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM02W5p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W1p65L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W1p65L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W1p65L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W3p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W3p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W3p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W5p00L0p15",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W5p00L0p18",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    (
        "rf_nfet_01v8_lvt_cM04W5p00L0p25",
        "rf_nfet_01v8_lvt",
        "dgsb",
    ),
    ("rf_nfet_01v8_mcM04W3p00L0p15", "rf_nfet_01v8", "dgsb"),
    ("rf_nfet_01v8_mcM04W5p00L0p15", "rf_nfet_01v8", "dgsb"),
    (
        "rf_nfet_20v0_nvt_withptap",
        "rf_nfet_20v0_nvt_withptap",
        "dgbs",
    ),
    (
        "rf_nfet_g5v0d10v5_aM04W3p00L0p50",
        "rf_nfet_g5v0d10v5",
        "dgsb",
    ),
    (
        "rf_nfet_g5v0d10v5_aM04W5p00L0p50",
        "rf_nfet_g5v0d10v5",
        "dgsb",
    ),
    (
        "rf_nfet_g5v0d10v5_aM04W7p00L0p50",
        "rf_nfet_g5v0d10v5",
        "dgsb",
    ),
    (
        "rf_nfet_g5v0d10v5_aM10W3p00L0p50",
        "rf_nfet_g5v0d10v5",
        "dgsb",
    ),
    (
        "rf_nfet_g5v0d10v5_aM10W5p00L0p50",
        "rf_nfet_g5v0d10v5",
        "dgsb",
    ),
    (
        "rf_nfet_g5v0d10v5_aM10W7p00L0p50",
        "rf_nfet_g5v0d10v5",
        "dgsb",
    ),
    ("rf_nfet_g5v0d10v5_bM02W3p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM02W5p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM04W3p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM04W5p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM04W7p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM10W3p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM10W5p00L0p50", "", "dgsb"),
    ("rf_nfet_g5v0d10v5_bM10W7p00L0p50", "", "dgsb"),
    ("rf_pfet_01v8_aF02W2p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF04W0p84L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF04W2p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF04W3p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF04W5p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF06W0p84L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF06W1p68L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF06W2p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF06W3p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF08W0p84L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aF08W1p68L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W1p65L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W1p65L0p18", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W1p65L0p25", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W3p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W3p00L0p18", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W3p00L0p25", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W5p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W5p00L0p18", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM02W5p00L0p25", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W1p65L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W1p65L0p18", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W1p65L0p25", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W3p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W3p00L0p18", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W3p00L0p25", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W5p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W5p00L0p18", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_aM04W5p00L0p25", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_bM02W1p65L0p15", "", "dgsb"),
    ("rf_pfet_01v8_bM02W1p65L0p18", "", "dgsb"),
    ("rf_pfet_01v8_bM02W1p65L0p25", "", "dgsb"),
    ("rf_pfet_01v8_bM02W3p00L0p15", "", "dgsb"),
    ("rf_pfet_01v8_bM02W3p00L0p18", "", "dgsb"),
    ("rf_pfet_01v8_bM02W3p00L0p25", "", "dgsb"),
    ("rf_pfet_01v8_bM02W5p00L0p15", "", "dgsb"),
    ("rf_pfet_01v8_bM02W5p00L0p18", "", "dgsb"),
    ("rf_pfet_01v8_bM02W5p00L0p25", "", "dgsb"),
    ("rf_pfet_01v8_bM04W1p65L0p15", "", "dgsb"),
    ("rf_pfet_01v8_bM04W1p65L0p18", "", "dgsb"),
    ("rf_pfet_01v8_bM04W1p65L0p25", "", "dgsb"),
    ("rf_pfet_01v8_bM04W3p00L0p15", "", "dgsb"),
    ("rf_pfet_01v8_bM04W3p00L0p18", "", "dgsb"),
    ("rf_pfet_01v8_bM04W3p00L0p25", "", "dgsb"),
    ("rf_pfet_01v8_bM04W5p00L0p15", "", "dgsb"),
    ("rf_pfet_01v8_bM04W5p00L0p18", "", "dgsb"),
    ("rf_pfet_01v8_bM04W5p00L0p25", "", "dgsb"),
    ("rf_pfet_01v8_hcM04W3p00L0p15", "rf_pfet_01v8", "bdgs"),
    ("rf_pfet_01v8_hcM04W5p00L0p15", "rf_pfet_01v8", "bdgs"),
    (
        "rf_pfet_01v8_lvt_aM02W3p00L0p35",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM02W3p00L0p50",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM02W5p00L0p35",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM02W5p00L0p50",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM04W3p00L0p35",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM04W3p00L0p50",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM04W5p00L0p35",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    (
        "rf_pfet_01v8_lvt_aM04W5p00L0p50",
        "rf_pfet_01v8_lvt",
        "bdgs",
    ),
    ("rf_pfet_01v8_mcM04W3p00L0p15", "rf_pfet_01v8", "dgsb"),
];

/// The RF subcircuits with a node inside (`inner.rs` compares their intrinsic
/// charges and `inner/ac.rs` their ports):
/// the fifteen `aF` cells the library loads, two cells on internal nodes, two
/// cells of the 20 V native and zero-threshold devices and three layout
/// check cells built of `aF` cells.
pub(super) const INTERNAL_NODES: [&str; 22] = [
    "rf_aura_blocking",
    "rf_aura_drc_flag_check",
    "rf_aura_lvs_drc",
    "rf_nfet_01v8_lvt_aF02W0p42L0p15",
    "rf_nfet_01v8_lvt_aF02W0p84L0p15",
    "rf_nfet_01v8_lvt_aF02W3p00L0p15",
    "rf_nfet_01v8_lvt_aF04W0p84L0p15",
    "rf_nfet_01v8_lvt_aF04W3p00L0p15",
    "rf_nfet_01v8_lvt_aF08W0p84L0p15",
    "rf_nfet_01v8_lvt_aF08W3p00L0p15",
    "rf_nfet_01v8_lvt_aM02W5p00L0p25",
    "rf_nfet_20v0_nvt_aup",
    "rf_nfet_20v0_zvt_withptap",
    "rf_pfet_01v8_aF02W0p84L0p15",
    "rf_pfet_01v8_aF02W1p68L0p15",
    "rf_pfet_01v8_aF02W3p00L0p15",
    "rf_pfet_01v8_aF02W5p00L0p15",
    "rf_pfet_01v8_aF04W1p68L0p15",
    "rf_pfet_01v8_mcM04W5p00L0p15",
    "rf_pfet_01v8_mvt_aF02W0p84L0p15",
    "rf_pfet_01v8_mvt_aF02W1p68L0p15",
    "rf_pfet_01v8_mvt_aF04W1p68L0p15",
];

/// Every subcircuit of the PDK's `cells/rf_*` directories is a core the RF
/// decks call, a cell of `CELLS` or one of `INTERNAL_NODES`, and no other.
fn assert_inventory(root: &Path) {
    let mut found = std::collections::BTreeSet::new();
    let directories = fs::read_dir(root.join("cells")).unwrap();
    for directory in directories.map(|e| e.unwrap()) {
        if !directory.file_name().to_string_lossy().starts_with("rf_") {
            continue;
        }
        for file in fs::read_dir(directory.path()).unwrap() {
            let path = file.unwrap().path();
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            if file.ends_with(".spice") && !file.contains("corner") {
                found.extend(subcircuits(&path).into_iter().map(|(name, ..)| name));
            }
        }
    }
    let mut listed = std::collections::BTreeSet::new();
    let cores = super::rf::CELLS.iter().map(|c| c.0.to_string());
    let cells = CELLS
        .iter()
        .map(|c| c.0)
        .chain(INTERNAL_NODES)
        .map(|c| format!("sky130_fd_pr__{c}"));
    listed.extend(cores.chain(cells));
    assert_eq!(found, listed, "the RF subcircuits of the PDK");
}

/// The forward and the reverse point, in the n-channel frame.
pub(super) const POINTS: [[f64; 3]; 2] = [BIASES[1], BIASES[5]];
const ROLES: [&str; 4] = ["d", "g", "s", "b"];

/// One wrapper call of a cell: the cell port (in `dgsb` order) each of the
/// wrapper's terminals is wired to, its subcircuit and its parameters.
struct Wired {
    ports: [usize; 4],
    subckt: String,
    params: String,
}

/// The lines of a SPICE file with continuations joined, comments dropped and
/// no space around `=`, as `update_rf_cells.py` reads them.
pub(super) fn logical_lines(path: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in expected_text(path).lines() {
        match line.strip_prefix('+') {
            Some(rest) if !out.is_empty() => {
                let last = out.last_mut().unwrap();
                last.push(' ');
                last.push_str(rest);
            }
            _ => {
                if !line.trim().is_empty() && !line.trim_start().starts_with('*') {
                    out.push(line.trim().to_string());
                }
            }
        }
    }
    for line in &mut out {
        let joined = line.split('=').map(str::trim).collect::<Vec<_>>();
        *line = joined.join("=");
    }
    out
}

/// The port names and element lines of every subcircuit of a file.
pub(super) fn subcircuits(path: &Path) -> Vec<(String, Vec<String>, Vec<Vec<String>>)> {
    let mut found: Vec<(String, Vec<String>, Vec<Vec<String>>)> = Vec::new();
    let mut open = false;
    for line in logical_lines(path) {
        let words: Vec<String> = line.split_whitespace().map(str::to_string).collect();
        match words[0].to_ascii_lowercase().as_str() {
            ".subckt" => {
                let ports = words[2..]
                    .iter()
                    .take_while(|w| {
                        !w.contains('=') && !w.to_ascii_lowercase().starts_with("param")
                    })
                    .map(|w| w.to_ascii_lowercase())
                    .collect();
                found.push((words[1].clone(), ports, Vec::new()));
                open = true;
            }
            ".ends" => open = false,
            first if open && !first.starts_with('.') => found.last_mut().unwrap().2.push(words),
            _ => {}
        }
    }
    found
}

/// The definition of every cell of `CELLS` below `root`: the library's where
/// it has one, else the cell's own file.
fn definitions(root: &Path) -> Vec<Vec<Wired>> {
    let mut library = HashMap::new();
    for device in ["nfet_01v8", "nfet_01v8_lvt", "nfet_g5v0d10v5", "pfet_01v8"] {
        let path = root.join(format!(
            "cells/rf_{device}/sky130_fd_pr__rf_{device}.pm3.spice"
        ));
        for (name, ports, body) in subcircuits(&path) {
            library.entry(name).or_insert((ports, body));
        }
    }
    CELLS
        .iter()
        .map(|&(cell, directory, order)| {
            let name = format!("sky130_fd_pr__{cell}");
            let (ports, body) = if directory.is_empty() {
                library[&name].clone()
            } else {
                assert!(!library.contains_key(&name), "{name}: the library's wins");
                let path = root.join(format!("cells/{directory}/{name}.spice"));
                let found = subcircuits(&path);
                let (_, ports, body) = found
                    .into_iter()
                    .find(|(found, ..)| *found == name)
                    .unwrap_or_else(|| panic!("{name}: not in its file"));
                (ports, body)
            };
            let roles: Vec<usize> = order
                .chars()
                .map(|c| "dgsb".find(c).expect("a role"))
                .collect();
            body.iter()
                .map(|words| {
                    let end = words.iter().rposition(|w| !w.contains('=')).unwrap();
                    let mut nodes = words[1..end].iter().map(|node| {
                        let node = node.to_ascii_lowercase();
                        let at = ports.iter().position(|p| *p == node);
                        roles[at.unwrap_or_else(|| panic!("{name}: an internal node {node}"))]
                    });
                    let wired = std::array::from_fn(|_| nodes.next().expect("four nodes"));
                    assert_eq!(nodes.next(), None, "{name}");
                    // `mult` takes its default of 1 inside an expression.
                    let params = words[end + 1..]
                        .join(" ")
                        .replace("*mult}", "")
                        .replace('{', "");
                    Wired {
                        ports: wired,
                        subckt: words[end].clone(),
                        params,
                    }
                })
                .collect()
        })
        .collect()
}

/// The point number, the cell and the voltages of its `dgsb` ports.
fn points() -> impl Iterator<Item = (usize, usize, [f64; 4])> {
    (0..CELLS.len())
        .flat_map(|cell| POINTS.map(|bias| (cell, bias)))
        .enumerate()
        .map(|(n, (cell, [vd, vg, vb]))| {
            let sign = cell_sign(cell);
            (n + 1, cell, [sign * vd, sign * vg, 0.0, sign * vb])
        })
}

fn cell_sign(cell: usize) -> f64 {
    if CELLS[cell].0.contains("pfet") {
        -1.0
    } else {
        1.0
    }
}

fn head(title: &[&str]) -> Vec<String> {
    let mut lines: Vec<String> = title.iter().map(|l| l.to_string()).collect();
    // The port network stamps the wrapper's parasitic diodes itself.
    lines.push("* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2".into());
    lines.extend(SKY130.iter().map(|l| l.to_string()));
    for device in ["nfet_20v0", "nfet_20v0_nvt"] {
        lines.push(format!(
            r#".include "$CAPSAICIN_PDK_SKY130/cells/{device}/sky130_fd_pr__{device}__tt_discrete.corner.spice""#
        ));
    }
    for (cell, directory, _) in CELLS {
        if !directory.is_empty() {
            lines.push(format!(
                r#".include "$CAPSAICIN_PDK_SKY130/cells/{directory}/sky130_fd_pr__{cell}.spice""#
            ));
        }
    }
    lines.push(".temp 27".into());
    lines
}

fn ac_deck() -> Vec<String> {
    let mut lines = head(&[
        "* Admittance of the pinned sky130 RF cells of directly connected wrappers,",
        "* by AC analysis at 1 MHz and 1 GHz.",
        "* reltol: 1e-3",
        "* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), G[i][j] = -real(i(v<i>_<device><j>)).",
    ]);
    for (n, cell, volts) in points() {
        let (name, _, order) = CELLS[cell];
        let name = format!("sky130_fd_pr__{name}");
        lines.push(format!(
            "* device x{n} {name} {} {} {}",
            volts[D], volts[G], volts[B]
        ));
        for j in ROLES {
            let nodes: Vec<String> = order.chars().map(|r| format!("{r}{n}{j}")).collect();
            lines.push(format!("x{n}{j} {} {name}", nodes.join(" ")));
            for (i, v) in ROLES.into_iter().zip(volts) {
                let ac = u8::from(i == j);
                lines.push(format!("v{i}{n}{j} {i}{n}{j} 0 {v} ac {ac}"));
            }
        }
    }
    lines.push(".end".into());
    lines
}

/// A voltage in microvolts, to tell bias points apart.
fn microvolts(volts: f64) -> i64 {
    (volts * 1e6).round() as i64
}

/// A wrapper's bias against its own source in its cell at the port voltages.
fn wrapper_bias(wired: &Wired, volts: [f64; 4]) -> [f64; 3] {
    let [d, g, s, b] = wired.ports.map(|p| volts[p]);
    [d - s, g - s, b - s].map(|v| microvolts(v) as f64 / 1e6)
}

/// A wrapper call at a bias, as the charge deck tells them apart.
type Point = (String, String, [i64; 3]);

fn point_of(wired: &Wired, volts: [f64; 4]) -> Point {
    (
        wired.subckt.clone(),
        wired.params.clone(),
        wrapper_bias(wired, volts).map(microvolts),
    )
}

/// `v` to ten significant digits, as the generator writes a source.
pub(super) fn ten_digits(v: f64) -> f64 {
    format!("{v:.9e}").parse().expect("a formatted number")
}

/// The lines of the five copies of wrapper call `number` of a charge deck, the
/// body stepped about `bias` (`vd`, `vg`, `vb` against the source).
pub(super) fn charge_copies(
    number: usize,
    (subckt, params): (&str, &str),
    [vd, vg, vb]: [f64; 3],
    sign: f64,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (suffix, step) in [
        ("l", -BODY_STEP),
        ("m", 0.0),
        ("h", BODY_STEP),
        ("j", -BODY_STEP / 2.0),
        ("k", BODY_STEP / 2.0),
    ] {
        let node = format!("{number}{suffix}");
        let call = format!("x{node} d{node} g{node} s{node} b{node} {subckt} {params}");
        lines.push(call.trim_end().to_string());
        for (i, v) in ROLES.into_iter().zip([vd, vg, 0.0, vb + sign * step]) {
            let v = ten_digits(v);
            lines.push(format!("v{i}{node} {i}{node} 0 {v}"));
        }
    }
    lines
}

/// The charge deck, one wrapper per distinct call and bias in order of first
/// use, its numbers and the MOSFETs' five copies.
fn charge_deck(cells: &[Vec<Wired>]) -> (Vec<String>, BTreeMap<Point, usize>) {
    let mut lines = head(&[
        "* Charges of the FETs of the pinned sky130 RF cells at five body biases.",
        "* reltol: 1e-3",
    ]);
    let mut numbers = BTreeMap::new();
    for (_, cell, volts) in points() {
        for wired in &cells[cell] {
            let next = numbers.len() + 1;
            let std::collections::btree_map::Entry::Vacant(entry) =
                numbers.entry(point_of(wired, volts))
            else {
                continue;
            };
            entry.insert(next);
            let call = (wired.subckt.as_str(), wired.params.as_str());
            let bias = wrapper_bias(wired, volts);
            lines.extend(charge_copies(next, call, bias, cell_sign(cell)));
        }
    }
    lines.push(".end".into());
    (lines, numbers)
}

fn add(sum: &mut [Matrix; 4], part: &[Matrix; 4], ports: [usize; 4]) {
    for (sum, part) in sum.iter_mut().zip(part) {
        for (i, row) in part.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                sum[ports[i]][ports[j]] += value;
            }
        }
    }
}

/// One wrapper of a cell at a point: the cell ports its terminals are wired
/// to, its network and the oracle's intrinsic matrices.
struct Part {
    ports: [usize; 4],
    network: Network,
    fet: FetOracle,
}

/// The whole reference calculation of a cell at a point, for a candidate
/// whose intrinsic capacitances are `scale` times this code's.
fn judge_cell(parts: &[Part], raw: &[Matrix; 4], scale: f64) -> Judged {
    let none = [[[0.0; 4]; 4]; 4];
    let mut sum = Judged {
        ours: none,
        printed: none,
        change: none,
        adjusted: none,
    };
    for part in parts {
        let candidate = part.fet.candidate.map(|row| row.map(|c| scale * c));
        let judged = judge(&part.network, candidate, &none, &part.fet.oracle);
        add(&mut sum.ours, &judged.ours, part.ports);
        add(&mut sum.printed, &judged.printed, part.ports);
        add(&mut sum.change, &judged.change, part.ports);
    }
    sum.adjusted = std::array::from_fn(|w| {
        std::array::from_fn(|i| std::array::from_fn(|j| raw[w][i][j] + sum.change[w][i][j]))
    });
    sum
}

#[test]
fn a_pinned_sky130_rf_cell_matches_the_oracle_at_its_ports() {
    let directory = decks_dir().join("charge_ac");
    let (name, charge_name) = ("rf_sky130_cells", "rf_sky130_cells_charge");
    // The port inventory needs no PDK.
    let path = directory.join(format!("{name}.sp"));
    assert_deck(name, &fs::read_to_string(&path).unwrap(), &ac_deck());
    let reference = path.with_extension("expected");
    let text = expected_text(&reference);
    let rtol = tolerance(&reference, &text);
    let rows = expected(&text);
    let mut ac_keys = Vec::new();
    for (n, ..) in points() {
        for (.., entry) in port_names() {
            ac_keys.push((format!("x{n}"), entry));
        }
    }
    assert_keys(name, &rows, ac_keys);
    let value: HashMap<(String, String), f64> =
        rows.into_iter().map(|(m, k, v)| ((m, k), v)).collect();

    let circuit = parse(&path);
    let mut loaded = Libraries::new();
    let Some(library) = load_library(&circuit, name, &mut loaded).map(Some) else {
        assert!(!require_pdk(), "{name} requires its pinned PDK");
        eprintln!("skipping {name}: its PDK is not set");
        return;
    };
    let root = PathBuf::from(std::env::var_os("CAPSAICIN_PDK_SKY130").unwrap());
    assert_inventory(&root);
    let cells = definitions(&root);
    let (deck, numbers) = charge_deck(&cells);
    let charge_path = directory.join(format!("{charge_name}.sp"));
    assert_deck(
        charge_name,
        &fs::read_to_string(&charge_path).unwrap(),
        &deck,
    );
    // Every observable of every copy, once: a map would hide a second row.
    let charge_rows = expected(&expected_text(&charge_path.with_extension("expected")));
    let keys = charge_keys(numbers.values().copied());
    assert_keys(charge_name, &charge_rows, keys);
    let charge_rows: HashMap<(String, String), f64> = charge_rows
        .into_iter()
        .map(|(m, k, v)| ((m, k), v))
        .collect();
    let charge = |device: &str, key: &str| -> f64 {
        *charge_rows
            .get(&(device.to_string(), key.to_string()))
            .unwrap_or_else(|| panic!("{charge_name}: missing @{device}[{key}]"))
    };

    let fets: Vec<Vec<Resolved>> = points()
        .map(|(n, ..)| {
            let line = circuit
                .devices
                .iter()
                .find(|d| d.name[1..] == format!("{n}d"))
                .unwrap_or_else(|| panic!("{name}: no copy of x{n}"));
            resolve(&circuit, library, name, line)
        })
        .collect();
    let checked = checked_geometries(&circuit, &resolve_deck(&circuit, library, name));
    let standalone = parse(&charge_path);
    let wrappers: HashMap<String, Resolved> = numbers
        .values()
        .map(|number| {
            let line = standalone
                .devices
                .iter()
                .find(|d| d.name[1..] == format!("{number}m"))
                .unwrap_or_else(|| panic!("{charge_name}: no copy of x{number}"));
            let found = resolve(&standalone, library, charge_name, line);
            let [fet] = <[Resolved; 1]>::try_from(found)
                .unwrap_or_else(|_| panic!("{charge_name}: x{number} holds more than one MOSFET"));
            (format!("x{number}"), fet)
        })
        .collect();
    let report = std::env::var_os("CAPSAICIN_BSIM4_REPORT").is_some();
    let mut adjusted_entries = Vec::new();
    let mut failures = Vec::new();
    for ((point, cell, volts), fets) in points().zip(fets) {
        let device = format!("x{point}");
        let sign = cell_sign(cell);
        assert_eq!(fets.len(), cells[cell].len(), "{name}: {device}");
        // The adjustment rule is BSIM4.5's alone.
        let release = |fet: &Resolved| fet.params.release == Release::Bsim45;
        assert!(fets.iter().all(release), "{name}: {device}");
        let mut parts = Vec::new();
        for (wired, fet) in cells[cell].iter().zip(&fets) {
            let bias = wrapper_bias(wired, volts);
            let copy = format!("x{}", numbers[&point_of(wired, volts)]);
            // The network is built from the wrapper called on its own, which
            // the reader reports with the resistors behind its own ports;
            // the FET the cell holds must be the same one.
            let single = &wrappers[&copy];
            let size = |f: &Resolved| [f.instance.w, f.instance.l, f.instance.nf, f.instance.m];
            assert_eq!(size(single), size(fet), "{name}: {device}: {copy}");
            let network = if single.params.rgatemod == 3 {
                rf_network(single, &checked, bias)
            } else {
                let middle = format!("{copy}m");
                let internal = ["vds", "vgs", "vbs"].map(|v| sign * charge(&middle, v));
                Network::for_grid(single, &checked, &wired.subckt, "tt", bias, internal)
                    .unwrap_or_else(|e| panic!("{name}: {device}: {e}"))
            };
            let fet = intrinsic_oracle(
                (&network.intrinsic, &network.inst, network.biases()),
                &charge,
                sign,
                &copy,
                charge_name,
                rtol,
            );
            parts.push(Part {
                ports: wired.ports,
                network,
                fet,
            });
        }

        let disagrees = parts.iter().any(|part| part.fet.disagrees);
        // Raw AC by matrix; `port_names` covers every entry it reads.
        let mut raw = [[[0.0; 4]; 4]; 4];
        for (which, i, j, entry) in port_names() {
            raw[which][i][j] = value[&(device.clone(), entry)];
        }
        let judged = judge_cell(&parts, &raw, 1.0);
        // The whole reference calculation again with a candidate 5 % off:
        // no reference may move by a bit.
        let off = judge_cell(&parts, &raw, 1.05);
        let bits = |m: &[Matrix; 4]| m.map(|w| w.map(|row| row.map(f64::to_bits)));
        for (suffix, a, b) in [
            ("printed", &off.printed, &judged.printed),
            ("adjusted", &off.adjusted, &judged.adjusted),
        ] {
            assert_eq!(bits(a), bits(b), "{name}: {device}: {suffix}");
        }
        let mut refined = [[[0.0; 4]; 4]; 4];
        for part in &parts {
            let fine = responses(&part.network, part.fet.fine.derivative);
            add(&mut refined, &fine, part.ports);
        }

        for (which, i, j, entry) in port_names() {
            let floor = if which == 2 {
                CONDUCTANCE_FLOOR
            } else {
                CAPACITANCE_FLOOR
            };
            let what = format!("{name} @{device}[{entry}]");
            let raw = raw[which][i][j];
            let here = judged.ours[which][i][j];
            if !misses(here, raw, floor, rtol, &what) {
                continue;
            }
            // Raw AC plus the change the derivative of the oracle's charges
            // makes in place of its printed terms.
            let change = judged.change[which][i][j];
            let printed = judged.printed[which][i][j];
            let adjusted = judged.adjusted[which][i][j];
            // The reference in use is the one a perturbed candidate gets.
            assert_eq!(
                adjusted.to_bits(),
                off.adjusted[which][i][j].to_bits(),
                "{what}: the reference depends on the candidate"
            );
            let confirmed = disagrees
                && change != 0.0
                && (change - (refined[which][i][j] - printed)).abs() <= 0.1 * change.abs()
                && error(printed, raw, floor) <= rtol
                && error(here, adjusted, floor) <= rtol
                && error(off.ours[which][i][j], adjusted, floor) > rtol;
            let line = format!("{device} {entry} raw {raw:.6e} adjusted {adjusted:.6e}");
            if report || !confirmed {
                eprintln!("{what}: {line} printed {printed:.6e} here {here:.6e}");
            }
            if confirmed {
                adjusted_entries.push(line);
            } else {
                failures.push(format!("{what} ({})", CELLS[cell].0));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} entries miss: {:?}",
        failures.len(),
        &failures[..failures.len().min(20)]
    );
    // The adjusted entries are recorded, each with both references.
    let recorded = directory.join(format!("{name}.adjusted"));
    if std::env::var_os("CAPSAICIN_BSIM4_RECORD").is_some() {
        fs::write(&recorded, adjusted_entries.join("\n") + "\n").unwrap();
    }
    let recorded: Vec<String> = expected_text(&recorded)
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(adjusted_entries.len(), recorded.len(), "{name}");
    for (here, recorded) in adjusted_entries.iter().zip(&recorded) {
        // `x<n> <entry> raw <value> adjusted <value>`
        let [here, recorded] = [here, recorded].map(|l| l.split(' ').collect::<Vec<_>>());
        assert_eq!(here[..3], recorded[..3], "{name}");
        for k in [3, 5] {
            let [got, want] = [here[k], recorded[k]].map(|v| v.parse::<f64>().unwrap());
            assert!(
                (got - want).abs() <= 1e-5 * want.abs(),
                "{name}: {here:?}, recorded {recorded:?}"
            );
        }
    }
}
