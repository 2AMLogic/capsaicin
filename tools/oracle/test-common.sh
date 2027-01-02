# shellcheck shell=bash
# The assertions and the upstream fetch that test.sh and test-osdi.sh share.
# Each sets ORACLE, the ngspice wrapper, and WORK, its temporary directory,
# before sourcing this file, and prints its own summary from $passed and
# $failed.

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
