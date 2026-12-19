//! `Oracle::with_version` given a bare executable name, as the public
//! constructor has always taken one: the name is found on `PATH`, not made a
//! path under the working directory. This file holds one test because it
//! changes the process's `PATH` and working directory, which another test of
//! the same process would see.

use std::path::PathBuf;

use capsaicin_device_oracle::ngspice::Oracle;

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
    assert_eq!(
        oracle.version(),
        "ngspice-47 : Circuit level simulation program"
    );

    // An explicit path keeps its meaning: it is relative to the working
    // directory, which holds no ngspice.
    let error = Oracle::with_version(PathBuf::from("./ngspice")).unwrap_err();
    assert!(error.ends_with("ngspice is not a file"), "{error}");

    let _ = std::fs::remove_dir_all(&empty);
}
