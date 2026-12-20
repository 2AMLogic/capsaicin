//! How the harness finds and identifies ngspice, on the stand-ins beside this
//! file: the binary, the repository's wrapper and a wrapper of another
//! release. They need neither the oracle nor a PDK, so they run everywhere;
//! the pinned wrapper itself is exercised by `oracle.rs`, where the oracle is
//! provided.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use capsaicin_device_oracle::deck::Deck;
use capsaicin_device_oracle::harness::cache_key;
use capsaicin_device_oracle::hash;
use capsaicin_device_oracle::identify::{
    recognize, recognize_with_response, IdentifyError, Launcher, Recognized,
};
use capsaicin_device_oracle::ngspice::Oracle;
use capsaicin_device_oracle::request::{PdkId, RequestSpec};
use capsaicin_device_oracle::SCHEMA_VERSION;

/// What `ngspice --version` prints for the stand-in binary, as the harness
/// records it: the text after `** ` on each line, joined with " | ".
const BANNER: &str = "ngspice-47 : Circuit level simulation program | Compiled with KLU Direct Linear Solver | The U. C. Berkeley CAD Group";

/// The `.spiceinit` a sky130 run writes beside its deck.
const SKY130_SPICEINIT: &str = "set ngbehavior=hsa\nset ng_nomodcheck\n";

/// The error `generate` stops at once the oracle is identified and the PDK
/// root it was given holds no library.
const NO_PDK: &str = "does not exist; point --pdk-root at a PDK root installed by 2AMLogic/pdks";

/// The error for a wrapper whose binary reports another release.
const ANOTHER_RELEASE: &str = "says ngspice 46, but its binary reports ngspice-47";

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn binary() -> PathBuf {
    fixture("ngspice")
}

fn wrapper() -> PathBuf {
    fixture("wrapper/ngspice")
}

/// The banner of the executable at `path`, read as the harness has always
/// read it: the text after `** ` on each line of `--version`, joined with
/// " | ".
fn banner_of(path: &Path) -> String {
    let output = Command::new(path).arg("--version").output().unwrap();
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("** "))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn deck() -> Deck {
    Deck {
        text: "* a deck the stand-in never reads\n".to_string(),
        dc_vectors: Vec::new(),
        ac_vectors: Vec::new(),
    }
}

/// The path with its symbolic links resolved, as two spellings of one file
/// are compared.
fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap()
}

/// A directory for one test, removed when the value is dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "capsaicin-device-oracle-identify-{}-{tag}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    /// A working directory that holds the repository's `tools/oracle/ngspice`:
    /// the stand-in wrapper, where a checkout has it.
    fn checkout() -> Self {
        let scratch = Scratch::new("checkout");
        std::fs::create_dir_all(scratch.path().join("tools")).unwrap();
        std::os::unix::fs::symlink(fixture("wrapper"), scratch.join("tools/oracle")).unwrap();
        scratch
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `generate` for a sky130 device whose PDK root holds nothing, run in `dir`
/// with no `CAPSAICIN_NGSPICE`: the oracle was identified when the command
/// stops at the missing PDK.
fn generate(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_capsaicin-device-oracle"));
    command
        .current_dir(dir)
        .env_remove("CAPSAICIN_NGSPICE")
        .args([
            "generate",
            "--pdk",
            "sky130",
            "--device",
            "sky130_fd_pr__nfet_01v8",
            "--pdk-root",
            "no-pdks",
        ]);
    command
}

fn stderr_of(command: &mut Command) -> String {
    let output = command.output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    stderr
}

#[test]
fn a_binary_is_the_oracle_with_the_banner_of_its_version() {
    let oracle = Oracle::with_version(binary()).unwrap();
    assert_eq!(oracle.path, binary());
    assert_eq!(oracle.banner, BANNER);
    assert_eq!(oracle.banner, banner_of(&binary()));
    assert_eq!(
        oracle.version(),
        "ngspice-47 : Circuit level simulation program"
    );
}

#[test]
fn the_wrappers_binary_is_the_oracle_and_keeps_the_banner_and_the_key_of_the_binary() {
    let request = RequestSpec::new(PdkId::Sky130, "sky130_fd_pr__nfet_01v8")
        .resolve()
        .unwrap();
    let direct = Oracle::with_version(binary()).unwrap();
    let wrapped = Oracle::with_version(wrapper()).unwrap();
    assert_ne!(wrapped.path, wrapper());
    assert_eq!(real(&wrapped.path), real(&binary()));
    assert_eq!(wrapped.banner, BANNER);
    assert_eq!(wrapped.banner, direct.banner);
    assert_eq!(wrapped.version(), direct.version());
    let key = cache_key(&wrapped, "fingerprint", &request);
    assert_eq!(key, cache_key(&direct, "fingerprint", &request));
    assert_eq!(
        key,
        hash::hex_digest(
            format!(
                "{SCHEMA_VERSION}\n{}\n{BANNER}\nfingerprint\n{}\n",
                capsaicin_device_oracle::VERSION,
                request.describe()
            )
            .as_bytes()
        )
    );
}

#[test]
fn a_wrapper_whose_binary_reports_another_release_is_refused() {
    let refused = Oracle::with_version(fixture("other-release-wrapper.sh")).unwrap_err();
    assert!(refused.contains(ANOTHER_RELEASE), "{refused}");
}

#[test]
fn a_launcher_that_is_not_the_wrapper_remains_the_oracle() {
    let launcher = fixture("launcher.sh");
    let oracle = Oracle::with_version(launcher.clone()).unwrap();
    assert_eq!(oracle.path, launcher);
    assert_eq!(oracle.banner, banner_of(&launcher));
}

#[test]
fn recognition_hands_back_the_answer_it_read() {
    let (what, response) =
        recognize_with_response(&fixture("launcher.sh"), Launcher::AsOracle).unwrap();
    assert_eq!(what, Recognized::Oracle);
    assert_eq!(
        String::from_utf8_lossy(&response.stdout).lines().next(),
        Some("** ngspice-47 : Circuit level simulation program")
    );

    let (what, response) =
        recognize_with_response(&fixture("wrapper/ngspice"), Launcher::Refuse).unwrap();
    let Recognized::Wrapper {
        binary: provided,
        wrapper,
    } = what
    else {
        panic!("the wrapper is recognized");
    };
    assert_eq!(real(&provided), real(&binary()));
    assert_eq!(wrapper.version, "47");
    assert_eq!(
        String::from_utf8_lossy(&response.stdout).lines().next(),
        Some("ngspice 47")
    );
}

#[test]
fn a_file_that_cannot_be_asked_is_an_error_only_to_a_caller_reading_its_answer() {
    let launcher = fixture("missing-interpreter/launcher.sh");
    assert_eq!(
        recognize(&launcher, Launcher::AsOracle).unwrap(),
        Recognized::Oracle
    );
    let error = recognize_with_response(&launcher, Launcher::AsOracle).unwrap_err();
    assert!(
        matches!(error, IdentifyError::Probe { ref path, .. } if path == &launcher),
        "{error}"
    );
}

#[test]
fn a_relative_path_is_made_absolute_before_a_run_changes_directory() {
    let oracle = Oracle::with_version(PathBuf::from("tests/fixtures/ngspice")).unwrap();
    assert!(oracle.path.is_absolute());
    assert_eq!(real(&oracle.path), real(&binary()));
    let run = oracle.run(&deck(), "").unwrap();
    assert_eq!(
        run.log,
        format!("cwd {}\nargs [-b] [deck.sp]\n", real(&run.path).display())
    );
}

#[test]
fn the_binary_runs_in_the_scratch_directory_with_its_spiceinit_and_no_n() {
    let oracle = Oracle::with_version(wrapper()).unwrap();
    let run = oracle.run(&deck(), SKY130_SPICEINIT).unwrap();
    let scratch = real(&run.path);
    assert_eq!(
        run.log,
        format!(
            "cwd {}\nargs [-b] [deck.sp]\nspiceinit:\n> set ngbehavior=hsa\n> set ng_nomodcheck\n",
            scratch.display()
        )
    );
    assert!(scratch.is_dir());
    drop(run);
    assert!(!scratch.exists(), "the scratch directory goes with the run");
}

#[test]
fn the_wrapper_in_the_working_directory_is_found_and_resolved_to_its_binary() {
    let checkout = Scratch::checkout();
    let message = stderr_of(&mut generate(checkout.path()));
    assert!(message.contains(NO_PDK), "{message}");
}

#[test]
fn the_environment_is_read_before_the_working_directorys_wrapper() {
    let checkout = Scratch::checkout();
    let message = stderr_of(
        generate(checkout.path()).env("CAPSAICIN_NGSPICE", fixture("other-release-wrapper.sh")),
    );
    assert!(message.contains(ANOTHER_RELEASE), "{message}");
}

#[test]
fn the_flag_is_read_before_the_environment() {
    let checkout = Scratch::checkout();
    let message = stderr_of(
        generate(checkout.path())
            .env("CAPSAICIN_NGSPICE", fixture("other-release-wrapper.sh"))
            .arg("--ngspice")
            .arg(wrapper()),
    );
    assert!(message.contains(NO_PDK), "{message}");
}

#[test]
fn a_wrapper_of_another_release_is_refused_on_the_command_line() {
    let scratch = Scratch::new("flag");
    let message = stderr_of(
        generate(scratch.path())
            .arg("--ngspice")
            .arg(fixture("other-release-wrapper.sh")),
    );
    assert!(message.contains(ANOTHER_RELEASE), "{message}");
}

#[test]
fn ngspice_is_taken_from_the_path_last() {
    let scratch = Scratch::new("path");
    let empty = scratch.join("empty");
    std::fs::create_dir(&empty).unwrap();
    let message = stderr_of(generate(scratch.path()).env("PATH", &empty));
    assert!(
        message.contains(
            "error: ngspice not found (tried tools/oracle/ngspice, ngspice); pass --ngspice PATH or set CAPSAICIN_NGSPICE"
        ),
        "{message}"
    );

    let bin = scratch.join("bin");
    std::fs::create_dir(&bin).unwrap();
    std::fs::copy(binary(), bin.join("ngspice")).unwrap();
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let message = stderr_of(generate(scratch.path()).env("PATH", path));
    assert!(message.contains(NO_PDK), "{message}");
}
