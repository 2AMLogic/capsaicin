#!/usr/bin/env bash
# A stand-in for the oracle in capsaicin-bench's tests. It reads the deck it is
# given and answers as ngspice would: one VARIANT line per `echo VARIANT`
# command of the deck's control block, and an accounting block when asked for
# it. FAKE_FAIL_ID names a variant that prints nothing, as a failed run does.
# It answers the wrapper's --version and the banner probe like the pinned oracle.
case "${1:-}" in
--version)
    echo "ngspice 47"
    echo "pin https://example.invalid/pin"
    echo "configure --disable-openmp"
    echo "binary $(cd "$(dirname "$0")" && pwd -P)/$(basename "$0")"
    exit 0
    ;;
--version-full)
    echo "** ngspice-47 : Circuit level simulation program"
    echo "** Compiled with KLU Direct Linear Solver"
    exit 0
    ;;
esac
deck=${!#}
case " $* " in
*" -D acct "*)
    echo "Number of lines in the deck = 20"
    echo "Netlist loading time = 0.01"
    echo "Circuit Equations = 12"
    echo "Total analysis time (seconds) = 0.02"
    exit 0
    ;;
esac
grep -o "echo VARIANT [0-9]* " "$deck" | while read -r _ _ id _; do
    [ "${FAKE_FAIL_ID:-}" = "$id" ] && continue
    echo "VARIANT $id 1.5 2.5"
done
exit 0
