#!/usr/bin/env bash
# Regenerates the outputs of the pinned oracle that tests/transient_oracle.rs
# compares with: one binary raw file per deck.
#
# The decks are the four transient decks of corpus/decks/generic/ that hold
# linear elements only, and the decks beside this script. Two of the corpus
# decks run for 100,000 and 22,000 points at their default step ceiling, so
# their raw files keep a selection of vectors and every k-th point (the last
# always); `thinned` below records k for each.
#
# Usage: capsaicin/tests/transient_decks/update_expected.sh
set -euo pipefail
cd "$(dirname "$0")"
root="$(cd ../../.. && pwd)"
ngspice="$root/tools/oracle/ngspice"
"$ngspice" --version | grep -m1 '^ngspice'
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

generic="$root/corpus/decks/generic"

# run_deck NAME DECK [SAVE] [KEEP]: the oracle's raw file of the deck, with
# the vectors of SAVE when given and every KEEP-th point when given.
run_deck() {
    local name="$1" deck="$2" save="${3:-}" keep="${4:-}"
    if [ -n "$save" ]; then
        sed "s/^\.end\$/.save $save\n.end/" "$deck" >"$tmp/$name.sp"
    else
        cp "$deck" "$tmp/$name.sp"
    fi
    (cd "$tmp" && "$ngspice" -b -r "$name.raw" "$name.sp" >"$name.log" 2>&1) \
        || { cat "$tmp/$name.log" >&2; exit 1; }
    if [ -n "$keep" ]; then
        python3 - "$tmp/$name.raw" "$keep" >"$name.raw" <<'PY'
import struct, sys
data = open(sys.argv[1], 'rb').read()
keep = int(sys.argv[2])
head, _, body = data.partition(b'Binary:\n')
lines = head.split(b'\n')
for i, line in enumerate(lines):
    if line.startswith(b'No. Points:'):
        points = int(line.split(b':')[1])
        lines[i] = b'No. Points: %10d' % ((points - 1) // keep + 1)
variables = sum(1 for l in lines if l.strip()[:1].isdigit())
rows = [body[o:o + 8 * variables] for o in range(0, len(body), 8 * variables)]
kept = rows[keep - 1::keep]
if (len(rows) - 1) % keep != 0:
    kept.append(rows[-1])
sys.stdout.buffer.write(b'\n'.join(lines) + b'Binary:\n' + b''.join(kept))
PY
    else
        cp "$tmp/$name.raw" "$name.raw"
    fi
    echo "$name.raw $(stat -c %s "$name.raw") bytes"
}

run_deck rc-step-tran "$generic/rc-step-tran.spice"
run_deck rc-ladder-40-tran "$generic/rc-ladder-40-tran.spice" "v(in) v(n10) v(n20) v(n30) v(n40) i(v1)" 10
run_deck rlc-ringdown-tran "$generic/rlc-ringdown-tran.spice" "" 10
run_deck opamp-macro-tran "$generic/opamp-macro-tran.spice"
for deck in *.sp; do
    run_deck "${deck%.sp}" "$deck"
done
