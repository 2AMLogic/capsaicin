//! Rebuild the ASCII raw files with `capsaicin/tests/dc_decks/update_expected.sh`
//! (pinned ngspice-47). Keep the sweep order even where the axis restarts.

use capsaicin::dc;
use capsaicin_diff::compare::{compare, CompareOptions, Comparison, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};
use std::path::Path;

// Volts or amperes. Both solves use the same grid and differ by round-off.
const TOL: Tolerance = Tolerance::new(1e-14, 1e-10);

fn plots(name: &str) -> (Plot, Plot) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("tests/dc_decks");
    let path = if name == "rc-divider-op" {
        root.join("../corpus/decks/generic/rc-divider-op.spice")
    } else {
        dir.join(format!("{name}.sp"))
    };
    let text = std::fs::read_to_string(path).unwrap();
    let deck = capsaicin_netlist::parse_str(&text).unwrap();
    let mut results = dc::run(&deck).unwrap();
    assert_eq!(results.len(), 1);
    let result = results.pop().unwrap();
    let n_points = result.vectors[0].values.len();
    let (variables, columns) = result
        .vectors
        .into_iter()
        .map(|v| {
            assert_eq!(v.values.len(), n_points);
            (
                Variable {
                    name: v.name,
                    kind: String::new(),
                    extra: vec![],
                },
                v.values,
            )
        })
        .unzip();
    let actual = Plot {
        title: deck.title,
        date: None,
        command: None,
        plot_name: None,
        flags: vec!["real".to_owned()],
        n_points,
        variables,
        data: Data::Real(columns),
    };
    let oracle = raw::read_file(dir.join(format!("{name}.raw"))).unwrap();
    (oracle, actual)
}

fn comparison(oracle: &Plot, actual: &Plot) -> Comparison {
    let options = CompareOptions {
        default: TOL,
        ..CompareOptions::default()
    };
    compare(oracle, actual, &options).unwrap()
}

// The interpolating comparison alone can pass a truncated or reversed
// sweep. Check every coordinate and value in the order the oracle wrote it.
// In nested.sp, v(bias) also measures the outer current through 1 kOhm.
fn check_rows(name: &str, oracle: &Plot, actual: &Plot) {
    assert_eq!(actual.n_points, oracle.n_points, "{name} point count");
    assert_eq!(
        actual.variables.len(),
        oracle.variables.len(),
        "{name} vector count"
    );
    for var in &oracle.variables {
        let reference = oracle.signal(&var.name).unwrap();
        let signal = actual
            .signal(&var.name)
            .unwrap_or_else(|| panic!("{name} missing {}", var.name));
        for k in 0..oracle.n_points {
            let expected = reference.get(k).re;
            let got = signal.get(k).re;
            assert!(
                (got - expected).abs() <= TOL.atol + TOL.rtol * expected.abs(),
                "{name} {}[{k}] got {got}, expected {expected}",
                var.name
            );
        }
    }
}

#[test]
fn operating_points_and_sweeps_match_ngspice() {
    for name in [
        "rc-divider-op",
        "linear-op",
        "waveforms-op",
        "voltage",
        "current",
        "nested",
        "endpoint",
        "endpoint-ascending",
        "endpoint-descending",
        "decimal-endpoint-one",
        "decimal-endpoint-two",
        "decimal-endpoint-scaled",
        "decimal-endpoint-expression",
        "decimal-op",
        "empty-current-sweep",
        "parallel-op",
        "ground-alias",
        "hierarchical-sweep",
        "scale-name",
        "scale-current",
    ] {
        if name == "rc-divider-op"
            && !Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../.git")
                .exists()
        {
            continue; // The corpus is outside the packaged crate.
        }
        check_deck(name);
    }
}

fn check_deck(name: &str) -> Plot {
    let (oracle, actual) = plots(name);
    check_rows(name, &oracle, &actual);
    if name != "nested" {
        let diff = comparison(&oracle, &actual);
        assert!(diff.passed(), "{name}: {diff:#?}");
    }
    actual
}

#[test]
fn global_supply_takes_precedence_over_formal_port() {
    check_deck("global-port");
}

#[test]
fn substituted_expressions_match_numeric_cards() {
    let literal = check_deck("literal-step");
    for name in ["computed-step", "parameter-step"] {
        assert_eq!(check_deck(name).scale(), literal.scale(), "{name}");
    }
    check_deck("computed-bias");
}

#[test]
fn controlled_sources_and_couplings_use_spice_device_names() {
    for name in ["hierarchical-f", "hierarchical-h", "hierarchical-k"] {
        check_deck(name);
    }
}

#[test]
fn saved_branch_names_select_the_node_when_present() {
    for name in ["branch-node", "branch-collision"] {
        check_deck(name);
    }
}

#[test]
fn reversing_a_branch_current_fails_the_comparison() {
    let (oracle, mut actual) = plots("linear-op");
    let index = actual.index_of("i(vin)").unwrap();
    let Data::Real(columns) = &mut actual.data else {
        unreachable!()
    };
    columns[index][0] *= -1.0;
    let diff = comparison(&oracle, &actual);
    assert!(!diff.passed());
    assert_eq!(diff.failed().next().unwrap().name, "i(vin)");
}
