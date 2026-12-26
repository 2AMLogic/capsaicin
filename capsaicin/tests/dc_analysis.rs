//! Deck-level DC semantics and errors that cannot be checked by comparing
//! two successful raw files.

use capsaicin::dc::{run, DcError, DcResult};
use capsaicin::mna::{BuildError, Circuit};
use capsaicin::newton::{LinearSolver, SparseSolver};
use capsaicin_netlist::parse_str;

fn solve(cards: &str) -> Result<Vec<DcResult>, DcError> {
    run(&parse_str(&format!("test\n{cards}\n.end\n")).unwrap())
}

#[test]
fn analyses_share_the_deck_but_not_the_swept_bias() {
    let results = solve("V1 a 0 9\nI1 0 b 3m\nR1 b 0 1k\n.dc I1 0 1m 0.5m V1 2 1 -1\n.op").unwrap();
    assert_eq!(results.len(), 2);
    let sweep = &results[0];
    assert_eq!(
        sweep.signal("i(i-sweep)").unwrap(),
        [0.0, 0.0005, 0.001, 0.0, 0.0005, 0.001]
    );
    assert_eq!(sweep.signal("v(a)").unwrap(), [2., 2., 2., 1., 1., 1.]);
    assert_eq!(sweep.signal("v(b)").unwrap(), [0., 0.5, 1., 0., 0.5, 1.]);
    assert_eq!(results[1].signal("v(a)").unwrap(), [9.]);
    assert_eq!(results[1].signal("v(b)").unwrap(), [3.]);
}

#[test]
fn each_point_starts_at_the_previous_solution() {
    // Only one update allowed. Each step fits vntol, but a cold start
    // would exceed it by the second nonzero point.
    let results =
        solve("V1 a 0 0\n.param tol=1m\n.options itl1=1 vntol={tol}\n.dc V1 0 5m 0.75m").unwrap();
    let plot = &results[0];
    assert_eq!(plot.sweeps[0].values.len(), 7);
    assert_eq!(plot.signal("v(a)").unwrap(), plot.sweeps[0].values);
    let cold = solve("V1 a 0 5m\n.options itl1=1 vntol=1m\n.op");
    assert!(matches!(
        cold,
        Err(DcError::Iteration(
            capsaicin::newton::Reason::IterationLimit
        ))
    ));
}

#[test]
fn save_is_a_union_and_all_overrides_it() {
    let deck = "V1 in 0 1\nR1 in mid 1k\nL1 mid 0 1m\n.op\n.save v(mid) i(l1) v(0)\n.save v(mid) v(v1#branch) i(v1)";
    let results = solve(deck).unwrap();
    let op = &results[0];
    assert_eq!(op.vectors.len(), 3);
    assert!(op.signal("v(in)").is_none());
    assert_eq!(op.signal("v(mid)").unwrap(), [0.]);
    assert_eq!(op.signal("i(l1)").unwrap(), [1e-3]);
    assert_eq!(op.signal("i(v1)").unwrap(), [-1e-3]);
    let all = solve(&format!("{deck}\n.save all")).unwrap();
    assert_eq!(all[0].vectors.len(), 4);
    assert_eq!(all[0].signal("v(in)").unwrap(), [1.]);
    assert!(matches!(
        solve("R1 a 0 1k\n.op\n.save v(0) i(r1) v(missing)"),
        Err(DcError::NoData)
    ));
}

#[test]
fn hierarchical_names_and_top_level_parameters() {
    let results = solve(".param stop={twice} twice=2\n.subckt load a\nVx a b 1\nR1 b 0 1k\n.ends\nX1 in load\nVin in 0 0\n.dc Vin 0 {stop} {stop/2}\n.save v(x1.b) i(v.x1.vx)").unwrap();
    assert_eq!(results[0].signal("v(x1.b)").unwrap(), [-1., 0., 1.]);
    assert_eq!(results[0].signal("i(v.x1.vx)").unwrap(), [-1e-3, 0., 1e-3]);
}

#[test]
fn printing_card_values_preserves_the_decimal_grid() {
    let deck = parse_str("test\nV1 in 0 3000.1\n.dc V1 3000.1 3000.4 0.3\n.op\n.end\n").unwrap();
    let original = run(&deck).unwrap();
    let printed = parse_str(&deck.to_string()).unwrap();
    assert_eq!(run(&printed).unwrap(), original);
    assert_eq!(original[0].signal("v(v-sweep)").unwrap().len(), 1);
}

#[test]
fn unsupported_cards_and_element_parameters_name_the_problem() {
    for (card, name) in [
        (".option rshunt=1g", "rshunt"),
        (".options klu", "klu"),
        (".opt reltol=-1", "reltol"),
        (".option itl1=1.5", "itl1"),
        (".temp 90", ".temp"),
        (".ic v(a)=1", ".ic"),
        (".nodeset v(a)=2", ".nodeset"),
        (".ac lin 3 1 2", ".ac"),
        (".tran 1n 10n", ".tran"),
        ("Rload a 0 1k m=2", "rload"),
        (".subckt s a\nCload a 0 1n m=2\n.ends\nX1 a s", "x1.cload"),
        ("Vwave b 0 PULSE(1 2 -1n)", "vwave"),
    ] {
        let err = solve(&format!("V1 a 0 1\n{card}\n.op")).unwrap_err();
        assert!(err.to_string().contains(name), "{err}");
    }
}

#[test]
fn invalid_sweeps_are_refused() {
    for card in [
        "v1 0 1 -0.3",
        "v1 1 0 0.3",
        "v1 0 1 0",
        "v1 1 2 1e-30",
        "v1 0 1 1 v1 0 1 1",
        "r1 0 1 1",
        "v2 0 1 1",
        "v1 0 1 1 i1 0 1 1 i2 0 1 1",
        "v1 0 10000 1 i1 0 10000 1",
    ] {
        let err = solve(&format!(
            "V1 a 0 1\nR1 a 0 1k\nI1 a 0 0\nI2 a 0 0\n.dc {card}"
        ))
        .unwrap_err();
        assert!(matches!(err, DcError::InvalidSweep { .. }), "{card}: {err}");
    }
}

#[test]
fn structural_and_numeric_singularities_name_the_unknown() {
    for (deck, names) in [
        ("V1 in 0 1\nC1 in floating 1n", &["v(floating)"][..]),
        ("R1 a b 1k", &["v(a)", "v(b)"]),
        ("R1 a b 1k\nR2 b c 3k\nR3 c a 7k", &["v(a)", "v(b)", "v(c)"]),
        // The pattern has full rank, but the conductances cancel. The
        // solver must translate its permuted column back to the right node.
        ("V1 in 0 1\nR1 x 0 1k\nR2 x 0 -1k", &["v(x)"]),
        ("V1 a 0 1\nV2 a 0 2", &["i(v1)", "i(v2)"]),
    ] {
        let err = solve(&format!("{deck}\n.op")).unwrap_err();
        let DcError::Singular { unknown } = err else {
            panic!("{err}")
        };
        assert!(names.contains(&unknown.as_str()), "{deck}: {unknown}");
    }
}

#[test]
fn a_saved_node_does_not_duplicate_the_sweep_scale() {
    let deck = "V1 in 0 0\nR1 in v-sweep 1k\nR2 v-sweep 0 1k\n.dc V1 0 2 1\n.op";
    for save in ["", "\n.save v(v-sweep) v(in)"] {
        let plots = solve(&format!("{deck}{save}")).unwrap();
        let names: Vec<_> = plots[0].vectors.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names.iter().filter(|&&n| n == "v(v-sweep)").count(), 1);
        assert_eq!(plots[0].signal("v(v-sweep)").unwrap(), [0., 1., 2.]);
        // Outside a sweep the name is an ordinary node.
        assert_eq!(plots[1].signal("v(v-sweep)").unwrap(), [0.]);
    }
    assert_eq!(
        solve(&format!("{deck}\n.save v(v-sweep)")),
        Err(DcError::NoData)
    );

    let deck = "I1 0 in 0\nR1 in i-sweep 1k\nR2 i-sweep 0 1k\n.dc I1 0 2m 1m";
    let plots = solve(&format!("{deck}\n.save v(i-sweep) v(in)")).unwrap();
    let names: Vec<_> = plots[0].vectors.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["i(i-sweep)", "v(in)"]);
    assert_eq!(
        solve(&format!("{deck}\n.save v(i-sweep)")),
        Err(DcError::NoData)
    );
}

#[test]
fn a_colliding_device_name_is_rejected_in_either_card_order() {
    // A hierarchical device receives its type prefix in the oracle name.
    // The parser's internal names alone are distinct.
    for (kind, terminals, analysis) in [
        ('v', "p 0 1", ".dc v.x1.vdev 0 1 1"),
        ('i', "p 0 1m", ".dc i.x1.idev 0 1m 1m"),
        ('l', "p 0 1m", ".op"),
        ('e', "p 0 0 0 1", ".op"),
        ('h', "p 0 vsense 1", ".op"),
        ('r', "p 0 1k", ".op"),
        ('c', "p 0 1n", ".op"),
        ('g', "p 0 0 0 1m", ".op"),
        ('f', "p 0 vsense 1", ".op"),
        ('k', "la lb 0.5", ".op"),
    ] {
        let bare = format!("{kind}dev");
        let public = format!("{kind}.x1.{bare}");
        let local = format!("{bare} {terminals}");
        let top = format!("{public} {}", terminals.replace("p ", "a "));
        let subckt = format!(
            ".subckt s p\nVsense sense 0 0\nLa ia 0 1m\nLb ib 0 1m\n{local}\n.ends\nX1 b s"
        );
        // Bias, sensing and coupling references are otherwise valid.
        let support = "Vsense sense 0 0\nLa ia 0 1m\nLb ib 0 1m\nRa a 0 1k\nRb b 0 1k";
        for cards in [format!("{top}\n{subckt}"), format!("{subckt}\n{top}")] {
            let error = solve(&format!("{support}\n{cards}\n{analysis}")).unwrap_err();
            assert_eq!(
                error,
                DcError::Build(BuildError::DuplicateName(public.clone()))
            );
        }
    }
}

#[test]
fn a_dotted_hierarchical_source_has_one_public_name() {
    let deck = ".subckt s p\nVlocal.part p 0 3\n.ends\nX1 b s\nRb b 0 1k";
    for source in ["v.x1.vlocal.part", "x1.vlocal.part"] {
        let plots = solve(&format!("{deck}\n.dc {source} 0 1 1")).unwrap();
        assert_eq!(plots[0].signal("v(b)").unwrap(), [0., 1.]);
        assert_eq!(plots[0].signal("i(v.x1.vlocal.part)").unwrap(), [0., -1e-3]);
    }
}

#[test]
fn filtering_the_last_circuit_vector_is_not_an_empty_circuit() {
    let deck = "I1 0 i-sweep 1\nR1 i-sweep 0 1k\n.dc I1 0 2 1";
    for save in ["", "\n.save all", "\n.save v(i-sweep)"] {
        assert_eq!(solve(&format!("{deck}{save}")), Err(DcError::NoData));
    }

    for save in ["", "\n.save all"] {
        let plots = solve(&format!("I1 0 0 1\n.dc I1 0 2 1{save}")).unwrap();
        assert_eq!(plots[0].vectors.len(), 1);
        assert_eq!(plots[0].signal("i(i-sweep)").unwrap(), [0., 1., 2.]);
    }
}

#[test]
fn sensing_a_floating_part_does_not_ground_it() {
    const ISLAND: &str = "R1 a b 1k\nR2 b c 3k\nR3 c a 7k";
    for sensor in [
        "E1 out 0 a 0 1",
        "G1 out 0 a 0 1m\nRo out 0 1k",
        // Current reaches the island, but no voltage refers it to ground.
        "V1 x 0 1\nRx x 0 1k\nG1 a 0 x 0 1m\nE1 out 0 a 0 1",
        // Two sources that say the same thing are one equation.
        "G1 a 0 y 0 1m\nVy y 0 1\nE1 o 0 a 0 2\nE2 p o a 0 3\nRp p o 1k",
    ] {
        let err = solve(&format!("{ISLAND}\n{sensor}\n.op")).unwrap_err();
        assert!(matches!(err, DcError::Singular { .. }), "{sensor}: {err}");
    }
}

#[test]
fn coupled_controlled_sources_do_not_ground_a_floating_part() {
    // The island can shift by d if out shifts by -gm R d, whatever the values.
    let island = "R1 a b 1k\nR2 b c 1k\nR3 c a 2k\nGdrive a 0 b c 1m\nGsense out 0 a 0 1m";
    for load in ["1k", "3k"] {
        let err = solve(&format!("{island}\nRout out 0 {load}\n.op")).unwrap_err();
        assert!(matches!(err, DcError::Singular { .. }), "{load}: {err}");
    }
}

#[test]
fn reciprocal_conductances_preserve_singular_feedback() {
    // out = 6 * mid, so (mid - out) / 5 + mid vanishes identically.
    // With no injection the voltage is undetermined. With 1 A it is impossible.
    let feedback = "R1 out mid 5\nR2 mid 0 1\nE1 out 0 mid 0 6";
    for source in ["", "\nI1 0 mid 1"] {
        let err = solve(&format!("{feedback}{source}\n.op")).unwrap_err();
        let DcError::Singular { unknown } = err else {
            panic!("{err}");
        };
        assert!(["v(mid)", "v(out)", "i(e1)"].contains(&unknown.as_str()));
    }
}

#[test]
fn a_badly_scaled_cascade_solves_in_either_card_order() {
    let mut cards = [
        "E1 out 0 n1 0 1000",
        "E2 n1 0 n2 0 1000",
        "E3 n2 0 n3 0 1000",
        "E4 n3 0 n4 0 1000",
        "E5 n4 0 n5 0 1000",
        "E6 n5 0 in 0 1",
    ];
    for _ in 0..2 {
        let plots = solve(&format!("V1 in 0 1f\n{}\n.op", cards.join("\n"))).unwrap();
        let out = plots[0].signal("v(out)").unwrap()[0];
        assert!((out - 1.0).abs() < 1e-12, "{out}");
        cards.reverse();
    }
}

#[test]
fn a_vcvs_can_supply_the_dc_reference_in_combination() {
    // Only the E equation refers a to ground: out = 2 a and out = a + 1.
    let plots = solve("V1 out a 1\nE1 out 0 a 0 2\n.op").unwrap();
    assert_eq!(plots[0].signal("v(a)").unwrap(), [1.0]);
    assert_eq!(plots[0].signal("v(out)").unwrap(), [2.0]);
}

#[test]
fn a_control_voltage_can_supply_the_dc_reference() {
    let plots = solve("I1 0 a 1m\nG1 a 0 a 0 1m\n.op").unwrap();
    assert_eq!(plots[0].signal("v(a)").unwrap(), [1.0]);
}

#[test]
fn sparse_adapter_updates_factors_and_recovers_after_a_singular_matrix() {
    let assembly = Circuit::new()
        .resistor("r", "a", "0", 1.0)
        .assemble()
        .unwrap();
    let mut matrix = assembly.matrix();
    let mut solver = SparseSolver::new(assembly.pattern()).unwrap();
    let mut out = [0.0];
    for g in [1., 2., 0., 2., 4.] {
        matrix.values_mut()[0] = g;
        let result = solver.solve(&matrix, &[2.], &mut out);
        if g == 0. {
            assert_eq!(result.unwrap_err().unknown, 0);
        } else {
            result.unwrap();
            assert_eq!(out[0], 2. / g);
        }
    }
}
