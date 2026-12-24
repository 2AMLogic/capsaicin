//! A subcircuit that declares a parameter under one of the names the reader
//! otherwise supplies (`pi`, `e`, `temper`, `time`, `hertz`) and reads it
//! above the declaration.

mod common;

use capsaicin_modelcard::{Instance, LibraryBuilder};
use common::{close, ngspice, run_deck};

/// Each name with `@m.x1.m1[w]` as ngspice-47 prints it for [`library`],
/// with or without the global declaration: the local 7 µm, and for
/// `temper` the circuit temperature, 27.
const WIDTHS: [(&str, f64); 5] = [
    ("pi", 7e-6),
    ("e", 7e-6),
    ("temper", 27e-6),
    ("time", 7e-6),
    ("hertz", 7e-6),
];

fn library(name: &str, global: bool) -> String {
    let global = if global {
        format!(".param {name}=7\n")
    } else {
        String::new()
    };
    format!(
        "* {name}\n{global}.model mn nmos level=1\n.subckt stage d g s b\n\
         .param picked={{{name}*1u}}\n.param {name}=7\n\
         M1 d g s b mn l=1u w={{picked}}\n.ends stage\n"
    )
}

#[test]
fn a_pending_declaration_is_waited_for_under_every_constant_name() {
    let dir = std::env::temp_dir().join(format!("capsaicin-constants-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, width) in WIDTHS {
        for global in [true, false] {
            let path = dir.join(format!("{name}-{global}.lib"));
            std::fs::write(&path, library(name, global)).unwrap();
            let lib = LibraryBuilder::new().include(&path).load().unwrap();
            let got = lib.resolve(&Instance::subckt("stage")).unwrap().w;
            assert!(close(got, width), "{name}, global {global}: {got:e}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Holds [`WIDTHS`] to a live ngspice; without one, this prints why and
/// passes.
#[test]
fn the_widths_are_what_ngspice_prints() {
    let Some(oracle) = ngspice() else {
        return;
    };
    for (name, width) in WIDTHS {
        for global in [true, false] {
            let deck = format!(
                "{}X1 0 0 0 0 stage\n.control\nop\nprint @m.x1.m1[w]\n.endc\n.end\n",
                library(name, global)
            );
            let out = run_deck(&format!("constant-{name}-{global}"), &deck, "", &oracle).unwrap();
            let got: f64 = out
                .lines()
                .find_map(|line| line.strip_prefix("@m.x1.m1[w] ="))
                .unwrap_or_else(|| panic!("{name}: no width printed:\n{out}"))
                .trim()
                .parse()
                .unwrap();
            assert!(close(got, width), "{name}, global {global}: {got:e}");
        }
    }
}
