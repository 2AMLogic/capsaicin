//! Reader tests against committed ngspice-47 output.

mod common;

use std::f64::consts::PI;

use capsaicin_diff::raw::{self, RawError};
use capsaicin_diff::Complex;
use common::{fixture, plot, values, SINGLE_PLOT_FIXTURES};

const TAU_RC: f64 = 2.0 * PI * 1.0e-6;

#[test]
fn reads_binary_operating_point() {
    let p = plot("op.raw");
    assert_eq!(p.title, "* resistor divider, operating point");
    assert_eq!(p.plot_name.as_deref(), Some("Operating Point"));
    assert_eq!(p.flags, ["real"]);
    assert!(!p.is_complex());
    assert_eq!(p.n_points, 1);
    assert!(p.date.is_some(), "date header");
    assert!(
        p.command.as_deref().unwrap().starts_with("ngspice-"),
        "command header carries the version: {:?}",
        p.command
    );
    let names: Vec<_> = p.variables.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["v(in)", "v(out)", "i(v1)"]);
    assert_eq!(p.variables[2].kind, "current");
    assert_eq!(values(&p, "v(in)")[0], Complex::new(5.0, 0.0));
    assert_eq!(values(&p, "v(out)")[0], Complex::new(2.5, 0.0));
    assert_eq!(values(&p, "i(v1)")[0], Complex::new(-2.5e-3, 0.0));
    assert_eq!(p.scale().get(0), Complex::new(5.0, 0.0));
}

#[test]
fn reads_binary_dc_sweep() {
    let p = plot("dc.raw");
    assert_eq!(p.plot_name.as_deref(), Some("DC transfer characteristic"));
    assert_eq!(p.n_points, 6);
    assert_eq!(p.variables[0].name, "v(v-sweep)");
    let sweep = values(&p, "v(v-sweep)");
    let out = values(&p, "v(out)");
    let current = values(&p, "i(v1)");
    for i in 0..6 {
        assert_eq!(sweep[i].re, i as f64);
        assert_eq!(out[i].re, i as f64 / 2.0, "divider at sweep {}", i);
        assert!((current[i].re + out[i].re / 1.0e3).abs() < 1e-18);
    }
    assert_eq!(p.index_of("v(out)"), Some(2));
    assert_eq!(p.index_of("v(nothing)"), None);
    assert_eq!(p.signal_at(2).get(3), Complex::new(1.5, 0.0));
}

#[test]
fn reads_binary_transient() {
    let p = plot("tran.raw");
    assert_eq!(p.plot_name.as_deref(), Some("Transient Analysis"));
    assert_eq!(p.variables[0].name, "time");
    assert_eq!(p.n_points, 85);
    let t = values(&p, "time");
    assert_eq!(t[0].re, 0.0);
    assert!((t[84].re - 1.0e-5).abs() < 1e-18);
    assert!(t.windows(2).all(|w| w[0].re < w[1].re), "time increases");
    let vin: Vec<f64> = p.signal("v(in)").unwrap().as_real().unwrap().to_vec();
    assert_eq!(vin.iter().cloned().fold(f64::MIN, f64::max), 1.0);
}

#[test]
fn reads_binary_ac_analysis() {
    let p = plot("ac.raw");
    assert_eq!(p.plot_name.as_deref(), Some("AC Analysis"));
    assert_eq!(p.flags, ["complex"]);
    assert!(p.is_complex());
    assert_eq!(p.n_points, 5);
    assert_eq!(p.variables[0].name, "frequency");
    assert_eq!(p.variables[0].kind, "frequency");
    assert_eq!(p.variables[0].extra, ["grid=3"], "extra fields are kept");
    let f: Vec<f64> = p
        .signal("frequency")
        .unwrap()
        .as_complex()
        .unwrap()
        .iter()
        .map(|c| c.re)
        .collect();
    for (i, f) in f.iter().enumerate() {
        assert!((f - 1.0e3 * 10f64.powf(i as f64 / 2.0)).abs() < 1e-9 * f);
    }
    // 1 / (1 + jw) for the RC low-pass with R*C = 1 us.
    let expected = |f: f64| {
        let w = TAU_RC * f;
        Complex::new(1.0 / (1.0 + w * w), -w / (1.0 + w * w))
    };
    for (got, f) in values(&p, "v(out)").iter().zip(&f) {
        let want = expected(*f);
        assert!(
            (*got - want).magnitude() < 1e-9,
            "v(out) at {f} Hz: got {got:?}, want {want:?}"
        );
    }
}

#[test]
fn decodes_every_binary_fixture_independently() {
    // A second decoder written here from the layout the reader is built on:
    // after "Binary:\n", point-major little-endian f64, two per variable in
    // a complex plot. Agreement shows the reader returns the file's numbers.
    for (name, _, _) in SINGLE_PLOT_FIXTURES
        .iter()
        .filter(|(n, _, _)| !n.contains("ascii"))
    {
        let bytes = fixture(name);
        let plots = raw::read_all(&bytes).unwrap();
        assert_eq!(plots.len(), 1, "{name}");
        let p = &plots[0];
        let start = bytes.windows(8).position(|w| w == b"Binary:\n").unwrap() + 8;
        let width = if p.is_complex() { 2 } else { 1 };
        let n_vars = p.variables.len();
        let expected_len = p.n_points * n_vars * width;
        assert!(
            start + expected_len * 8 <= bytes.len(),
            "{name}: truncated data"
        );
        let raw: Vec<f64> = (0..expected_len)
            .map(|i| {
                let at = start + 8 * i;
                f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
            })
            .collect();
        assert_eq!(
            start + expected_len * 8,
            bytes.len(),
            "{name}: trailing bytes"
        );
        for (v, variable) in p.variables.iter().enumerate() {
            let signal = p.signal(&variable.name).unwrap();
            for point in 0..p.n_points {
                let base = (point * n_vars + v) * width;
                let want = if width == 2 {
                    Complex::new(raw[base], raw[base + 1])
                } else {
                    Complex::new(raw[base], 0.0)
                };
                assert_eq!(
                    signal.get(point),
                    want,
                    "{name}: {}[{point}]",
                    variable.name
                );
            }
        }
    }
}

#[test]
fn ascii_matches_binary_for_every_fixture() {
    for (bin, asc) in [
        ("op.raw", "op_ascii.raw"),
        ("dc.raw", "dc_ascii.raw"),
        ("ac.raw", "ac_ascii.raw"),
        ("tran.raw", "tran_ascii.raw"),
        ("multi.raw", "multi_ascii.raw"),
    ] {
        let b = raw::read_all(&fixture(bin)).unwrap();
        let a = raw::read_all(&fixture(asc)).unwrap();
        assert_eq!(a.len(), b.len(), "{asc}");
        for (pa, pb) in a.iter().zip(&b) {
            assert_eq!(pa.plot_name, pb.plot_name, "{asc}");
            assert_eq!(pa.is_complex(), pb.is_complex(), "{asc}");
            assert_eq!(pa.n_points, pb.n_points, "{asc}");
            assert_eq!(pa.variables.len(), pb.variables.len(), "{asc}");
            for (va, vb) in pa.variables.iter().zip(&pb.variables) {
                assert_eq!(va.name, vb.name, "{asc}");
                // ASCII carries 16 significant digits.
                for (x, y) in values(pa, &va.name).iter().zip(values(pb, &vb.name)) {
                    let tol = 1e-15 * x.magnitude().max(y.magnitude()).max(1e-300);
                    // ngspice leaves the imaginary part of the AC frequency
                    // unset, so it differs between two runs of one deck.
                    let skip_im = va.name == "frequency";
                    assert!(
                        (x.re - y.re).abs() <= tol,
                        "{asc}: {} {x:?} vs {y:?}",
                        va.name
                    );
                    assert!(
                        skip_im || (x.im - y.im).abs() <= tol,
                        "{asc}: {} {x:?} vs {y:?}",
                        va.name
                    );
                }
            }
        }
    }
}

#[test]
fn reads_several_plots_from_one_file() {
    let plots = raw::read_all(&fixture("multi.raw")).unwrap();
    assert_eq!(plots.len(), 2);
    assert_eq!(plots[0].plot_name.as_deref(), Some("AC Analysis"));
    assert!(plots[0].is_complex());
    assert_eq!(plots[0].n_points, 2);
    assert_eq!(plots[1].plot_name.as_deref(), Some("Transient Analysis"));
    assert!(!plots[1].is_complex());
    assert_eq!(plots[1].n_points, 68);
    assert_eq!(plots[1].variables[1].name, "v(in)");
    assert_eq!(plots[1].variables[4].name, "i(@d1[id])");
    // A device current stays real-valued inside the complex plot.
    for i in 0..2 {
        assert_eq!(values(&plots[0], "i(@d1[id])")[i].im, 0.0);
    }
    assert!(matches!(
        raw::read(&fixture("multi.raw")),
        Err(RawError::MultiplePlots(2))
    ));
    assert!(matches!(
        raw::read(&fixture("multi_ascii.raw")),
        Err(RawError::MultiplePlots(2))
    ));
}

#[test]
fn read_file_reads_from_disk() {
    let p = raw::read_file(common::fixture_path("dc.raw")).unwrap();
    assert_eq!(p.n_points, 6);
    let all = raw::read_file_all(common::fixture_path("multi.raw")).unwrap();
    assert_eq!(all.len(), 2);
}

#[test]
fn missing_file_is_an_io_error() {
    assert!(matches!(
        raw::read_file(common::fixture_path("does-not-exist.raw")),
        Err(RawError::Io(_))
    ));
}
