#!/usr/bin/env bash
set -euo pipefail

GATE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/check-project-rules.sh"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/check-project-rules.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
CLAUDE_MD="$TMP/CLAUDE.md"
AGENTS_MD="$TMP/AGENTS.md"

BEGIN='<!-- BEGIN PROJECT RULES -->'
END='<!-- END PROJECT RULES -->'

RULES=$'# Working in capsaicin\n\nA from-scratch MIT Rust circuit simulator.\n\n## Rules for this repo\n\n'
RULES+=$'- **Licence boundary.** Never copy or translate code from another simulator.\n'
RULES+=$'- **ngspice is the oracle.** Every device model is tested against it.\n'
RULES+=$'- **Siblings first.** Check the sibling engines before building.'

EDITED="${RULES/Every device model/Every analysis}"

# pair <CLAUDE.md block> <AGENTS.md block>: each block between the markers,
# followed by a Loom block that differs between the two files, as in the repository.
pair() {
  printf '%s\n%s\n%s\n\n<!-- BEGIN LOOM ORCHESTRATION -->\nloom block for Claude Code\n<!-- END LOOM ORCHESTRATION -->\n' \
    "$BEGIN" "$1" "$END" > "$CLAUDE_MD"
  printf '%s\n%s\n%s\n\n<!-- BEGIN LOOM ORCHESTRATION (AGENTS) -->\nloom block for AGENTS.md-aware runtimes\n<!-- END LOOM ORCHESTRATION (AGENTS) -->\n' \
    "$BEGIN" "$2" "$END" > "$AGENTS_MD"
}

passed=0
failed=0
last_out=''

run() {
  local want="$1" name="$2" out rc
  shift 2
  rc=0
  out="$("$GATE" "$@" 2>&1)" || rc=$?
  last_out="$out"
  if [[ "$rc" -eq "$want" ]]; then
    passed=$((passed + 1))
    echo "ok      $name"
  else
    failed=$((failed + 1))
    echo "FAIL    $name: expected exit $want, got $rc" >&2
    printf '%s\n' "$out" | sed 's/^/        | /' >&2
  fi
}

# Checks the two fixture files.
expect() {
  run "$1" "$2" "$CLAUDE_MD" "$AGENTS_MD"
}

expect_line() {
  local name="$1" line="$2"
  if printf '%s\n' "$last_out" | grep -qxF -- "$line"; then
    passed=$((passed + 1))
    echo "ok      $name"
  else
    failed=$((failed + 1))
    echo "FAIL    $name: message lacks the line '$line'" >&2
    printf '%s\n' "$last_out" | sed 's/^/        | /' >&2
  fi
}

reject_line() {
  local name="$1" line="$2"
  if printf '%s\n' "$last_out" | grep -qxF -- "$line"; then
    failed=$((failed + 1))
    echo "FAIL    $name: message names '$line'" >&2
  else
    passed=$((passed + 1))
    echo "ok      $name"
  fi
}

pair "$RULES" "$RULES"
expect 0 'identical blocks pass, with different Loom blocks around them'
expect_line 'the ok message names both files' \
  'project-rules-gate: ok: CLAUDE.md and AGENTS.md carry the same PROJECT RULES block'

pair "$RULES" "$EDITED"
expect 1 'a changed rule fails'
expect_line 'the failure names the rule source' \
  'Rule (CONTRIBUTING.md, "Everything else", the CLAUDE.md and AGENTS.md bullet):'
expect_line 'the difference shows the CLAUDE.md line' \
  '< - **ngspice is the oracle.** Every device model is tested against it.'
expect_line 'the difference shows the AGENTS.md line' \
  '> - **ngspice is the oracle.** Every analysis is tested against it.'

pair "$RULES" "${RULES%$'\n'*}"
expect 1 'a rule missing from AGENTS.md fails'
expect_line 'the difference names the missing rule' \
  '< - **Siblings first.** Check the sibling engines before building.'

pair "$RULES" "$RULES "
expect 1 'a trailing space in one copy fails'

pair "$RULES" "$RULES"
printf '%s\n' "$RULES" > "$CLAUDE_MD"
expect 2 'no markers in CLAUDE.md is refused'
expect_line 'the refusal names the file' \
  'project-rules-gate: CLAUDE.md has no well-formed PROJECT RULES block.'

pair "$RULES" "$RULES"
printf '%s\n%s\n%s\n' "$BEGIN" "$RULES" "$RULES" > "$AGENTS_MD"
expect 2 'no end marker in AGENTS.md is refused'
expect_line 'the refusal names the file' \
  'project-rules-gate: AGENTS.md has no well-formed PROJECT RULES block.'

pair "$RULES" "$RULES"
printf '%s\n%s\n%s\n%s\n%s\n%s\n' "$BEGIN" "$RULES" "$END" "$BEGIN" "$RULES" "$END" > "$CLAUDE_MD"
expect 2 'two blocks in one file are refused'

pair "$RULES" "$RULES"
printf '%s\n%s\n%s\n%s\n' "$END" "$RULES" "$BEGIN" "$RULES" > "$CLAUDE_MD"
expect 2 'an end marker before the begin marker is refused'

pair "$RULES" "$RULES"
printf '%s (mirrored in AGENTS.md)\n%s\n%s\n' "$BEGIN" "$RULES" "$END" > "$CLAUDE_MD"
expect 2 'a begin marker with text after it is not a marker'

pair "$RULES" "$RULES"
printf '%s\n%s\n' "$BEGIN" "$END" > "$AGENTS_MD"
expect 2 'an empty block is refused'
expect_line 'the refusal says the block is empty' \
  'project-rules-gate: the PROJECT RULES block in AGENTS.md is empty; both runtimes must see the rules.'

run 2 'a missing file is refused' "$CLAUDE_MD" "$TMP/missing/AGENTS.md"
expect_line 'the refusal names the missing path' \
  "project-rules-gate: AGENTS.md not found at $TMP/missing/AGENTS.md"

run 0 "the repository's own CLAUDE.md and AGENTS.md pass with no arguments"

echo
echo "$passed passed, $failed failed"
[[ "$failed" -eq 0 ]]
