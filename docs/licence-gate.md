# The licence gate

`capsaicin` is MIT and written from scratch; nothing is copied or translated
from another simulator ([`CONTRIBUTING.md`](../CONTRIBUTING.md)). The gate is
that rule run by a machine on every pull request, so it does not depend on
anyone remembering it. It has three checks, each a job in
[`.github/workflows/licence.yml`](../.github/workflows/licence.yml):

| Check | Command | Fails when |
|---|---|---|
| Dependency licences and sources | `cargo deny check licenses sources` | a dependency carries a licence outside the allowlist in [`deny.toml`](../deny.toml), or comes from anywhere but crates.io |
| Copyleft notice scan | `scripts/notice-scan.sh` | a tracked file outside the vendored trees carries the notice text of the GPL, AGPL or LGPL |
| Third-party licence list | `scripts/third-party-licences.sh --check` | [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md) differs from what the dependency graph generates |

The workflow runs on every pull request and on every push to `main`, the same
trigger as [`ci.yml`](../.github/workflows/ci.yml), and on no other push. With
a bare `push:` trigger, a push to a branch that has a pull request open starts
every job twice, once for the `push` event and once for the `pull_request`
event. The two runs sit in different concurrency groups: on a push,
`github.event.pull_request.number` is empty, so the `concurrency` group falls
back to `github.ref`. Neither cancels the other, and the `push` run checks the
same tree as the `pull_request` run. To run the gate on a branch before a pull
request exists, dispatch the workflow from that branch (`workflow_dispatch`).
The three checks also run on a release tag, as the first jobs of
[`release.yml`](../.github/workflows/release.yml), before anything is
published ([`CONTRIBUTING.md`](../CONTRIBUTING.md#releases-and-the-changelog)).

## Running it locally

CI pins `cargo-deny` 0.22.3 and `cargo-about` 0.9.3; install the same
versions, and `jq`:

```sh
cargo install cargo-deny --locked --version 0.22.3
cargo install cargo-about --locked --version 0.9.3
```

Then, from the repository root:

```sh
cargo deny check licenses sources
bash scripts/notice-scan.sh
scripts/third-party-licences.sh --check
```

The two scripts' tests are `scripts/tests/test-notice-scan.sh` and
`scripts/tests/test-third-party-licences.sh`; CI runs both.

## Adding a dependency

1. The crate must come from crates.io and carry one of the licences in
   [`deny.toml`](../deny.toml): MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause,
   Zlib, Unicode-3.0 or Unlicense. Development and build dependencies count.
   There are no per-crate exceptions. A crate outside the list is replaced, or
   the rule in `CONTRIBUTING.md` changes first, in which case the new licence
   is added to `deny.toml` and `about.toml` together, each with a comment
   saying why it is allowed.
2. An optional dependency counts the same as a required one, and a dependency
   that only a cargo feature enables is listed with the rest: `deny.toml`
   checks the graph with every feature enabled, and the generator runs
   `--all-features`.
3. Run `scripts/third-party-licences.sh --write` and commit the result with
   the dependency. CI fails while the file is stale.

## The notice scan

The scan searches every tracked file outside the vendored trees (`.loom`,
`.claude`, `.codex` and `.agents`, which other projects install with their own
licence headers), skipping binary files. Three shapes of text fail it:

- the full name of a GNU licence, as the canonical notice text spells it out;
- a versioned identifier, whether the SPDX form, the form with a `v`, or a
  licence field in a manifest;
- a phrase that puts a file under one of those licences.

A bare acronym is a mention, not a notice, and passes. The exact regular
expressions are `PATTERNS` in [`notice-scan.sh`](../scripts/notice-scan.sh).

The scan is deliberately broader than a pasted file's header: a document that
names a copyleft licence fails it too. Such a file goes on the exemption list,
`EXEMPT_FILES` in the same script, with a comment saying why it may name the
licence. The scan refuses an exemption that is not a tracked file, so the list
cannot go stale.

The list names files one at a time; it holds no directory and no pattern. The
documents on it record another project's licence, as a register entry does and
a notice does not: `docs/sources.md` has a row per source, and `docs/osdi.md`
sets out the licence of the OSDI header that its OpenVAF rows point at. A
document is exempted by name, not by a marker in its own text, so that each
exemption is a change to this gate that a reviewer sees, and a new page under
`docs/` that carries a copied notice still fails the scan.

A specification's header is the one exception, exempted by position rather than
by file. [`docs/specs/README.md`](specs/README.md) requires every specification
to open with a header block whose `Licence:` line names the licence of the
source it describes, and for a copyleft source that is the identifier this scan
fails on. The scan therefore passes the `Licence:` lines of a specification's
opening header block: the first fenced block of a `docs/specs/*.md` file, which
only blank lines and headings may precede. Nothing else in a specification is
exempt. A notice in its body or in another header field fails the scan, a
`Licence:` line in a fenced block that follows prose fails it, and the same
header in any other file fails it too.

When the scan fails, the output names each match as `file:line:text`. Copied
code or text is removed. A file that only names a licence is exempted.

## Pre-merge

A `pull_request` run tests the head merged into `main` as it was when the run
started, not as it is when the pull request merges. Two pull requests that each
pass alone can therefore fail together, and only the push to `main` is red:
the pull request that added this scan and the pull request that added the page
it first flagged were both green. The scan needs no toolchain, so it also runs
at merge time: `.loom/config.json` lists it in `merge.treeChecks`, and
`merge-pr.sh` runs it on the tree the merge would produce, before merging.
That tree is a plain directory with no repository, and the scan reads the
index (`git ls-files`, `git grep`), so the listed command first stages the
tree in a throwaway repository (`git init -q && git add -A -f`; `-f` keeps a
tracked file that matches `.gitignore`) and then runs the scan unchanged. A
failing scan refuses the merge, prints the matches as above and comments on
the pull request; `merge-pr.sh --allow-red-tree` merges anyway, with a warning
and an audit comment. The other two checks need a toolchain and are not run
at merge time.

## THIRD_PARTY_LICENSES.md

`cargo-about` walks the dependency graph, checks every crate against the
licence list in [`about.toml`](../about.toml) (the same list as `deny.toml`),
and reads each crate's licence text from its source. The renderer,
[`third-party-licences.jq`](../scripts/third-party-licences.jq), turns that
into the file: one overview row per third-party crate, then one section per
licence text. Crates without a registry source are the workspace's own and are
left out.

The file is generated, never edited: `--write` regenerates it and `--check`
fails when the committed copy differs. With no third-party dependencies it
says so.

## The fuzz crate is outside the gate

`fuzz/` is a separate Cargo project: the root `Cargo.toml` lists it in
`exclude` and `fuzz/Cargo.toml` declares its own `[workspace]`, so `cargo deny`
and `cargo-about` at the repository root never resolve its dependency graph,
and `fuzz/Cargo.lock` is not committed. That graph is `libfuzzer-sys`
(MIT OR Apache-2.0, from crates.io) and what it pulls in (`arbitrary`, `cc`,
`libc`, ...). None of it is linked into a published crate; it is built only by
the fuzz workflow. Because the gate cannot see it, a dependency added to
`fuzz/Cargo.toml` is checked by the reviewer against the licence list in
[`deny.toml`](../deny.toml) by hand, and `THIRD_PARTY_LICENSES.md` does not
list it.
