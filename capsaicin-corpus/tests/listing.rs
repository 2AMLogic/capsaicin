use capsaicin_corpus::listing::{parse_expanded_listing, Counts};

const SAMPLE: &str = "\
******
** ngspice-47 : Circuit level simulation program

Batch mode

Circuit: * fixture
	* fixture

 20274 : vdd vdd 0 1.8
 20275 : vin in 0 dc 0.9
 1 : r1 a b 1k
 2 : c1 a 0 1n
 3 : l1 b 0 1u
 4 : d1 a 0 dmod
 5 : q1 c b 0 qmod
 6 : q2 c b e s qmod
 7 : m1 d g 0 0 mmod l=0.15 w=1
 8 : m2 d g s b mmod l=0.15 w=1
 9 : xnotexpanded d g 0 submod
 11 : .model mmod nmos level=54
 12 : e1 out 0 in 0 2
 13 : e2 out2 0 vol='2*v(in)'
 14 : g1 out 0 in 0 1m
 15 : f1 out 0 vname 2
 16 : h1 out 0 vname 2
 17 : k1 l1 l2 0.9
 18 : s1 a b nc nc0 smod
 19 : w1 a b vname wmod
 20 : t1 n1 n2 n3 n4 z0=50 td=1n
 21 : j1 d g s jmod
 22 : z1 d g s zmod
 23 : .dc vin 0 1.8 0.01
 24 : .end
ngspice-47 done
";

#[test]
fn element_cards_are_counted_except_models_and_directives() {
    let counts = parse_expanded_listing(SAMPLE);
    // 22 element cards: vdd vin r1 c1 l1 d1 q1 q2 m1 m2 xnotexpanded e1 e2 g1 f1 h1
    // k1 s1 w1 t1 j1 z1. .model, .dc and .end are not devices.
    assert_eq!(counts.devices, 22);
}

#[test]
fn nodes_exclude_ground_and_are_deduplicated_across_elements() {
    let counts = parse_expanded_listing(SAMPLE);
    // vdd in a b c e d g s out out2 n1 n2 n3 n4 nc nc0. Not 0; controlling
    // nodes and source names count where they are nodes (e1/g1: in; f1/h1/w1:
    // vname is a source, not a node); k1 has none.
    let expected: Vec<&str> = "vdd in a b c e d g s out out2 n1 n2 n3 n4 nc nc0"
        .split_whitespace()
        .collect();
    let mut got = counts.nodes_list.clone();
    got.sort();
    let mut want = expected.clone();
    want.sort();
    assert_eq!(got, want);
    assert_eq!(counts.nodes, got.len());
}

#[test]
fn continuation_lines_are_joined_before_parsing() {
    let text = "\
Circuit: * fixture
 1 : m1 d g s b mmod l=0.15
 + w=1
 + nf=2
 2 : .end
";
    assert_eq!(
        parse_expanded_listing(text),
        Counts {
            devices: 1,
            nodes: 4,
            nodes_list: vec!["d".into(), "g".into(), "s".into(), "b".into()],
        }
    );
}

#[test]
fn blank_input_has_no_counts() {
    assert_eq!(parse_expanded_listing("").devices, 0);
}
