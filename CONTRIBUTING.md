# Contributing

## The one hard rule: written from scratch, and MIT-clean

`capsaicin` is released under MIT. Everything in it is written here, from
published methods, model documentation and our own measurements. No code,
comments, data tables or test fixtures are copied or translated from
another simulator, whatever its licence. The licence gate enforces both
halves in CI: no tracked file may carry a copyleft notice, and no dependency
may carry a copyleft licence ([`docs/licence-gate.md`](docs/licence-gate.md)).

Learning from other projects is encouraged. What you may have open depends
on the licence:

| Licence | Rule |
|---|---|
| None: papers, textbooks, model manuals, file-format descriptions | Read freely; cite in the code that implements them |
| BSD-3, MIT or Apache-2.0 | May be read for design ideas. Do not copy or transliterate |
| Copyleft (GPL, AGPL, LGPL) | Papers, documentation and published benchmarks for anyone. Source only through the spec route below. Do not have the source open while writing code here, and do not transcribe from memory |

Which source carries which licence is recorded in
[`docs/sources.md`](docs/sources.md), the single register of external
sources: one row per source, with what it is, its licence, the date it was
read and what may be opened. Check a project's licence yourself before
reading its source and write the check in its row; licences change.

Running any of these as an external program is fine: ngspice is the
reference oracle, and a model compiler is a tool, not a dependency.

**Open questions, to settle in an issue before the work that needs them:**

- The OSDI interface header ships inside a GPL-3.0 repository with no
  licence text of its own. Decide whether and how this project declares
  that ABI before any code loads `.osdi` models.
- Each reference device-model implementation (BSIM4, BSIM-CMG, PSP, HICUM,
  VBIC) has its own licence. Record it in `docs/sources.md` before reading
  the reference code; the model manual is always in bounds.

## The spec route for copyleft sources

Copyright covers how a program is written, not what it does. So what a
copyleft simulator does can be learned from its source and written down as
a specification, and the engine can be implemented from that
specification, as long as the two steps are kept apart. This is the
two-team clean room, and it is always available here.

1. **A spec issue names the source.** Its title starts with `Spec:` and it
   records the project, the revision read and its licence.
2. **The reading session writes only the spec.** Its pull request touches
   `docs/specs/` and its provenance row in
   [`docs/sources.md`](docs/sources.md) (step 6), and nothing else: no
   engine code, no tests, no fixtures.
   A session that has opened copyleft source for a spec issue does not
   write engine code in that same session.
3. **The spec holds behaviour, not expression.** Algorithms in prose and
   mathematics, observable semantics, file formats, edge cases, numerical
   tolerances and defaults. No code excerpts, no copied comments or
   messages, and no mirroring of the original's identifiers, file layout
   or function structure.
4. **A separate session reviews the spec** for copied expression before it
   merges.
5. **Implementing sessions read the spec, never the source.** They cite
   the spec in the code that implements it.
6. **Each spec records its provenance** in `docs/sources.md`: source,
   revision, licence, date and the spec it produced.

Differential testing against the running original stays the check on
behaviour. This process has not been reviewed by counsel; treat it as the
project's working practice, not as legal advice.

## Continuous integration

`.github/workflows/ci.yml` runs on every pull request and on every push to
`main`, on Linux x86-64 (`ubuntu-24.04`) and arm64 (`ubuntu-24.04-arm`):

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --features capsaicin/faer -- -D warnings`,
  on both architectures
- `cargo test --workspace --features capsaicin/faer`, on both architectures

Run the same three commands before pushing. A new push to a pull request
cancels the run of the push it supersedes. A push to `main` is never
cancelled, so every commit on `main` keeps its own result.

The `faer` feature of `capsaicin` is off by default: it builds the comparison
solver, `solver::faer_lu::FaerLu`, the only user of a third-party crate in
the library. Nothing fails without it, because cargo skips a target whose
`required-features` are unmet and compiles a feature-gated test away. So
clippy and test enable it: without the flag the `faer` tests, the `faer` half
of `capsaicin/tests/solver_alloc.rs` and the `solver` benchmark would leave
CI without a red run.

`rust-toolchain.toml` names the compiler for CI and for a local checkout: the
stable channel, with `rustfmt` and `clippy`. rustup installs it on the first
`cargo` command run in the repository, and CI installs it with
`rustup toolchain install`, which reads the same file. To move the project to
another version, change that one file.

Every workflow under `.github/workflows/` pins its runner image,
`ubuntu-24.04` or `ubuntu-24.04-arm`, and checks out with `actions/checkout@v7`
or with a full commit SHA followed by a `# v7` comment, which names the major
the commit is at. A pinned image keeps a run reproducible: `ubuntu-latest`
changes underneath a green workflow when GitHub moves the label, and an older
checkout major goes stale the same way. A commit SHA is the stronger pin: a
tag can be moved to new code by whoever controls the action's repository, and
a SHA always names the one commit. Moving either is one deliberate change,
made in every workflow at once; `capsaicin/tests/ci_workflow.rs` fails on a
workflow that drifts from the two, and on a commit SHA whose comment names
another major or is missing.

The vendored trees (`.loom`, `.claude`, `.codex`, `.agents`) are excluded
from all three commands: they are not workspace members, so cargo never reads
them. `capsaicin/tests/ci_workflow.rs` keeps that true. It fails when Rust
source or a `Cargo.toml` is tracked under one of them: nothing would format,
lint or test it. The same test pins the rest of the workflow's contract: the
triggers, the two architectures, the cancelled runs and the toolchain
install. `.github/workflows/licence.yml` and `.github/workflows/oracle.yml`
run on the same trigger, and the same trigger assertions hold them there; the
oracle also never cancels a run on main, and the same cancellation assertion
holds it there. Both are named in that test by hand, so a new workflow file is
not covered until it is added there. Change a workflow and that test together.

## Releases and the changelog

`CHANGELOG.md` records every change a reader of a release can see, under the
release that carries it. Its format:

- `## Unreleased` sits at the top, followed by one section per release,
  newest first, headed `## X.Y.Z - YYYY-MM-DD`: the version `Cargo.toml`
  names and the date its tag was pushed.
- A section holds the headings that have entries, in this order: `### Added`,
  `### Changed`, `### Deprecated`, `### Removed`, `### Fixed`,
  `### Security`. An empty heading is left out.
- An entry is one bullet: what changed, for whom, and why it matters, ending
  with the number of the pull request that made the change.
- A pull request that changes what a user of a crate or a tool sees, or what
  a contributor has to do, adds its entry under `Unreleased` in the same
  pull request. The changelog is not a work log: an internal change with no
  effect on a reader has no entry.

A release is a version, a tag and a run of
[`.github/workflows/release.yml`](.github/workflows/release.yml), in that
order:

1. Set `version` under `[workspace.package]` in `Cargo.toml` to the release
   version, which follows semantic versioning. Every crate takes its version
   from there, so one tag names the whole workspace. Run
   `cargo metadata --format-version 1` to refresh `Cargo.lock`, then
   `cargo metadata --locked --format-version 1` to verify that it is current.
2. Rename `## Unreleased` to `## X.Y.Z - YYYY-MM-DD` and open a new, empty
   `## Unreleased` above it.
3. Commit `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md` together. Push the
   commit, then the tag: `git tag vX.Y.Z` and
   `git push origin vX.Y.Z`.

The tag push starts the release workflow, and nothing else does: it has no
`pull_request` or `branches` trigger, so no pull request and no branch push
reaches its publish step. On the tagged commit it runs the CI gates and the
licence gate, the same commands as [`ci.yml`](.github/workflows/ci.yml) and
[`licence.yml`](.github/workflows/licence.yml). The publish job waits on all
six jobs and runs in the `release` environment, where the repository's
protection rules (a required reviewer, for instance) can hold it. Before it
builds, it checks that the tag names the workspace version: `cargo publish`
sends whatever `Cargo.toml` says, so a tag that names another version stops
the job instead. It then publishes every crate not marked `publish = false`,
with `cargo publish --workspace --locked`, reading the token from the
`CARGO_REGISTRY_TOKEN` secret of the `release` environment.

`capsaicin/tests/release_workflow.rs` pins this contract: the tag trigger and
no other, each gate's command, the publish job's `needs` on every gate, its
environment, and the version check before the publish. Change the workflow
and that test together. The test runs the version check with Bash and jq,
which must be installed to run it locally.

## Everything else

- Rust stable; `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
  green, in CI and before pushing (see [Continuous
  integration](#continuous-integration)).
- The workspace manifest sets `repository` and no `homepage`. Cargo warns
  `cargo::redundant_homepage` when the two are the same URL, and the
  repository is the project's home page; a crate that gets a site of its own
  sets `homepage` to that different URL.
- A new dependency must be permissively licensed (MIT, Apache-2.0, BSD,
  Zlib, Unicode-3.0) and come from crates.io.
- A performance claim in the README or docs names the circuit, the
  hardware, the thread count, the reference version and the command that
  reproduces it. The full rules are in
  [`docs/benchmarks.md`](docs/benchmarks.md).
- A benchmark runs through `capsaicin-criterion`, which prints those fields as
  the record of the run ([`docs/benchmarks.md`](docs/benchmarks.md#the-harness)).
  Benchmarks are not tests: `cargo test --workspace` runs none of them, and
  CI runs them in [`.github/workflows/bench.yml`](.github/workflows/bench.yml).
- A device model or analysis lands with its differential test against the
  reference.
- The licence gate enforces the dependency rule in CI, with the exact
  allowlist (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, Zlib,
  Unicode-3.0, Unlicense) and crates.io as the only source. A new
  dependency regenerates `THIRD_PARTY_LICENSES.md` with
  `scripts/third-party-licences.sh --write` and commits the result. See
  [`docs/licence-gate.md`](docs/licence-gate.md).
- `CLAUDE.md` and `AGENTS.md` carry the same project rules between their
  `<!-- BEGIN PROJECT RULES -->` and `<!-- END PROJECT RULES -->` lines,
  so a runtime that reads only `AGENTS.md` still sees the licence
  boundary. Edit the block in one file and copy it to the other;
  `scripts/check-project-rules.sh` fails CI when the two differ.
