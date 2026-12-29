# Roadmap

capsaicin is a from-scratch, MIT-licensed Rust circuit simulator in the SPICE
problem class: DC operating point, AC and transient analysis of nonlinear
analog circuits on open PDKs, with ngspice as the oracle and none of its code
([`README.md`](README.md)). It is driving toward running a corner or Monte
Carlo sweep as one in-process job, with device models evaluated in blocks and
a solver that takes a batch of same-pattern matrices. The stated goal
([#28](https://github.com/2AMLogic/capsaicin/issues/28)) is ngspice-accurate
results on sky130, gf180mcu, IHP SG13G2 and ASAP7, at least 2x faster on a
single run and 10x cheaper on a sweep; both figures are targets, and no
capsaicin-against-reference number has been published
([`docs/benchmarks.md`](docs/benchmarks.md#results)).

Status as of 2026-12-21, `main` @ `e9ce4bb`. This file orders the work. It is
not the evidence: the state of the tree is in [`README.md`](README.md) and the
"What exists" table of [`docs/architecture.md`](docs/architecture.md), the
reasoning behind the order is in
[`docs/roadmap-review.md`](docs/roadmap-review.md), the tracker of record is
[#28](https://github.com/2AMLogic/capsaicin/issues/28) with its epics, and
`WORK_PLAN.md` is a generated snapshot of labels, not direction.

## The order, and why

The six milestones of [`README.md`](README.md#milestones) stand in their
order: profile the reference (epic #8, closed), linear core (#12), BSIM4
(#16), sweep engine (#20), compiled Verilog-A models (#24), and a GPU backend
only if measurements justify it (studied in phase 2 of #20).
[`docs/roadmap-review.md`](docs/roadmap-review.md) read them against the
measured profile of the oracle on 2026-12-16 and moved none, so a proposal
that reorders them needs a measurement the review did not have. Every item
works under the rules of [`CLAUDE.md`](CLAUDE.md) and
[`CONTRIBUTING.md`](CONTRIBUTING.md): the licence boundary, ngspice as the
oracle, no unmeasured performance claims, and measure before optimizing.

## Where it stands

**No deck is simulated yet** ([`README.md`](README.md)). On `main`:

- **Foundation (#3), phase 1 done.** CI, the licence gate
  ([`docs/licence-gate.md`](docs/licence-gate.md)) and the pinned oracle
  ([`tools/oracle/`](tools/oracle/README.md)) are in place (#4 to #7, #30).
- **Reference profile (#8), done.** The deck corpus, `capsaicin-diff`, the
  phase-timing harness, the corpus profile
  ([`docs/profile.md`](docs/profile.md)) and the roadmap review (#9 to #11,
  #110, #111).
- **Linear core (#12), two of three phase-1 items.** The netlist parser for
  the linear subset (#13, [`docs/netlist-subset.md`](docs/netlist-subset.md))
  and MNA assembly with a fixed pattern (#14, [`docs/mna.md`](docs/mna.md)).
  The Newton iteration of the DC operating point runs on a dense LU until the
  sparse solver lands ([`docs/architecture.md`](docs/architecture.md),
  [`docs/newton.md`](docs/newton.md)).
- **BSIM4 (#16), phase 1 done, phase 2 started.** Sources record, the PDK
  library reader ([`docs/modelcard.md`](docs/modelcard.md)) and the
  single-device oracle harness ([`docs/models.md`](docs/models.md)) (#17 to
  #19). The DC core lands in increments, each feature held to the oracle or
  refused; the table of record is
  [`docs/bsim4.md`](docs/bsim4.md#the-dc-core-feature-set-and-status).
- **Sweep engine (#20), phase 1 done.** The job model
  ([`docs/sweeps.md`](docs/sweeps.md)), Monte Carlo semantics and sampling
  ([`docs/monte-carlo.md`](docs/monte-carlo.md)), and the benchmark protocol
  with its reference baseline ([`docs/benchmarks.md`](docs/benchmarks.md))
  (#21 to #23).
- **Verilog-A (#24), phase 1 done and the route ruled.** The operator approved
  Route B on 2026-12-18 (recorded on #24): compile the compact-model subset
  into batched Rust ([`docs/verilog-a.md`](docs/verilog-a.md)). A PSP and
  BSIM-CMG capable oracle is pinned (#248).

Not on `main`: the sparse LU and solver trait, any analysis that reads a deck
end to end (`.op`, `.dc`, transient, AC), the `capsaicin` CLI, the BSIM4
charge model, the block evaluator, any sweep, and any compiled Verilog-A
model.

## Now

- **BSIM4 DC core against the oracle** (#120, `loom:very-important`). The
  item every stage takes first. Two things remain: the features the core
  still refuses, in the "not yet held" and "deferred" rows of
  [`docs/bsim4.md`](docs/bsim4.md#the-dc-core-feature-set-and-status), and
  the comparison of drain current and conductances with the oracle on both
  PDKs, across bias, geometry, bin, corner and temperature, within the
  committed tolerance. #120 stays open until that comparison passes.
- **Sparse LU: measured choice, reusable symbolic phase and a batched
  interface** (#15, `loom:important`; PR #82 approved). It closes phase 1 of
  the linear core. The review says the choice shows on the two `large` corpus
  decks.
- **Foundation phase 2**: the criterion benchmark harness (#80, PR #86) and
  the release workflow and changelog (#81, PR #85).
- **Verilog-A front end, first step**: source-aware tokenization and macro
  preprocessing (#276, PR #295), the head of the Route B chain.
- **One expression evaluator** for the netlist and model-card crates (#126,
  PR #160), and the nesting-limit defect beside it (#272, `loom:important`).

## Next

- **Linear core phase 2** (#12): operating point and `.dc`, transient
  (trapezoidal and Gear-2, truncation-error step control, breakpoints), AC,
  and the CLI that runs a deck and writes a raw file. The review keeps the
  order operating point, transient, AC. The epic creates these issues when
  phase 1 completes; none is filed yet apart from #316 (below).
- **The rest of BSIM4 phase 2** (#16), in the epic's order after #120. Each
  step is done when its comparison with the oracle is committed and passes:
  1. Charge and capacitance models and gate currents (#121; the DC junction
     currents are in):
     terminal charges, capacitances and gate currents match the oracle over
     bias, geometry, corner and temperature.
  2. The struct-of-arrays block evaluator (#122): a committed profile
     before any SIMD work, and the SIMD and scalar paths bit-compared.
  3. Newton integration (#123): the loop with device limiting, gmin and
     source stepping is on `main` (PR #125, PR #141). Still open is a BSIM4
     block on the production evaluator of #122, driven by that loop and
     held to the oracle by a committed deck and tolerance.
  4. First circuits (#124): an inverter, a ring oscillator and a two-stage
     op-amp on both PDKs, matching ngspice at the operating point and,
     where it applies, in transient, which takes the analyses of the
     linear core as well.
- **Verilog-A compiler smoke models** (#249): parse the subset (#277), lower
  to expression graphs (#278), automatic differentiation (#279), emit batched
  Rust for a resistor and a diode (#280), then `ddt` with a capacitor (#281).

## Later

- **Sweep engine phase 2** (#20): corner and grid sweeps in one process,
  Monte Carlo with variant-batched evaluation and batched refactorization,
  and the published sweep benchmark against both reference arrangements. Its
  success criterion is a 1,000-sample Monte Carlo of a real open-PDK circuit
  at least 10x faster than one ngspice process per sample, with results
  identical for any thread count.
- **PSP through the compiler** (#282 to #284), then SG13G2 device coverage,
  the HBT models and their transit-time derivatives included (#250), and
  ASAP7 BSIM-CMG coverage (#251).
- **The two benchmarks that decide the single-run target**: a small sky130
  deck and a BSIM4 ring
  ([`docs/roadmap-review.md`](docs/roadmap-review.md#what-the-single-run-target-asks)).
  Neither can run before the core and a device model exist.
- **GPU backend study** (phase 2 of #20): measure first, build only if
  justified. Until then keep the seams and write no GPU code
  ([`docs/sweeps.md`](docs/sweeps.md#10-open-questions-and-recommendations),
  row 8).

## Blocked and waiting

- **Linear core phase 2** waits on phase 1, which is #15 and PR #82.
- **BSIM4 phase 2** waits in the order above: #121 on the DC core (#120),
  #122 on #120 and #121, the BSIM4 block of #123 on #120 to #122, and #124
  on #120 to #123 and on the operating point and transient analysis of the
  linear core.
- **Sweep engine phase 2** is blocked by the linear core and BSIM4 (#20;
  the review confirms the gate on #16).
- **Verilog-A chain**: #277 to #284 wait in sequence behind #276; #250 and
  #251 wait on #249.
- **Analog side of the mixed-signal boundary** (#316, specification in
  [`docs/specs/mixed-signal-cosim.md`](docs/specs/mixed-signal-cosim.md)):
  the analog operations wait on the transient analysis of the linear core
  and on the scheduler operations of
  [cosim-bridge#7](https://github.com/2AMLogic/cosim-bridge/issues/7). The
  digital operations of
  [iapyx#647](https://github.com/2AMLogic/iapyx/issues/647) gate the
  closed-loop SAR run alone: the analog operations, the oracle decks and
  the digital-only replay do not wait for them. It changes no epic's order.
- **Held for a second review**: PR #325 under a merge-risk hold (#92).

## Not planned

- **Copying or translating another simulator's code**, or opening copyleft
  simulator source outside the spec route ([`CONTRIBUTING.md`](CONTRIBUTING.md)).
- **Loading externally compiled models.** Route A is parked and its interface
  licence question is not pursued for now (operator ruling on #24). The
  conditions that would reopen it are in
  [`docs/verilog-a.md`](docs/verilog-a.md#what-would-change-this).
- **A speed claim from the rewrite alone.** "A rewrite in Rust is not by
  itself a speedup, and this project does not claim one"
  ([`README.md`](README.md#why-another-simulator)).
- **GPU code before the study**, and SIMD or threading work without a
  committed profile ([`CLAUDE.md`](CLAUDE.md)).
- **Harmonic balance, multi-time PDE and parallel partitioning**: specified
  as beyond the roadmap in
  [`docs/specs/xyce-distinctive.md`](docs/specs/xyce-distinctive.md) (#132).

## Open direction questions

1. #28 counts its targets in weeks from 2026-12-15, and week 1 includes
   "linear DC matching ngspice", which has not landed. Are the week targets
   still the plan of record, or does the milestone order alone govern from
   here?
2. The ruling on #24 approves the independent compiler and parks the route
   that loads externally compiled models, its interface licence question
   not pursued for now. Three places do not record that yet.
   `CONTRIBUTING.md` asks for a decision on the interface before any code
   loads `.osdi` models, which gates the parked loader alone. `README.md`
   milestone 5 is worded more widely and puts the compiled models after
   that question. The decision record of `docs/osdi.md` still reads
   "nothing below is decided yet". How should the ruling be recorded:
   milestone 5 reworded to the approved route, and the `docs/osdi.md`
   record completed as "avoid the interface" or marked parked?
3. #28 names all four open PDKs, and `docs/pdk-models.md` lists sky130 and
   gf180mcu devices outside BSIM4: built-in diode, capacitor, resistor and
   bipolar primitives, and a few BSIM3v3 cards in sky130. #16 covers the
   BSIM4 MOSFETs of the two PDKs and #250 the SG13G2 inventory, the HBT
   models included, so no epic owns these. Which milestone do they belong
   to?
4. `docs/roadmap-review.md` records that the corpus has nothing between 403
   and 2001 devices and that the README's "large post-layout netlists" are
   unmeasured. Is extending the corpus to that scale wanted before the GPU
   study, or out of scope for now?
5. #28's last target is the "first open design repo running its verification
   on capsaicin by default". Which analyses and devices must that first user
   need, so that the linear-core and BSIM4 phases can be cut to it?
