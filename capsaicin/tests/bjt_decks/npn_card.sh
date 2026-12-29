#!/usr/bin/env bash
# Project the isolated SKY130 NPN card and its parameter scope from the
# pinned wrapper. Both the Rust and ngspice tests read this same text.
set -eu
awk '
  /^[[:space:]]*([*$]|$)/ { next }
  /^\+/ { if (keep) print; next }
  { keep = tolower($1) == ".param" || (tolower($1) == ".model" && tolower($3) == "npn") }
  keep { print; if (tolower($1) == ".model") models++ }
  END { if (models != 1) exit 1 }
' "$1"
