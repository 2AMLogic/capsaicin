#!/usr/bin/env bash
# Tests for the pinned ngspice oracle, tools/oracle/ngspice.
#
#   tools/oracle/test.sh
#
# The first run fetches the pin and builds the oracle (network, a few
# minutes); later runs use the local build. Exit status is non-zero when any
# check fails. CI runs this in .github/workflows/oracle.yml.

set -euo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
ORACLE=$HERE/ngspice
PIN=$HERE/ngspice.lock
DECK=$HERE/decks/rc-lowpass.sp
REPO=$(git -C "$HERE" rev-parse --show-toplevel)
ORACLE_HOME=${CAPSAICIN_ORACLE_HOME:-${XDG_CACHE_HOME:-$HOME/.cache}/capsaicin/oracle}
WORK=$(mktemp -d)
# The trap also removes the version-search probes, which live inside the tree.
trap 'rm -rf "$WORK" "$REPO/tools/version-probe" "$REPO/.github/workflows/version-probe"' EXIT

# shellcheck source=tools/oracle/test-common.sh
source "$HERE/test-common.sh"

# near GOT WANT RELTOL: |GOT - WANT| <= RELTOL * |WANT|.
near() {
  awk -v g="$1" -v w="$2" -v r="$3" 'BEGIN { d = g - w; if (d < 0) d = -d; exit !(d <= r * (w < 0 ? -w : w)) }'
}

# check NUMBER NAME GOT WANT RELTOL: a numeric oracle result against its closed form.
check() {
  local name=$1 got=$2 want=$3 tol=$4
  if [ -z "$got" ]; then bad "$name: no value in the output" "$out"
  elif near "$got" "$want" "$tol"; then ok "$name ($got)"
  else bad "$name: got $got, want $want within $tol" "$out"; fi
}

# measured NAME: a .meas result ("name = value") from the last run output.
measured() { printf '%s\n' "$out" | awk -v n="$1" '$1 == n && $2 == "=" { print $3; exit }'; }

# solution NODE: a node voltage or branch current from the batch-mode
# "Initial Transient Solution" table ("node value") of the last run output.
solution() { printf '%s\n' "$out" | awk -v n="$1" '$1 == n && NF == 2 { print $2; exit }'; }

# oracle HOME CMD...: the oracle with a chosen home.
oracle() { CAPSAICIN_ORACLE_HOME="$1" "$ORACLE" "${@:2}"; }

[ -x "$ORACLE" ] || { echo "tools/oracle/ngspice is missing or not executable" >&2; exit 1; }

# --- --version: the pinned version, the pin and the build options -------------

pass 'ngspice --version exits 0' "$ORACLE" --version
version_out=$out
ver=$(printf '%s\n' "$version_out" | sed -n 's/^ngspice //p')
holds "the version line is 'ngspice <version>' ($ver)" test "$(printf '%s\n' "$version_out" | sed -n '1p')" = "ngspice $ver"
holds 'the version is non-empty' test -n "$ver"

pin_repo=$(sed -n 's/^PDKS_REPO=//p' "$PIN")
pin_ref=$(sed -n 's/^PDKS_REF=//p' "$PIN")
pin_lock=$(sed -n 's/^PDKS_LOCK=//p' "$PIN")
pin_configure=$(sed -n 's/^NGSPICE_CONFIGURE=//p' "$PIN")

out=$version_out
holds '--version names the pin: the pdks lock at the pinned commit' \
  test "$(field pin)" = "https://github.com/$pin_repo/blob/$pin_ref/$pin_lock"
holds '--version prints the build options from the pin file' test "$(field configure)" = "$pin_configure"

# Independently of the script, read the pdks lock at the pinned commit: the
# version and checksum the script resolved must be the ones written there.
upstream=$WORK/upstream.lock
fetch "https://raw.githubusercontent.com/$pin_repo/$pin_ref/$pin_lock" "$upstream"
upstream_version=$(sed -n 's/^NGSPICE_VERSION=//p' "$upstream")
upstream_sha=$(sed -n 's/^NGSPICE_SHA256=//p' "$upstream")
out=$version_out
holds "--version reports the pdks pin (ngspice $upstream_version)" test "$ver" = "$upstream_version"
holds '--version reports the pdks source checksum' \
  test "$(printf '%s\n' "$(field source)" | awk '{print $2}')" = "sha256=$upstream_sha"

pass 'a second --version exits 0' "$ORACLE" --version
holds '--version is stable across runs' test "$out" = "$version_out"

# --- --path: the verified binary -------------------------------------------------

pass 'ngspice --path exits 0' "$ORACLE" --path
bin=$out
holds '--path is the binary --version named' \
  test "$bin" = "$(printf '%s\n' "$version_out" | awk '$1 == "binary" { print $2; exit }')"
holds '--path names an executable' test -x "$bin"
reported=$("$bin" -v | sed -n 's/^\*\* ngspice-\([0-9][0-9A-Za-z.]*\).*/\1/p')
holds "the binary reports ngspice-$ver" test "$reported" = "$ver"

# --- the RC deck: the oracle's output against the closed form -------------------

# V(out) charges towards 1 V with tau = R1 * C1 = 1 ms: V(t) = 1 - exp(-t / tau).
# The divider V2, R2, R3 fixes the DC operating point the transient starts from.
mkdir -p "$WORK/run"
pass 'the RC deck runs through the oracle' run_deck "$WORK/run" "$DECK"
want_tau=$(awk 'BEGIN { print 1 - exp(-1) }')
want_late=$(awk 'BEGIN { print 1 - exp(-4.9) }')
check 'v(out) at t = tau' "$(measured v_tau)" "$want_tau" 2e-3
check 'v(out) at t = 4.9 tau' "$(measured v_late)" "$want_late" 2e-3
check 'DC: v(mid) = 1.5 V * 1k / (1k + 1k)' "$(solution mid)" 0.75 1e-5
check 'DC: i(v2) = -1.5 V / (1k + 1k)' "$(solution 'v2#branch')" "$(awk 'BEGIN { print -1.5 / 2000 }')" 1e-3

# --- the oracle ignores .spiceinit ----------------------------------------------

# ngspice reads .spiceinit next to the deck unless -n is given; the wrapper
# adds it, so a stray file cannot change a result.
mkdir -p "$WORK/spiceinit"
cp "$DECK" "$WORK/spiceinit/"
echo 'rubbish_command_xyz' >"$WORK/spiceinit/.spiceinit"
pass 'a deck beside a .spiceinit runs' run_deck "$WORK/spiceinit" rc-lowpass.sp
case $out$err in
  *rubbish_command_xyz*) bad 'the oracle ignores .spiceinit (the file was read)' "$out
$err" ;;
  *) ok 'the oracle ignores .spiceinit' ;;
esac

# --- the pin is enforced --------------------------------------------------------

# A binary that reports another version than the pin is refused, even under a
# valid build stamp.
cp -R "$ORACLE_HOME" "$WORK/tampered"
printf '%s\n' '#!/bin/sh' 'printf "******\n** ngspice-'"$ver"'.1 : Circuit level simulation program\n******\n"' \
  >"$WORK/tampered/ngspice-$ver/bin/ngspice"
chmod +x "$WORK/tampered/ngspice-$ver/bin/ngspice"
fail 'a binary reporting another version is refused' oracle "$WORK/tampered" --version
has 'the refusal names the reported and the pinned version' "reports ngspice-$ver.1 but the pin is ngspice-$ver"

# A source tarball whose checksum differs from the pin is refused before anything is built.
mkdir -p "$WORK/badsum/locks"
printf 'this is not ngspice\n' >"$WORK/badsum/source.tar.gz"
{
  echo "NGSPICE_VERSION=$ver"
  echo "NGSPICE_URL=file://$WORK/badsum/source.tar.gz"
  echo "NGSPICE_SHA256=0000000000000000000000000000000000000000000000000000000000000000"
} >"$WORK/badsum/locks/pdks-$pin_ref.lock"
fail 'a source whose checksum differs from the pin is refused' oracle "$WORK/badsum" --version
has 'the refusal names the checksum' 'sha256'
holds 'nothing was installed for the refused source' test ! -e "$WORK/badsum/ngspice-$ver"

# A branch name is not a pin: it would move.
mkdir -p "$WORK/mutable"
cp "$ORACLE" "$WORK/mutable/"
sed 's/^PDKS_REF=.*/PDKS_REF=main/' "$PIN" >"$WORK/mutable/ngspice.lock"
fail 'a branch name as PDKS_REF is refused' env CAPSAICIN_ORACLE_HOME="$WORK/mutable-home" "$WORK/mutable/ngspice" --version
has 'the refusal names PDKS_REF' 'PDKS_REF'
holds 'the refused pin fetched nothing' test ! -e "$WORK/mutable-home"

# An install directory the script did not build is refused, not overwritten.
mkdir -p "$WORK/foreign/locks" "$WORK/foreign/ngspice-$ver"
cp "$ORACLE_HOME/locks/pdks-$pin_ref.lock" "$WORK/foreign/locks/"
fail 'an install directory not built by the script is refused' oracle "$WORK/foreign" --version
has 'the refusal names the directory' "$WORK/foreign/ngspice-$ver"

# Search tracked and untracked configuration. The expected tables, like
# measured results in docs/, record which pin produced their measurements.
config_paths=(tools .github/workflows ':(exclude,glob)tools/oracle/expected/*.txt')
pin_hits() { git -C "$REPO" grep --untracked -l -F "$pin_ref" -- "${config_paths[@]}" || true; }
holds 'the pin is named in exactly one config file' test "$(pin_hits)" = "tools/oracle/ngspice.lock"
# Search for the release in version context, to allow unrelated issue numbers.
ver_re="\b(ngspice|version|release|v)[ -]*${ver//./\\.}([^0-9]|$)"
version_hits() { git -C "$REPO" grep --untracked -l -i -E "$ver_re" -- "${config_paths[@]}" || true; }
holds 'the version number appears in no config' test -z "$(version_hits)"
# Plant a second pin and release in each configuration tree, including
# untracked files as a contributor would see them before committing.
for dir in tools .github/workflows; do
  probe=$REPO/$dir/version-probe
  printf 'key: oracle-ngspice-%s\nPDKS_REF=%s\n' "$ver" "$pin_ref" >"$probe"
  holds "the version search finds the number written under $dir" grep -Fxq "$dir/version-probe" <<<"$(version_hits)"
  holds "the pin search finds a second pin under $dir" grep -Fxq "$dir/version-probe" <<<"$(pin_hits)"
  rm -f "$probe"
done

# --- summary --------------------------------------------------------------------

printf '%d passed, %d failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
