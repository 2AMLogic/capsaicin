#!/usr/bin/env bash
# Regenerate from the repository root with capsaicin/tests/dc_decks/update_expected.sh.
# Keep ngspice-47's vectors and values verbatim. Drop the date and build timestamp.
set -euo pipefail
cd "$(dirname "$0")"
oracle=../../../tools/oracle/ngspice
"$oracle" --version
export SPICE_ASCIIRAWFILE=1
for deck in ../../../corpus/decks/generic/rc-divider-op.spice *.sp; do
    name=$(basename "$deck")
    raw="${name%.*}.raw"
    "$oracle" -b -r "$raw" "$deck"
    sed -i -e '/^Date:/d' -e 's/^\(Command: ngspice-[0-9]*\),.*/\1/' -e 's/[[:space:]]*$//' "$raw"
done
