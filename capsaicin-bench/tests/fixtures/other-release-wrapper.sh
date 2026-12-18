#!/usr/bin/env bash
# A stand-in for the repository's wrapper that names another release than its
# binary reports: --version claims ngspice 46 and provides fake-ngspice.sh
# beside it, whose banner says ngspice-47. capsaicin-bench and
# capsaicin-profile must both refuse it.
here=$(cd "$(dirname "$0")" && pwd -P)
if [ "${1:-}" = --version ]; then
    echo "ngspice 46"
    echo "pin https://example.invalid/pin"
    echo "configure --disable-openmp"
    echo "binary $here/fake-ngspice.sh"
    exit 0
fi
exit 2
