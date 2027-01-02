#!/usr/bin/env bash
# Regenerates the *.expected files with ngspice as the oracle.
#
# `operating_points.sh` holds the deck format and the loop.
# `tests/oracle.rs` compares the operating points found here, with the
# generated devices, against the values.
#
# Usage: tests/oracle_decks/update_expected.sh   (NGSPICE=/path/to/ngspice to override;
#        the pinned oracle is tools/oracle/ngspice at the repository root)
set -euo pipefail
cd "$(dirname "$0")"
exec bash ./operating_points.sh -n
