# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-29T00:44:55Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

_None._

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle

## Important

`loom:important`; taken before unlabelled work.

- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice
- **#437**: Add the capsaicin command: run a deck and write an ngspice-readable raw file *(held)*
- **#562**: Lower Verilog-A variables assigned and read under related parameter conditions
- **#563**: Support Verilog-A branches with a contributed voltage and the flow read of such a branch

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

_None._

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle — open PR #467 (held)

## In Progress

Issues currently being built (`loom:building`).

- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice
- **#562**: Lower Verilog-A variables assigned and read under related parameter conditions
- **#563**: Support Verilog-A branches with a contributed voltage and the flow read of such a branch
- **#564**: Accept `$simparam` in Verilog-A parameter defaults, as R3_CMC uses it

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#467**: feat(bsim4): check a shared model at the geometry set up last *(held)*
- **#565**: Accept $simparam in Verilog-A parameter defaults, as R3_CMC uses it
- **#570**: Support Verilog-A branches with a contributed voltage and their flow read

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides), and PRs marked `*(draft: not queued)*` are drafts the Champion queue skips.

_None._

## Proposed

Issues carrying `loom:curated`.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice *(curated)*
- **#437**: Add the capsaicin command: run a deck and write an ngspice-readable raw file *(curated)* *(held)*
- **#562**: Lower Verilog-A variables assigned and read under related parameter conditions *(curated)*
- **#563**: Support Verilog-A branches with a contributed voltage and the flow read of such a branch *(curated)*
- **#564**: Accept `$simparam` in Verilog-A parameter defaults, as R3_CMC uses it *(curated)*

## Proposed (Architect / Hermit)

- **#249**: [Epic #24] Phase 2: Compile compact-model Verilog-A into batched Rust, starting with PSP *(architect)* *(held)*
- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)* *(held)*
- **#251**: [Epic #24] Phase 2: ASAP7 BSIM-CMG compiled device coverage *(architect)* *(held)*
- **#466**: Reuse the shared allocation counter in the sparse-solver tests *(hermit)* *(held)*
- **#476**: Reuse the shared circuit builder in AC and transient fixture loaders *(hermit)* *(held)*
- **#481**: Read the clamped-a2 bin outcomes from the BSIM4 oracle table *(hermit)* *(held)*
- **#487**: Reuse the factorization of fixed transient clamp matrices *(hermit)* *(held)*
- **#502**: Store profiler log markers with their byte ranges *(hermit)* *(held)*
- **#545**: Skip the full transient matrix reload after step halving *(hermit)*
- **#557**: Share the sparse solve used by linear transient steps and Newton updates *(hermit)*
- **#572**: Remove the uncalled Model::mfactor_alias query *(hermit)*

## Epics

- **#3**: Epic: Project foundation — CI gates, licence gate and the pinned ngspice oracle *(held)*
- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job *(held)*
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 0 |
| Very important | 1 |
| Important | 4 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 4 |
| Held, no other bucket | 7 |
| PRs awaiting review | 3 |
| Approved PRs awaiting merge | 0 |
| Curated | 7 |
| Architect / Hermit proposals | 11 |
| Active epics | 5 |
<!-- guide:plan-body:end -->
