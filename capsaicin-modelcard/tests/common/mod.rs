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

use capsaicin_device_oracle::ngspice;
use capsaicin_modelcard::{Instance, Library, Pdk, Pdks, ResolvedInstance};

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

/// The ngspice the comparison runs, as the shared resolver identifies it,
/// and where its path came from.
#[derive(Clone, Debug)]
pub struct Oracle {
    /// The oracle: the binary to run and the banner it prints.
    pub identified: ngspice::Oracle,
    /// Where the path came from, for the record.
    pub source: &'static str,
}

/// The ngspice to run. `CAPSAICIN_NGSPICE` names a binary; otherwise the
/// repository's pinned oracle, `tools/oracle/ngspice`, when it is present,
/// supplies the verified binary it built, and the comparison runs the pin
/// or not at all; without the script, `ngspice` on `PATH`. The shared
/// resolver identifies the chosen path, so a path that is the wrapper
/// gives the binary it provides, the one to run for a deck's `.spiceinit`
/// to apply. The path is chosen here because the resolver looks for the
/// wrapper in the working directory, which is this crate's, not the
/// repository's.
pub fn ngspice() -> Option<Oracle> {
    let (path, source) = if let Some(path) = std::env::var_os(ngspice::NGSPICE_ENV) {
        (PathBuf::from(path), "CAPSAICIN_NGSPICE")
    } else {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/oracle/ngspice");
        if script.is_file() {
            (script, "tools/oracle/ngspice")
        } else {
            (PathBuf::from("ngspice"), "ngspice on PATH")
        }
    };
    match ngspice::Oracle::with_version(path) {
        Ok(identified) => Some(Oracle { identified, source }),
        Err(e) => {
            eprintln!("skipping: no ngspice oracle from {source}: {e}");
            None
        }
    }
}

/// The pinned oracle, or `None` with the reason printed.
pub fn oracle() -> Option<Oracle> {
    let oracle = ngspice();
    if oracle.is_none() {
        eprintln!("skipping: no ngspice oracle; see CAPSAICIN_NGSPICE");
    }
    oracle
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
    // The identified binary, never the oracle script, which adds `-n`: run
    // the way the PDK's own decks are run, in a directory that holds the
    // PDK's settings, so that sky130's apply.
    let status = Command::new(&oracle.identified.path)
        .arg("-b")
        .arg("-o")
        .arg(&output)
        .arg(&deck)
        .current_dir(&dir)
        .status()
        .map_err(|e| format!("cannot run {}: {e}", oracle.identified.path.display()))?;
    let text = std::fs::read_to_string(&output).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    if !status.success() || text.contains("Simulation interrupted") || text.contains("aborted") {
        return Err(format!("ngspice failed on {}:\n{text}", deck.display()));
    }
    Ok(text)
}

/// The reader on `text`, written to a file in a scratch directory of its
/// own, which is removed afterwards; `tag` names the directory.
pub fn load_text(tag: &str, text: &str) -> Library {
    let dir = scratch_dir(tag);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("deck.spice");
    std::fs::write(&file, text).unwrap();
    let lib = Library::load(&file).unwrap_or_else(|e| panic!("loading the deck: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    lib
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

/// `deck` with its first `from` changed to `to`, which it must hold.
pub fn changed(deck: &str, from: &str, to: &str) -> String {
    let changed = deck.replacen(from, to, 1);
    assert_ne!(changed, deck, "the deck has no {from}");
    changed
}

/// What the reader needs from a deck: its model, parameters and
/// subcircuits, which are everything before the control block.
pub fn definitions(deck: &str) -> String {
    let before = deck.split(".control").next().unwrap();
    format!("{before}.end\n")
}

pub fn resolve(lib: &Library, instance: &Instance) -> ResolvedInstance {
    lib.resolve(instance)
        .unwrap_or_else(|e| panic!("resolving {}: {e}", instance.name))
}

/// A scalar from a control-block print command.
pub fn scalar(out: &str, name: &str) -> Option<f64> {
    let prefix = format!("{name} =");
    out.lines()
        .find_map(|line| line.strip_prefix(&prefix))?
        .trim()
        .parse()
        .ok()
}

/// The value ngspice printed for a MOSFET parameter.
pub fn printed(out: &str, mos: &str, param: &str) -> Option<f64> {
    scalar(out, &format!("@{mos}[{param}]"))
}
