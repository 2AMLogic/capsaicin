#!/usr/bin/env bash
# Runs the reference side of the sweep benchmark (docs/benchmarks.md, "The
# sweep benchmark") for one deck, one job and one arrangement, and writes the
# report capsaicin-bench produces.
#
#   scripts/sweep-baseline.sh --deck <DECK> --job <JOB> --arrangement <NAME> \
#       --repeats <N> --output <FILE.json> [--workers <N>]
#
# From a clean checkout, on a host with a C toolchain (make, a C compiler,
# bison, flex), curl and tar, this provides everything the measurement needs:
#
#   tools/oracle/ngspice      the pinned oracle, built from the pin if needed
#   cargo                     the stable toolchain, installed by rustup into
#                             the work directory when the host has none
#   SKY130_A                  the sky130A library, read from the environment;
#                             fetched from the pin in 2AMLogic/pdks (the
#                             commit tools/oracle/ngspice.lock names) and
#                             checked by SHA-256 when the variable is unset
#
# The work directory holds what the script installed; it is kept, so a second
# run starts at once:
#   CAPSAICIN_BENCH_WORK      default ~/.cache/capsaicin/bench
# A clean, quiet host is the point of the protocol: the report records the
# load average it saw, and a loaded host stretches every timing.

set -euo pipefail

usage() {
    sed -n '2,25p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

deck=''
job=''
arrangement=''
repeats=''
output=''
workers=''

while [ "$#" -gt 0 ]; do
    case $1 in
        --deck) deck=${2:?} ;;
        --job) job=${2:?} ;;
        --arrangement) arrangement=${2:?} ;;
        --repeats) repeats=${2:?} ;;
        --output) output=${2:?} ;;
        --workers) workers=${2:?} ;;
        -h | --help) usage ;;
        *) echo "sweep-baseline: unknown argument $1" >&2; usage ;;
    esac
    shift 2
done
if [ -z "$deck" ] || [ -z "$job" ] || [ -z "$arrangement" ] || [ -z "$repeats" ] || [ -z "$output" ]; then usage; fi
case $arrangement in processes | loop) ;; *) echo "sweep-baseline: --arrangement is processes or loop" >&2; exit 2 ;; esac

root=$(cd "$(dirname "$0")/.." && pwd -P)
work=${CAPSAICIN_BENCH_WORK:-${XDG_CACHE_HOME:-$HOME/.cache}/capsaicin/bench}
mkdir -p "$work"

log() { echo "[sweep-baseline $(date -u +%Y-%m-%dT%H:%M:%SZ)] $*" >&2; }

# --- the oracle ---------------------------------------------------------------

log "providing the pinned oracle"
"$root/tools/oracle/ngspice" --version
# The wrapper is named, not the binary it provides: the report then carries
# the pin and the configure options. capsaicin-bench runs the binary itself.
oracle=$root/tools/oracle/ngspice

# --- cargo --------------------------------------------------------------------

if ! command -v cargo >/dev/null 2>&1; then
    log "installing the stable toolchain with rustup into $work/rust"
    export CARGO_HOME="$work/rust/cargo" RUSTUP_HOME="$work/rust/rustup"
    if [ ! -x "$CARGO_HOME/bin/cargo" ]; then
        curl -fsSL --retry 3 https://sh.rustup.rs | sh -s -- -y --profile minimal --no-modify-path
    fi
    export PATH="$CARGO_HOME/bin:$PATH"
fi
log "building capsaicin-bench with $(cargo --version)"
target=$(cd "$root" && cargo metadata --format-version 1 --no-deps     | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
(cd "$root" && cargo build --release -p capsaicin-bench)
bench=$target/release/capsaicin-bench

# --- the library --------------------------------------------------------------

library_args=()
if [ -n "${SKY130_A:-}" ]; then
    library_args=(--library "$SKY130_A/libs.tech/ngspice/sky130.lib.spice")
else
    pdk="$work/pdk"
    if [ ! -f "$pdk/sky130A/libs.tech/ngspice/sky130.lib.spice" ]; then
        log "fetching the pinned sky130A library"
        lock=$root/tools/oracle/ngspice.lock
        repo=$(sed -n 's/^PDKS_REPO=//p' "$lock")
        ref=$(sed -n 's/^PDKS_REF=//p' "$lock")
        mkdir -p "$pdk"
        curl -fsSL --retry 3 -o "$pdk/upstream.lock" \
            "https://raw.githubusercontent.com/$repo/$ref/pdks/sky130/upstream.lock"
        base=$(sed -n 's/^SKY130_URL_BASE=//p' "$pdk/upstream.lock")
        # Decompress through zstd, or through python's zstandard where the
        # host has no zstd binary.
        if command -v zstd >/dev/null 2>&1; then
            unzstd() { zstd -dc "$1"; }
        else
            python3 -c 'import zstandard' 2>/dev/null || {
                echo "sweep-baseline: no zstd binary and no python zstandard module; install zstd (or pip install zstandard) and rerun" >&2
                exit 1
            }
            unzstd() {
                python3 - "$1" <<'PY'
import sys, zstandard
with open(sys.argv[1], "rb") as source:
    sys.stdout.buffer.write(zstandard.ZstdDecompressor().stream_reader(source).read())
PY
            }
        fi
        # Download one tarball, check it against the pin and extract it.
        extract() {
            local part=$1 pattern=$2 key want got
            case $part in
                common) key=SKY130_COMMON_SHA256 ;;
                sky130_fd_pr) key=SKY130_FD_PR_SHA256 ;;
            esac
            want=$(sed -n "s/^${key}=//p" "$pdk/upstream.lock")
            curl -fsSL --retry 3 -o "$pdk/$part.tar.zst" "$base/$part.tar.zst"
            got=$(sha256sum "$pdk/$part.tar.zst" | cut -d' ' -f1)
            [ "$got" = "$want" ] || { echo "sweep-baseline: $part.tar.zst sha256 $got, want $want" >&2; exit 1; }
            unzstd "$pdk/$part.tar.zst" | tar -x -C "$pdk" --wildcards "$pattern"
        }
        # Each tarball is extracted by what it holds: a pattern that matches
        # nothing makes tar exit non-zero.
        extract common 'sky130A/libs.tech/ngspice/*'
        extract sky130_fd_pr 'sky130A/libs.ref/sky130_fd_pr/spice/*'
    fi
    library_args=(--library "$pdk/sky130A/libs.tech/ngspice/sky130.lib.spice")
fi

# --- the measurement ----------------------------------------------------------

worker_args=()
[ -z "$workers" ] || worker_args=(--workers "$workers")
log "running $arrangement, $repeats repeats"
mkdir -p "$(dirname "$output")"
status=0
"$bench" run \
    --deck "$deck" --job "$job" --arrangement "$arrangement" \
    --repeats "$repeats" --ngspice "$oracle" "${library_args[@]}" "${worker_args[@]}" \
    --compact --output "$output" || status=$?
log "capsaicin-bench exited $status (3: a variant failed, 4: the arrangements disagree)"
exit "$status"
