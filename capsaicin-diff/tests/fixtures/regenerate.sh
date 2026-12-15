#!/usr/bin/env bash
# Regenerate the committed raw fixtures with a local ngspice.
#
# Usage: NGSPICE=ngspice ./regenerate.sh
#
# Regenerated files are equivalent but not byte-identical: the "Date:" header
# and the unset imaginary part of the "frequency" vector differ per run.
set -euo pipefail
cd "$(dirname "$0")"
NGSPICE="${NGSPICE:-ngspice}"

run() {
  local deck=$1 out=$2
  shift 2
  "$NGSPICE" -b -r "$out" "$@" "decks/$deck" >/dev/null
}

run op.cir op.raw
run op.cir op_ascii.raw -D filetype=ascii
run dc.cir dc.raw
run dc.cir dc_ascii.raw -D filetype=ascii
run dc_descending.cir dc_descending.raw
run ac.cir ac.raw
run ac.cir ac_ascii.raw -D filetype=ascii
run tran.cir tran.raw
run tran.cir tran_ascii.raw -D filetype=ascii
run multi.cir multi.raw
run multi.cir multi_ascii.raw -D filetype=ascii
run diode_dc.cir diode_dc.raw
run diode_dc_reltol_1e-5.cir diode_dc_reltol_1e-5.raw
run diode_dc_reltol_1e-9.cir diode_dc_reltol_1e-9.raw
run sine_tran.cir sine_tran.raw
run sine_tran_reltol_1e-6.cir sine_tran_reltol_1e-6.raw
