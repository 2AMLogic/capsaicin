# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-15T09:07:32Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#59**: chore: gate merges on the notice scan of the merge tree *(held: champion merge-risk hold)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

_None._

## Important

`loom:important`; taken before unlabelled work.

- **#14**: [Epic #12] Circuit representation and MNA assembly with a fixed pattern
- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#64**: main is red: project-rules-gate.yml runs on ubuntu-latest and checks out @v4, which the workflow pin guard rejects
- **#68**: main is red: the oracle's "version number appears in no doc or config" gate contradicts docs/profile.md, docs/verilog-a.md and the CLAUDE.md measurement rule

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

- **#14**: [Epic #12] Circuit representation and MNA assembly with a fixed pattern
- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#9**: [Epic #8] Open deck corpus with a pinned manifest
- **#13**: [Epic #12] Netlist parser for the linear subset
- **#17**: [Epic #16] Sources and licence record for BSIM4
- **#18**: [Epic #16] Model-card and library reader for sky130 and gf180mcu
- **#19**: [Epic #16] Single-device oracle harness
- **#22**: [Epic #20] Monte Carlo semantics in open PDKs and reproducible sampling
- **#23**: [Epic #20] Sweep benchmark protocol
- **#25**: [Epic #24] Which models the open PDKs need, and in what form they ship
- **#52**: Two green pull requests can land a red main: the licence gate is not checked against the merge tree
- **#60**: The workflow pin guard does not read a block-sequence matrix
- **#61**: Pin licence.yml's trigger in a test, as ci_workflow.rs pins ci.yml's
- **#64**: main is red: project-rules-gate.yml runs on ubuntu-latest and checks out @v4, which the workflow pin guard rejects
- **#68**: main is red: the oracle's "version number appears in no doc or config" gate contradicts docs/profile.md, docs/verilog-a.md and the CLAUDE.md measurement rule
- **#69**: Project rules gate fails on every pull request: AGENTS.md does not mirror the widened licence-boundary rule in CLAUDE.md

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#50**: feat: add the single-device oracle harness and reference-table metric
- **#65**: feat: add counter-based Monte Carlo sampling and oracle protocol
- **#70**: docs: mirror widened licence-boundary rule into AGENTS.md

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#59**: chore: gate merges on the notice scan of the merge tree — closes #52 *(held: champion merge-risk hold)*

## Proposed

Issues carrying `loom:curated`.

- **#52**: Two green pull requests can land a red main: the licence gate is not checked against the merge tree *(curated)*
- **#60**: The workflow pin guard does not read a block-sequence matrix *(curated)*
- **#61**: Pin licence.yml's trigger in a test, as ci_workflow.rs pins ci.yml's *(curated)*
- **#62**: Pin oracle.yml's trigger and concurrency contract in a test *(curated)*
- **#64**: main is red: project-rules-gate.yml runs on ubuntu-latest and checks out @v4, which the workflow pin guard rejects *(curated)*
- **#68**: main is red: the oracle's "version number appears in no doc or config" gate contradicts docs/profile.md, docs/verilog-a.md and the CLAUDE.md measurement rule *(curated)*
- **#69**: Project rules gate fails on every pull request: AGENTS.md does not mirror the widened licence-boundary rule in CLAUDE.md *(curated)*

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
| Operator merge-risk holds | 1 |
| Very important | 0 |
| Important | 4 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 2 |
| In Progress (`loom:building`) | 14 |
| Held, no other bucket | 1 |
| PRs awaiting review | 3 |
| Approved PRs awaiting merge | 1 |
| Curated | 7 |
| Architect / Hermit proposals | 0 |
| Active epics | 6 |
<!-- guide:plan-body:end -->
