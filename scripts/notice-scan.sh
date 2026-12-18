#!/usr/bin/env bash
# Fails when a tracked file outside the vendored trees carries the notice text of
# a copyleft licence. The project is written from scratch (CONTRIBUTING.md), so a
# file that carries such a notice is either copied code or a document that names
# a licence; the second kind belongs on the exemption list below.
#
# --list-exempt prints that list, one path per line.
#
# See docs/licence-gate.md.
set -euo pipefail

# Trees installed by other projects (Loom, Repo Skills, the Codex CLI). They are
# tooling with their own licence headers, not this project's code.
VENDORED_TREES=(
    .loom
    .claude
    .codex
    .agents
)

# Tracked files that may name a copyleft licence without failing the scan. Each
# entry says why it is here, and an entry that stops being a tracked file is an
# error, so the list cannot go stale.
EXEMPT_FILES=(
    # Names the licence of the repository that ships the OSDI header, in its
    # open questions.
    CONTRIBUTING.md
    # The register of external sources: one row per source, each naming the
    # licence its source carries.
    docs/sources.md
    # Records which licence the OSDI header carries: names the licence of the
    # OpenVAF repositories and quotes their owner's statements about it.
    docs/osdi.md
    # The PDK and compact-model survey: names the licence of two files it
    # deliberately did not read.
    docs/pdk-models.md
    # The Verilog-A route study: a licence-exposure analysis that names the
    # versioned licence of the external compiler and interface repository.
    docs/verilog-a.md
    # The Xyce nonlinear-solver spec: its header block records the licence of
    # the source it was read from, as the spec route requires; the body is our
    # own description of behaviour.
    docs/specs/xyce-nonlinear.md
    # Holds the patterns this scan searches for.
    scripts/notice-scan.sh
    # Plants the notice texts it checks are caught.
    scripts/tests/test-notice-scan.sh
)

# POSIX extended regular expressions, matched case-insensitively against each
# line. A bare acronym is a mention and passes; the full name, a versioned
# identifier or a licensing phrase is notice text and fails.
PATTERNS=(
    # The full name of any GNU licence, as in the canonical notice text.
    '(Affero |Lesser |Library )?General Public License'
    # A versioned identifier: the SPDX form, the "v" form, or a licence field.
    '(^|[^A-Za-z0-9_])(A?GPL|LGPL)[- ]?v?[0-9]'
    # A licensing phrase with no version: "licensed under the GPL".
    'licen[sc]ed under (the )?(A?GPL|LGPL)([^A-Za-z0-9_]|$)'
    # The acronym as an adjective: "GPL-licensed", "LGPL licence".
    '(^|[^A-Za-z0-9_])(A?GPL|LGPL)[- ]licen[sc]e'
)

# Matches shown per file, so one pasted file with a long header does not flood
# the log.
MAX_MATCHES_PER_FILE=5

die() {
    echo "notice-scan: $*" >&2
    exit 2
}

case "${1:-}" in
    --list-exempt)
        printf '%s\n' "${EXEMPT_FILES[@]}"
        exit 0
        ;;
    "") ;;
    *) die "unknown argument '$1'" ;;
esac

root="$(git rev-parse --show-toplevel 2>/dev/null)" || die "not inside a git checkout"
cd "$root"

exclude=()
for tree in "${VENDORED_TREES[@]}"; do
    exclude+=(":(exclude)$tree")
done
for file in "${EXEMPT_FILES[@]}"; do
    git ls-files --error-unmatch -- "$file" >/dev/null 2>&1 \
        || die "exempt file '$file' is not tracked; stage it, or remove the entry"
    exclude+=(":(exclude)$file")
done

grep_args=()
for pattern in "${PATTERNS[@]}"; do
    grep_args+=(-e "$pattern")
done

status=0
git grep -n -I -i -E -m "$MAX_MATCHES_PER_FILE" "${grep_args[@]}" -- . "${exclude[@]}" || status=$?

case "$status" in
    1)
        tracked="$(git ls-files -- . "${exclude[@]}" | wc -l | tr -d '[:space:]')"
        echo "notice-scan: no copyleft notice text in $tracked tracked files"
        ;;
    0)
        echo "notice-scan: copyleft notice text found (file:line:text above)" >&2
        echo "" >&2
        echo "Nothing is copied or translated from another simulator. Remove copied" >&2
        echo "code or text. If the file only names a copyleft licence, add it to" >&2
        echo "EXEMPT_FILES in scripts/notice-scan.sh with a comment saying why." >&2
        exit 1
        ;;
    *)
        exit "$status"
        ;;
esac
