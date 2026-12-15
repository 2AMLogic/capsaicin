#!/usr/bin/env bash
# Generates THIRD_PARTY_LICENSES.md from the dependency graph with cargo-about,
# or checks that the committed file is current. Needs `cargo-about` (0.9.3, the
# version CI pins) and `jq`. See docs/licence-gate.md.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
out="$root/THIRD_PARTY_LICENSES.md"
renderer="$here/third-party-licences.jq"

die() {
    echo "third-party-licences: $*" >&2
    exit 2
}

mode="${1:-}"
if [ "$#" -ne 1 ] || { [ "$mode" != --check ] && [ "$mode" != --write ]; }; then
    die "usage: $0 --check | --write"
fi

command -v cargo-about >/dev/null 2>&1 \
    || die "cargo-about is not installed: cargo install cargo-about --locked --version 0.9.3"
command -v jq >/dev/null 2>&1 || die "jq is not installed"

# --locked makes the run fail rather than resolve a new dependency: the
# committed Cargo.lock is what THIRD_PARTY_LICENSES.md must describe.
generate() {
    (cd "$root" && cargo about generate --workspace --all-features --locked --format json) \
        | jq -r -f "$renderer"
}

generated="$(mktemp)"
trap 'rm -f "$generated"' EXIT
generate >"$generated"

if [ "$mode" = --write ]; then
    cp "$generated" "$out"
    echo "third-party-licences: wrote ${out#"$root"/}"
elif cmp -s "$generated" "$out"; then
    echo "third-party-licences: ${out#"$root"/} is current"
else
    diff -u "$out" "$generated" || true
    die "${out#"$root"/} is out of date; run $0 --write and commit the result"
fi
