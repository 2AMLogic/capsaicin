//! Assembly: numbering, errors and the shape of the result.

use super::*;

#[test]
fn nodes_are_numbered_in_the_order_they_are_first_named() {
    let mut circuit = Circuit::new();
    circuit
        .resistor("r1", "c", "0", 1.0)
        .resistor("r2", "a", "b", 2.0)
        .resistor("r3", "b", "a", 3.0)
        .resistor("r4", "0", "0", 4.0);
    let assembly = circuit.assemble().unwrap();
    assert_eq!(assembly.node_count(), 3);
    assert_eq!(assembly.node_name(0), "c");
    assert_eq!(assembly.node_name(1), "a");
    assert_eq!(assembly.node_name(2), "b");
    assert_eq!(assembly.branch_count(), 0);
    assert_eq!(assembly.dimension(), 3);
    assert_eq!(assembly.node_unknown("c"), Some(0));
    assert_eq!(assembly.node_unknown("0"), None);
    assert_eq!(assembly.node_unknown("nowhere"), None);
    assert_eq!(assembly.unknown_name(1), "v(a)");
}

#[test]
fn branches_are_numbered_after_the_nodes_in_element_order() {
    let mut circuit = Circuit::new();
    circuit
        .inductor("l1", "a", "0", 1e-3)
        .voltage_source("v1", "a", "b", 1.0)
        .resistor("r1", "b", "0", 1.0)
        .ccvs("h1", "b", "0", "v1", 2.0)
        .cccs("f1", "b", "0", "v1", 3.0)
        .vcvs("e1", "a", "0", "b", "0", 4.0);
    let assembly = circuit.assemble().unwrap();
    // Nodes: 0 v(a), 1 v(b). Branches: 2 i(l1), 3 i(v1), 4 i(h1), 5 i(e1).
    assert_eq!(assembly.dimension(), 6);
    assert_eq!(assembly.node_count(), 2);
    assert_eq!(
        assembly.branch_unknown("l1"),
        Some(2),
        "the inductor comes first"
    );
    assert_eq!(assembly.branch_unknown("v1"), Some(3));
    assert_eq!(assembly.branch_unknown("h1"), Some(4));
    assert_eq!(assembly.branch_unknown("e1"), Some(5));
    assert_eq!(
        assembly.branch_unknown("f1"),
        None,
        "a current source has no branch"
    );
    assert_eq!(assembly.branch_unknown("r1"), None);
    assert_eq!(assembly.unknown_name(3), "i(v1)");
    assert_eq!(assembly.branches()[1].element, 1);
    assert_eq!(assembly.branches()[1].name, "v1");
}

#[test]
fn a_faulty_circuit_reports_why() {
    let mut duplicate = Circuit::new();
    duplicate
        .resistor("r1", "a", "0", 1.0)
        .resistor("r1", "b", "0", 2.0);
    assert_eq!(
        duplicate.assemble(),
        Err(BuildError::DuplicateName("r1".to_owned()))
    );

    let cases: Vec<(Circuit, BuildError)> = vec![
        {
            let mut c = Circuit::new();
            c.resistor("r1", "a", "0", 0.0);
            (c, BuildError::ZeroResistance("r1".to_owned()))
        },
        {
            let mut c = Circuit::new();
            c.resistor("r1", "a", "0", f64::NAN);
            (
                c,
                BuildError::NonFiniteValue {
                    element: "r1".to_owned(),
                    parameter: "resistance",
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.voltage_source_ac("v1", "a", "0", 1.0, Ac::new(f64::INFINITY, 0.0));
            (
                c,
                BuildError::NonFiniteValue {
                    element: "v1".to_owned(),
                    parameter: "AC magnitude",
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.capacitor("c1", "", "0", 1e-9);
            (
                c,
                BuildError::EmptyNodeName {
                    element: "c1".to_owned(),
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.push(Element::Resistor {
                name: String::new(),
                a: "a".into(),
                b: "0".into(),
                ohms: 1.0,
            });
            (c, BuildError::EmptyName)
        },
        {
            let mut c = Circuit::new();
            c.ccvs("h1", "a", "0", "v1", 2.0);
            (
                c,
                BuildError::SensingSourceMissing {
                    element: "h1".to_owned(),
                    sensing: "v1".to_owned(),
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.resistor("v1", "a", "0", 1.0)
                .cccs("f1", "a", "0", "v1", 2.0);
            (
                c,
                BuildError::SensingSourceNotVoltageSource {
                    element: "f1".to_owned(),
                    sensing: "v1".to_owned(),
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.coupling("k1", "l1", "l2", 0.5);
            (
                c,
                BuildError::InductorMissing {
                    element: "k1".to_owned(),
                    inductor: "l1".to_owned(),
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.voltage_source("l1", "a", "0", 0.0)
                .coupling("k1", "l1", "l1", 0.5);
            (
                c,
                BuildError::NotAnInductor {
                    element: "k1".to_owned(),
                    inductor: "l1".to_owned(),
                },
            )
        },
        {
            let mut c = Circuit::new();
            c.inductor("l1", "a", "0", 1e-3)
                .coupling("k1", "l1", "l1", 0.5);
            (c, BuildError::SelfCoupling("k1".to_owned()))
        },
    ];
    for (circuit, expected) in cases {
        assert_eq!(
            circuit.assemble().err(),
            Some(expected.clone()),
            "{expected}"
        );
        assert!(!expected.to_string().is_empty());
    }
}

#[test]
fn values_are_kept_next_to_the_slots_per_kind() {
    let mut circuit = Circuit::new();
    circuit
        .resistor("r1", "a", "0", 2.0)
        .resistor("r2", "b", "0", 4.0)
        .capacitor("c1", "a", "0", 1e-6)
        .inductor("l1", "a", "b", 1e-3)
        .inductor("l2", "b", "0", 4e-3)
        .coupling("k1", "l2", "l1", 0.5)
        .voltage_source_ac("v1", "a", "0", 1.0, Ac::new(2.0, 45.0))
        .current_source("i1", "0", "b", 3e-3)
        .vcvs("e1", "b", "0", "a", "0", 5.0)
        .vccs("g1", "b", "0", "a", "0", 6e-3)
        .ccvs("h1", "a", "0", "v1", 7.0)
        .cccs("f1", "b", "0", "v1", 8.0);
    let assembly = circuit.assemble().unwrap();

    assert_eq!(assembly.resistors.ohms, [2.0, 4.0]);
    assert_eq!(assembly.capacitors.farads, [1e-6]);
    assert_eq!(assembly.inductors.henries, [1e-3, 4e-3]);
    assert!((assembly.couplings.mutual_henries[0] - 0.5 * (1e-3 * 4e-3f64).sqrt()).abs() < 1e-18);
    assert_eq!(assembly.voltage_sources.dc, [1.0]);
    assert_eq!(assembly.voltage_sources.ac, [Some(Ac::new(2.0, 45.0))]);
    assert_eq!(assembly.current_sources.dc, [3e-3]);
    assert_eq!(assembly.current_sources.ac, [None]);
    assert_eq!(assembly.vcvss.gain, [5.0]);
    assert_eq!(assembly.vccss.gain, [6e-3]);
    assert_eq!(assembly.ccvss.gain, [7.0]);
    assert_eq!(assembly.cccss.gain, [8.0]);
    for len in [
        assembly.resistors.len(),
        assembly.capacitors.len(),
        assembly.inductors.len(),
        assembly.couplings.len(),
        assembly.voltage_sources.len(),
        assembly.current_sources.len(),
        assembly.vcvss.len(),
        assembly.vccss.len(),
        assembly.ccvss.len(),
        assembly.cccss.len(),
    ] {
        assert!(len >= 1);
    }
    assert!(!assembly.resistors.is_empty());
    assert_eq!(assembly.node_unknown("a"), Some(0));
    assert_eq!(assembly.node_unknown("b"), Some(1));
    assert!(assembly.pattern().nonzeros() > 0);
}

#[test]
fn a_coupling_may_name_inductors_declared_after_it() {
    let mut circuit = Circuit::new();
    circuit
        .coupling("k1", "l2", "l1", 0.5)
        .inductor("l1", "a", "0", 1e-3)
        .inductor("l2", "b", "0", 4e-3);
    let assembly = circuit.assemble().unwrap();

    assert_eq!(assembly.branch_unknown("l1"), Some(2));
    assert_eq!(assembly.branch_unknown("l2"), Some(3));
    assert_eq!(
        assembly.couplings.slots[0],
        stamp::CouplingSlots {
            ab: assembly.pattern().slot(3, 2).unwrap(),
            ba: assembly.pattern().slot(2, 3).unwrap(),
        }
    );
    assert!((assembly.couplings.mutual_henries[0] - 0.5 * (4e-3 * 1e-3f64).sqrt()).abs() < 1e-18);
}

#[test]
fn nonlinear_instances_reserve_every_terminal_pair() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 1.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("d1", ["a", "0"])
        .nonlinear("m1", ["a", "in", "0", "0"]);
    let assembly = circuit.assemble().unwrap();

    // Nodes: 0 v(in), 1 v(a). Branches: 2 i(v1). The nonlinear instances
    // add no unknown. Their entries: d1, between a and the ground, only
    // A[a][a]; m1, on a, in and the ground twice, A[a][a], A[a][in],
    // A[in][a] and A[in][in]. With the linear elements that is six entries.
    assert_eq!(assembly.node_count(), 2);
    assert_eq!(assembly.branch_count(), 1);
    assert_eq!(assembly.pattern().nonzeros(), 6);

    let nonlinear = &assembly.nonlinear;
    assert_eq!(nonlinear.len(), 2);
    assert!(!nonlinear.is_empty());
    assert_eq!(nonlinear.names, ["d1", "m1"]);
    assert_eq!(nonlinear.find("m1"), Some(1));
    assert_eq!(nonlinear.find("r1"), None);
    assert_eq!(nonlinear.terminals(0), &[1, NO_SLOT]);
    assert_eq!(nonlinear.terminals(1), &[1, 0, NO_SLOT, NO_SLOT]);
    assert_eq!(
        nonlinear.slot(0, 0, 0),
        assembly.pattern().slot(1, 1).unwrap()
    );
    assert_eq!(
        (
            nonlinear.slot(0, 0, 1),
            nonlinear.slot(0, 1, 0),
            nonlinear.slot(0, 1, 1)
        ),
        (NO_SLOT, NO_SLOT, NO_SLOT)
    );
    assert_eq!(
        nonlinear.slot(1, 0, 0),
        assembly.pattern().slot(1, 1).unwrap()
    );
    assert_eq!(
        nonlinear.slot(1, 0, 1),
        assembly.pattern().slot(1, 0).unwrap()
    );
    assert_eq!(
        nonlinear.slot(1, 1, 0),
        assembly.pattern().slot(0, 1).unwrap()
    );
    assert_eq!(
        nonlinear.slot(1, 1, 1),
        assembly.pattern().slot(0, 0).unwrap()
    );
    assert_eq!(nonlinear.slot(1, 2, 3), NO_SLOT);

    // A nonlinear instance writes no stamp of its own: after the DC stamps,
    // A[a][a] holds the resistor's conductance alone.
    let mut m = assembly.matrix::<f64>();
    assembly.stamp_dc(&mut m);
    assert_eq!(m.get(1, 1), 1e-3);
    assert_eq!(m.get(1, 0), -1e-3);
}

#[test]
fn a_faulty_nonlinear_instance_reports_why() {
    let mut one_terminal = Circuit::new();
    one_terminal.nonlinear("d1", ["a"]);
    assert_eq!(
        one_terminal.assemble(),
        Err(BuildError::NonlinearTerminals("d1".to_owned()))
    );

    let mut unnamed = Circuit::new();
    unnamed.nonlinear("", ["a", "0"]);
    assert_eq!(unnamed.assemble(), Err(BuildError::EmptyName));

    let mut empty_node = Circuit::new();
    empty_node.nonlinear("d1", ["a", ""]);
    assert_eq!(
        empty_node.assemble(),
        Err(BuildError::EmptyNodeName {
            element: "d1".to_owned()
        })
    );

    let mut duplicate = Circuit::new();
    duplicate
        .resistor("d1", "a", "0", 1.0)
        .nonlinear("d1", ["a", "0"]);
    assert_eq!(
        duplicate.assemble(),
        Err(BuildError::DuplicateName("d1".to_owned()))
    );
}
