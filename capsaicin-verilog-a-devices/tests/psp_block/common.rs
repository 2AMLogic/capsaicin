//! What the two comparisons of the generated PSP block share: the oracle's
//! conventions, and the layout of a device's terminals. `tools/oracle/psp-device`
//! copies it beside them.

use capsaicin::newton::Block;
use capsaicin_verilog_a::graph::Simparam;
use capsaicin_verilog_a_devices::Constants;
use psp_device::psp103va::{PSP103VAInstance, PSP103VA};

/// The oracle's `gmin`, in siemens, which its deck leaves at the default.
pub const GMIN: f64 = 1e-12;

/// The `$vt` constants of the oracle's compiled model.
pub const CONSTANTS: Constants = Constants::CODATA_2014;

/// The block of `instances` with the oracle's constants, carrying `gmin` as
/// its simulation parameter when `simparams` is true.
pub fn block(instances: &[PSP103VAInstance], simparams: bool) -> PSP103VA {
    let mut block = PSP103VA::from_instances(instances).unwrap();
    block.constants = CONSTANTS;
    if simparams {
        block.simparams = vec![Simparam {
            name: "gmin".to_owned(),
            value: GMIN,
        }];
    }
    block
}

/// For each terminal of a lane of one `instance`, the least terminal of the
/// group the instance's shorts join it to.
pub fn groups(instance: &PSP103VAInstance) -> Vec<usize> {
    let block = block(std::slice::from_ref(instance), false);
    let terminals = block.terminals();
    assert_eq!(block.ports(), 4);
    let mut parent: Vec<usize> = (0..terminals).collect();
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }
    for &(a, b) in block.shorts(0) {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra < rb {
            parent[rb] = ra;
        } else {
            parent[ra] = rb;
        }
    }
    (0..terminals).map(|t| root(&mut parent, t)).collect()
}

/// The circuit node of each terminal of `instance` bound to `ports`, in the
/// block's order: the four ports as the deck names them, then, for each
/// group of internal terminals a short joins, a node of its own named for
/// the instance. The layout is read from the block, so the test does not
/// depend on the terminal order the emitter chooses.
pub fn nodes(instance: &PSP103VAInstance, name: &str, ports: [&str; 4]) -> Vec<String> {
    let groups = groups(instance);
    let terminals = groups.len();
    let mut nodes = vec![String::new(); terminals];
    nodes[..4]
        .iter_mut()
        .zip(ports)
        .for_each(|(node, port)| *node = port.to_owned());
    for terminal in 4..terminals {
        let group = groups[terminal];
        if nodes[group].is_empty() {
            nodes[group] = format!("{name}.{}", PSP103VA::TERMINAL_NAMES[group]);
        }
        nodes[terminal] = nodes[group].clone();
    }
    nodes
}
