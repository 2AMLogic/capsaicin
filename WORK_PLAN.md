# Work Plan

Backlog snapshot from current GitHub label state, maintained by the Guide role.
The [roadmap](ROADMAP.md) sets the milestone order.

The body below is a snapshot of GitHub label state as of the last merged docs-maintenance PR — it may lag live labels until the next one merges. The `_Generated:` stamp at the top of the generated region dates the snapshot; `git log -1 -- WORK_PLAN.md` finds the merge that wrote it.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

<!-- guide:plan-body:start -->
_Generated: 2026-12-21T17:29:16Z (snapshot; compare against live labels)_
## Operator Attention: Merge-Risk-Hold Pileup

Judge-approved PRs under a hold (`loom:blocked` or `loom:operator`) — a human merge decision, or the prerequisite shown, is missing.

- **#325**: Bump Repo Skills 0.29.20 -> 0.29.29 *(held: champion merge-risk hold)*

## Very Important

`loom:very-important` (one counts per workspace); every stage takes these first.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle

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

- **#15**: [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface — open PR #82 (approved)
- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle — open PR #352 (in review)

## In Progress

Issues currently being built (`loom:building`).

- **#80**: [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md
- **#81**: [Epic #3] Release workflow and changelog for the first functional crate version
- **#126**: Merge the two SPICE expression evaluators in capsaicin-netlist and capsaicin-modelcard
- **#276**: Verilog-A source-aware tokenization and macro preprocessing
- **#326**: Replace the hand-rolled YAML scanner in ci_workflow.rs with a YAML parser
- **#353**: test flake: capsaicin-corpus a_launcher_reports_the_release_of_its_banner fails on cargo test (ubuntu-24.04) with ETXTBSY

## PRs Awaiting Review

PRs waiting on Judge (`loom:review-requested`).

- **#349**: test: read the workflow contract through a YAML parser
- **#352**: test(bsim4): hold the default grid at every corner and temperature

## Approved (Awaiting Merge)

PRs that passed review (`loom:pr`); unmarked PRs are queued for Champion auto-merge, PRs marked `*(held …)*` are not (the hold decides).

- **#82**: feat: add the solver trait with in-house and faer sparse LU
- **#85**: feat: add the tag-triggered release workflow and the changelog — closes #81
- **#325**: Bump Repo Skills 0.29.20 -> 0.29.29 *(held: champion merge-risk hold)*
- **#355**: test(corpus): guard curl and shell spawns during fixture writes — closes #353

## Proposed

Issues carrying `loom:curated`.

- **#120**: [Epic #16] Phase 2: BSIM4 DC core against the oracle *(curated)*
- **#123**: [Epic #16] Phase 2: Newton iteration with device limiting, gmin and source stepping *(curated)* *(held)*
- **#272**: Netlist expression round trip exceeds the nesting limit on a long binary-operator chain *(curated)*
- **#276**: Verilog-A source-aware tokenization and macro preprocessing *(curated)*
- **#353**: test flake: capsaicin-corpus a_launcher_reports_the_release_of_its_banner fails on cargo test (ubuntu-24.04) with ETXTBSY *(curated)*

## Proposed (Architect / Hermit)

- **#249**: [Epic #24] Phase 2: Compile compact-model Verilog-A into batched Rust, starting with PSP *(architect)* *(held)*
- **#250**: [Epic #24] Phase 2: SG13G2 compiled device coverage *(architect)* *(held)*
- **#251**: [Epic #24] Phase 2: ASAP7 BSIM-CMG compiled device coverage *(architect)* *(held)*
- **#326**: Replace the hand-rolled YAML scanner in ci_workflow.rs with a YAML parser *(hermit)*
- **#354**: Initialize BSIM4 polarity from the shared parameter defaults *(hermit)*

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
| Important | 3 |
| Ready (`loom:issue`, net of holds/building/open-linked-PRs) | 1 |
| In Progress (`loom:building`) | 6 |
| Held, no other bucket | 17 |
| PRs awaiting review | 2 |
| Approved PRs awaiting merge | 4 |
| Curated | 5 |
| Architect / Hermit proposals | 5 |
| Active epics | 5 |
<!-- guide:plan-body:end -->
