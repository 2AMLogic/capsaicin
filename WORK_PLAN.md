# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-16T07:37:09Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#59**: chore: gate merges on the notice scan of the merge tree *(held: champion merge-risk hold)*
- **#85**: feat: add the tag-triggered release workflow and the changelog *(held: champion critical-file hold)*
- **#139**: docs(sources): Xyce provenance for the six spec-route specs *(held: champion merge-risk hold: merge after spec PR)*
- **#145**: fix: let the notice scan pass a specification's header Licence line *(held: champion merge-risk hold)*
- **#160**: refactor: merge the two SPICE expression evaluators into one *(held: champion critical-file hold)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

_None._

## Important

`loom:important`; taken before unlabelled work.

- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#56**: A base-caused CI red cannot be cleared by a rerun: stranded PRs need a branch update, and no role is told to do it
- **#140**: The notice scan rejects the licence header that docs/specs/README.md requires, so no spec-route spec can merge

## Ready

Human-approved issues (`loom:issue`) ready for implementation — excluding held (`loom:blocked`/`loom:operator`/`loom:frozen`), `loom:building`, and issues with an open linked PR (native admission `OPEN_PR`; listed under Issues with Open PRs).

_None._

## Issues with Open PRs (Not Dispatchable)

`loom:issue` issues an open linked PR already holds — native admission would refuse them (`OPEN_PR`); listed with the PR and its stage, not counted above.

_None._

## In Progress

Issues currently being built (`loom:building`).

- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **#52**: Two green pull requests can land a red main: the licence gate is not checked against the merge tree
- **#63**: device-oracle: bound the bias-axis point count before allocating, and self-check a cache hit
- **#80**: [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md
- **#81**: [Epic #3] Release workflow and changelog for the first functional crate version
- **#114**: capsaicin-netlist fuzz targets are not hermetic: check_parser and check_includes read the real file system
- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle
- **#126**: Merge the two SPICE expression evaluators in capsaicin-netlist and capsaicin-modelcard
- **#140**: The notice scan rejects the licence header that docs/specs/README.md requires, so no spec-route spec can merge
- **#149**: Netlist expression printer can exceed the parser nesting limit on round trip
- **#166**: Two power expressions disagree with ngspice-47 on operating-point voltage
- **#167**: capsaicin-netlist: a nested relative include resolves only against the including file; ngspice 47 also finds it beside the deck

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#133**: docs(specs): Xyce DC operating-point continuation (spec route)
- **#168**: fix(netlist): search for include files the way ngspice does
- **#169**: fix(netlist): print a prefixed exponent as the parser reads it

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#59**: chore: gate merges on the notice scan of the merge tree — closes #52 *(held: champion merge-risk hold)*
- **#85**: feat: add the tag-triggered release workflow and the changelog — closes #81 *(held: champion critical-file hold)*
- **#102**: fix: harden device-oracle axis limit, cache hit check and schema line — closes #63
- **#139**: docs(sources): Xyce provenance for the six spec-route specs *(held: champion merge-risk hold: merge after spec PR)*
- **#145**: fix: let the notice scan pass a specification's header Licence line — closes #140 *(held: champion merge-risk hold)*
- **#146**: test: resolve netlist fuzz includes against an in-memory tree — closes #114
- **#160**: refactor: merge the two SPICE expression evaluators into one — closes #126 *(held: champion critical-file hold)*

## Proposed

Issues carrying `loom:curated`.

- **#52**: Two green pull requests can land a red main: the licence gate is not checked against the merge tree *(curated)*
- **#63**: device-oracle: bound the bias-axis point count before allocating, and self-check a cache hit *(curated)*
- **#114**: capsaicin-netlist fuzz targets are not hermetic: check_parser and check_includes read the real file system *(curated)*
- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#127**: Spec: Xyce DC operating-point continuation (gmin, source and pseudo-transient stepping, arc length) *(curated)* *(held)*
- **#140**: The notice scan rejects the licence header that docs/specs/README.md requires, so no spec-route spec can merge *(curated)*
- **#149**: Netlist expression printer can exceed the parser nesting limit on round trip *(curated)*
- **#166**: Two power expressions disagree with ngspice-47 on operating-point voltage *(curated)*
- **#167**: capsaicin-netlist: a nested relative include resolves only against the including file; ngspice 47 also finds it beside the deck *(curated)*

## Proposed (Architect / Hermit)

_None._

## Epics

- **#3**: Epic: Project foundation — CI gates, licence gate and the pinned ngspice oracle
- **#12**: Epic: Linear core — parser, MNA, sparse LU with a batched interface, DC/AC/transient
- **#16**: Epic: BSIM4, batched — sky130 and gf180mcu devices matching ngspice
- **#20**: Epic: Sweep engine and batched solve — corners and Monte Carlo as one job
- **#24**: Epic: Compiled Verilog-A models — SG13G2 and ASAP7 device support

## Backlog Balance

| Bucket | Count |
|------|-------|
| Operator merge-risk holds | 5 |
| Very important | 0 |
| Important | 3 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 0 |
| In Progress (`loom:building`) | 12 |
| Held, no other bucket | 7 |
| PRs awaiting review | 3 |
| Approved PRs awaiting merge | 7 |
| Curated | 10 |
| Architect / Hermit proposals | 0 |
| Active epics | 5 |
<!-- guide:plan-body:end -->
