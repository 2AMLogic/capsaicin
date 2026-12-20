# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-20T17:29:48Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#82**: feat: add the solver trait with in-house and faer sparse LU *(held: champion critical-file hold)*
- **#139**: docs(sources): Xyce provenance for the six spec-route specs *(held: champion merge-risk hold: merge after spec PR)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

_None._

## Important

`loom:important`; taken before unlabelled work.

- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#56**: A base-caused CI red cannot be cleared by a rerun: stranded PRs need a branch update, and no role is told to do it
- **#272**: Netlist expression round trip exceeds the nesting limit on a long binary-operator chain

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

- **#272**: Netlist expression round trip exceeds the nesting limit on a long binary-operator chain

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#80**: [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md
- **#81**: [Epic #3] Release workflow and changelog for the first functional crate version
- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle
- **#126**: Merge the two SPICE expression evaluators in capsaicin-netlist and capsaicin-modelcard
- **#276**: Verilog-A source-aware tokenization and macro preprocessing
- **#305**: Generate BSIM4 model-card presence flags from one declaration

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#133**: docs(specs): Xyce DC operating-point continuation (spec route)
- **#306**: refactor(bsim4): generate presence flags from one declaration

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#82**: feat: add the solver trait with in-house and faer sparse LU *(held: champion critical-file hold)*
- **#85**: feat: add the tag-triggered release workflow and the changelog — closes #81
- **#139**: docs(sources): Xyce provenance for the six spec-route specs *(held: champion merge-risk hold: merge after spec PR)*

## Proposed

Issues carrying `loom:curated`.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#127**: Spec: Xyce DC operating-point continuation (gmin, source and pseudo-transient stepping, arc length) *(curated)* *(held)*
- **#263**: bsim4: hold that the core refuses the bins the _bins_fingers decks leave out *(curated)* *(held)*
- **#272**: Netlist expression round trip exceeds the nesting limit on a long binary-operator chain *(curated)*
- **#276**: Verilog-A source-aware tokenization and macro preprocessing *(curated)*
- **#287**: Unify capsaicin-corpus's ngspice lookup with the shared identification *(curated)*

## Proposed (Architect / Hermit)

- **#249**: [Epic #24] Phase 2: Compile compact-model Verilog-A into batched Rust, starting with PSP *(architect)* *(held)*
- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)* *(held)*
- **#251**: [Epic #24] Phase 2: ASAP7 BSIM-CMG compiled device coverage *(architect)* *(held)*
- **#208**: Replace BSIM4 deck name inventories with fixture pair checks *(hermit)* *(held)*

## Epics

- **#3**: Epic: Project foundation — CI gates, licence gate and the pinned ngspice oracle
- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 2 |
| Very important | 0 |
| Important | 3 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 1 |
| In Progress (`loom:building`) | 7 |
| Held, no other bucket | 16 |
| PRs awaiting review | 2 |
| Approved PRs awaiting merge | 3 |
| Curated | 7 |
| Architect / Hermit proposals | 4 |
| Active epics | 5 |
<!-- guide:plan-body:end -->
