//! Integration tests that run the real oracle. They need ngspice and an
//! installed PDK root, so they are skipped unless `CAPSAICIN_ORACLE_IT=1`;
//! `CAPSAICIN_NGSPICE` and `CAPSAICIN_PDK_ROOT` (or `PDK_ROOT`, `~/pdks`)
//! say which. The repository's wrapper, `tools/oracle/ngspice`, is exercised
//! as the harness finds it by default, next to the binary CI names.

use std::path::{Path, PathBuf};
use std::process::Command;

use capsaicin_device_oracle::compare::{compare, Tolerances};
use capsaicin_device_oracle::harness::{default_pdk_root, Harness};
use capsaicin_device_oracle::ngspice::Oracle;
use capsaicin_device_oracle::request::{Axis, PdkId, RequestSpec};
use capsaicin_device_oracle::table::ReferenceTable;
use capsaicin_device_oracle::validate::Validation;

fn enabled() -> bool {
    std::env::var("CAPSAICIN_ORACLE_IT")
        .map(|v| v == "1")
        .unwrap_or(false)
}

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits inside the repository")
}

/// The binary the repository's wrapper provides, which is also the one CI
/// hands the harness in `CAPSAICIN_NGSPICE`.
fn pinned_binary(wrapper: &Path) -> PathBuf {
    let provided = Command::new(wrapper)
        .arg("--path")
        .output()
        .expect("run the pinned oracle wrapper");
    assert!(
        provided.status.success(),
        "the pinned oracle is unavailable ({})\n{}{}",
        provided.status,
        String::from_utf8_lossy(&provided.stdout),
        String::from_utf8_lossy(&provided.stderr)
    );
    let binary = PathBuf::from(String::from_utf8_lossy(&provided.stdout).trim());
    if let Some(named) = std::env::var_os("CAPSAICIN_NGSPICE") {
        assert_eq!(PathBuf::from(named), binary, "$CAPSAICIN_NGSPICE");
    }
    binary
}

/// The `** ` lines of a `--version` output on stdout, as the harness records
/// the banner: the text after `** ` on each line, joined with " | ".
fn banner(output: &[u8]) -> String {
    String::from_utf8_lossy(output)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("** "))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn harness() -> Harness {
    let oracle = Oracle::locate(None).expect("ngspice");
    let cache = std::env::temp_dir().join(format!("capsaicin-it-cache-{}", std::process::id()));
    Harness::new(oracle, default_pdk_root(None), cache)
}

fn spec(pdk: PdkId, device: &str, vdd: f64) -> RequestSpec {
    let mut spec = RequestSpec::new(pdk, device);
    let sign = spec.resolve().unwrap().polarity.sign();
    spec.vgs = Some(Axis::parse(&format!("0:{}:{}", sign * vdd, sign * vdd / 4.0)).unwrap());
    spec.vds = Some(Axis::parse(&format!("0:{}:{}", sign * vdd, sign * vdd / 2.0)).unwrap());
    spec.vbs = Some(Axis::parse("0").unwrap());
    spec
}

fn find(table: &ReferenceTable, vgs: f64) -> &capsaicin_device_oracle::Point {
    table
        .points
        .iter()
        .find(|p| (p.vgs - vgs).abs() < 1e-9 && (p.vds - vgs).abs() < 1e-9)
        .unwrap_or_else(|| panic!("no point at vgs = {vgs}"))
}

#[test]
fn gf180mcu_nfet_table_is_physical_and_self_consistent() {
    if !enabled() {
        eprintln!("skipped: CAPSAICIN_ORACLE_IT is not 1");
        return;
    }
    let harness = harness();
    let request = spec(PdkId::Gf180mcu, "nfet_03v3", 3.3).resolve().unwrap();
    let generated = harness.generate(&request, true).unwrap();
    assert!(!generated.from_cache);
    let table = &generated.table;
    assert_eq!(table.points.len(), 5 * 3);
    assert_eq!(table.get("pdk"), Some("gf180mcu"));
    assert_eq!(table.get("corner"), Some("typical"));
    assert_eq!(table.get("temp_c"), Some("25"));
    Validation::from_points(&table.points)
        .unwrap()
        .check()
        .unwrap();
    let on = find(table, 3.3);
    let mid = find(table, 1.65);
    assert!(
        on.current[0] > 1e-4 && on.current[0] < 1e-2,
        "Id at 3.3 V = {}",
        on.current[0]
    );
    assert!(mid.current[0] > 1e-6 && mid.current[0] < on.current[0]);
    assert!(on.conductance[0][1] > 0.0, "gm is positive");
    assert!(on.conductance[0][0] > 0.0, "gds is positive");
    assert!(on.capacitance[1][1] > 0.0, "cgg is positive");
    assert!(on.capacitance[1][0] < 0.0, "cgd is negative in saturation");
    assert!(generated.path.is_file());
    let result = compare(table, table, &Tolerances::default()).unwrap();
    assert!(result.passed(), "{}", result.report());

    let mut broken = table.clone();
    let on_index = table
        .points
        .iter()
        .position(|p| p.vgs == 3.3 && p.vds == 3.3)
        .unwrap();
    broken.points[on_index].current[0] *= 1.01;
    broken.points[on_index].capacitance[1][1] *= 1.01;
    let result = compare(table, &broken, &Tolerances::default()).unwrap();
    assert!(!result.passed(), "{}", result.report());
    assert_eq!(result.classes[0].failed, 1);
    assert_eq!(result.classes[2].failed, 1);
}

#[test]
fn sky130_tables_are_cached_and_reproducible() {
    if !enabled() {
        eprintln!("skipped: CAPSAICIN_ORACLE_IT is not 1");
        return;
    }
    let harness = harness();
    let request = spec(PdkId::Sky130, "sky130_fd_pr__nfet_01v8", 1.8)
        .resolve()
        .unwrap();
    let first = harness.generate(&request, true).unwrap();
    assert!(!first.from_cache);
    let again = harness.generate(&request, false).unwrap();
    assert!(again.from_cache);
    assert_eq!(first.table, again.table);
    let path = first.path.clone();
    let text = std::fs::read_to_string(&path).unwrap();
    let refreshed = harness.generate(&request, true).unwrap();
    assert!(!refreshed.from_cache);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        text,
        "a refresh reproduces the table byte for byte"
    );
    Validation::from_points(&refreshed.table.points)
        .unwrap()
        .check()
        .unwrap();
    let on = find(&refreshed.table, 1.8);
    assert!(
        on.current[0] > 1e-4 && on.current[0] < 1e-2,
        "Id = {}",
        on.current[0]
    );
    assert!(on.capacitance[1][1] > 0.0);

    let pfet = spec(PdkId::Sky130, "sky130_fd_pr__pfet_01v8", 1.8)
        .resolve()
        .unwrap();
    let pfet = harness.generate(&pfet, false).unwrap();
    let on = find(&pfet.table, -1.8);
    assert!(
        on.current[0] < -1e-4,
        "pFET drain current is negative: {}",
        on.current[0]
    );
}

#[test]
fn every_catalogue_device_produces_a_validated_table() {
    if !enabled() {
        eprintln!("skipped: CAPSAICIN_ORACLE_IT is not 1");
        return;
    }
    let harness = harness();
    for pdk in PdkId::ALL {
        for device in pdk.catalog().devices {
            let mut spec = RequestSpec::new(pdk, device.name);
            let sign = device.polarity.sign();
            spec.vgs = Some(Axis::parse(&format!("{}", sign * device.vdd)).unwrap());
            spec.vds = Some(Axis::parse(&format!("{}", sign * device.vdd)).unwrap());
            spec.vbs = Some(Axis::parse("0").unwrap());
            let request = spec.resolve().unwrap();
            let generated = harness
                .generate(&request, true)
                .unwrap_or_else(|e| panic!("{}: {e}", device.name));
            Validation::from_points(&generated.table.points)
                .unwrap()
                .check()
                .unwrap_or_else(|e| panic!("{}: {e}", device.name));
            let point = &generated.table.points[0];
            let id = point.current[0] * sign;
            assert!(
                id > 1e-7 && id.is_finite(),
                "{}: drain current {} at full bias",
                device.name,
                point.current[0]
            );
            assert!(point.capacitance[1][1] > 0.0, "{}: cgg", device.name);
        }
    }
}

#[test]
fn a_device_that_does_not_exist_fails_loudly() {
    if !enabled() {
        eprintln!("skipped: CAPSAICIN_ORACLE_IT is not 1");
        return;
    }
    let harness = harness();
    let mut spec = RequestSpec::new(PdkId::Gf180mcu, "no_such_fet");
    spec.kind = Some(capsaicin_device_oracle::request::DeviceKind::Mosfet);
    spec.polarity = Some(capsaicin_device_oracle::request::Polarity::N);
    spec.w = Some(1.0);
    spec.l = Some(0.28);
    spec.vgs = Some(Axis::parse("1").unwrap());
    spec.vds = Some(Axis::parse("1").unwrap());
    spec.vbs = Some(Axis::parse("0").unwrap());
    let request = spec.resolve().unwrap();
    let error = match harness.generate(&request, true) {
        Ok(_) => panic!("a device that does not exist produced a table"),
        Err(error) => error,
    };
    assert!(error.contains("ngspice"), "{error}");
    let prefix = format!("capsaicin-device-oracle-{}-", std::process::id());
    let leftovers: Vec<PathBuf> = std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .map(|e| e.path())
        .collect();
    assert!(
        leftovers.is_empty(),
        "scratch directories left behind: {leftovers:?}"
    );
}

#[test]
fn the_pinned_wrapper_is_resolved_to_its_binary() {
    if !enabled() {
        eprintln!("skipped: CAPSAICIN_ORACLE_IT is not 1");
        return;
    }
    let wrapper = repo().join("tools/oracle/ngspice");
    let binary = pinned_binary(&wrapper);
    let through = Oracle::with_version(wrapper.clone()).unwrap();
    assert_eq!(through.path, binary);
    assert!(through.path.is_absolute());
    assert_eq!(
        through.banner,
        Oracle::with_version(binary.clone()).unwrap().banner
    );

    let answer = Command::new(&wrapper).arg("--version").output().unwrap();
    let claimed = String::from_utf8_lossy(&answer.stdout);
    let release = claimed
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("ngspice "))
        .expect("the wrapper names its release");
    assert!(
        through.banner.starts_with(&format!(
            "ngspice-{release} : Circuit level simulation program | "
        )),
        "{}",
        through.banner
    );

    let short = Command::new(&binary).arg("--version").output().unwrap();
    let full = Command::new(&binary)
        .arg("--version-full")
        .output()
        .unwrap();
    assert_eq!(through.banner, banner(&short.stdout));
    assert!(
        banner(&full.stdout).len() > banner(&short.stdout).len(),
        "the full banner is the longer one: the tables keep the short one"
    );
}

#[test]
fn the_wrapper_and_the_binary_find_the_same_cached_table() {
    if !enabled() {
        eprintln!("skipped: CAPSAICIN_ORACLE_IT is not 1");
        return;
    }
    let wrapper = repo().join("tools/oracle/ngspice");
    let binary = pinned_binary(&wrapper);
    let request = spec(PdkId::Sky130, "sky130_fd_pr__nfet_01v8", 1.8)
        .resolve()
        .unwrap();
    let cache =
        std::env::temp_dir().join(format!("capsaicin-it-wrapper-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    let pdk_root = default_pdk_root(None);
    let generated = Harness::new(
        Oracle::with_version(wrapper).unwrap(),
        pdk_root.clone(),
        cache.clone(),
    )
    .generate(&request, true)
    .unwrap();
    assert!(!generated.from_cache);
    let cached = Harness::new(
        Oracle::with_version(binary).unwrap(),
        pdk_root,
        cache.clone(),
    )
    .generate(&request, false)
    .unwrap();
    assert!(
        cached.from_cache,
        "the binary did not find the wrapper's table: their keys differ"
    );
    assert_eq!(cached.table, generated.table);
    assert_eq!(cached.table.get("key"), generated.table.get("key"));
    let _ = std::fs::remove_dir_all(&cache);
}
