#!/usr/bin/env bash
# A stand-in for the repository's wrapper that names a release which is only
# a suffix of the one its binary reports: --version claims ngspice 7 and
# provides fake-ngspice.sh beside it, whose banner says ngspice-47.
# capsaicin-bench and capsaicin-profile must both refuse it.
here=$(cd "$(dirname "$0")" && pwd -P)
if [ "${1:-}" = --version ]; then
    echo "ngspice 7"
    echo "pin https://example.invalid/pin"
    echo "configure --disable-openmp"
    echo "binary $here/fake-ngspice.sh"
    exit 0
fi
exit 2
