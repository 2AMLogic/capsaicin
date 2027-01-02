#!/usr/bin/env bash
# Tests for the oracle's Verilog-A models, tools/oracle/osdi, and for the
# PSP, BSIM-CMG and MoM capacitor decks run through the pinned ngspice with
# them loaded.
#
#   tools/oracle/test-osdi.sh [--record]
#
# Without an argument every check runs, and the exit status is non-zero when
# one fails. The first run installs the compiler and the models (network,
# under a minute); later runs use the local install.
#
#   --record   validate complete recordings of all four decks and rewrite
#              their expected files under expected/ if the checks pass
#
# CI runs this in .github/workflows/oracle.yml, on x86-64 only: the compiler
# publishes no Linux arm64 binary. The expected files name no ngspice
# release: under tools/ that number lives in the pin alone.

set -euo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
ORACLE=$HERE/ngspice
OSDI=$HERE/osdi
PIN=$HERE/osdi.lock
DECKS=$HERE/decks
EXPECTED=$HERE/expected
ORACLE_HOME=${CAPSAICIN_ORACLE_HOME:-${XDG_CACHE_HOME:-$HOME/.cache}/capsaicin/oracle}
WORK=$(mktemp -d)
RECORD_DIR=''
trap 'rm -rf "${WORK:?}"; if [ -n "$RECORD_DIR" ]; then rm -rf "${RECORD_DIR:?}"; fi' EXIT

case ${1:-} in
  --record) RECORD=1 ;;
  "") RECORD=0 ;;
  *) echo "usage: tools/oracle/test-osdi.sh [--record]" >&2; exit 2 ;;
esac

# How the oracle must meet the expected files: a current is checked within
# RELTOL of the expected one, unless both are below FLOOR. The models are
# compiled for a generic CPU, so every x86-64 host runs the same code, and
# the tolerance leaves room for a host's math library and for nothing
# larger. The floor is the one docs/models.md sets for terminal currents:
# below it a current is the roundoff of the model's own arithmetic, as the
# gate current of the FinFET at zero gate bias is.
RELTOL=1e-9
FLOOR=1e-12

[ -x "$OSDI" ] || { echo "tools/oracle/osdi is missing or not executable" >&2; exit 1; }
[ -x "$ORACLE" ] || { echo "tools/oracle/ngspice is missing or not executable" >&2; exit 1; }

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

# --- device commands on systems without realpath -----------------------------------

mkdir "$WORK/help-bin" "$WORK/links"
for tool in awk bash dirname readlink; do
  ln -s "$(command -v "$tool")" "$WORK/help-bin/$tool"
done
help_matches() {
  PATH=$WORK/help-bin "$1" --help >"$WORK/actual.help" && cmp "$WORK/expected.help" "$WORK/actual.help"
}
for device in psp-device mom-device; do
  ln -s "$HERE/$device" "$WORK/links/$device"
  ln -s "links/$device" "$WORK/$device"
  "$HERE/$device" --help >"$WORK/expected.help"
  holds "$device --help matches without realpath" help_matches "$HERE/$device"
  holds "$device --help through chained symlinks matches without realpath" help_matches "$WORK/$device"
done

# --- --version: the compiler, the pins and the model versions ----------------------

pass 'osdi --version exits 0' "$OSDI" --version
version_out=$out
compiler_line=$(printf '%s\n' "$version_out" | sed -n '1p')
compiler_version=$(printf '%s\n' "$compiler_line" | awk '{print $2}')
holds "the first line is 'openvaf-r <release>' ($compiler_line)" \
  test "$(printf '%s\n' "$compiler_line" | awk '{print $1}')" = openvaf-r

# Independently of the script: the pdks lock at the pinned commit, the same
# read tools/oracle/test.sh makes, and the PSP source at its pinned revision.
pin_repo=$(sed -n 's/^PDKS_REPO=//p' "$HERE/ngspice.lock")
pin_ref=$(sed -n 's/^PDKS_REF=//p' "$HERE/ngspice.lock")
pin_lock=$(sed -n 's/^PDKS_LOCK=//p' "$HERE/ngspice.lock")
psp_repo=$(sed -n 's/^PSP_REPO=//p' "$PIN")
psp_ref=$(sed -n 's/^PSP_REF=//p' "$PIN")
psp_dir=$(sed -n 's/^PSP_DIR=//p' "$PIN")
psp_discipline=$(sed -n 's/^PSP_DISCIPLINE=//p' "$PIN")
psp_pin=$(sed -n 's/^PSP_VERSION=//p' "$PIN")
case $(uname -s)/$(uname -m) in
  Darwin/arm64) plat=macos_aarch64 ;;
  Darwin/x86_64) plat=macos_x86_64 ;;
  *) plat=linux_x86_64 ;;
esac
fetch "https://raw.githubusercontent.com/$pin_repo/$pin_ref/$pin_lock" "$WORK/upstream.lock"
fetch "https://raw.githubusercontent.com/$psp_repo/$psp_ref/$psp_dir/psp103.va" "$WORK/psp103.va"
upstream_compiler=$(sed -n 's/^OPENVAF_VERSION=//p' "$WORK/upstream.lock")
upstream_sha=$(sed -n "s/^OPENVAF_SHA256_$plat=//p" "$WORK/upstream.lock")
upstream_bsimcmg=$(sed -n 's/^BSIMCMG_VERSION=//p' "$WORK/upstream.lock")
upstream_psp=$(awk '$1 == "//" && $2 == "Version:" { print $3; exit }' "$WORK/psp103.va")

pass 'ngspice --version exits 0' "$ORACLE" --version
oracle_pin_line=$(printf '%s\n' "$out" | sed -n 's/^pin //p')

out=$version_out
holds "--version reports the compiler release of the pdks pin ($upstream_compiler)" \
  test "$compiler_version" = "$upstream_compiler"
holds '--version reports the compiler checksum of the pdks pin' \
  test "$(field compiler | awk '{print $2}')" = "sha256=$upstream_sha"
holds '--version names the pin the ngspice oracle was built from' \
  test "$(field pin)" = "$oracle_pin_line"
holds "--version reports PSP as the header of its source states it ($upstream_psp)" \
  test "$(field psp)" = "$upstream_psp"
holds 'osdi.lock pins that PSP' test "$psp_pin" = "$upstream_psp"
holds "--version reports the BSIM-CMG release of the pdks pin ($upstream_bsimcmg)" \
  test "$(field bsimcmg)" = "$upstream_bsimcmg"

pass 'a second --version exits 0' "$OSDI" --version
holds '--version is stable across runs' test "$out" = "$version_out"

# --- --path: the verified model files ----------------------------------------------

# model_path NAME: the file --version named for the model.
model_path() { printf '%s\n' "$version_out" | awk -v m="$1" '$1 == "model" && $2 == m { print $3; exit }'; }

pass 'osdi --path psp103 exits 0' "$OSDI" --path psp103
psp_osdi=$out
holds '--path psp103 is the file --version named' test "$psp_osdi" = "$(model_path psp103)"
holds '--path psp103 names a file' test -s "$psp_osdi"
pass 'osdi --path bsimcmg exits 0' "$OSDI" --path bsimcmg
bsimcmg_osdi=$out
holds '--path bsimcmg is the file --version named' test "$bsimcmg_osdi" = "$(model_path bsimcmg)"
holds '--path bsimcmg names a file' test -s "$bsimcmg_osdi"
fail 'osdi --path with an unknown model is refused' "$OSDI" --path hicum
has 'the refusal names the model' "unknown model 'hicum'"

# --- --source: the PSP source at its pin, for capsaicin's own compiler -----------

# The checkout tools/oracle/psp-device generates the PSP block from: at the
# pinned revision, and holding the top file and the discipline file it
# includes, which capsaicin's compiler reads where the model compiler does not.
pass 'osdi --source exits 0' "$OSDI" --source
psp_source=$out
holds '--source names a directory' test -d "$psp_source"
holds '--source holds psp103.va' test -f "$psp_source/$psp_dir/psp103.va"
holds '--source holds the discipline file psp103.va includes' \
  test -f "$psp_source/$psp_discipline"
holds '--source is at PSP_REF' \
  test "$(git -C "$psp_source" rev-parse HEAD 2>/dev/null)" = "$psp_ref"
pass 'a second --source exits 0' "$OSDI" --source
holds '--source is stable across runs' test "$out" = "$psp_source"

# A cached checkout that differs from the pinned tree is not handed out: it
# is fetched again. In a home of its own, so the cache of the run is not
# touched; and as on a platform the compiler has no binary for, with curl
# refusing, since the source needs neither.
stale_home=$WORK/stale-home
stale=$stale_home/sources/$(basename "$psp_source")
mkdir -p "$stale_home/sources" "$WORK/arm64-bin"
cp -R "$psp_source" "$stale"
# shellcheck disable=SC2016 # $1 is the shim's own
printf '#!/bin/sh\ncase $1 in -m) echo aarch64 ;; *) echo Linux ;; esac\n' >"$WORK/arm64-bin/uname"
printf '#!/bin/sh\nexit 1\n' >"$WORK/arm64-bin/curl"
chmod +x "$WORK/arm64-bin/uname" "$WORK/arm64-bin/curl"
stale_source() {
  CAPSAICIN_ORACLE_HOME=$stale_home PATH=$WORK/arm64-bin:$PATH "$OSDI" --source
}
include=$psp_dir/PSP103_scaling.include
pass 'osdi --source runs with no compiler for the platform' stale_source
printf '// changed\n' >>"${stale:?}/${include:?}"
pass 'osdi --source over a changed include exits 0' stale_source
holds 'the changed include is the pinned one again' cmp -s "$stale/$include" "$psp_source/$include"
rm "${stale:?}/${include:?}"
pass 'osdi --source over a missing include exits 0' stale_source
holds 'the missing include is there again' cmp -s "$stale/$include" "$psp_source/$include"
for dir_key in CMOMI_DIR CMOMF_DIR; do
  mom_dir=$(sed -n "s/^$dir_key=//p" "$PIN")
  mom=$mom_dir/$(basename "$mom_dir").va
  printf '// changed\n' >>"${stale:?}/${mom:?}"
  pass "osdi --source over a changed $(basename "$mom") exits 0" stale_source
  holds "the changed $(basename "$mom") is the pinned one again" cmp -s "$stale/$mom" "$psp_source/$mom"
done
: >"${stale:?}/${psp_dir:?}/disciplines.vams"
pass 'osdi --source over an added file exits 0' stale_source
holds 'the added file is gone' test ! -e "$stale/$psp_dir/disciplines.vams"

# --- the decks: what the oracle prints, against the expected files -----------------

# results NAME PLACEHOLDER OSDI OUT-DIR: render the deck NAME into OUT-DIR
# with the OSDI path in place of @PLACEHOLDER@, and run it there through the
# oracle.
results() {
  sed "s|@$2@|$3|" "$DECKS/$1.sp.in" >"$4/$1.sp"
  (cd "$4" && "$ORACLE" -b "$1.sp")
}

# printed: the tables of a deck's output (on stdin), one "vector index value"
# line per sweep point. A table opens with the header "Index v-sweep
# <vector>"; each of its rows holds the index, the sweep value and the vector.
printed() {
  awk '
    /^Index[ \t]+v-sweep[ \t]+/ {
      line = $0
      sub(/^Index[ \t]+v-sweep[ \t]+/, "", line)
      gsub(/[ \t]+$/, "", line)
      name = line
      next
    }
    /^[0-9]+\t/ { if (name != "") { split($0, f, "\t"); printf "%s\t%s\t%s\n", name, f[1], f[3] }; next }
  '
}

# compare EXPECTED GOT [SHAPE-ONLY]: non-zero when a current differs from the expected
# file beyond its tolerance, or when the two do not hold the same vectors and
# points exactly once, or when a number in either file is not finite. With
# SHAPE-ONLY=1, EXPECTED specifies only the required vector/index pairs, so
# recordings can be validated independently of the reference values. A current
# passes when it is within the file's relative tolerance of the expected one,
# or when both are below the file's floor. It prints
# how many currents were checked and how many were below the floor, and
# names what differs on stderr.
compare() {
  awk -v shape_only="${3:-0}" '
    # finite: whether s is a decimal number that a double holds. A NaN would
    # pass every tolerance comparison below.
    function finite(s) {
      if (s !~ /^[-+]?([0-9]+([.][0-9]*)?|[.][0-9]+)([eE][-+]?[0-9]+)?$/) return 0
      return s + 0 <= 1.7976931348623157e308 && s + 0 >= -1.7976931348623157e308
    }
    FILENAME == ARGV[1] {
      if ($1 == "reltol") { reltol = $2; next }
      if ($1 == "floor") { floor = $2; next }
      if ($0 ~ /^#/ || NF == 0) next
      if (($1 SUBSEP $2) in want) { printf "%s[%s] is expected twice\n", $1, $2 > "/dev/stderr"; status = 1 }
      if (!shape_only && (NF != 3 || !finite($3))) { printf "%s[%s]: expected %s is not a finite sample\n", $1, $2, $3 > "/dev/stderr"; status = 1 }
      want[$1 SUBSEP $2] = $3
      order[++points] = $1 SUBSEP $2
      next
    }
    $0 ~ /^#/ || NF == 0 { next }
    {
      key = $1 SUBSEP $2
      if (!(key in want)) { printf "the oracle printed %s[%s], which is not expected\n", $1, $2 > "/dev/stderr"; status = 1; next }
      if (seen[key]++) { printf "the oracle printed %s[%s] twice\n", $1, $2 > "/dev/stderr"; status = 1 }
      if (NF != 3 || !finite($3)) { printf "%s[%s]: got %s, not a finite sample\n", $1, $2, $3 > "/dev/stderr"; status = 1 }
      got[key] = $3
    }
    END {
      if (!points) { print "no expected samples" > "/dev/stderr"; status = 1 }
      for (i = 1; i <= points; i++) {
        key = order[i]
        split(key, part, SUBSEP)
        if (!seen[key]) { printf "the oracle printed nothing for %s[%s]\n", part[1], part[2] > "/dev/stderr"; status = 1; continue }
        checked++
        if (shape_only) continue
        w = want[key]
        g = got[key]
        wm = (w < 0 ? -w : w)
        gm = (g < 0 ? -g : g)
        if (wm < floor && gm < floor) { below++; continue }
        d = g - w
        if (d < 0) d = -d
        if (w == 0) {
          if (g != 0) { printf "%s[%s]: got %s, want 0\n", part[1], part[2], g > "/dev/stderr"; status = 1 }
        } else if (d > reltol * wm) {
          printf "%s[%s]: got %s, want %s: error %.3g, tolerance %g\n", part[1], part[2], g, w, d / wm, reltol > "/dev/stderr"
          status = 1
        }
      }
      if (shape_only) printf "%d samples checked\n", checked
      else printf "%d currents checked, %d below the floor\n", checked, below
      exit status
    }
  ' "$1" "$2"
}

# sample_keys DECK: the independent sample contract for each deck. Each MoM
# port has one DC current, six complex AC currents and 61 transient currents
# (0 to 600 ps in 10 ps steps). Each PLUS node also has 61 voltage samples.
sample_keys() {
  awk -v deck="$1" '
    function samples(name, n, i) {
      for (i = 0; i < n; i++) printf "%s\t%d\n", name, i
    }
    BEGIN {
      if (deck == "psp103" || deck == "bsimcmg") {
        samples("i(vda)", 5)
        samples("i(vds)", 5)
        samples(deck == "psp103" ? "i(vdb)" : "i(vg)", 5)
        exit
      }
      if (deck == "cap_cmomi") { instances = 6; ports = "pms" }
      else if (deck == "cap_cmomf") { instances = 3; ports = "pm" }
      else exit 1
      for (k = 1; k <= instances; k++) {
        for (p = 1; p <= length(ports); p++) {
          port = substr(ports, p, 1) k
          samples("dc:i(v" port ")", 1)
          samples("ac:i(v" port ").re", 6)
          samples("ac:i(v" port ").im", 6)
          samples("tran:i(vt" port ")", 61)
        }
        samples("tran:v(tp" k ")", 61)
      }
    }
  '
}

validate_samples() {
  sample_keys "$1" >"$WORK/sample.keys" || return 1
  compare "$WORK/sample.keys" "$2" 1
}

# meets NAME EXPECTED GOT: the oracle's currents meet the expected file.
meets() {
  local name=$1
  if out=$(compare "$2" "$3" 2>&1); then ok "$name ($out)"; else bad "$name" "$out"; fi
}

# A nonfinite number on either side is refused.
printf 'reltol 1e-6\nfloor 1e-16\nx\t0\t1.0\n' >"$WORK/finite.expected"
printf 'x\t0\t1.0\n' >"$WORK/finite.got"
pass 'the comparison accepts finite numbers' compare "$WORK/finite.expected" "$WORK/finite.got"
for bad_number in nan NaN -nan inf -inf 1e999; do
  printf 'x\t0\t%s\n' "$bad_number" >"$WORK/nonfinite.got"
  fail "the comparison refuses $bad_number from the oracle" compare "$WORK/finite.expected" "$WORK/nonfinite.got"
  printf 'reltol 1e-6\nfloor 1e-16\nx\t0\t%s\n' "$bad_number" >"$WORK/nonfinite.expected"
  fail "the comparison refuses an expected $bad_number" compare "$WORK/nonfinite.expected" "$WORK/finite.got"
done

mkdir -p "$WORK/run"
pass 'the PSP deck runs through the oracle' results psp103 PSP103_OSDI "$psp_osdi" "$WORK/run"
printf '%s\n' "$out" | printed >"$WORK/psp103.got"
pass 'the BSIM-CMG deck runs through the oracle' results bsimcmg BSIMCMG_OSDI "$bsimcmg_osdi" "$WORK/run"
printf '%s\n' "$out" | printed >"$WORK/bsimcmg.got"

# The MoM capacitor decks print every current and voltage by name, under an
# "@@ dc", "@@ ac <n>" or "@@ tran" line that names the analysis. Their
# currents are far smaller than a transistor's, so their floor is lower.
MOM_FLOOR=1e-16

# printed_mom: one "analysis:vector index value" line per number of a MoM
# deck's output (on stdin). A complex number gives two vectors, ".re" and
# ".im", indexed by the AC point; a transient vector is indexed by time point.
printed_mom() {
  awk '
    $1 == "@@" { tag = $2; point = tag == "ac" ? $3 : 0; name = ""; next }
    tag == "" { next }
    tag != "tran" && /^[iv]\([a-z0-9]+\) = / {
      n = split($3, z, ",")
      if (n == 2) { printf "%s:%s.re\t%s\t%s\n", tag, $1, point, z[1]; printf "%s:%s.im\t%s\t%s\n", tag, $1, point, z[2] }
      else printf "%s:%s\t%s\t%s\n", tag, $1, point, z[1]
      next
    }
    tag == "tran" && /^Index[ \t]+[iv]\(/ { name = $2; next }
    tag == "tran" && name != "" && /^[0-9]+\t/ { split($0, f, "\t"); printf "tran:%s\t%s\t%s\n", name, f[1], f[2]; next }
  '
}

# record DECK GOT DEST: validate the complete sample set before writing a
# candidate reference file, even when recording without a previous fixture.
record() {
  local deck=$1 model floor
  validate_samples "$deck" "$2" || return 1
  case $deck in
    psp103) model="PSP $upstream_psp"; floor=$FLOOR ;;
    bsimcmg) model="BSIM-CMG $upstream_bsimcmg"; floor=$FLOOR ;;
    cap_cmomi|cap_cmomf) model=''; floor=$MOM_FLOOR ;;
  esac
  {
    echo "# The $deck oracle deck (tools/oracle/decks/$deck.sp.in) through the pinned"
    if [ -n "$model" ]; then
      echo "# ngspice, with the $model model that tools/oracle/osdi compiled: what each"
      echo "# print gave, one line per sweep point: the vector, its index and the"
      echo "# current in amperes. The biases are the deck's."
    else
      echo "# ngspice, with the model that tools/oracle/osdi compiled from the PDK's"
      echo "# $deck.va: one line per printed number: analysis and vector, index of the"
      echo "# AC or time point, and the value in amperes or volts. The biases are"
      echo "# the deck's."
    fi
    echo "# Oracle: tools/oracle/ngspice, built from the pin tools/oracle/ngspice.lock"
    echo "# names. Compiler: $compiler_line"
    echo "# Recorded $(date -u +%F) with: tools/oracle/test-osdi.sh --record"
    if [ -n "$model" ]; then
      echo "# The next two lines are the relative tolerance the currents are checked"
      echo "# within, and the current in amperes below which both sides pass unchecked."
    else
      echo "# The next two lines are the relative tolerance the oracle is checked"
      echo "# within, and the magnitude below which both sides pass unchecked."
    fi
    echo "reltol $RELTOL"
    echo "floor $floor"
    cat "$2"
  } >"$3"
}

# Each deck with its placeholder, spelled out: macOS's Bash 3.2 has no ${x^^}.
for pair in cap_cmomi:CAP_CMOMI_OSDI cap_cmomf:CAP_CMOMF_OSDI; do
  deck=${pair%:*}
  pass "osdi --path $deck exits 0" "$OSDI" --path "$deck"
  mom_osdi=$out
  holds "--path $deck is the file --version named" test "$mom_osdi" = "$(model_path "$deck")"
  pass "the $deck deck runs through the oracle" results "$deck" "${pair#*:}" "$mom_osdi" "$WORK/run"
  printf '%s\n' "$out" | printed_mom >"$WORK/$deck.got"
done

# Every expected vector and index must appear exactly once, with a finite
# value, in both recording and comparison runs.
for deck in psp103 bsimcmg cap_cmomi cap_cmomf; do
  pass "the $deck deck printed every required sample" validate_samples "$deck" "$WORK/$deck.got"
done

reference_dir=$EXPECTED
if [ "$RECORD" = 1 ] && [ "$failed" -eq 0 ]; then
  # Build candidates on the reference files' filesystem. Publish them by
  # rename only after all checks pass, so a failed run preserves the fixtures.
  RECORD_DIR=$(mktemp -d "$EXPECTED/.recording.XXXXXX")
  for deck in psp103 bsimcmg cap_cmomi cap_cmomf; do
    record "$deck" "$WORK/$deck.got" "$RECORD_DIR/$deck.txt"
  done
  reference_dir=$RECORD_DIR
fi

for deck in psp103 bsimcmg cap_cmomi cap_cmomf; do
  meets "the $deck deck meets its expected file" "$reference_dir/$deck.txt" "$WORK/$deck.got"
done

# A valid recording can be made without an existing reference, while a bad
# recording must preserve the bytes of an existing reference file.
sample_keys cap_cmomf | awk '{ printf "%s\t%s\t1.0\n", $1, $2 }' >"$WORK/record-valid.got"
pass 'a complete MoM recording succeeds' record cap_cmomf "$WORK/record-valid.got" "$WORK/record-test.txt"
cp "$WORK/record-test.txt" "$WORK/record-original.txt"
for defect in vector point index duplicate nonfinite; do
  case $defect in
    vector) awk '$1 != "tran:v(tp3)"' "$WORK/record-valid.got" ;;
    point) awk '$1 != "tran:v(tp3)" || $2 != 60' "$WORK/record-valid.got" ;;
    index) awk '$1 == "ac:i(vp1).re" && $2 == 5 { $2 = 6 } { print }' "$WORK/record-valid.got" ;;
    duplicate) awk '{ print } $1 == "ac:i(vp1).im" && $2 == 0 { print }' "$WORK/record-valid.got" ;;
    nonfinite) awk '$1 == "dc:i(vp1)" { $3 = "NaN" } { print }' "$WORK/record-valid.got" ;;
  esac >"$WORK/record-invalid.got"
  fail "recording refuses MoM samples with $defect corruption" record \
    cap_cmomf "$WORK/record-invalid.got" "$WORK/record-test.txt"
  holds "the $defect recording leaves the reference intact" cmp -s \
    "$WORK/record-test.txt" "$WORK/record-original.txt"
done

# Without its pre_osdi line a deck has no model: the pinned ngspice alone
# evaluates neither PSP nor BSIM-CMG, so the models are what was measured.
sed '/^pre_osdi /d' "$WORK/run/psp103.sp" >"$WORK/run/nopre-psp103.sp"
fail 'the PSP deck without its pre_osdi line is refused' run_deck "$WORK/run" nopre-psp103.sp
has 'the refusal names the missing model' 'Unable to find definition of model'
sed '/^pre_osdi /d' "$WORK/run/bsimcmg.sp" >"$WORK/run/nopre-bsimcmg.sp"
fail 'the BSIM-CMG deck without its pre_osdi line is refused' run_deck "$WORK/run" nopre-bsimcmg.sp
has 'the refusal names the missing model' 'Unable to find definition of model'

# --- the tolerance is enforced ------------------------------------------------------

# perturb SRC DST FACTOR: the expected file SRC with its first current above
# the floor multiplied by FACTOR.
perturb() {
  awk -v k="$3" -v floor="$FLOOR" '
    !done && $0 !~ /^#/ && $1 !~ /^(reltol|floor)$/ && ($3 >= floor || -$3 >= floor) {
      printf "%s\t%s\t%.15e\n", $1, $2, $3 * k; done = 1; next
    }
    { print }
  ' "$1" >"$2"
}

within=$(awk -v r="$RELTOL" 'BEGIN { printf "%.15g", 1 + r / 2 }')
beyond=$(awk -v r="$RELTOL" 'BEGIN { printf "%.15g", 1 + 10 * r }')
for deck in psp103 bsimcmg; do
  perturb "$reference_dir/$deck.txt" "$WORK/$deck-within.txt" "$within"
  pass "a current of the $deck deck off by half a tolerance still meets the file" \
    compare "$WORK/$deck-within.txt" "$WORK/$deck.got"
  perturb "$reference_dir/$deck.txt" "$WORK/$deck-beyond.txt" "$beyond"
  fail "a current of the $deck deck off by ten tolerances fails the comparison" \
    compare "$WORK/$deck-beyond.txt" "$WORK/$deck.got"
  has 'the failure names the error and the tolerance' 'tolerance'
done

# A current below the floor is not judged: one expected where the oracle
# printed another, both below it, meets the file.
awk -v floor="$FLOOR" 'BEGIN { printf "i(vg)\t0\t%.15e\n", floor / 2 }' >"$WORK/below.got"
{
  echo "reltol $RELTOL"
  echo "floor $FLOOR"
  printf 'i(vg)\t0\t0\n'
} >"$WORK/below-expected.txt"
pass 'a current below the floor on both sides meets the file' compare "$WORK/below-expected.txt" "$WORK/below.got"
has 'the report counts the current as below the floor' '1 below the floor'

# --- the pins are enforced ----------------------------------------------------------

# The script with locks of its own beside it, so that a pin can be changed.
mkdir -p "$WORK/script"
cp "$OSDI" "$HERE/install-lock.sh" "$HERE/ngspice.lock" "$PIN" "$WORK/script/"

# osdi HOME CMD...: the models script with a chosen home.
osdi() { CAPSAICIN_ORACLE_HOME="$1" "$WORK/script/osdi" "${@:2}"; }

# A branch name is not a pin: it would move. It is refused before anything
# is installed.
sed 's/^PSP_REF=.*/PSP_REF=main/' "$PIN" >"$WORK/script/osdi.lock"
fail 'a branch name as PSP_REF is refused' osdi "$WORK/mutable-home" --version
has 'the refusal names PSP_REF' 'PSP_REF'
holds 'the refused pin installed nothing' test ! -e "$WORK/mutable-home"

# A PSP source of another version than the pin is refused, once the source
# is fetched and before the compiler is installed.
sed 's/^PSP_VERSION=.*/PSP_VERSION=0.0.1/' "$PIN" >"$WORK/script/osdi.lock"
mkdir -p "$WORK/other-version"
cp -R "$ORACLE_HOME/locks" "$WORK/other-version/"
fail 'a PSP source of another version than the pin is refused' osdi "$WORK/other-version" --version
has 'the refusal names both versions' "is PSP $upstream_psp"
has 'the refusal names the pin' 'pins 0.0.1'
holds 'no model was built from the refused source' test ! -e "$WORK/other-version/osdi/psp103.osdi"
holds 'the compiler was not installed for the refused source' test ! -e "$WORK/other-version/openvaf-r-$upstream_compiler"

# A compiler whose checksum differs from the pin is refused, and nothing of
# it is installed.
cp "$PIN" "$WORK/script/osdi.lock"
mkdir -p "$WORK/badsum/locks" "$WORK/badsum-src"
cp "$ORACLE_HOME/locks/pdks-$pin_ref."* "$WORK/badsum/locks/"
printf 'this is not a compiler\n' >"$WORK/badsum-src/openvaf-r-$upstream_compiler-${plat/_/-}.tar.gz"
sed -e "s|^OPENVAF_URL_BASE=.*|OPENVAF_URL_BASE=file://$WORK/badsum-src|" \
  -e "s/^OPENVAF_SHA256_$plat=.*/OPENVAF_SHA256_$plat=0000000000000000000000000000000000000000000000000000000000000000/" \
  "$ORACLE_HOME/locks/pdks-$pin_ref.lock" >"$WORK/badsum/locks/pdks-$pin_ref.lock"
fail 'a compiler whose checksum differs from the pin is refused' osdi "$WORK/badsum" --version
has 'the refusal names the checksum' 'the pin is 0000'
holds 'no compiler was installed for the refused checksum' test ! -e "$WORK/badsum/openvaf-r-$upstream_compiler"

# Another worktree can replace the shared models while a comparison runs.
# Move an isolated installation aside as a rebuild would, then load the copy.
mkdir -p "$WORK/snapshot-home"
cp -R "$ORACLE_HOME/locks" "$ORACLE_HOME/osdi" "$WORK/snapshot-home/"
pass 'prepare the BSIM-CMG inputs with a verified OSDI snapshot' osdi \
  "$WORK/snapshot-home" --prepare-bsimcmg "$WORK/snapshot" --with-osdi
mv "$WORK/snapshot-home/osdi" "$WORK/snapshot-home/old-models"
holds 'the snapshot still holds the verified bytes after cache replacement' cmp -s \
  "$WORK/snapshot/bsimcmg.osdi" "$WORK/snapshot-home/old-models/bsimcmg.osdi"
pass 'the BSIM-CMG deck runs from its snapshot during a rebuild' results \
  bsimcmg BSIMCMG_OSDI "$WORK/snapshot/bsimcmg.osdi" "$WORK/run"

mv "$WORK/snapshot-home/old-models" "$WORK/snapshot-home/osdi"
printf 'x' >>"$WORK/snapshot-home/osdi/bsimcmg.osdi"
fail 'preparation refuses to snapshot a changed OSDI file' osdi \
  "$WORK/snapshot-home" --prepare-bsimcmg "$WORK/changed" --with-osdi
holds 'no changed file was handed out' test ! -e "$WORK/changed/bsimcmg.osdi"
manifest=$WORK/snapshot-home/osdi/.oracle-sha256
sed '/ bsimcmg\.osdi$/d' "$manifest" >"$WORK/partial-manifest"
mv "$WORK/partial-manifest" "$manifest"
fail 'preparation refuses a snapshot missing its digest' osdi \
  "$WORK/snapshot-home" --prepare-bsimcmg "$WORK/unverified" --with-osdi
holds 'no unverified file was handed out' test ! -e "$WORK/unverified/bsimcmg.osdi"

# A model file changed after the build is refused, not handed out.
mkdir -p "$WORK/tampered"
cp -R "$ORACLE_HOME/locks" "$ORACLE_HOME/osdi" "$WORK/tampered/"
printf 'x' >>"$WORK/tampered/osdi/psp103.osdi"
fail 'a model file changed after the build is refused' osdi "$WORK/tampered" --version
has 'the refusal names the models directory' "$WORK/tampered/osdi"

for model in cap_cmomi cap_cmomf; do
  rm -rf "$WORK/tampered"
  mkdir -p "$WORK/tampered"
  cp -R "$ORACLE_HOME/locks" "$ORACLE_HOME/osdi" "$WORK/tampered/"
  printf 'x' >>"$WORK/tampered/osdi/$model.osdi"
  fail "a $model file changed after the build is refused" osdi "$WORK/tampered" --version
done

# A models directory the script did not build is refused, not replaced.
mkdir -p "$WORK/foreign/locks" "$WORK/foreign/osdi"
cp -R "$ORACLE_HOME/locks/." "$WORK/foreign/locks/"
fail 'a models directory not built by the script is refused' osdi "$WORK/foreign" --version
has 'the refusal names the directory' "$WORK/foreign/osdi"

# --- no compiled model is committed ---------------------------------------------------

holds 'no compiled model is tracked in the repository' test -z "$(git -C "$HERE" ls-files -- '*.osdi')"

# --- summary --------------------------------------------------------------------------

if [ "$RECORD" = 1 ] && [ "$failed" -eq 0 ]; then
  for deck in psp103 bsimcmg cap_cmomi cap_cmomf; do
    mv "$RECORD_DIR/$deck.txt" "$EXPECTED/$deck.txt"
  done
fi

printf '%d passed, %d failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
