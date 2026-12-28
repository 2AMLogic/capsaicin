//! `Oracle::with_version` given a bare executable name, as the public
//! constructor takes one: the name is looked up on `PATH` with the lookup the
//! rest of the workspace uses, never made a path under the working directory.
//! This file holds one test because it changes the process's `PATH` and
//! working directory, which another test of the same process would see.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use capsaicin_device_oracle::ngspice::Oracle;

const VERSION: &str = "ngspice-47 : Circuit level simulation program";

#[test]
fn a_bare_name_is_found_on_the_path_and_not_in_the_working_directory() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let empty = std::env::temp_dir().join(format!(
        "capsaicin-device-oracle-bare-name-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&empty).unwrap();
    std::env::set_current_dir(&empty).unwrap();
    // The fixtures first; the system directories after them, for the `env bash`
    // its shebang names.
    let path =
        std::env::join_paths([fixtures.as_path(), "/usr/bin".as_ref(), "/bin".as_ref()]).unwrap();
    std::env::set_var("PATH", path);

    let oracle = Oracle::with_version(PathBuf::from("ngspice")).unwrap();
    assert_eq!(oracle.path, fixtures.join("ngspice"));
    assert_eq!(oracle.version(), VERSION);

    // An explicit path keeps its meaning: it is relative to the working
    // directory, which holds no ngspice.
    let error = Oracle::with_version(PathBuf::from("./ngspice")).unwrap_err();
    assert!(error.ends_with("ngspice is not a file"), "{error}");

    // A bare name that misses on `PATH` is not found, even where the working
    // directory holds a file of that name.
    std::fs::copy(
        fixtures.join("launcher.sh"),
        empty.join("local-launcher.sh"),
    )
    .unwrap();
    let error = Oracle::with_version(PathBuf::from("local-launcher.sh")).unwrap_err();
    assert_eq!(error, "local-launcher.sh not found on PATH");
    // The explicit path to it is relative to the working directory.
    let local = Oracle::with_version(PathBuf::from("./local-launcher.sh")).unwrap();
    assert_eq!(local.path, empty.join("local-launcher.sh"));

    // A file on `PATH` without the execute bit does not hide the executable
    // behind it.
    let plain = empty.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    std::fs::copy(fixtures.join("launcher.sh"), plain.join("launcher.sh")).unwrap();
    let first = plain.join("launcher.sh");
    std::fs::set_permissions(&first, std::fs::Permissions::from_mode(0o644)).unwrap();
    let path = std::env::join_paths([
        plain.as_path(),
        fixtures.as_path(),
        "/usr/bin".as_ref(),
        "/bin".as_ref(),
    ])
    .unwrap();
    std::env::set_var("PATH", path);
    let oracle = Oracle::with_version(PathBuf::from("launcher.sh")).unwrap();
    assert_eq!(oracle.path, fixtures.join("launcher.sh"));
    assert_eq!(oracle.version(), VERSION);

    // A first entry with the execute bit is the one found, and a failure to
    // launch it is the error: the lookup does not go on to the entries behind.
    let path = std::env::join_paths([
        fixtures.join("missing-interpreter"),
        fixtures.clone(),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ])
    .unwrap();
    std::env::set_var("PATH", path);
    let error = Oracle::with_version(PathBuf::from("launcher.sh")).unwrap_err();
    assert_eq!(
        error,
        format!(
            "cannot run {}: No such file or directory (os error 2)",
            fixtures.join("missing-interpreter/launcher.sh").display()
        )
    );

    std::env::set_current_dir(&fixtures).unwrap();
    let _ = std::fs::remove_dir_all(&empty);
}
