#!/usr/bin/env bash
# A stand-in for a launcher script that is not the repository's wrapper: its
# --version prints the oracle's banner and names no binary, and anything else
# runs the oracle, fake-ngspice.sh beside it. capsaicin-profile measures it as
# the oracle it runs; capsaicin-bench refuses it.
if [ "${1:-}" = --version ]; then
    echo "** ngspice-47 : Circuit level simulation program"
    exit 0
fi
exec "$(cd "$(dirname "$0")" && pwd -P)/fake-ngspice.sh" "$@"
