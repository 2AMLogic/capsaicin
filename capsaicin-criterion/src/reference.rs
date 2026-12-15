//! The reference: the pinned ngspice oracle, as `tools/oracle/ngspice
//! --version` reports it.

use std::path::Path;
use std::process::{Command, Stdio};

/// The wrapper that provides the oracle, from the root of the checkout.
const WRAPPER: &str = "tools/oracle/ngspice";

/// The reference the oracle pins, as its wrapper reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    Pinned {
        version: String,
        configure: String,
        pin: String,
    },
    /// Why it could not be read; a number from such a run is not published.
    Unresolved { why: String },
}

/// Reads the banner `tools/oracle/ngspice --version` prints: the version,
/// the pin and the build options. Anything else is an error saying which line
/// is missing.
pub fn parse(banner: &str) -> Result<Reference, String> {
    let line = |prefix: &str, missing: &str| {
        banner
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| missing.to_owned())
    };
    Ok(Reference::Pinned {
        version: line("ngspice ", "no `ngspice <version>` line")?.to_owned(),
        pin: line("pin ", "no `pin <url>` line")?.to_owned(),
        configure: line("configure ", "no `configure <options>` line")?.to_owned(),
    })
}

/// Asks `tools/oracle/ngspice --version` in the checkout rooted at `root`.
/// The script builds the oracle on first use, with its progress on stderr.
/// When it fails, the reference is unresolved, saying how it failed.
pub fn pinned(root: &Path) -> Reference {
    let wrapper = root.join(WRAPPER);
    if !wrapper.is_file() {
        return Reference::Unresolved {
            why: format!("{WRAPPER} is not in this tree"),
        };
    }
    let output = Command::new(&wrapper)
        .arg("--version")
        .current_dir(root)
        .stderr(Stdio::inherit())
        .output();
    match output {
        Ok(output) if output.status.success() => {
            match parse(&String::from_utf8_lossy(&output.stdout)) {
                Ok(reference) => reference,
                Err(why) => Reference::Unresolved {
                    why: format!("{WRAPPER} --version printed no reference: {why}"),
                },
            }
        }
        Ok(output) => Reference::Unresolved {
            why: format!("{WRAPPER} --version failed with {}", output.status),
        },
        Err(error) => Reference::Unresolved {
            why: format!("{WRAPPER} --version did not run: {error}"),
        },
    }
}
