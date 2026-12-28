//! Runs a deck directory's generator under a live ngspice, so a test can
//! compare what it writes with the committed expected files.
//!
//! The other crates include this module by path. Their crates and this one
//! sit directly under the repository root, which the oracle's path relies on.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Copies the decks (`*.sp`), the scripts (`*.sh`) and any `lib/` of
/// `decks_dir` into a temporary directory named from `prefix` and the process
/// id, and runs `update_expected.sh` there under the ngspice that
/// `CAPSAICIN_NGSPICE` names. Returns that directory; the caller removes it
/// once its comparison passes.
pub fn rederive(decks_dir: &Path, prefix: &str) -> PathBuf {
    let ngspice = PathBuf::from(
        std::env::var_os("CAPSAICIN_NGSPICE")
            .expect("set CAPSAICIN_NGSPICE to the pinned oracle, tools/oracle/ngspice"),
    );
    // Cargo runs a test from its crate and the generator runs in the
    // temporary directory, so a repository-relative path is resolved from the
    // repository root first. A bare executable name still uses PATH.
    let ngspice = if ngspice.is_relative() && ngspice.components().count() > 1 {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(ngspice)
    } else {
        ngspice
    };
    let work = std::env::temp_dir().join(format!("{prefix}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for entry in fs::read_dir(decks_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "sp" || e == "sh") {
            fs::copy(&path, work.join(path.file_name().unwrap())).unwrap();
        }
    }
    let lib = decks_dir.join("lib");
    if lib.is_dir() {
        fs::create_dir_all(work.join("lib")).unwrap();
        for entry in fs::read_dir(&lib).unwrap() {
            let path = entry.unwrap().path();
            fs::copy(&path, work.join("lib").join(path.file_name().unwrap())).unwrap();
        }
    }
    let status = Command::new("bash")
        .arg(work.join("update_expected.sh"))
        .env("NGSPICE", &ngspice)
        .current_dir(&work)
        .status()
        .expect("run update_expected.sh");
    assert!(status.success(), "update_expected.sh failed");
    work
}
