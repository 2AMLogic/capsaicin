#!/usr/bin/env bash
# Regenerates the *.raw files with ngspice as the oracle.
#
# Each deck names the vectors to keep in its `* observe:` line. A `.dc` card
# gives <deck>.dc.raw; a `.tran` card gives <deck>.tran.raw and, from the
# same sources at time zero, <deck>.op.raw.
#
# The oracle is the repository's pinned ngspice (`tools/oracle/ngspice`);
# NGSPICE=/path/to/ngspice overrides it. A deck reads its PDK through
# $CAPSAICIN_PDK_SKY130 or $CAPSAICIN_PDK_GF180MCU (`capsaicin-corpus env`
# prints them) and is skipped when its variable is unset.
#
# Usage: tests/circuit_decks/update_expected.sh [deck ...]

set -euo pipefail

cd "$(dirname "$0")"
NGSPICE="${NGSPICE:-$PWD/../../../tools/oracle/ngspice}"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

decks=("$@")
[ ${#decks[@]} -gt 0 ] || decks=(*.sp)
for deck in "${decks[@]}"; do
  deck="$(basename "$deck")"
  name="${deck%.sp}"
  variable="CAPSAICIN_PDK_$(printf '%s' "${name##*_}" | tr '[:lower:]' '[:upper:]')"
  if [ -z "${!variable:-}" ]; then
    echo "$name: skipped, $variable is not set" >&2
    continue
  fi
  observe="$(sed -n 's/^\* observe: //p' "$deck")"
  dc="$(sed -n 's/^\.dc /dc /p' "$deck")"
  tran="$(sed -n 's/^\.tran /tran /p' "$deck")"
  kinds=()
  {
    grep -v -E '^\.(dc|tran|end)( |$)' "$deck"
    printf '.control\nset filetype=ascii\n'
    if [ -n "$dc" ]; then
      printf '%s\nwrite %s.dc.raw %s\n' "$dc" "$name" "$observe"
    fi
    printf 'op\nwrite %s.op.raw %s\n' "$name" "$observe"
    printf '%s\nwrite %s.tran.raw %s\n' "$tran" "$name" "$observe"
    printf 'quit\n.endc\n.end\n'
  } >"$TMP/$deck"
  [ -z "$dc" ] || kinds+=(dc)
  kinds+=(op tran)
  # -n: ignore any user or system .spiceinit.
  (cd "$TMP" && "$NGSPICE" -n -b -o "$TMP/$name.out" "$TMP/$deck") >/dev/null 2>&1 || true
  for kind in "${kinds[@]}"; do
    if [ ! -s "$TMP/$name.$kind.raw" ]; then
      cat "$TMP/$name.out" >&2
      echo "$name: ngspice wrote no $kind result" >&2
      exit 1
    fi
  done
  for kind in "${kinds[@]}"; do
    # The date changes from run to run. `write` ends each point with a blank
    # line, which `capsaicin-diff` does not read.
    grep -v -e '^Date:' -e '^$' "$TMP/$name.$kind.raw" >"$name.$kind.raw"
  done
  echo "$name: ${kinds[*]}"
done
