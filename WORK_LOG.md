# Work Log

Chronological record of completed work in this repository, maintained by the Guide role.

Entries are grouped by date, newest first. Each entry references the merged PR or closed issue.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

## Archives

## Entries

### 2026-12-15

- **PR #84**: feat: add the sweep benchmark protocol, reference runner and baseline
- **PR #106**: docs: attribute the reference tables to the pinned ngspice oracle
- **PR #109**: docs: sync README.md's document list and tool count with the tree
- **PR #65**: feat: add counter-based Monte Carlo sampling and oracle protocol
- **PR #107**: docs: link pdk-models.md from architecture.md's Related documents
- **PR #101**: test(corpus): name test temp dirs from a counter, not the clock
- **PR #99**: ci: take the device-oracle pdks commit from the oracle pin
- **PR #79**: feat: add MNA circuit assembly with a fixed sparse pattern
- **PR #46**: docs: survey SG13G2 and ASAP7 device models and Verilog-A features
- **PR #96**: docs: make architecture.md's crate and document lists match the tree
- **PR #93**: fix: add a merge_group trigger to the corpus workflow
- **PR #50**: feat: add the single-device oracle harness and reference-table metric
- **Issue #23** (closed): [Epic #20] Sweep benchmark protocol
- **Issue #103** (closed): docs: models.md names pdks' bootstrap.sh as the build the reference tables came from, but the job runs the pinned wrapper
- **Issue #98** (closed): docs: README.md's Documentation list and status paragraph have the same drift architecture.md just had
- **Issue #22** (closed): [Epic #20] Monte Carlo semantics in open PDKs and reproducible sampling
- **Issue #108** (closed): docs: architecture.md does not link pdk-models.md, so every_document_in_docs_is_a_related_document fails on main
- **Issue #105** (closed): main is red: docs/pdk-models.md is not linked from architecture.md's Related documents
- **Issue #97** (closed): test flake: capsaicin-corpus a_failing_listing_run_is_an_error_not_a_partial_count fails on cargo test (ubuntu-24.04)
- **Issue #71** (closed): device-oracle CI pins a second pdks commit, which can drift from tools/oracle/ngspice.lock
- **Issue #14** (closed): [Epic #12] Circuit representation and MNA assembly with a fixed pattern
- **Issue #25** (closed): [Epic #24] Which models the open PDKs need, and in what form they ship
- **Issue #95** (closed): docs: architecture.md 'What exists' and 'Planned' lists have drifted from the tree
- **Issue #91** (closed): main is red: corpus.yml gates pull requests without a merge_group trigger
- **Issue #19** (closed): [Epic #16] Single-device oracle harness
- **PR #77**: test: pin oracle.yml's trigger and cancellation contract
- **PR #74**: test: hold licence.yml to the same trigger as ci.yml
- **PR #75**: fix: read a block-sequence matrix in the workflow pin guard
- **PR #76**: feat: add the pinned deck corpus with its fetch, run and size tool
- **PR #48**: docs: record BSIM4 sources, licences and PDK selectors
- **PR #89**: ci: run every pull-request gate on merge groups too
- **PR #66**: fix: pin the runner and checkout in two workflows the guard rejects
- **PR #70**: docs: mirror widened licence-boundary rule into AGENTS.md
- **PR #72**: test: scope the oracle version-number gate to config, not docs
- **PR #87**: fix: land the three red-main fixes together
- **Issue #62** (closed): Pin oracle.yml's trigger and concurrency contract in a test
- **Issue #61** (closed): Pin licence.yml's trigger in a test, as ci_workflow.rs pins ci.yml's
- **Issue #60** (closed): The workflow pin guard does not read a block-sequence matrix
- **Issue #9** (closed): [Epic #8] Open deck corpus with a pinned manifest
- **Issue #17** (closed): [Epic #16] Sources and licence record for BSIM4
- **Issue #64** (closed): main is red: project-rules-gate.yml runs on ubuntu-latest and checks out @v4, which the workflow pin guard rejects
- **Issue #68** (closed): main is red: the oracle's "version number appears in no doc or config" gate contradicts docs/profile.md, docs/verilog-a.md and the CLAUDE.md measurement rule
- **Issue #69** (closed): Project rules gate fails on every pull request: AGENTS.md does not mirror the widened licence-boundary rule in CLAUDE.md
- **PR #53**: docs: resolve the per-source licences in the sources register
- **PR #35**: feat: add the Verilog-A route study and its measurement harness
- **PR #43**: feat: add the pinned ngspice oracle under tools/oracle
- **PR #58**: feat: add ngspice phase-timing harness capsaicin-profile
- **PR #45**: docs: mirror the repo rules into AGENTS.md with a CI drift check
- **PR #54**: chore: align workflow runner and checkout pins, drop homepage
- **PR #57**: fix: run the licence gate on pull requests and pushes to main only
- **PR #49**: fix: exempt the OSDI licence page from the copyleft notice scan
- **Issue #67** (closed): main is red: oracle.yml checks out with a SHA pin, which the workflow pin guard rejects
- **Issue #36** (closed): Resolve the per-source licence for the seven permissive projects in docs/sources.md
- **Issue #27** (closed): [Epic #24] Route study: load compiled models or compile Verilog-A to batched code
- **Issue #6** (closed): [Epic #3] Pinned ngspice oracle for CI and local runs
- **Issue #10** (closed): [Epic #8] ngspice phase-timing harness
- **Issue #31** (closed): AGENTS.md carries no licence boundary or project rules
- **Issue #39** (closed): Unify the two workflows' runner/checkout pins and settle the redundant_homepage warning
- **Issue #42** (closed): licence.yml runs every job twice per push: bare push: trigger plus pull_request
- **Issue #47** (closed): Licence gate red on main: the copyleft notice scan fails on docs/osdi.md
- **PR #41**: feat: add capsaicin-diff raw-file reader and waveform comparator
- **PR #38**: docs: record the OSDI interface's licence status and routes
- **PR #40**: chore: add the licence gate: cargo-deny, notice scan, licence list
- **PR #32**: chore: add CI gate keeping spec pull requests inside docs/specs
- **Issue #11** (closed): [Epic #8] Raw-file reader and waveform comparator (`capsaicin-diff`)
- **Issue #26** (closed): [Epic #24] The OSDI interface: licence status and a clean declaration route
- **Issue #5** (closed): [Epic #3] Licence gate: cargo-deny allowlist and a copyleft-notice scan
- **PR #34**: chore: add CI for fmt, clippy and tests on x86-64 and arm64
- **PR #37**: docs: add the sweep job model architecture note
- **PR #33**: docs: add architecture note, benchmark rules and sources register
- **PR #29**: Add the spec route for learning from copyleft sources
- **PR #2**: Add the Cargo workspace and the capsaicin crate skeleton
- **PR #1**: chore(loom): Install Loom 0.20.137
- **Issue #4** (closed): [Epic #3] CI workflow: fmt, clippy, tests on Linux x86-64 and arm64
- **Issue #21** (closed): [Epic #20] Architecture note: the sweep job model
- **Issue #7** (closed): [Epic #3] Docs skeleton: architecture, benchmarks protocol and the sources register
- **Issue #30** (closed): [Epic #3] CI gate: a pull request touching docs/specs/ touches nothing else
