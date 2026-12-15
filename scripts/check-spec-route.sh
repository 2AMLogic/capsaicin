#!/usr/bin/env bash
set -euo pipefail

SPEC_DIR='docs/specs/'
SPEC_README='docs/specs/README.md'
SOURCES='docs/sources.md'

if [[ -t 0 ]]; then
  echo "usage: $0 < changed-paths   (one path per line, as git diff --name-only prints them)" >&2
  exit 2
fi

specs=()
offences=()
seen=0

while IFS= read -r path || [[ -n "$path" ]]; do
  [[ -n "$path" ]] || continue
  seen=$((seen + 1))
  if [[ "$path" == "$SPEC_README" ]]; then
    continue
  fi
  if [[ "$path" == "$SPEC_DIR"* ]]; then
    specs+=("$path")
  elif [[ "$path" != "$SOURCES" ]]; then
    offences+=("$path")
  fi
done

if [[ "$seen" -eq 0 ]]; then
  echo "spec-route-gate: no changed paths on stdin; the diff that feeds this gate produced nothing" >&2
  exit 2
fi

if [[ "${#specs[@]}" -eq 0 ]]; then
  echo "spec-route-gate: ok: no specification file changed"
  exit 0
fi

if [[ "${#offences[@]}" -eq 0 ]]; then
  echo "spec-route-gate: ok: ${#specs[@]} specification file(s) changed; every other path is in docs/specs/ or is docs/sources.md"
  exit 0
fi

{
  echo "spec-route-gate: FAIL: this pull request changes a specification file and also touches paths outside docs/specs/."
  echo
  echo 'Rule (CONTRIBUTING.md, "The spec route for copyleft sources", step 2; docs/specs/README.md):'
  echo '  A pull request that adds or changes a specification file touches nothing'
  echo "  outside docs/specs/ except that spec's provenance row in docs/sources.md."
  echo
  echo 'Specification files changed:'
  printf '  %s\n' "${specs[@]}"
  echo
  echo 'Changed outside docs/specs/, and not docs/sources.md:'
  printf '  %s\n' "${offences[@]}"
  echo
  echo 'Split the change: the specification and its provenance row in one pull request, everything else in another.'
} >&2
exit 1
