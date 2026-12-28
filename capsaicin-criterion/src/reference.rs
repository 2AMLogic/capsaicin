//! The reference: the pinned ngspice oracle, as `tools/oracle/ngspice
//! --version` reports it.

use std::path::Path;
use std::process::{Command, Stdio};

use capsaicin_device_oracle::identify::{wrapper_version, Wrapper};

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

/// The reference in what the wrapper said of itself. It must have told its
/// pin and its build options; the error says which line is missing.
fn reference(wrapper: Wrapper) -> Result<Reference, String> {
    let told = |value: Option<String>, missing: &str| {
        value
            .filter(|value| !value.is_empty())
            .ok_or_else(|| missing.to_owned())
    };
    Ok(Reference::Pinned {
        version: wrapper.version,
        pin: told(wrapper.pin, "no `pin <url>` line")?,
        configure: told(wrapper.configure, "no `configure <options>` line")?,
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
        Ok(output) if output.status.success() => wrapper_version(&wrapper, &output)
            .ok_or_else(|| {
                "no `ngspice <release>` first line with a `binary <path>` line".to_owned()
            })
            .and_then(|(_, wrapper)| reference(wrapper))
            .unwrap_or_else(|why| Reference::Unresolved {
                why: format!("{WRAPPER} --version printed no reference: {why}"),
            }),
        Ok(output) => Reference::Unresolved {
            why: format!("{WRAPPER} --version failed with {}", output.status),
        },
        Err(error) => Reference::Unresolved {
            why: format!("{WRAPPER} --version did not run: {error}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrapper(configure: Option<&str>, pin: Option<&str>) -> Wrapper {
        Wrapper {
            path: WRAPPER.into(),
            version: "0.0.0".to_owned(),
            configure: configure.map(str::to_owned),
            pin: pin.map(str::to_owned),
        }
    }

    #[test]
    fn the_reference_is_what_the_wrapper_told() {
        assert_eq!(
            reference(wrapper(
                Some("--with-x=no"),
                Some("https://example.invalid/lock")
            )),
            Ok(Reference::Pinned {
                version: "0.0.0".to_owned(),
                configure: "--with-x=no".to_owned(),
                pin: "https://example.invalid/lock".to_owned(),
            })
        );
    }

    #[test]
    fn a_wrapper_that_told_no_pin_or_no_configure_is_unresolved() {
        for pin in [None, Some("")] {
            assert_eq!(
                reference(wrapper(Some("--with-x=no"), pin)),
                Err("no `pin <url>` line".to_owned())
            );
        }
        for configure in [None, Some("")] {
            assert_eq!(
                reference(wrapper(configure, Some("https://example.invalid/lock"))),
                Err("no `configure <options>` line".to_owned())
            );
        }
    }
}
