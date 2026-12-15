#!/usr/bin/env bash
# Tests scripts/spec-route-range.sh against throwaway repositories.
set -euo pipefail

SCRIPT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/spec-route-range.sh"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

passed=0
failed=0

check() {
  local want="$1" name="$2" rc=0
  shift 2
  ( cd "$WORK/repo" && env "$@" "$SCRIPT" ) >"$WORK/out" 2>&1 || rc=$?
  if [[ "$rc" -eq "$want" ]]; then
    passed=$((passed + 1))
    echo "ok      $name"
  else
    failed=$((failed + 1))
    echo "FAIL    $name: expected exit $want, got $rc" >&2
    sed 's/^/        | /' "$WORK/out" >&2
  fi
}

g() {
  git -C "$WORK/repo" -c user.name=test -c user.email=test@example.invalid -c commit.gpgsign=false "$@"
}

# land <branch> <path>...: a branch off the current tip that writes each path,
# merged back with a merge commit, as the queue does for one pull request.
land() {
  local branch="$1" path
  shift
  g checkout -q -b "$branch"
  for path in "$@"; do
    mkdir -p "$WORK/repo/$(dirname "$path")"
    echo "$branch" >>"$WORK/repo/$path"
    g add "$path"
  done
  g commit -q -m "$branch"
  g checkout -q main
  g merge -q --no-ff -m "merge $branch" "$branch"
}

mkdir "$WORK/repo"
g init -q -b main
echo seed >"$WORK/repo/README.md"
g add README.md
g commit -q -m seed
base="$(g rev-parse HEAD)"

land spec-only docs/specs/a.md docs/sources.md
after_spec="$(g rev-parse HEAD)"
land code-only src/lib.rs
after_code="$(g rev-parse HEAD)"
land mixed docs/specs/b.md src/other.rs
after_mixed="$(g rev-parse HEAD)"

check 0 'a group of one specification pull request passes' \
  EVENT_NAME=merge_group GROUP_BASE_SHA="$base" GROUP_HEAD_SHA="$after_spec"
check 0 'a specification pull request queued with a code pull request passes' \
  EVENT_NAME=merge_group GROUP_BASE_SHA="$base" GROUP_HEAD_SHA="$after_code"
check 1 'a pull request mixing a specification with code fails inside a group' \
  EVENT_NAME=merge_group GROUP_BASE_SHA="$base" GROUP_HEAD_SHA="$after_mixed"
check 1 'a group of only the mixed pull request fails' \
  EVENT_NAME=merge_group GROUP_BASE_SHA="$after_code" GROUP_HEAD_SHA="$after_mixed"
check 2 'a merge group without a base is an error' \
  EVENT_NAME=merge_group GROUP_BASE_SHA= GROUP_HEAD_SHA="$after_spec"
check 2 'a merge group whose base is not a commit is an error' \
  EVENT_NAME=merge_group GROUP_BASE_SHA=0000000000000000000000000000000000000000 GROUP_HEAD_SHA="$after_spec"
check 2 'an empty merge group range is an error' \
  EVENT_NAME=merge_group GROUP_BASE_SHA="$after_spec" GROUP_HEAD_SHA="$after_spec"
check 2 'an unknown event is an error' EVENT_NAME=push

# pull_request: origin/<base> against HEAD.
g update-ref refs/remotes/origin/main "$base"
g checkout -q -b pr-spec "$base"
mkdir -p "$WORK/repo/docs/specs"
echo spec >"$WORK/repo/docs/specs/c.md"
g add docs/specs/c.md
g commit -q -m pr-spec
check 0 'a specification pull request passes' EVENT_NAME=pull_request PR_BASE_REF=main
echo code >"$WORK/repo/code.rs"
g add code.rs
g commit -q -m pr-mixed
check 1 'a mixed pull request fails' EVENT_NAME=pull_request PR_BASE_REF=main
check 2 'a pull request without a base ref is an error' EVENT_NAME=pull_request PR_BASE_REF=
check 2 'a pull request whose base ref is missing is an error' EVENT_NAME=pull_request PR_BASE_REF=absent

echo "$passed passed, $failed failed"
[[ "$failed" -eq 0 ]]
