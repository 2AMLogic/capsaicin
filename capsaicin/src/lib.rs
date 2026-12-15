//! capsaicin: a from-scratch circuit simulator in the SPICE problem class.
//!
//! This release holds the crate name and contains no functionality. See
//! <https://github.com/2AMLogic/capsaicin> for the plan and status.

/// Deliberate clippy failure: the CI clippy job must go red on this.
pub fn always_true() -> bool {
    let value = true;
    if value == true {
        true
    } else {
        false
    }
}
