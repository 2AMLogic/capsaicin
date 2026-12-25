# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-24T17:16:50Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#86**: feat: add the criterion benchmark harness and its CI run *(held: champion critical-file hold)*
- **#160**: refactor: merge the two SPICE expression evaluators into one *(held: champion critical-file hold)*
- **#422**: build(solver): make the faer comparison solver an off-by-default cargo feature *(held: champion critical-file hold)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle

## Important

`loom:important`; taken before unlabelled work.

- **#420**: lc-ladder-ac has an inductor from a node to itself, which MNA cannot factor

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

_None._

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#80**: [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md
- **#81**: [Epic #3] Release workflow and changelog for the first functional crate version
- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle
- **#126**: Merge the two SPICE expression evaluators in capsaicin-netlist and capsaicin-modelcard
- **#276**: Verilog-A source-aware tokenization and macro preprocessing
- **#326**: Replace the hand-rolled YAML scanner in ci_workflow.rs with a YAML parser
- **#412**: Make the faer comparison solver an optional feature so capsaicin's default build drops faier and dyn-stack
- **#420**: lc-ladder-ac has an inductor from a node to itself, which MNA cannot factor

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#424**: fix(corpus): remove the inductor from n1 to itself in lc-ladder-ac

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#85**: feat: add the tag-triggered release workflow and the changelog — closes #81
- **#86**: feat: add the criterion benchmark harness and its CI run — closes #80 *(held: champion critical-file hold)*
- **#160**: refactor: merge the two SPICE expression evaluators into one — closes #126 *(held: champion critical-file hold)*
- **#422**: build(solver): make the faer comparison solver an off-by-default cargo feature — closes #412 *(held: champion critical-file hold)*

## Proposed

Issues carrying `loom:curated`.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#276**: Verilog-A source-aware tokenization and macro preprocessing *(curated)*
- **#420**: lc-ladder-ac has an inductor from a node to itself, which MNA cannot factor *(curated)*

## Proposed (Architect / Hermit)

- **#249**: [Epic #24] Phase 2: Compile compact-model Verilog-A into batched Rust, starting with PSP *(architect)* *(held)*
- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)* *(held)*
- **#251**: [Epic #24] Phase 2: ASAP7 BSIM-CMG compiled device coverage *(architect)* *(held)*
- **#326**: Replace the hand-rolled YAML scanner in ci_workflow.rs with a YAML parser *(hermit)*
- **#407**: Replace capsaicin-wasm's hand-written JSON codec with serde_json *(hermit)* *(held)*
- **#416**: Move the ngspice show/showmod table parser out of capsaicin-modelcard's public API *(hermit)* *(held)*
- **#425**: Make capsaicin's solver::dense reference LU a test-only module *(hermit)*

## Epics

- **#3**: Epic: Project foundation — CI gates, licence gate and the pinned ngspice oracle
- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 3 |
| Very important | 1 |
| Important | 1 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 8 |
| Held, no other bucket | 16 |
| PRs awaiting review | 1 |
| Approved PRs awaiting merge | 4 |
| Curated | 4 |
| Architect / Hermit proposals | 7 |
| Active epics | 5 |
<!-- guide:plan-body:end -->
