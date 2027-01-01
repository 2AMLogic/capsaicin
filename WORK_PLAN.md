# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2027-01-01T04:06:40Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

_None._

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

_None._

## Important

`loom:important`; taken before unlabelled work.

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

- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice
- **#694**: Compare the port capacitances of the sky130 RF cells with internal nodes

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

_None._

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides), and PRs marked `*(draft: not queued)*` are drafts the Champion queue skips.

_None._

## Proposed

Issues carrying `loom:curated`.

- **#434**: Solve .op and .dc of a linear deck with the sparse solver and check them against ngspice *(curated)*
- **#437**: Add the capsaicin command: run a deck and write an ngspice-readable raw file *(curated)* *(held)*
- **#694**: Compare the port capacitances of the sky130 RF cells with internal nodes *(curated)*

## Proposed (Architect / Hermit)

- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)*
- **#600**: Remove the WASM runner request fields that the workbench never sends *(hermit)* *(held)*
- **#626**: Build profiler phase timings directly in PhasesReport *(hermit)* *(held)*
- **#628**: Remove the write-only Deck.volts vector from the BJT oracle test reader *(hermit)* *(held)*
- **#673**: Share the corpus runner’s deck membership check with the profiler *(hermit)*
- **#679**: Share the install lock used by ngspice and OSDI *(hermit)*
- **#680**: Share the operating-point fixture regeneration loop *(hermit)*
- **#683**: Share the scratch-run guard between bsimcmg-device and the SG13G2 commands *(hermit)*
- **#690**: Borrow one global parameter map throughout netlist expansion *(hermit)*
- **#692**: Share the SG13G2 PSP instance-argument oracle checks *(hermit)*
- **#693**: Share the assertion and retry helpers in the oracle regression suites *(hermit)*

## Epics

- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 0 |
| Very important | 0 |
| Important | 2 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 2 |
| Held, no other bucket | 3 |
| PRs awaiting review | 0 |
| Approved PRs awaiting merge | 0 |
| Curated | 3 |
| Architect / Hermit proposals | 11 |
| Active epics | 4 |
<!-- guide:plan-body:end -->
