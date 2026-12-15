//! End-to-end tests of the `capsaicin-diff` command.

mod common;

use std::process::{Command, Output};

use common::{fixture_path, perturbed, SINGLE_PLOT_FIXTURES};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_capsaicin-diff"))
        .args(args)
        .output()
        .expect("run capsaicin-diff")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("utf-8 stdout")
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("utf-8 stderr")
}

fn fixture_arg(name: &str) -> String {
    fixture_path(name).to_str().unwrap().to_string()
}

#[test]
fn exits_zero_when_a_run_compares_with_itself() {
    for (name, _, _) in SINGLE_PLOT_FIXTURES {
        let f = fixture_arg(name);
        let out = run(&[&f, &f]);
        assert_eq!(out.status.code(), Some(0), "{name}: {}", stdout(&out));
        let text = stdout(&out);
        assert!(text.contains("PASS"), "{name}: {text}");
        assert!(
            text.contains("verdict"),
            "{name} lists the verdict column: {text}"
        );
        assert!(stderr(&out).is_empty(), "{name}: {}", stderr(&out));
    }
}

#[test]
fn exits_one_and_names_the_signal_on_a_perturbed_copy() {
    let reference = fixture_arg("tran.raw");
    let actual = perturbed("tran.raw", 2, 40, 1.0e-2)
        .to_str()
        .unwrap()
        .to_string();
    let out = run(&[&reference, &actual]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    assert!(text.contains("FAIL"), "{text}");
    assert!(
        text.contains("v(out)"),
        "the failing signal is named: {text}"
    );
    assert!(text.contains("max_abs"), "{text}");
    assert!(
        text.contains("at time="),
        "the worst sample is located: {text}"
    );
    assert!(!stderr(&out).contains("panicked"), "{}", stderr(&out));
}

#[test]
fn quiet_prints_the_failing_signals_only() {
    let reference = fixture_arg("tran.raw");
    let actual = perturbed("tran.raw", 2, 40, 1.0e-2)
        .to_str()
        .unwrap()
        .to_string();
    let out = run(&["--quiet", &reference, &actual]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    assert!(text.contains("v(out)") && text.contains("FAIL"), "{text}");
    assert!(!text.contains("v(in)"), "{text}");
    let out = run(&["--quiet", &reference, &reference]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "PASS\n");
}

#[test]
fn per_signal_tolerance_option_flips_the_verdict() {
    let reference = fixture_arg("tran.raw");
    let actual = perturbed("tran.raw", 2, 40, 1.0e-2)
        .to_str()
        .unwrap()
        .to_string();
    let out = run(&[&reference, &actual, "--tol", "v(out)=1,1"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    let out = run(&[&reference, &actual, "--tol", "v(in)=1,1"]);
    assert_eq!(out.status.code(), Some(1));
    let out = run(&[&reference, &actual, "--rtol", "1"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
}

#[test]
fn signals_option_restricts_the_comparison() {
    let reference = fixture_arg("tran.raw");
    let actual = perturbed("tran.raw", 2, 40, 1.0e-2)
        .to_str()
        .unwrap()
        .to_string();
    let out = run(&[&reference, &actual, "--signals", "v(in),i(v1)"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    let out = run(&[&reference, &actual, "--signals", "v(out)"]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn exits_two_on_a_missing_or_malformed_file() {
    let reference = fixture_arg("tran.raw");
    let out = run(&[&reference, "/nonexistent/dir/out.raw"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("nonexistent"), "{}", stderr(&out));
    let not_raw = fixture_path("decks/tran.cir");
    let out = run(&[&reference, not_raw.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(!stderr(&out).is_empty());
}

#[test]
fn exits_two_on_a_usage_error() {
    for args in [
        vec![],
        vec!["only-one-file.raw"],
        vec!["a.raw", "b.raw", "c.raw"],
        vec!["a.raw", "b.raw", "--no-such-option"],
        vec!["a.raw", "b.raw", "--rtol"],
        vec!["a.raw", "b.raw", "--rtol", "abc"],
        vec!["a.raw", "b.raw", "--tol", "v(out)=1"],
        vec!["a.raw", "b.raw", "--tol", "v(out)=x,y"],
        vec!["a.raw", "b.raw", "--xscale", "sqrt"],
        vec!["a.raw", "b.raw", "--plot", "-1"],
    ] {
        let out = run(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stdout(&out));
        assert!(stderr(&out).contains("usage"), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn multi_plot_file_needs_the_plot_option() {
    let f = fixture_arg("multi.raw");
    let out = run(&[&f, &f]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("2 plots"), "{}", stderr(&out));
    let out = run(&[&f, &f, "--plot", "1"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert!(stdout(&out).contains("Transient Analysis"));
}

#[test]
fn list_prints_the_plots_and_signals() {
    let out = run(&["--list", &fixture_arg("multi_ascii.raw")]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("AC Analysis"), "{text}");
    assert!(text.contains("Transient Analysis"), "{text}");
    assert!(text.contains("i(@d1[id])"), "{text}");
    assert!(text.contains("68 points"), "{text}");
    let out = run(&["--list", &fixture_arg("ac.raw")]);
    let text = stdout(&out);
    assert!(text.contains("complex"), "{text}");
    assert!(text.contains("5 points"), "{text}");
    assert!(
        text.contains("ngspice-"),
        "the header's command line is shown: {text}"
    );
}

#[test]
fn log_axis_option_compares_the_ac_fixture() {
    let f = fixture_arg("ac.raw");
    let out = run(&[&f, &f, "--xscale", "log"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    let text = stdout(&out);
    assert!(text.contains("x = frequency"), "{text}");
    assert!(text.contains("log"), "{text}");
}

#[test]
fn help_describes_the_options() {
    let out = run(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    let text = stdout(&out);
    for option in [
        "--atol",
        "--rtol",
        "--tol",
        "--signals",
        "--x",
        "--xscale",
        "--plot",
        "--quiet",
        "--list",
    ] {
        assert!(text.contains(option), "--help lacks {option}: {text}");
    }
    assert!(
        text.contains("Exit status"),
        "--help documents the exit codes: {text}"
    );
}

#[test]
fn tolerance_pair_passes_at_the_loose_reltol_and_fails_below_it() {
    let tight = fixture_arg("diode_dc_reltol_1e-9.raw");
    let loose = fixture_arg("diode_dc.raw");
    let out = run(&[&tight, &loose, "--atol", "1e-12", "--rtol", "1e-3"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    let out = run(&[&tight, &loose, "--atol", "1e-12", "--rtol", "1e-4"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(stdout(&out).contains("v(out)"));
}
