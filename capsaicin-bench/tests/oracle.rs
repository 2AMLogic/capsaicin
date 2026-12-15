//! The runner against the pinned oracle and the pinned sky130A library. The
//! run needs both: `$NGSPICE` names the oracle (the wrapper or its binary) and
//! `$SKY130_A` the library's root. Without them the test skips, since neither
//! is in the tree; `$NGSPICE` is read from the test's working directory, so
//! an absolute path is the safe one. With them it checks what the protocol
//! claims: the two arrangements compute the same figures of merit for every
//! sample, and the samples differ.

use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_capsaicin-bench"))
}

fn deck(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("benchmarks/sky130")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

#[test]
fn the_two_arrangements_agree_under_the_oracle() {
    let (Ok(ngspice), Ok(sky130)) = (std::env::var("NGSPICE"), std::env::var("SKY130_A")) else {
        eprintln!("skipping: set NGSPICE and SKY130_A to run against the oracle");
        return;
    };
    let scratch =
        std::env::temp_dir().join(format!("capsaicin-bench-oracle-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let job = scratch.join("mc.sweep");
    std::fs::write(
        &job,
        ".sweep lib=sky130.lib.spice:tt_mm\n.sweep monte_carlo count=4 seed=1\n",
    )
    .unwrap();
    let library = PathBuf::from(&sky130).join("libs.tech/ngspice/sky130.lib.spice");
    let output = scratch.join("report.json");
    let status = Command::new(bin())
        .args([
            "run",
            "--deck",
            &deck("inverter.sp"),
            "--job",
            &job.to_string_lossy(),
            "--ngspice",
            &ngspice,
            "--library",
            &library.to_string_lossy(),
            "--repeats",
            "1",
            "--output",
            &output.to_string_lossy(),
        ])
        .status()
        .unwrap();
    let code = status.code().unwrap_or(-1);
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&output).unwrap_or_default())
            .unwrap_or(serde_json::Value::Null);
    let _ = std::fs::remove_dir_all(&scratch);
    assert_eq!(code, 0, "{report}");
    assert_eq!(report["versions"]["ngspice"], "ngspice-47");
    assert_eq!(report["circuit"]["equations"], 12);
    assert_eq!(report["agreement"]["variants_compared"], 4);
    assert_eq!(report["agreement"]["max_rel_difference"], 0.0);
    let samples = report["arrangements"][0]["values"].as_array().unwrap();
    let delays: Vec<f64> = samples
        .iter()
        .map(|sample| sample["values"][2].as_f64().unwrap())
        .collect();
    assert!(
        delays.windows(2).any(|pair| pair[0] != pair[1]),
        "every sample drew the same delay: {delays:?}"
    );
}
