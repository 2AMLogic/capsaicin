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

passed=0
failed=0
out=''
err=''

ok() { passed=$((passed + 1)); printf 'ok      %s\n' "$1"; }
bad() {
  failed=$((failed + 1)); printf 'FAILED  %s\n' "$1"
  [ -z "${2:-}" ] || printf '%s\n' "$2" | sed 's/^/        /'
}

# pass NAME CMD... / fail NAME CMD...: pass when CMD exits 0 / non-zero. The
# command's stdout and stderr are kept in $out and $err for the assertions
# that follow.
pass() {
  local name=$1; shift
  if out=$("$@" 2>"$WORK/stderr"); then ok "$name"; else bad "$name" "$out
$(cat "$WORK/stderr")"; fi
  err=$(cat "$WORK/stderr")
}

fail() {
  local name=$1; shift
  if out=$("$@" 2>"$WORK/stderr"); then bad "$name (it succeeded)" "$out
$(cat "$WORK/stderr")"; else ok "$name"; fi
  err=$(cat "$WORK/stderr")
}

# holds NAME CMD...: pass when CMD exits 0; a failure shows the last oracle output.
holds() {
  local name=$1; shift
  if "$@"; then ok "$name"; else bad "$name" "$out
$err"; fi
}

# has NAME TEXT: pass when the last oracle output (stdout or stderr) contains TEXT.
has() {
  case $out$err in
    *"$2"*) ok "$1" ;;
    *) bad "$1: '$2' not found" "$out
$err" ;;
  esac
}

# field KEY: the value of "KEY value" on the last captured output.
field() { printf '%s\n' "$out" | awk -v k="$1" '$1 == k { $1 = ""; sub(/^ +/, ""); print; exit }'; }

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

# run_deck DIR DECK-NAME: run a deck through the oracle from DIR.
run_deck() { (cd "$1" && "$ORACLE" -b "$2"); }

# How long fetch keeps trying: RETRIES more attempts, DELAY seconds apart,
# a minute of summed backoff, and at most MAX_TIME seconds for each attempt, so
# an upstream that stalls mid-transfer is cut off too. Long enough to ride out a
# hiccup of raw.githubusercontent.com, which answers 503 for some seconds;
# short enough that a URL failing for good stops the job within a few minutes
# (13 transfers of 10 s and 12 delays of 5 s: 190 s at worst).
RETRIES=12
DELAY=5
MAX_TIME=10

# fetch URL DEST: a file of upstream. The retries are the script's own, not
# curl's --retry: curl follows a Retry-After header in place of its delay,
# which would let the server shorten or lengthen the window. A fetch that
# fails for good stops the script, naming the URL.
fetch() {
  local url=$1 dest=$2 try=0
  until curl -fsSL --max-time "$MAX_TIME" -o "$dest" "$url"; do
    [ "$try" -lt "$RETRIES" ] || { echo "cannot fetch $url" >&2; exit 1; }
    try=$((try + 1))
    sleep "$DELAY"
  done
}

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

# The pin is written in exactly one config file. Untracked files are
# searched too, so this holds before a commit. Like the version search below,
# it covers the places a second config could live (tools/ and the workflows),
# not docs/: a measured number names the oracle it was measured with, so the
# committed profile (docs/profile.md and the reports under docs/profile/)
# records the pin it ran under, as the repo's rule on performance claims
# requires. A record of a measurement is not a second config.
files=$(git -C "$REPO" grep --untracked -l -F "$pin_ref" -- tools .github/workflows || true)
holds 'the pin is named in exactly one file' test "$files" = "tools/oracle/ngspice.lock"
# The version number it resolves to is written in no config under tools/ or
# the workflows: both read it from the pin. Docs are not searched: a measured
# number names its reference version, as the repo's rule on performance claims
# requires, so docs/ and the README do write it. The number is looked for in
# version context (the word ngspice, version, release or a leading v, then
# the number), not as a bare token: a bare match would also hit an issue
# reference ("#" plus the same digits) and fail for a reason unrelated to
# the pin.
ver_re="\b(ngspice|version|release|v)[ -]*${ver//./\\.}([^0-9]|$)"
version_hits() { git -C "$REPO" grep --untracked -l -i -E "$ver_re" -- tools .github/workflows || true; }
holds 'the version number appears in no config' test -z "$(version_hits)"
# The search is itself under test: the number written into a config file is
# found, so the case above fails on it. Each probe is looked for among the
# hits, not as the only hit, so a real violation fails that case alone. The
# probes are untracked and removed at once.
for dir in tools .github/workflows; do
  probe=$REPO/$dir/version-probe
  printf 'key: oracle-ngspice-%s\n' "$ver" >"$probe"
  hits=$(version_hits)
  rm -f "$probe"
  holds "the version search finds the number written under $dir" grep -Fxq "$dir/version-probe" <<<"$hits"
done

# --- summary --------------------------------------------------------------------

printf '%d passed, %d failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
