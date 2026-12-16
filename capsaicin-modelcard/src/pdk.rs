//! Finding installed PDKs and loading their MOSFET libraries.
//!
//! The PDKs come from [2AMLogic/pdks], which fetches sky130 and gf180mcu
//! at pinned revisions into `<prefix>/<pdk>/` and exports `PDK_ROOT` in
//! the `env.sh` it writes. Nothing of a PDK is vendored here: the reader
//! needs the installed files.
//!
//! [2AMLogic/pdks]: https://github.com/2AMLogic/pdks
//!
//! ```text
//! git clone https://github.com/2AMLogic/pdks && cd pdks
//! ./bootstrap.sh --pdk sky130,gf180mcu --prefix "$HOME/pdks"
//! . "$HOME/pdks/env.sh"      # sets PDK_ROOT and puts the pinned ngspice on PATH
//! ```
//!
//! The two libraries are laid out differently, and the loader follows each
//! one's own entry points:
//!
//! - sky130: `.lib "<prefix>/sky130/sky130A/libs.tech/ngspice/sky130.lib.spice" <corner>`.
//!   Every device is a subcircuit and every model family lives inside its
//!   wrapper; the library sets `.option scale=1u`, so sizes are in
//!   micrometres, as in the PDK's own decks.
//! - gf180mcu: `.include ".../gf180mcu_fd_pr/models/ngspice/design.spice"`
//!   then `.lib ".../sm141064.spice" <corner>`. The 3.3 V devices are model
//!   families an `M` line names directly (and, in `fets_mm`, subcircuits
//!   that add mismatch); the 5 V and 6 V devices are subcircuits. No
//!   scale is set, so sizes are in metres with their suffixes.

use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::library::{Library, LibraryBuilder};
use crate::resolve::BinRule;

/// An installed pair of PDKs, as `2AMLogic/pdks` lays them out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pdks {
    root: PathBuf,
}

/// Which PDK a library or deck belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pdk {
    Sky130,
    Gf180mcu,
}

impl Pdk {
    /// Every name the PDK answers to.
    pub const ALL: [Pdk; 2] = [Pdk::Sky130, Pdk::Gf180mcu];

    pub fn name(self) -> &'static str {
        match self {
            Pdk::Sky130 => "sky130",
            Pdk::Gf180mcu => "gf180mcu",
        }
    }

    /// The `.lib` sections that hold MOSFETs, in the order the PDK lists
    /// them.
    pub fn corners(self) -> [&'static str; 5] {
        match self {
            Pdk::Sky130 => ["tt", "ss", "ff", "sf", "fs"],
            Pdk::Gf180mcu => ["typical", "ss", "ff", "sf", "fs"],
        }
    }
}

impl Pdks {
    /// Reads `PDK_ROOT`, the variable `2AMLogic/pdks`'s `env.sh` exports.
    pub fn from_env() -> Result<Self, Error> {
        let root = std::env::var_os("PDK_ROOT")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                Error::new(
                    "PDK_ROOT is not set; install the PDKs with 2AMLogic/pdks and source its env.sh",
                )
            })?;
        Self::at(PathBuf::from(root))
    }

    /// Uses a prefix directly.
    pub fn at(root: impl Into<PathBuf>) -> Result<Self, Error> {
        let pdks = Self { root: root.into() };
        for pdk in Pdk::ALL {
            for file in pdks.entry_files(pdk) {
                if !file.is_file() {
                    return Err(Error::new(format!(
                        "{} is not installed under {} (missing {})",
                        pdk.name(),
                        pdks.root.display(),
                        file.display()
                    )));
                }
            }
        }
        Ok(pdks)
    }

    /// The install prefix.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The files a PDK's MOSFET library is loaded from.
    pub fn entry_files(&self, pdk: Pdk) -> Vec<PathBuf> {
        match pdk {
            Pdk::Sky130 => vec![self.sky130_lib()],
            Pdk::Gf180mcu => vec![self.gf180mcu_design(), self.gf180mcu_models()],
        }
    }

    /// `sky130A/libs.tech/ngspice/sky130.lib.spice`.
    pub fn sky130_lib(&self) -> PathBuf {
        self.root
            .join("sky130/sky130A/libs.tech/ngspice/sky130.lib.spice")
    }

    /// `gf180mcu_fd_pr/models/ngspice/design.spice`.
    pub fn gf180mcu_design(&self) -> PathBuf {
        self.root
            .join("gf180mcu/gf180mcu_fd_pr/models/ngspice/design.spice")
    }

    /// `gf180mcu_fd_pr/models/ngspice/sm141064.spice`.
    pub fn gf180mcu_models(&self) -> PathBuf {
        self.root
            .join("gf180mcu/gf180mcu_fd_pr/models/ngspice/sm141064.spice")
    }

    /// Loads a PDK's MOSFET library for one corner, by the entry points
    /// its own example decks use, and with the bin rule its own ngspice
    /// settings select: sky130's `spinit` turns on HSPICE compatibility, so
    /// it is read per finger; gf180mcu sets nothing and is read in
    /// ngspice's default mode.
    pub fn library(&self, pdk: Pdk, corner: &str) -> Result<Library, Error> {
        match pdk {
            Pdk::Sky130 => Library::load_section(self.sky130_lib(), corner)
                .map(|lib| lib.with_bin_rule(BinRule::Hspice)),
            Pdk::Gf180mcu => LibraryBuilder::new()
                .include(self.gf180mcu_design())
                .lib_section(self.gf180mcu_models(), corner)
                .load(),
        }
    }

    /// How [`library`](Self::library) picks bins for a PDK.
    pub fn bin_rule(pdk: Pdk) -> BinRule {
        match pdk {
            Pdk::Sky130 => BinRule::Hspice,
            Pdk::Gf180mcu => BinRule::Ngspice,
        }
    }

    /// The `.lib` section names of a PDK's library file, in order.
    pub fn sections(&self, pdk: Pdk) -> Result<Vec<String>, Error> {
        let file = match pdk {
            Pdk::Sky130 => self.sky130_lib(),
            Pdk::Gf180mcu => self.gf180mcu_models(),
        };
        Library::section_names(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_pdk_root_the_reason_is_named() {
        // The variable is absent in CI; when a developer has it set, the
        // lookup still succeeds or fails for the right reason.
        match std::env::var_os("PDK_ROOT") {
            Some(root) => assert_eq!(Pdks::from_env().unwrap().root(), Path::new(&root)),
            None => assert_eq!(
                Pdks::from_env().unwrap_err().message(),
                "PDK_ROOT is not set; install the PDKs with 2AMLogic/pdks and source its env.sh"
            ),
        }
    }

    #[test]
    fn an_empty_prefix_names_the_missing_file() {
        let dir =
            std::env::temp_dir().join(format!("capsaicin-modelcard-pdk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let err = Pdks::at(&dir).unwrap_err();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            err.to_string(),
            format!(
                "sky130 is not installed under {} (missing {})",
                dir.display(),
                dir.join("sky130/sky130A/libs.tech/ngspice/sky130.lib.spice")
                    .display()
            )
        );
    }
}
