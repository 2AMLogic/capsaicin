//! `Oracle::with_version` given a bare executable name, as the public
//! constructor has always taken one: the name is found on `PATH`, not made a
//! path under the working directory. This file holds one test because it
//! changes the process's `PATH` and working directory, which another test of
//! the same process would see.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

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

    // A bare name that misses on `PATH` is not found, even where the working
    // directory holds a file of that name.
    std::fs::copy(
        fixtures.join("launcher.sh"),
        empty.join("local-launcher.sh"),
    )
    .unwrap();
    let error = Oracle::with_version(PathBuf::from("local-launcher.sh")).unwrap_err();
    assert!(error.contains("No such file or directory"), "{error}");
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
    assert_eq!(
        oracle.version(),
        "ngspice-47 : Circuit level simulation program"
    );

    // The owner has no execute permission even though the group execute bit
    // is set. Root can execute this file, so use the actual launch result to
    // establish which candidate the kernel permits.
    std::fs::set_permissions(&first, std::fs::Permissions::from_mode(0o650)).unwrap();
    let expected = match Command::new(&first).arg("--version").output() {
        Ok(_) => first,
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
            fixtures.join("launcher.sh")
        }
    };
    let oracle = Oracle::with_version(PathBuf::from("launcher.sh")).unwrap();
    assert_eq!(oracle.path, expected);

    // A script can have execute permission and still fail to start.
    let path = std::env::join_paths([
        fixtures.join("missing-interpreter"),
        fixtures.clone(),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ])
    .unwrap();
    std::env::set_var("PATH", path);
    let oracle = Oracle::with_version(PathBuf::from("launcher.sh")).unwrap();
    assert_eq!(oracle.path, fixtures.join("launcher.sh"));
    assert_eq!(
        oracle.version(),
        "ngspice-47 : Circuit level simulation program"
    );

    // With PATH unset, the platform can launch executables from its default
    // directories. `true` is available there even on hosts without ngspice.
    std::env::remove_var("PATH");
    assert!(Command::new("true").arg("--version").output().is_ok());
    let error = Oracle::with_version(PathBuf::from("true")).unwrap_err();
    assert!(error.starts_with('/'), "{error}");
    assert!(
        error.ends_with("did not print an ngspice version banner (is it ngspice?)"),
        "{error}"
    );
    if Command::new("ngspice").arg("--version").output().is_ok() {
        let oracle = Oracle::with_version(PathBuf::from("ngspice")).unwrap();
        assert!(oracle.path.is_absolute());
        assert!(oracle.version().starts_with("ngspice-"));
    }

    std::env::set_current_dir(&fixtures).unwrap();
    let _ = std::fs::remove_dir_all(&empty);
}
