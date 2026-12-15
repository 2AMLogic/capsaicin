# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-15T20:06:33Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#59**: chore: gate merges on the notice scan of the merge tree *(held: champion merge-risk hold)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

_None._

## Important

`loom:important`; taken before unlabelled work.

- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#56**: A base-caused CI red cannot be cleared by a rerun: stranded PRs need a branch update, and no role is told to do it

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

_None._

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#13**: [Epic #12] Netlist parser for the linear subset
- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#18**: [Epic #16] Model-card and library reader for sky130 and gf180mcu
- **#52**: Two green pull requests can land a red main: the licence gate is not checked against the merge tree
- **#63**: device-oracle: bound the bias-axis point count before allocating, and self-check a cache hit
- **#80**: [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md
- **#81**: [Epic #3] Release workflow and changelog for the first functional crate version

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#82**: feat: add the solver trait with in-house and faer sparse LU
- **#86**: feat: add the criterion benchmark harness and its CI run

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#59**: chore: gate merges on the notice scan of the merge tree — closes #52 *(held: champion merge-risk hold)*
- **#102**: fix: harden device-oracle axis limit, cache hit check and schema line — closes #63

## Proposed

Issues carrying `loom:curated`.

- **#52**: Two green pull requests can land a red main: the licence gate is not checked against the merge tree *(curated)*
- **#63**: device-oracle: bound the bias-axis point count before allocating, and self-check a cache hit *(curated)*

## Proposed (Architect / Hermit)

- **#110**: [Epic #8] Phase 2: Publish the corpus-wide ngspice profile in docs/profile.md *(architect)*
- **#111**: [Epic #8] Phase 2: Roadmap review against the measured profile *(architect)*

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
| Operator merge-risk holds | 1 |
| Very important | 0 |
| Important | 2 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 7 |
| Held, no other bucket | 6 |
| PRs awaiting review | 2 |
| Approved PRs awaiting merge | 2 |
| Curated | 2 |
| Architect / Hermit proposals | 2 |
| Active epics | 6 |
<!-- guide:plan-body:end -->
