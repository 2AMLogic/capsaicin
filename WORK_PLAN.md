# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-25T08:31:05Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#86**: feat: add the criterion benchmark harness and its CI run *(held: champion critical-file hold)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle

## Important

`loom:important`; taken before unlabelled work.

- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice
- **#435**: Add transient analysis of linear circuits: trapezoidal and Gear-2 with error-controlled steps and breakpoints

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle
- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice
- **#435**: Add transient analysis of linear circuits: trapezoidal and Gear-2 with error-controlled steps and breakpoints
- **#436**: Add AC analysis with a complex-valued sparse LU on the shared pattern

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

- **#80**: [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md — open PR #86 (held)

## In Progress

Issues currently being built (`loom:building`).

- **#81**: [Epic #3] Release workflow and changelog for the first functional crate version
- **#252**: test(modelcard): overflow.sp is outside the cross-crate expression comparison, and docs/modelcard.md understates it
- **#276**: Verilog-A source-aware tokenization and macro preprocessing
- **#326**: Replace the hand-rolled YAML scanner in ci_workflow.rs with a YAML parser

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#447**: test(modelcard): compare overflow.sp and name the decks left out

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#85**: feat: add the tag-triggered release workflow and the changelog — closes #81
- **#86**: feat: add the criterion benchmark harness and its CI run — closes #80 *(held: champion critical-file hold)*

## Proposed

Issues carrying `loom:curated`.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#252**: test(modelcard): overflow.sp is outside the cross-crate expression comparison, and docs/modelcard.md understates it *(curated)*
- **#276**: Verilog-A source-aware tokenization and macro preprocessing *(curated)*
- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice *(curated)*
- **#435**: Add transient analysis of linear circuits: trapezoidal and Gear-2 with error-controlled steps and breakpoints *(curated)*
- **#436**: Add AC analysis with a complex-valued sparse LU on the shared pattern *(curated)*
- **#437**: Add the capsaicin command: run a deck and write an ngspice-readable raw file *(curated)* *(held)*

## Proposed (Architect / Hermit)

- **#249**: [Epic #24] Phase 2: Compile compact-model Verilog-A into batched Rust, starting with PSP *(architect)* *(held)*
- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)* *(held)*
- **#251**: [Epic #24] Phase 2: ASAP7 BSIM-CMG compiled device coverage *(architect)* *(held)*
- **#326**: Replace the hand-rolled YAML scanner in ci_workflow.rs with a YAML parser *(hermit)*
- **#443**: Resolve bare ngspice names in Oracle::with_version with on_path instead of an execvp emulation *(hermit)* *(held)*

## Epics

- **#3**: Epic: Project foundation — CI gates, licence gate and the pinned ngspice oracle
- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 1 |
| Very important | 1 |
| Important | 2 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 4 |
| In Progress (`loom:building`) | 4 |
| Held, no other bucket | 14 |
| PRs awaiting review | 1 |
| Approved PRs awaiting merge | 2 |
| Curated | 8 |
| Architect / Hermit proposals | 5 |
| Active epics | 5 |
<!-- guide:plan-body:end -->
