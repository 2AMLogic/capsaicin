#!/usr/bin/env bash
# With the pinned oracle and compiler, a transient that aborts at 2 ns
# still prints its four measurements. The recorder must reject it.
set -euo pipefail
decks="$(cd "$(dirname "$0")" && pwd)"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
copied="$scratch/capsaicin-verilog-a-devices/tests/gmin_decks"
mkdir -p "$copied"
ln -s "$decks/../../../capsaicin-verilog-a" "$scratch/capsaicin-verilog-a"
cp "$decks/update_expected.sh" "$decks/"*.expected "$decks/divider.sp" "$copied"
awk '/^\.control/ {
        print "I3 0 bad 1u"
        print "B3 bad 0 I=V(bad)*(time < 2n)"
      }
      { print }' "$decks/capacitor.sp" >"$copied/capacitor.sp"
if "$copied/update_expected.sh" >"$scratch/log" 2>&1; then
  echo "the recorder accepted an aborted transient" >&2
  exit 1
fi
if ! grep -Fq 'tran simulation(s) aborted' "$scratch/log" ||
   [[ "$(grep -c '^record_' "$scratch/log")" != 4 ]] ||
   ! grep -Fq 'capacitor: expected four values and a trace reaching 5 ns' "$scratch/log"; then
  cat "$scratch/log" >&2
  exit 1
fi
for name in capacitor divider; do
  cmp "$decks/$name.expected" "$copied/$name.expected"
done
