# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-15T07:36:13Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

_None._

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

_None._

## Important

`loom:important`; taken before unlabelled work.

_None._

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

_None._

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#5**: [Epic #3] Licence gate: cargo-deny allowlist and a copyleft-notice scan
- **#6**: [Epic #3] Pinned ngspice oracle for CI and local runs
- **#9**: [Epic #8] Open deck corpus with a pinned manifest
- **#10**: [Epic #8] ngspice phase-timing harness
- **#11**: [Epic #8] Raw-file reader and waveform comparator (`capsaicin-diff`)
- **#13**: [Epic #12] Netlist parser for the linear subset
- **#14**: [Epic #12] Circuit representation and MNA assembly with a fixed pattern
- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#17**: [Epic #16] Sources and licence record for BSIM4
- **#18**: [Epic #16] Model-card and library reader for sky130 and gf180mcu
- **#19**: [Epic #16] Single-device oracle harness
- **#22**: [Epic #20] Monte Carlo semantics in open PDKs and reproducible sampling
- **#23**: [Epic #20] Sweep benchmark protocol
- **#25**: [Epic #24] Which models the open PDKs need, and in what form they ship
- **#26**: [Epic #24] The OSDI interface: licence status and a clean declaration route
- **#27**: [Epic #24] Route study: load compiled models or compile Verilog-A to batched code
- **#31**: AGENTS.md carries no licence boundary or project rules

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#35**: feat: add the Verilog-A route study and its measurement harness
- **#38**: docs: record the OSDI interface's licence status and routes
- **#40**: chore: add the licence gate: cargo-deny, notice scan, licence list
- **#41**: feat: add capsaicin-diff raw-file reader and waveform comparator

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

_None._

## Proposed

Issues carrying `loom:curated`.

- **#31**: AGENTS.md carries no licence boundary or project rules *(curated)*

## Proposed (Architect / Hermit)

_None._

## Epics

- **#3**: Epic: Project foundation — CI gates, licence gate and the pinned ngspice oracle
- **#8**: Epic: Reference profile and differential-test harness
- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 0 |
| Very important | 0 |
| Important | 0 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 17 |
| Held, no other bucket | 0 |
| PRs awaiting review | 4 |
| Approved PRs awaiting merge | 0 |
| Curated | 1 |
| Architect / Hermit proposals | 0 |
| Active epics | 6 |
<!-- guide:plan-body:end -->
