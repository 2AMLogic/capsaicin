#!/usr/bin/env bash
# spec-route-range.sh — run the spec route gate over what a CI event changes.
#
#   EVENT_NAME=pull_request PR_BASE_REF=main scripts/spec-route-range.sh
#   EVENT_NAME=merge_group GROUP_BASE_SHA=<sha> GROUP_HEAD_SHA=<sha> scripts/spec-route-range.sh
#
# The rule (CONTRIBUTING.md, "The spec route for copyleft sources", step 2) is
# about one pull request: a change to a specification file touches nothing
# outside docs/specs/ but its provenance row. A pull_request event is one
# such change. A merge_group event is the queue's candidate commit, which can
# stack several pull requests on the base; checking the whole range as one
# diff would fail a specification pull request queued next to a code pull
# request, so each first-parent commit in the range is checked on its own
# diff against its first parent.
#
# Exit: 0 every change passes; 1 a change breaks the rule; 2 the range could
# not be resolved (an absent base or head is an error, never a pass).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GATE="$HERE/check-spec-route.sh"

die() {
  echo "spec-route-range: $*" >&2
  exit 2
}

paths_between() {
  git -c core.quotePath=false diff --no-renames --name-only "$@"
}

need_commit() {
  git cat-file -e "$1^{commit}" 2>/dev/null || die "$2 '$1' is not a commit in this checkout"
}

case "${EVENT_NAME:-}" in
  pull_request)
    [[ -n "${PR_BASE_REF:-}" ]] || die "pull_request event without PR_BASE_REF"
    need_commit "origin/$PR_BASE_REF" "base ref"
    paths_between "origin/$PR_BASE_REF...HEAD" | "$GATE"
    ;;
  merge_group)
    [[ -n "${GROUP_BASE_SHA:-}" ]] || die "merge_group event without GROUP_BASE_SHA"
    [[ -n "${GROUP_HEAD_SHA:-}" ]] || die "merge_group event without GROUP_HEAD_SHA"
    need_commit "$GROUP_BASE_SHA" "merge group base"
    need_commit "$GROUP_HEAD_SHA" "merge group head"
    commits="$(git rev-list --first-parent --reverse "$GROUP_BASE_SHA..$GROUP_HEAD_SHA")"
    [[ -n "$commits" ]] || die "no commits between merge group base and head"
    status=0
    while IFS= read -r commit; do
      echo "spec-route-range: checking $commit"
      paths_between "$commit^1" "$commit" | "$GATE" || status=$?
      [[ "$status" -le 1 ]] || exit "$status"
    done <<<"$commits"
    exit "$status"
    ;;
  *)
    die "unsupported event '${EVENT_NAME:-}' (expected pull_request or merge_group)"
    ;;
esac
