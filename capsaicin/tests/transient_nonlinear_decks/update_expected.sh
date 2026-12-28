#!/usr/bin/env bash
# Regenerates the outputs of the pinned oracle that
# tests/transient_nonlinear_oracle.rs compares with: one binary raw file
# per deck beside this script. The circuits are built here from blocks, so
# each deck names the block its nonlinear element stands for.
#
# Usage: capsaicin/tests/transient_nonlinear_decks/update_expected.sh
set -euo pipefail
cd "$(dirname "$0")"
root="$(cd ../../.. && pwd)"
ngspice="$root/tools/oracle/ngspice"
"$ngspice" --version | grep -m1 '^ngspice'
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

for deck in *.sp; do
    name="${deck%.sp}"
    cp "$deck" "$tmp/$deck"
    (cd "$tmp" && "$ngspice" -b -r "$name.raw" "$deck" >"$name.log" 2>&1) \
        || { cat "$tmp/$name.log" >&2; exit 1; }
    # Keep the oracle version and remove the wall-clock timestamp so a
    # rerun with the same values leaves the fixtures byte-identical.
    python3 - "$tmp/$name.raw" >"$name.raw" <<'PY'
import re, sys
data = open(sys.argv[1], 'rb').read()
head, body = data.split(b'Binary:\n', 1)
head = re.sub(rb'(?m)^Date:.*\n', b'', head)
head = re.sub(rb'(?m)^(Command: ngspice-[^,\n]+),.*$', rb'\1', head)
sys.stdout.buffer.write(head + b'Binary:\n' + body)
PY
    echo "$name.raw"
done
