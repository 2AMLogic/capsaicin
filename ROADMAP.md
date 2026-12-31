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

Status verified 2026-12-31 against `origin/main` at
[`444aecdb`](https://github.com/2AMLogic/capsaicin/commit/444aecdbd53eb08148d9e9b6c9a4066b5cbbc471),
and the ASAP7 coverage (#251) at
[`bf411363`](https://github.com/2AMLogic/capsaicin/commit/bf411363c317150dddb7fb2794a2eb10cd128c14).
This file orders the work. The [README](README.md) and the architecture's
[crate layout](docs/architecture.md#crate-layout) describe what has shipped.
The [milestone review](docs/roadmap-review.md) explains the order.
[#28](https://github.com/2AMLogic/capsaicin/issues/28) and its epics are the
tracker of record. `WORK_PLAN.md` is a generated snapshot of labels.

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

- **Foundation (#3) and reference profile (#8).** CI, the licence gate, the
  pinned oracle, the criterion benchmark harness and the release workflow
  have landed (#4–#7, #30, #80, #81). The deck corpus, phase-timing harness
  and waveform comparator underpin the [oracle profile](docs/profile.md)
  and [milestone review](docs/roadmap-review.md) (#9–#11, #110, #111).
- **Linear core (#12).** The parser, fixed-pattern MNA assembly and
  [sparse LU](docs/solver.md) with reusable symbolic factorization and
  batched solves complete phase 1 (#13–#15). The netlist and model-card
  crates share an expression evaluator (#126). Given an assembled circuit,
  the library finds a DC operating point with Newton, sweeps AC on a linear
  circuit or around a nonlinear operating point (#436, #542), and integrates
  linear circuits and nonlinear device blocks with trapezoidal or Gear-2
  steps (#435, #541). Callers supply the AC grid or the transient settings
  and waveforms. [Analysis entry points](docs/architecture.md#ac-analysis).
- **BSIM4 (#16).** The [PDK library reader](docs/modelcard.md) resolves
  model cards, and the [device oracle](docs/models.md) supplies reference
  tables (#17–#19). Tests compare the scalar core's threshold voltage,
  drain current and conductances with ngspice on supported sky130 and
  gf180mcu cards (#120). The [feature table](docs/bsim4.md#the-dc-core-feature-set-and-status)
  records coverage across bias, geometry, corner and temperature, refused
  configurations and cases needing a circuit solve. Across all 80,145
  catalogue tuples, tests compare intrinsic charges, their voltage
  derivatives and the capacitance seen at the four ports (#121). Some
  BSIM4.5 port entries use the documented charge-derived reference.
  The [sky130 RF comparisons](docs/bsim4.md#the-rf-wrappers-at-their-ports)
  cover 30 single-MOSFET cores and 171 directly wired cells at their ports.
  Of 22 cells with internal nodes, 19 have intrinsic charges and capacitances
  checked at biases supplied by ngspice. The oracle refuses the other three.
- **Sweeps (#20).** The [job model](docs/sweeps.md), the
  [counter-based Monte Carlo sampler](docs/monte-carlo.md) in
  `capsaicin::monte_carlo`, and the [reference benchmark baseline](docs/benchmarks.md#reference-baseline-of-the-sweep-benchmark)
  have landed (#21–#23). Running the variants together is phase 2.
- **Verilog-A (#24).** The Route B compiler emits batched Rust from
  compact-model Verilog-A (#249, #276–#284). The generated-device crate
  includes committed resistor, capacitor and diode smoke-test blocks.
  The pinned [quasi-static PSP comparison](docs/verilog-a.md#the-psp-block)
  generates and compiles the block outside the repository and checks its
  currents, conductances and capacitances against ngspice across bias,
  geometry and temperature. A separate
  [BSIM-CMG comparison](docs/verilog-a.md#the-bsim-cmg-dc-block) checks
  DC, charge, AC and a switching transient on its test cards. The same
  block binds all 24 [ASAP7 card and corner pairs](docs/verilog-a.md#asap7-r1p7-model-cards),
  compared with ngspice over geometry, bias and temperature, and solves a TT
  inverter in DC and transient (#251). On those cards it returns NaN at zero
  intrinsic drain-source voltage (#687).

## Now

- **Run a linear deck end to end (#434).** Connect the expanded deck to the
  sparse solver for `.op` and one- or two-source `.dc` sweeps. Compare the
  named node voltages and branch currents with ngspice.
- **Build the BSIM4 block evaluator (#122).** Profile the scalar evaluator
  before SIMD work. Evaluate instances in struct-of-arrays form and
  bit-compare the SIMD and scalar paths on the oracle cases.

## Next

- **Deck-to-raw command (#437).** Run the analyses named by the deck and
  write the results to an ngspice-readable raw file.
- **BSIM4 circuits (#124).** The block evaluator runs in the Newton loop
  for DC operating points
  ([the BSIM4 block](docs/newton.md#the-bsim4-block)). Compare an inverter,
  ring oscillator and two-stage op-amp on both PDKs at the operating point
  and, where applicable, in transient, which also needs the block to stamp
  its charges.

## Later

- **In-process sweeps (#20).** Run corners, grids and Monte Carlo samples
  with batched evaluation and refactorization. Compare with both reference
  arrangements under the [sweep protocol](docs/benchmarks.md#the-sweep-benchmark).
  The target is a 1,000-sample open-PDK Monte Carlo at least 10x faster
  than one ngspice process per sample, with identical results at any thread
  count.
- **Compiled PDK library coverage (#250).** Integrate and check SG13G2
  library devices, including HBT transit-time derivatives, with comparisons
  on circuits using the generated blocks.
- **Single-run benchmarks.** Measure the small sky130 deck and the BSIM4
  ring once their deck and device paths are available, as specified in the
  [milestone review](docs/roadmap-review.md#what-the-single-run-target-asks).
- **GPU backend study (#20).** Use the sweep measurements to decide whether
  to build a GPU backend for batched solves
  ([sweep design, question 8](docs/sweeps.md#10-open-questions-and-recommendations)).

## Blocked and waiting

- The deck-to-raw command (#437) needs the linear deck analysis in #434.
- The remaining sky130 port and circuit comparisons (#607), including the
  19 RF cells with measured intrinsic charges, need the internal node
  voltages solved in a circuit.
- In-process sweeps (#20, phase 2) depend on the linear core and BSIM4
  circuit support.
- The analog co-simulation adapter (#316) awaits a crates.io release of
  `cosim-bridge` with the analog operations in
  [§5.2 of the contract](docs/specs/mixed-signal-cosim.md#52-the-operations-each-engine-exposes).
  The [first scheduler slice](https://github.com/2AMLogic/cosim-bridge/issues/7)
  has landed. The [digital operations](https://github.com/2AMLogic/iapyx/issues/647)
  gate only the closed-loop SAR run. The oracle decks and digital-only
  replay can proceed independently of that work.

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
