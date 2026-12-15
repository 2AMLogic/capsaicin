#!/usr/bin/env bash
# Run one Monte Carlo oracle deck with ngspice and collect its samples
# (docs/monte-carlo.md, section 4). The deck is rendered into OUT and run
# there; OUT/samples.txt then holds one SAMPLE line per run.
#
# usage: run.sh <deck> [out-directory]
#   deck: distribution-functions, gf180mcu-process, gf180mcu-mismatch,
#         sky130-mismatch or sky130-process
# environment:
#   N             samples per deck (default 10000)
#   GF180_MODELS  directory holding design.spice and sm141064.spice
#   SKY130_A     the sky130A root (needed by the sky130 decks only)
#   NGSPICE       the ngspice binary (default ngspice)
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
deck="${1:?usage: run.sh <deck> [out-directory]}"
out="${2:-$PWD/$deck}"
: "${N:=10000}"
: "${NGSPICE:=ngspice}"
[[ -f "$here/$deck.cir" ]] || { echo "run.sh: no deck named $deck" >&2; exit 2; }

render=(-e "s|@N@|$N|g")
[[ -n "${GF180_MODELS:-}" ]] && render+=(-e "s|@GF180_MODELS@|$GF180_MODELS|g")
[[ -n "${SKY130_A:-}" ]] && render+=(-e "s|@SKY130_A@|$SKY130_A|g")

mkdir -p "$out"
sed "${render[@]}" "$here/$deck.cir" > "$out/deck.cir"
if grep -q '@[A-Z0-9_]*@' "$out/deck.cir"; then
  for missing in $(grep -o '@[A-Z0-9_]*@' "$out/deck.cir" | sort -u); do
    name="${missing#@}"
    echo "run.sh: $deck needs ${name%@} set to the path it stands for" >&2
  done
  exit 2
fi

(cd "$out" && "$NGSPICE" -b -n deck.cir > ngspice.log 2>&1)
grep '^SAMPLE' "$out/ngspice.log" > "$out/samples.txt" || true
echo "$deck: $(wc -l < "$out/samples.txt") of $N samples in $out/samples.txt"
