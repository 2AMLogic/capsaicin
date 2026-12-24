#!/usr/bin/env bash
# A stand-in for a launcher script that is not the repository's wrapper: its
# --version prints the oracle's banner and names no binary, and anything else
# runs the oracle, ngspice beside it. The harness keeps it as the oracle it
# was given, as it did before it knew the wrapper.
if [ "${1:-}" = --version ]; then
    echo "** ngspice-47 : Circuit level simulation program"
    echo "** Compiled with KLU Direct Linear Solver"
    exit 0
fi
exec "$(cd "$(dirname "$0")" && pwd -P)/ngspice" "$@"
