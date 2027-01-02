//! Inputs shared with the single-lane profile in src/bsim4/block/profile.rs.

use crate::bsim4::{Dc, Instance, Params, Polarity};
use capsaicin_modelcard::{Instance as Call, LibraryBuilder};

pub const BIASES: usize = 64;

// PDK, model, W and L in the wrapper's units (metres for gf180mcu,
// micrometres for sky130), supply in volts.
pub const CARDS: [(&str, &str, f64, f64, f64); 2] = [
    ("gf180mcu", "nfet_03v3", 10.0e-6, 1.0e-6, 3.3),
    ("sky130", "sky130_fd_pr__nfet_01v8", 1.0, 0.15, 1.8),
];

pub fn bias(vdd: f64, i: usize) -> (f64, f64, f64) {
    let f = i as f64 / BIASES as f64;
    (vdd * f, vdd * (1.0 - 0.7 * f), -0.3 * f)
}

fn root(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name} as in docs/benchmarks.md"))
}

/// The card and instance of one PDK MOSFET, at the typical corner and 27 C.
pub fn device(pdk: &str, model: &str, w: f64, l: f64) -> (Dc, Instance) {
    let builder = if pdk == "gf180mcu" {
        let dir = root("CAPSAICIN_PDK_GF180MCU");
        LibraryBuilder::new()
            .include(format!("{dir}/design.spice"))
            .lib_section(format!("{dir}/sm141064.spice"), "typical")
    } else {
        let dir = root("CAPSAICIN_PDK_SKY130");
        LibraryBuilder::new().lib_section(format!("{dir}/models/sky130.lib.spice"), "tt")
    };
    let fet = builder
        .load()
        .expect("the pinned library loads")
        .resolve(&Call::subckt(model).w(w).l(l))
        .expect("the device resolves");
    let mut params = Params::with_polarity(Polarity::Nmos);
    assert!(params.set("version", fet.param("version").expect("a version")));
    for (name, value) in &fet.params {
        params.set(name, *value);
    }
    let mut instance = Instance {
        temp: 27.0,
        ..Instance::default()
    };
    for (name, value) in &fet.instance_params {
        assert!(instance.set(name, *value), "{name}");
    }
    (instance.w, instance.l) = (fet.w, fet.l);
    (Dc::new(params, Polarity::Nmos, 27.0), instance)
}
