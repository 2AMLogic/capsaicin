//! Shared by the tests that need the installed PDKs and ngspice.
//!
//! Both come from outside the tree: the PDKs from an install of
//! 2AMLogic/pdks (`PDK_ROOT`, see `env.sh` there) and ngspice from the
//! repository's pinned oracle, `tools/oracle/ngspice` (`CAPSAICIN_NGSPICE`
//! names another binary). A test that cannot find them prints why and
//! passes without asserting anything, so CI without the PDKs stays green.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use capsaicin_modelcard::{Library, Pdk, Pdks};

/// The PDKs under `PDK_ROOT`, or `None` with the reason printed.
pub fn pdks() -> Option<Pdks> {
    match Pdks::from_env() {
        Ok(pdks) => Some(pdks),
        Err(e) => {
            eprintln!("skipping: {}", e.message());
            None
        }
    }
}

/// The ngspice binary the comparison runs: the pinned oracle's.
#[derive(Clone, Debug)]
pub struct Oracle {
    pub binary: PathBuf,
    /// Where it came from, for the record.
    pub source: &'static str,
}

/// The ngspice to run. `CAPSAICIN_NGSPICE` names a binary; otherwise the
/// repository's pinned oracle, `tools/oracle/ngspice`, when it is present,
/// supplies the verified binary it built (`--path`), and the comparison
/// runs the pin or not at all; without the script, `ngspice` on `PATH`.
pub fn ngspice() -> Option<Oracle> {
    if let Some(path) = std::env::var_os("CAPSAICIN_NGSPICE") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(Oracle {
            binary: path,
            source: "CAPSAICIN_NGSPICE",
        });
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/oracle/ngspice");
    if script.is_file() {
        let out = Command::new(&script).arg("--path").output();
        return match out {
            Ok(out) if out.status.success() => {
                let binary = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
                binary.is_file().then_some(Oracle {
                    binary,
                    source: "tools/oracle/ngspice",
                })
            }
            other => {
                let stderr = other
                    .as_ref()
                    .map(|o| String::from_utf8_lossy(&o.stderr).to_string())
                    .unwrap_or_else(|e| e.to_string());
                eprintln!("skipping: the pinned oracle is not available: {stderr}");
                None
            }
        };
    }
    which("ngspice").map(|binary| Oracle {
        binary,
        source: "ngspice on PATH",
    })
}

/// The first line of ngspice's banner, for the record.
pub fn version(oracle: &Oracle) -> String {
    Command::new(&oracle.binary)
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .find(|l| l.contains("ngspice-"))
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "unknown".to_owned())
}

fn which(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
}

/// The `.spiceinit` written next to a deck, so that ngspice reads the PDK
/// the way its own settings do: sky130's `spinit` selects HSPICE
/// compatibility (`ngbehavior=hsa`), which bins a MOSFET in a subcircuit on
/// its width per finger, and turns the model parameter check off; gf180mcu
/// sets nothing. The reader follows the same choice per PDK
/// (`Pdks::bin_rule`).
pub fn spiceinit(pdk: Pdk) -> &'static str {
    match pdk {
        Pdk::Sky130 => "set ngbehavior=hsa\nset ng_nomodcheck\n",
        Pdk::Gf180mcu => "",
    }
}

/// The lines that load a PDK's library for a corner, as its decks write them.
pub fn library_lines(pdks: &Pdks, pdk: Pdk, corner: &str) -> String {
    match pdk {
        Pdk::Sky130 => format!(".lib \"{}\" {corner}\n", pdks.sky130_lib().display()),
        Pdk::Gf180mcu => format!(
            ".include \"{}\"\n.lib \"{}\" {corner}\n",
            pdks.gf180mcu_design().display(),
            pdks.gf180mcu_models().display()
        ),
    }
}

/// A deck of MOSFETs that share one set of biases, with the `showmod` and
/// `show` commands that report each one.
pub struct Deck {
    pub name: String,
    spiceinit: &'static str,
    library: String,
    pub instances: Vec<Line>,
}

/// One MOSFET in the deck.
pub struct Line {
    /// The deck's element: `x1 ...` or `m1 ...`.
    pub line: String,
    /// ngspice's name for the MOSFET: `m.x1.m0` inside a wrapper, `m1`
    /// for a direct `M` line.
    pub mos: String,
}

impl Deck {
    pub fn new(pdk: Pdk, corner: &str, tag: &str) -> Option<Self> {
        let pdks = pdks()?;
        Some(Self {
            name: format!("{}-{corner}-{tag}", pdk.name()),
            spiceinit: spiceinit(pdk),
            library: library_lines(&pdks, pdk, corner),
            instances: Vec::new(),
        })
    }

    /// Adds a subcircuit instance `xN d g s b <device> <params>`, where
    /// `mos` is ngspice's name for the MOSFET inside it.
    pub fn subckt(&mut self, device: &str, params: &str, mos: &str) -> usize {
        let n = self.instances.len() + 1;
        let name = format!("x{n}");
        self.instances.push(Line {
            line: format!("{name} d g s b {device} {params}"),
            mos: mos.replace("{x}", &name),
        });
        n
    }

    /// Adds a MOSFET line `mN d g s b <model> <params>`.
    pub fn mos(&mut self, model: &str, params: &str) -> usize {
        let n = self.instances.len() + 1;
        let name = format!("m{n}");
        self.instances.push(Line {
            line: format!("{name} d g s b {model} {params}"),
            mos: name,
        });
        n
    }

    pub fn text(&self) -> String {
        let mut text = String::from("* capsaicin-modelcard oracle deck\n");
        text.push_str(&self.library);
        text.push_str("vdd d 0 0.9\nvgg g 0 0.9\nvss s 0 0\nvbb b 0 0\n");
        for instance in &self.instances {
            text.push_str(&instance.line);
            text.push('\n');
        }
        text.push_str(".op\n.control\nrun\n");
        for instance in &self.instances {
            text.push_str(&format!("echo ==== MODEL {}\n", instance.mos));
            text.push_str(&format!("showmod {}\n", instance.mos));
        }
        for instance in &self.instances {
            text.push_str(&format!("echo ==== DEVICE {}\n", instance.mos));
            text.push_str(&format!("show {}\n", instance.mos));
        }
        text.push_str("quit\n.endc\n.end\n");
        text
    }

    /// Runs the deck through ngspice and returns what it wrote.
    pub fn run(&self, oracle: &Oracle) -> Result<String, String> {
        run_deck(&self.name, &self.text(), self.spiceinit, oracle)
    }
}

static DECKS: AtomicU64 = AtomicU64::new(0);

/// The directory one `run_deck` call writes its deck in: under this
/// process's own directory, named after the deck and counted per call, so
/// that two calls on one deck never share it.
pub fn scratch_dir(name: &str) -> PathBuf {
    let stem = name.replace(['/', ' '], "_");
    std::env::temp_dir()
        .join(format!("capsaicin-modelcard-oracle-{}", std::process::id()))
        .join(format!("{stem}-{}", DECKS.fetch_add(1, Ordering::Relaxed)))
}

/// Runs the deck `text` through ngspice and returns what it wrote. Each
/// call writes its deck in a directory of its own, so the tests that run
/// in parallel, on one deck or many, share neither a `.spiceinit` nor the
/// files ngspice writes: `spiceinit` is written beside the deck unless it
/// is empty.
pub fn run_deck(
    name: &str,
    text: &str,
    spiceinit: &str,
    oracle: &Oracle,
) -> Result<String, String> {
    let dir = scratch_dir(name);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let deck = dir.join("deck.spice");
    let output = dir.join("deck.out");
    std::fs::write(&deck, text).map_err(|e| e.to_string())?;
    if !spiceinit.is_empty() {
        std::fs::write(dir.join(".spiceinit"), spiceinit).map_err(|e| e.to_string())?;
    }
    // The pinned binary, run the way the PDK's own decks are run: in a
    // directory that holds the PDK's settings, without `-n`. The oracle
    // script itself adds `-n`; `--path` gives its binary so that sky130's
    // settings can apply.
    let status = Command::new(&oracle.binary)
        .arg("-b")
        .arg("-o")
        .arg(&output)
        .arg(&deck)
        .current_dir(&dir)
        .status()
        .map_err(|e| format!("cannot run {}: {e}", oracle.binary.display()))?;
    let text = std::fs::read_to_string(&output).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    if !status.success() || text.contains("Simulation interrupted") || text.contains("aborted") {
        return Err(format!("ngspice failed on {}:\n{text}", deck.display()));
    }
    Ok(text)
}

/// Loads a corner, or `None` with the error printed.
pub fn library(pdk: Pdk, corner: &str) -> Option<Library> {
    let pdks = pdks()?;
    match pdks.library(pdk, corner) {
        Ok(lib) => Some(lib),
        Err(e) => panic!("cannot load {corner} of {}: {e}", pdk.name()),
    }
}

/// The `.lib` sections of a PDK's library, or `None` when there are no PDKs.
/// With PDKs installed, a library whose sections cannot be read is a failure,
/// not a skip.
pub fn sections(pdk: Pdk) -> Option<Vec<String>> {
    let pdks = pdks()?;
    match pdks.sections(pdk) {
        Ok(sections) => Some(sections),
        Err(e) => panic!("cannot read the sections of {}: {e}", pdk.name()),
    }
}

/// Relative and absolute slack for comparing with a value ngspice prints
/// with six significant digits.
pub fn close(actual: f64, printed: f64) -> bool {
    (actual - printed).abs() <= 1e-5 * actual.abs().max(printed.abs()).max(1e-30)
}
