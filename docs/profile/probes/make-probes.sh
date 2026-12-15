#!/usr/bin/env bash
# The probe decks of docs/profile.md, "How the estimates were checked" (checks
# 4 and 6), written from the committed corpus decks by the edits named there.
#
# usage: docs/profile/probes/make-probes.sh OUTDIR [--run]
#
# Writes OUTDIR/<probe>.sp for each probe. With --run, also profiles each one
# once under the pinned oracle and writes OUTDIR/<probe>.json:
#
#   capsaicin-profile --ngspice "$(tools/oracle/ngspice --path)" \
#       --no-spiceinit --min-coverage 0 --output OUTDIR/<probe>.json OUTDIR/<probe>.sp
#
# The empty deck is profiled five times (empty-1.json to empty-5.json). The
# reports of the original session were not kept; run this to get new ones.
set -euo pipefail

out=${1:?usage: make-probes.sh OUTDIR [--run]}
run=${2:-}
root=$(cd "$(dirname "$0")/../../.." && pwd -P)
ring1001=$root/corpus/decks/generic/ring-osc-1001-tran-long.spice
ring101=$root/corpus/decks/generic/ring-osc-101-tran.spice
mkdir -p "$out"

# check 4: a title line and .end
printf 'empty deck\n.end\n' >"$out/empty.sp"

# check 6, the 1001-stage ring (KLU) cut to 12 ns: 1 208 points
sed 's/^\.tran 10p 1\.2u$/.tran 10p 12n/' "$ring1001" >"$out/ring1001-12n.sp"
# the same, .save line removed
sed '/^\.save /d' "$out/ring1001-12n.sp" >"$out/ring1001-12n-nosave.sp"
# the same, .save v(x0) alone
sed 's/^\.save .*$/.save v(x0)/' "$out/ring1001-12n.sp" >"$out/ring1001-12n-save-x0.sp"
# the same, .options klu removed (SPARSE 1.3)
sed '/^\.options klu$/d' "$out/ring1001-12n.sp" >"$out/ring1001-12n-sparse.sp"
# the 101-stage ring as committed (SPARSE 1.3), and with .options klu added
cp "$ring101" "$out/ring101.sp"
sed 's/^\.tran /.options klu\n.tran /' "$ring101" >"$out/ring101-klu.sp"

probes=(ring1001-12n ring1001-12n-nosave ring1001-12n-save-x0 ring1001-12n-sparse ring101 ring101-klu)
for probe in "${probes[@]}"; do
  [ -s "$out/$probe.sp" ] || { echo "make-probes: $probe.sp is empty" >&2; exit 1; }
done
grep -q '^\.tran 10p 12n$' "$out/ring1001-12n.sp" || { echo "make-probes: the .tran edit did not apply" >&2; exit 1; }
! grep -q '^\.options klu$' "$out/ring1001-12n-sparse.sp" || { echo "make-probes: .options klu is still there" >&2; exit 1; }
grep -q '^\.options klu$' "$out/ring101-klu.sp" || { echo "make-probes: .options klu was not added" >&2; exit 1; }

if [ "$run" = --run ]; then
  ngspice=$("$root/tools/oracle/ngspice" --path)
  prof=(cargo run --release -q -p capsaicin-profile --manifest-path "$root/Cargo.toml" --)
  for probe in "${probes[@]}"; do
    "${prof[@]}" --ngspice "$ngspice" --no-spiceinit --min-coverage 0 --output "$out/$probe.json" "$out/$probe.sp" >/dev/null
  done
  for n in 1 2 3 4 5; do
    "${prof[@]}" --ngspice "$ngspice" --no-spiceinit --min-coverage 0 --output "$out/empty-$n.json" "$out/empty.sp" >/dev/null
  done
fi
