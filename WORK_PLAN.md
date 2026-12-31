# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-31T01:21:36Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

_None._

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

- **#121**: [Epic #16] Phase 2: Charge and capacitance models, gate and junction currents

## Important

`loom:important`; taken before unlabelled work.

- **#122**: [Epic #16] Phase 2: Struct-of-arrays block evaluator with portable SIMD and a scalar fallback *(held)*
- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice
- **#437**: Add the capsaicin command: run a deck and write an ngspice-readable raw file *(held)*

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

_None._

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#121**: [Epic #16] Phase 2: Charge and capacitance models, gate and junction currents
- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

_None._

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides), and PRs marked `*(draft: not queued)*` are drafts the Champion queue skips.

_None._

## Proposed

Issues carrying `loom:curated`.

- **#121**: [Epic #16] Phase 2: Charge and capacitance models, gate and junction currents *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice *(curated)*
- **#437**: Add the capsaicin command: run a deck and write an ngspice-readable raw file *(curated)* *(held)*
- **#607**: Compare the pinned sky130 cells with internal nodes once a circuit solve covers BSIM4 *(curated)* *(held)*

## Proposed (Architect / Hermit)

- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)*
- **#251**: [Epic #24] Phase 2: ASAP7 BSIM-CMG compiled device coverage *(architect)*
- **#545**: Skip the full transient matrix reload after step halving *(hermit)*
- **#557**: Share the sparse solve used by linear transient steps and Newton updates *(hermit)*
- **#572**: Remove the unused query for instance multiplier aliases *(hermit)*
- **#575**: Share the smoke-fixture and matrix helpers across the Verilog-A tests *(hermit)*
- **#595**: Remove the empty Geometry::UNHELD list and the unheld() query *(hermit)*
- **#600**: Remove the WASM runner request fields that the workbench never sends *(hermit)*
- **#624**: Share fixture-loading helpers between the BJT and diode oracle tests *(hermit)*
- **#626**: Build profiler phase timings directly in PhasesReport *(hermit)*
- **#628**: Remove the write-only Deck.volts vector from the BJT oracle test reader *(hermit)*
- **#630**: Share the common shell helpers between psp-device and mom-device *(hermit)*
- **#632**: Share the TranResult-to-Plot conversion across the four transient oracle tests *(hermit)*
- **#634**: Store the BSIM4 port oracle substrate resistor branches once *(hermit)*
- **#636**: Derive the left-looking LU dimension from its row permutation *(hermit)*
- **#644**: Reuse the checkout-aware repository reader in docs_sources *(hermit)*

## Epics

- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 0 |
| Very important | 1 |
| Important | 3 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 2 |
| Held, no other bucket | 4 |
| PRs awaiting review | 0 |
| Approved PRs awaiting merge | 0 |
| Curated | 5 |
| Architect / Hermit proposals | 16 |
| Active epics | 4 |
<!-- guide:plan-body:end -->
