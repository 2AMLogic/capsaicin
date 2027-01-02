#!/usr/bin/env bash
# Regenerates the *.expected files with ngspice as the oracle.
#
# `operating_points.sh` holds the deck format and the loop.
# `tests/newton_oracle.rs` and, through the link in `tests/newton_bsim4_decks`,
# `tests/newton_bsim4_oracle.rs` compare the operating points found here
# against the values.
#
# Usage: tests/newton_decks/update_expected.sh   (NGSPICE=/path/to/ngspice to override)
set -euo pipefail
cd "$(dirname "$0")"
exec bash ./operating_points.sh
