#!/usr/bin/env bash
set -euo pipefail

BEGIN_MARKER='<!-- BEGIN PROJECT RULES -->'
END_MARKER='<!-- END PROJECT RULES -->'

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CLAUDE_MD="${1:-$ROOT/CLAUDE.md}"
AGENTS_MD="${2:-$ROOT/AGENTS.md}"

block() {
  awk -v begin="$BEGIN_MARKER" -v end="$END_MARKER" '
    BEGIN { inside = 0; begins = 0; ends = 0 }
    $0 == begin { begins++; inside = 1; next }
    $0 == end { ends++; inside = 0; next }
    inside { print }
    END { exit ((begins == 1 && ends == 1 && inside == 0) ? 0 : 1) }
  ' "$1"
}

load_block() {
  local file="$1" name="$2"
  if [[ ! -f "$file" ]]; then
    echo "project-rules-gate: $name not found at $file" >&2
    exit 2
  fi
  BLOCK="$(block "$file")" || {
    {
      echo "project-rules-gate: $name has no well-formed PROJECT RULES block."
      echo "It needs exactly one $BEGIN_MARKER line and, after it, exactly one $END_MARKER line, each alone on its own line."
    } >&2
    exit 2
  }
  if [[ -z "$BLOCK" ]]; then
    echo "project-rules-gate: the PROJECT RULES block in $name is empty; both runtimes must see the rules." >&2
    exit 2
  fi
}

load_block "$CLAUDE_MD" CLAUDE.md
CLAUDE_BLOCK="$BLOCK"
load_block "$AGENTS_MD" AGENTS.md
AGENTS_BLOCK="$BLOCK"

if [[ "$CLAUDE_BLOCK" == "$AGENTS_BLOCK" ]]; then
  echo "project-rules-gate: ok: CLAUDE.md and AGENTS.md carry the same PROJECT RULES block"
  exit 0
fi

{
  echo "project-rules-gate: FAIL: the PROJECT RULES block differs between CLAUDE.md and AGENTS.md."
  echo
  echo 'Rule (CONTRIBUTING.md, "Everything else", the CLAUDE.md and AGENTS.md bullet):'
  echo '  CLAUDE.md and AGENTS.md carry the same project rules between their'
  echo "  $BEGIN_MARKER and $END_MARKER lines, so a runtime"
  echo '  that reads only AGENTS.md still sees the licence boundary.'
  echo
  echo 'Copy the block from one file to the other, markers included.'
  echo 'Difference (< CLAUDE.md, > AGENTS.md):'
  diff <(printf '%s\n' "$CLAUDE_BLOCK") <(printf '%s\n' "$AGENTS_BLOCK") || true
} >&2
exit 1
