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

# Check the last time in the ASCII plot against the deck's .tran stop.
# These decks give times in seconds, ns or ps. A failed transient can
# still leave a nonempty plot and a successful exit from ngspice's quit.
check_stop() {
  awk -v stop="$1" '
    BEGIN {
      if (stop ~ /p$/) stop *= 1e-12
      else if (stop ~ /n$/) stop *= 1e-9
      else if (stop !~ /^[0-9.]+([eE][+-]?[0-9]+)?$/) exit 1
    }
    /^No. Points:/ { points = $3 }
    /^Values:/ { values = 1; next }
    values && NF == 2 { last = $2; count++ }
    END {
      if (!(stop > 0 && count > 0 && count == points &&
            last >= stop * (1 - 1e-12) && last <= stop * (1 + 1e-12))) {
        print FILENAME ": transient ended at " last ", expected " stop > "/dev/stderr"
        exit 1
      }
    }
  ' "$2"
}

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
  if ! (cd "$TMP" && "$NGSPICE" -n -b -o "$TMP/$name.out" "$TMP/$deck") >/dev/null 2>&1 ||
     grep -qiE '(^|[[:space:]])(error|fatal):|simulation(s)? aborted' "$TMP/$name.out"; then
    cat "$TMP/$name.out" >&2
    exit 1
  fi
  for kind in "${kinds[@]}"; do
    if [ ! -s "$TMP/$name.$kind.raw" ]; then
      cat "$TMP/$name.out" >&2
      echo "$name: ngspice wrote no $kind result" >&2
      exit 1
    fi
  done
  read -r _ _ stop _ <<< "$tran"
  check_stop "$stop" "$TMP/$name.tran.raw"
  for kind in "${kinds[@]}"; do
    # The date changes from run to run. `write` ends each point with a blank
    # line, which `capsaicin-diff` does not read.
    grep -v -e '^Date:' -e '^$' "$TMP/$name.$kind.raw" >"$name.$kind.raw"
  done
  echo "$name: ${kinds[*]}"
done
