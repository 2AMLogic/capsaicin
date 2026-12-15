//! Shared helpers for the integration tests.

// Each test file uses a different subset of these helpers.
#![allow(dead_code)]

use std::path::PathBuf;

use capsaicin_diff::raw::{Data, Plot, Variable};
use capsaicin_diff::Complex;

pub fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

pub fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixture_path(name)).unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

pub fn plot(name: &str) -> Plot {
    capsaicin_diff::raw::read(&fixture(name)).unwrap_or_else(|e| panic!("parse {name}: {e}"))
}

/// Binary single-plot real fixture with one value shifted, written to a
/// temp file. `variable` and `point` index into the file's own layout.
pub fn perturbed(name: &str, variable: usize, point: usize, delta: f64) -> PathBuf {
    perturbed_complex(name, variable, point, delta, 0.0)
}

/// Binary single-plot fixture (real or complex) with one value shifted.
/// For a complex file the shift applies to the real and imaginary parts
/// separately; a real file ignores `imag`.
pub fn perturbed_complex(
    name: &str,
    variable: usize,
    point: usize,
    real: f64,
    imag: f64,
) -> PathBuf {
    let mut bytes = fixture(name);
    let plot = capsaicin_diff::raw::read(&bytes).expect("fixture parses");
    let n_vars = plot.variables.len();
    let width = if plot.is_complex() { 2 } else { 1 };
    assert!(real != 0.0 || imag != 0.0, "perturbation must be non-zero");
    let start = bytes
        .windows(b"Binary:\n".len())
        .position(|w| w == b"Binary:\n")
        .expect("binary section")
        + b"Binary:\n".len();
    let mut shift = |part: usize, delta: f64| {
        if delta == 0.0 {
            return;
        }
        let offset = start + ((point * n_vars + variable) * width + part) * 8;
        let old = f64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
        bytes[offset..offset + 8].copy_from_slice(&(old + delta).to_le_bytes());
    };
    if width == 2 {
        shift(0, real);
        shift(1, imag);
    } else {
        shift(0, real);
    }
    let unique = TEMP_FILES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let out = std::env::temp_dir().join(format!(
        "capsaicin-diff-test-{}-{unique}.raw",
        std::process::id()
    ));
    std::fs::write(&out, bytes).unwrap();
    out
}

static TEMP_FILES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A real-valued plot with `x` as its first variable and the given signals.
pub fn synthetic(title: &str, x: &[f64], signals: &[(&str, Vec<f64>)]) -> Plot {
    let mut variables = vec![Variable {
        name: "x".to_string(),
        kind: "time".to_string(),
        extra: Vec::new(),
    }];
    let mut columns = vec![x.to_vec()];
    for (name, values) in signals {
        assert_eq!(values.len(), x.len(), "signal {name} length");
        variables.push(Variable {
            name: (*name).to_string(),
            kind: "voltage".to_string(),
            extra: Vec::new(),
        });
        columns.push(values.clone());
    }
    Plot {
        title: title.to_string(),
        date: None,
        command: None,
        plot_name: Some("Synthetic".to_string()),
        flags: vec!["real".to_string()],
        n_points: x.len(),
        variables,
        data: Data::Real(columns),
    }
}

/// A complex-valued plot with `x` as its first variable and the given signals.
pub fn synthetic_complex(title: &str, x: &[f64], signals: &[(&str, Vec<Complex>)]) -> Plot {
    let mut variables = vec![Variable {
        name: "x".to_string(),
        kind: "frequency".to_string(),
        extra: Vec::new(),
    }];
    let mut columns = vec![x.iter().map(|v| Complex::new(*v, 0.0)).collect()];
    for (name, values) in signals {
        assert_eq!(values.len(), x.len(), "signal {name} length");
        variables.push(Variable {
            name: (*name).to_string(),
            kind: "voltage".to_string(),
            extra: Vec::new(),
        });
        columns.push(values.clone());
    }
    Plot {
        title: title.to_string(),
        date: None,
        command: None,
        plot_name: Some("Synthetic".to_string()),
        flags: vec!["complex".to_string()],
        n_points: x.len(),
        variables,
        data: Data::Complex(columns),
    }
}

/// Samples of a signal as complex values, through the public accessor.
pub fn values(plot: &Plot, name: &str) -> Vec<Complex> {
    let signal = plot.signal(name).unwrap_or_else(|| panic!("signal {name}"));
    (0..signal.len()).map(|i| signal.get(i)).collect()
}

/// Every single-plot fixture, as (file name, plot name, complex?).
pub const SINGLE_PLOT_FIXTURES: &[(&str, &str, bool)] = &[
    ("op.raw", "Operating Point", false),
    ("op_ascii.raw", "Operating Point", false),
    ("dc.raw", "DC transfer characteristic", false),
    ("dc_ascii.raw", "DC transfer characteristic", false),
    ("dc_descending.raw", "DC transfer characteristic", false),
    ("ac.raw", "AC Analysis", true),
    ("ac_ascii.raw", "AC Analysis", true),
    ("tran.raw", "Transient Analysis", false),
    ("tran_ascii.raw", "Transient Analysis", false),
    ("diode_dc.raw", "DC transfer characteristic", false),
    (
        "diode_dc_reltol_1e-5.raw",
        "DC transfer characteristic",
        false,
    ),
    (
        "diode_dc_reltol_1e-9.raw",
        "DC transfer characteristic",
        false,
    ),
    ("sine_tran.raw", "Transient Analysis", false),
    ("sine_tran_reltol_1e-6.raw", "Transient Analysis", false),
];
