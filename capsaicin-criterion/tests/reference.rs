use capsaicin_criterion::reference::{parse, pinned, Reference};
use std::path::{Path, PathBuf};

const BANNER: &str = "ngspice 0.0.0
pin https://example.invalid/pdks/blob/0000000000000000000000000000000000000000/tools/versions.lock
source https://example.invalid/ngspice-0.0.0.tar.gz sha256=0000000000000000000000000000000000000000000000000000000000000000
configure --enable-osdi --with-x=no
binary /home/user/.cache/capsaicin/oracle/ngspice-0.0.0/bin/ngspice
";

#[test]
fn the_reference_is_read_from_the_oracle_banner() {
    assert_eq!(
        parse(BANNER),
        Ok(Reference::Pinned {
            version: "0.0.0".to_owned(),
            configure: "--enable-osdi --with-x=no".to_owned(),
            pin: "https://example.invalid/pdks/blob/0000000000000000000000000000000000000000/tools/versions.lock".to_owned(),
        })
    );
}

#[test]
fn a_banner_that_is_not_the_oracles_is_unresolved() {
    assert_eq!(parse(""), Err("no `ngspice <version>` line".to_owned()));
    assert_eq!(
        parse("** ngspice-0.0.0 **\n"),
        Err("no `ngspice <version>` line".to_owned())
    );
    assert_eq!(
        parse("ngspice 0.0.0\n"),
        Err("no `pin <url>` line".to_owned())
    );
    assert_eq!(
        parse("ngspice 0.0.0\npin https://example.invalid/lock\n"),
        Err("no `configure <options>` line".to_owned())
    );
}

/// Where tools/oracle/ngspice builds the oracle, as the script resolves it.
fn oracle_home() -> PathBuf {
    if let Some(home) = std::env::var_os("CAPSAICIN_ORACLE_HOME") {
        return PathBuf::from(home);
    }
    let base = std::env::var_os("XDG_CACHE_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()),
        PathBuf::from,
    );
    base.join("capsaicin/oracle")
}

fn any_install(home: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(home) else {
        return false;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("ngspice-"))
        .any(|install| install.path().join(".oracle-stamp").is_file())
}

#[test]
fn the_pinned_oracle_of_this_checkout_is_resolved_when_it_is_built() {
    // pinned() runs tools/oracle/ngspice --version, which builds the oracle on
    // first use; a test run does not start that build, so this runs only where
    // an install already exists (and where this tree is the repository).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let wrapper = root.join("tools/oracle/ngspice");
    if !wrapper.is_file() {
        eprintln!("skipping: no tools/oracle/ngspice in this tree");
        return;
    }
    if !any_install(&oracle_home()) {
        eprintln!(
            "skipping: no oracle install under {}",
            oracle_home().display()
        );
        return;
    }
    match pinned(root) {
        Reference::Pinned { version, pin, .. } => {
            assert!(!version.is_empty(), "{version}");
            let lock = std::fs::read_to_string(root.join("tools/oracle/ngspice.lock")).unwrap();
            let reference = lock
                .lines()
                .find_map(|line| line.strip_prefix("PDKS_REF="))
                .unwrap();
            assert!(pin.contains(reference), "pin {pin} names not {reference}");
        }
        Reference::Unresolved { why } => panic!("the oracle was not resolved: {why}"),
    }
}
