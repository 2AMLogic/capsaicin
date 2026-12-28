#!/usr/bin/env bash
# Regenerates the outputs of the pinned oracle that tests/transient_oracle.rs
# compares with: one binary raw file per deck.
#
# The decks are the four transient decks of corpus/decks/generic/ that hold
# linear elements only, and the decks beside this script. Two of the corpus
# runs are long. For those the fourth argument keeps the first 100 points
# (including the source edges at start-up), every k-th point and the last.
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
    if [ "$name" = sine-capacitor-startup ]; then
        # Keep the candidate's wide ceiling. Resolve its 3 ns check point
        # separately in the oracle so there is no interpolation at that time.
        sed -e 's/^\.tran .*$/.tran 100n 3n 0 1p/' \
            -e 's/^\.end$/.save i(v1)\n.options reltol=1e-7 chgtol=1e-18\n.end/' \
            "$deck" >"$tmp/$name.sp"
    elif [ "$name" = balanced-capacitor-currents ]; then
        sed -e 's/^\.tran .*$/.tran 10p 100n 0 1p/' \
            -e 's/^\.end$/.save i(vsense)\n.options reltol=1e-7 chgtol=1e-18\n.end/' \
            "$deck" >"$tmp/$name.sp"
    elif [ "$name" = coupled-inductors-tran ] || [ "$name" = narrow-pulse-tran ]; then
        # Resolve the curvature of the responses during the short edges.
        sed 's/^\.end$/.options reltol=1e-6 chgtol=1e-18\n.end/' "$deck" >"$tmp/$name.sp"
    elif [ -n "$save" ]; then
        sed "s/^\.end\$/.save $save\n.end/" "$deck" >"$tmp/$name.sp"
    else
        cp "$deck" "$tmp/$name.sp"
    fi
    (cd "$tmp" && "$ngspice" -b -r "$name.raw" "$name.sp" >"$name.log" 2>&1) \
        || { cat "$tmp/$name.log" >&2; exit 1; }
    # Keep the oracle version and remove wall-clock and build timestamps
    # so a rerun with the same values leaves the fixtures byte-identical.
    python3 - "$tmp/$name.raw" "${keep:-1}" >"$name.raw" <<'PY'
import re, sys
data = open(sys.argv[1], 'rb').read()
keep = int(sys.argv[2])
head, body = data.split(b'Binary:\n', 1)
head = re.sub(rb'(?m)^Date:.*\n', b'', head)
head = re.sub(rb'(?m)^(Command: ngspice-[^,\n]+),.*$', rb'\1', head)
points = int(re.search(rb'No. Points:\s*(\d+)', head)[1])
stride = 8 * int(re.search(rb'No. Variables:\s*(\d+)', head)[1])
assert len(body) == stride * points
kept = [body[i*stride:(i+1)*stride] for i in range(points)
        if i < 100 or (i + 1) % keep == 0 or i == points - 1]
head = re.sub(rb'No. Points:\s*\d+', b'No. Points: %d' % len(kept), head)
sys.stdout.buffer.write(head + b'Binary:\n' + b''.join(kept))
PY
    echo "$name.raw"
}

run_deck rc-step-tran "$generic/rc-step-tran.spice"
run_deck rc-ladder-40-tran "$generic/rc-ladder-40-tran.spice" "v(in) v(n10) v(n20) v(n30) v(n40) i(v1)" 10
run_deck rlc-ringdown-tran "$generic/rlc-ringdown-tran.spice"
run_deck opamp-macro-tran "$generic/opamp-macro-tran.spice"
# The positive feedback amplifies phase and growth-rate error over 3 ms.
# Keep the deck unchanged except for the shared explicit step ceiling.
sed 's/^\.tran 5u 3m$/.tran 5u 3m 0 100n/' "$generic/opamp-macro-tran.spice" >"$tmp/opamp.sp"
run_deck opamp-refined "$tmp/opamp.sp" "" 5
for deck in *.sp; do
    case "$deck" in
        sine-capacitor-startup.sp) keep=10000 ;;
        balanced-capacitor-currents.sp) keep=20 ;;
        *) keep=1 ;;
    esac
    run_deck "${deck%.sp}" "$deck" "" "$keep"
done
