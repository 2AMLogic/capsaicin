#!/usr/bin/env bash
# Tests for scripts/notice-scan.sh. Each case builds a throwaway git repository
# and runs the scan in it; the last two run the scan outside a repository, or
# in one missing an exempt file. CI runs this script.
set -euo pipefail

scan="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/notice-scan.sh"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

passed=0
failed=0

# new_repo NAME: an empty repository holding a tracked stub for every exempt
# file, since the scan refuses an exemption that is not tracked.
new_repo() {
    mkdir -p "$work/$1"
    git -C "$work/$1" -c init.defaultBranch=main init -q
    while IFS= read -r file; do
        mkdir -p "$work/$1/$(dirname "$file")"
        : >"$work/$1/$file"
        git -C "$work/$1" add -- "$file"
    done < <("$scan" --list-exempt)
}

# track REPO PATH TEXT: write TEXT to PATH and stage it, so the scan sees it.
track() {
    mkdir -p "$work/$1/$(dirname "$2")"
    printf '%s\n' "$3" >"$work/$1/$2"
    git -C "$work/$1" add -- "$2"
}

# check NAME STATUS DIR [TEXT [ABSENT]]: run the scan in $work/DIR, expect exit
# STATUS, that the output contains TEXT, when given, and that it does not
# contain ABSENT, when given.
check() {
    local name="$1" want="$2" text="${4:-}" absent="${5:-}"
    local status=0 out
    out="$(cd "$work/$3" && "$scan" 2>&1)" || status=$?
    if [ "$status" -ne "$want" ]; then
        echo "FAIL $name: exit $status, expected $want"
        failed=$((failed + 1))
    elif [ -n "$text" ] && ! grep -qF -- "$text" <<<"$out"; then
        echo "FAIL $name: output does not mention '$text'"
        failed=$((failed + 1))
    elif [ -n "$absent" ] && grep -qF -- "$absent" <<<"$out"; then
        echo "FAIL $name: output mentions '$absent'"
        failed=$((failed + 1))
    else
        echo "ok   $name"
        passed=$((passed + 1))
        return
    fi
    while IFS= read -r line; do
        printf '       %s\n' "$line"
    done <<<"$out"
}

clean=0
caught=1
misuse=2

notice='This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.'

new_repo plain
track plain src/lib.rs '//! A from-scratch simulator.'
check "a file with no licence text passes" "$clean" plain

new_repo permissive
track permissive LICENSE-MIT 'Licensed under MIT OR Apache-2.0 or BSD-2-Clause or BSD-3-Clause; also Zlib, Unicode-3.0 and Unlicense.'
check "permissive licence names pass" "$clean" permissive

new_repo mention
track mention docs/notes.md 'The GPL is copyleft, and so are the LGPL and the AGPL. The word copyleft is fine too.'
check "a bare acronym is a mention and passes" "$clean" mention

new_repo untracked
mkdir -p "$work/untracked/src"
printf '%s\n' "/* $notice */" >"$work/untracked/src/lib.rs"
check "an untracked file is not scanned" "$clean" untracked

new_repo vendored
track vendored .loom/skills/gpl/COPYING "$notice"
track vendored .claude/skills/gpl.rs "// SPDX-License-Identifier: GPL-3.0-or-later"
check "a vendored tree is not scanned" "$clean" vendored

new_repo nested
track nested vendor/.loom/COPYING "$notice"
check "a directory named like a vendored tree, but nested, is scanned" "$caught" nested "vendor/.loom/COPYING"

new_repo exempt
track exempt CONTRIBUTING.md 'OpenVAF (GPL-3.0) is read only through the spec route.'
check "an exempt path passes" "$clean" exempt

register='The repository licence is GPL-3.0, and the header is licensed under GPLv3+ by the statement of its owner.'

new_repo osdi
track osdi docs/osdi.md "$register"
check "a register page on the list may name a licence" "$clean" osdi

new_repo sibling
track sibling docs/osdi-header.md "$register"
check "the same wording in a page beside it is caught" "$caught" sibling "docs/osdi-header.md:1"

spec='docs/specs/xyce-linear-solver.md'
header='# Xyce linear solver strategy

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437
Licence:   GPL-3.0
Read on:   2026-12-16
Scope:     How Xyce chooses its linear solvers.
```'

new_repo header
track header "$spec" "$header

This document describes what Xyce does, in our own words."
check "a specification's header naming a copyleft licence passes" "$clean" header

new_repo body
track body "$spec" "$header

The sparse solver is licensed under the GPL."
check "notice text in a specification's body is caught, its Licence line not" "$caught" body "$spec:11" ":6:"

new_repo field
track field "$spec" "${header/Revision:  master/Revision:  GPL-3.0 master}"
check "the identifier in another header field is caught" "$caught" field "$spec:5" ":6:"

new_repo preamble
track preamble "$spec" '# Xyce linear solver strategy

Prose comes before the header here.

```
Licence:   GPL-3.0
```'
check "a Licence line in a block that follows prose is caught" "$caught" preamble "$spec:6"

new_repo nested_headings
track nested_headings "$spec" "## Solver
### Strategy
#### Selection
##### Conditions
###### Defaults

$header"
check "headings at levels one through six may precede the header" "$clean" nested_headings

new_repo hash_prose
track hash_prose "$spec" '#140 documents this example.

```
Licence:   GPL-3.0
```'
check "a Licence line in a block after hash-prefixed prose is caught" "$caught" hash_prose "$spec:4"

new_repo too_many_hashes
track too_many_hashes "$spec" '####### This is prose.

```
Licence:   GPL-3.0
```'
check "a line with seven hashes is not a heading" "$caught" too_many_hashes "$spec:4"

new_repo outside
track outside docs/linear-solver.md "$header"
check "the same header outside docs/specs/ is caught" "$caught" outside "docs/linear-solver.md:6"

new_repo binary
mkdir -p "$work/binary"
printf '// %s\0\0\0' "$notice" >"$work/binary/fixture.bin"
git -C "$work/binary" add -- fixture.bin
check "a binary file is not scanned" "$clean" binary

new_repo canonical
track canonical src/lib.rs "/* $notice */"
check "the canonical notice text is caught" "$caught" canonical "src/lib.rs:1"

new_repo spdx
track spdx src/lib.rs '// SPDX-License-Identifier: GPL-3.0-or-later'
check "an SPDX identifier is caught" "$caught" spdx "src/lib.rs:1"

new_repo field
track field Cargo.toml '[package]
license = "AGPL-3.0"'
check "a licence field is caught" "$caught" field "Cargo.toml:2"

new_repo lesser
track lesser docs/klu.md 'KLU is distributed under the terms of the GNU Lesser General Public License, version 2.1 or later.'
check "the Lesser licence is caught" "$caught" lesser "docs/klu.md:1"

new_repo vform
track vform vform.h '/* This file is GPLv2. */'
check "the v form of the identifier is caught" "$caught" vform "vform.h"

new_repo phrase
track phrase README.md 'The parser is licensed under the LGPL.'
check "a licensing phrase without a version is caught" "$caught" phrase "README.md:1"

new_repo adjective
track adjective NOTES.md 'Do not link GPL-licensed code.'
check "the acronym as an adjective is caught" "$caught" adjective "NOTES.md:1"

new_repo mixed
track mixed x.md 'Gnu AFFERO General PUBLIC License'
check "matching ignores case" "$caught" mixed "x.md:1"

new_repo linestart
track linestart COPYING 'LGPL-2.1-or-later'
check "an identifier at the start of a line is caught" "$caught" linestart "COPYING:1"

# The merge gate runs the scan as `bash scripts/notice-scan.sh` in a checkout
# whose files may not be executable (a temporary directory mounted noexec, or a
# copy that lost its mode bits), so the scan must work without the execute bit.
new_repo noexec
mkdir -p "$work/noexec/scripts"
cp "$scan" "$work/noexec/scripts/notice-scan.sh"
chmod -x "$work/noexec/scripts/notice-scan.sh"
git -C "$work/noexec" add -f -- scripts/notice-scan.sh
track noexec src/lib.rs "/* $notice */"
status=0
out="$(cd "$work/noexec" && bash scripts/notice-scan.sh 2>&1)" || status=$?
if [ "$status" -eq "$caught" ] && grep -qF -- "src/lib.rs:1" <<<"$out"; then
    echo "ok   a checkout without the execute bit is scanned through bash"
    passed=$((passed + 1))
else
    echo "FAIL a checkout without the execute bit is scanned through bash: exit $status"
    printf '       %s\n' "$out"
    failed=$((failed + 1))
fi

mkdir -p "$work/stale"
git -C "$work/stale" -c init.defaultBranch=main init -q
check "an exemption that is not a tracked file is an error" "$misuse" stale "is not tracked"

mkdir -p "$work/notarepo"
check "a directory that is not a repository is an error" "$misuse" notarepo "not inside a git checkout"

echo "notice-scan tests: $passed passed, $failed failed"
[ "$failed" -eq 0 ]
