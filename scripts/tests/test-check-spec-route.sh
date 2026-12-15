#!/usr/bin/env bash
set -euo pipefail

GATE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/check-spec-route.sh"

passed=0
failed=0
last_out=''

expect() {
  local want="$1" name="$2" input="$3" out rc
  rc=0
  out="$("$GATE" 2>&1 <<<"$input")" || rc=$?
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

expect 0 'a specification alone passes' 'docs/specs/klu.md'

expect 0 'a specification with its provenance row passes' $'docs/sources.md\ndocs/specs/klu.md'

expect 0 'a specification with the exempt README passes' $'docs/specs/README.md\ndocs/specs/klu.md'

expect 0 'a change with no specification passes' $'capsaicin/src/lib.rs\nCargo.toml\ndocs/sources.md'

expect 0 'the README of docs/specs is not a specification' $'docs/specs/README.md\ncapsaicin/src/lib.rs'

expect 0 'a path that only starts like docs/specs is not a specification' \
  $'docs/specs-extra/klu.md\ndocs/specs.md\ncapsaicin/src/lib.rs'

expect 0 'blank lines are ignored' $'\ndocs/specs/klu.md\n\n'

expect 1 'a specification with a source file fails' $'docs/specs/klu.md\ncapsaicin/src/lib.rs'
expect_line 'the failure names the rule source' 'Rule (CONTRIBUTING.md, "The spec route for copyleft sources", step 2; docs/specs/README.md):'
expect_line 'the failure names the specification' '  docs/specs/klu.md'
expect_line 'the failure names the path outside docs/specs' '  capsaicin/src/lib.rs'

expect 1 'a specification in a subdirectory with a source file fails' $'docs/specs/solver/klu.md\ncapsaicin/src/lib.rs'

expect 1 'a specification with its provenance row and a source file fails' $'docs/specs/klu.md\ndocs/sources.md\ncapsaicin/src/lib.rs'
expect_line 'the failure names the path outside docs/specs' '  capsaicin/src/lib.rs'
reject_line 'the provenance row is not reported' '  docs/sources.md'

expect 1 'a specification with a test file fails' $'docs/specs/klu.md\ncapsaicin/tests/klu.rs'

expect 1 'the exempt README beside a specification and a source file still fails' \
  $'docs/specs/README.md\ndocs/specs/klu.md\ncapsaicin/src/lib.rs'
reject_line 'the README is not reported' '  docs/specs/README.md'

expect 2 'no changed paths is refused' ''

echo
echo "$passed passed, $failed failed"
[[ "$failed" -eq 0 ]]
