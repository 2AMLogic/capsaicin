#!/usr/bin/env bash
# A stand-in for the oracle in capsaicin-profile's corpus tests. It answers
# the banner probe and the wrapper's --version as the pinned oracle does, so
# that the corpus command takes it for the wrapper and its binary in one;
# to a batch run it prints a recorded ngspice output, chosen by the FAKE_
# word the deck carries:
#
#   FAKE_PRINT    the plain batch run prints the transient log and exits 0
#   FAKE_REFUSED  the plain run prints "no simulations run!" and exits 1;
#                 with -r, the transient log and exit 0
#   FAKE_NONZERO  the plain run runs the operating point alone, prints its
#                 accounting and exits 1; with -r, the transient log
#   FAKE_NOACCT   no accounting block in either mode
here=$(cd "$(dirname "$0")" && pwd -P)
case "${1:-}" in
--version)
    echo "ngspice 47"
    echo "pin https://example.invalid/pin"
    echo "configure --disable-openmp"
    echo "binary $here/$(basename "$0")"
    exit 0
    ;;
--version-full)
    echo "** ngspice-47 : Circuit level simulation program"
    echo "** Compiled with KLU Direct Linear Solver"
    echo "** Creation Date: Tue Dec 15 11:22:43 UTC 2026"
    exit 0
    ;;
esac
deck=${!#}
rawfile=no
for arg in "$@"; do
    [ "$arg" = "-r" ] && rawfile=yes
done
mode=$(grep -o "FAKE_[A-Z_]*" "$deck" | head -n 1)
transient() { cat "$here/tran_only_rawfile.log"; }
case "$mode" in
FAKE_NOACCT)
    echo "Circuit: fake"
    echo "Doing analysis at TEMP = 27.000000 and TNOM = 27.000000"
    exit 0
    ;;
FAKE_PRINT) transient; exit 0 ;;
FAKE_REFUSED)
    if [ "$rawfile" = yes ]; then transient; else cat "$here/tran_only_plain.log"; exit 1; fi
    ;;
FAKE_NONZERO)
    if [ "$rawfile" = yes ]; then transient; else cat "$here/op_only.log"; exit 1; fi
    ;;
*) echo "fake-ngspice: no FAKE_ word in $deck" >&2; exit 2 ;;
esac
