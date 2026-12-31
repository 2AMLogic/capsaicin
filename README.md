# capsaicin

A from-scratch, MIT-licensed Rust circuit simulator in the SPICE problem
class: DC operating point, AC and transient analysis of nonlinear analog
circuits on open PDKs. Built for the way simulation is run now: thousands
of corner and Monte Carlo variants of one circuit, on wide-vector CPUs with
many cores.

**Status: no deck is simulated yet.** The `capsaicin` library assembles a
circuit's system and finds the DC operating point of a circuit whose
nonlinear devices are blocks, checked against ngspice; it sweeps a circuit's
small-signal response over frequency, around the operating point where the
circuit is nonlinear (`capsaicin::ac`), also checked against ngspice. It
integrates linear circuits in time with trapezoidal or Gear-2 steps
(`capsaicin::transient`), checked against the same oracle. The Gummel-Poon
bipolar transistor (`capsaicin::bjt`, [`docs/bjt.md`](docs/bjt.md)) is a
device block checked against ngspice in DC, AC and transient.
BSIM4 devices are a block
(`capsaicin::bsim4::MosfetBlock`) in DC, AC and transient: an inverter, a
ring oscillator and a two-stage op-amp on sky130 and gf180mcu
[match ngspice](docs/bsim4.md#circuits-against-the-oracle), built by the
test from their decks, as the netlist parser does not yet read MOSFETs. The BSIM4 DC core (`capsaicin::bsim4`) checks threshold voltage, drain
current and conductances for supported n- and p-channel configurations
against ngspice on the committed decks. Its coverage and remaining gaps
are tracked in [the BSIM4 feature table](docs/bsim4.md#the-dc-core-feature-set-and-status).
The SPICE junction diode (`capsaicin::diode`, `level = 1` and `level = 3`)
runs in all three analyses, checked against ngspice
([`docs/diode.md`](docs/diode.md)).
This repository
holds the plan and the rules, and the tools made so far, among them
`capsaicin-diff`, the raw-file reader and waveform comparator the tests
against ngspice are made with, `capsaicin-netlist`, the netlist parser for
the linear subset, `capsaicin-verilog-a`, which tokenizes, preprocesses,
parses, lowers, differentiates and emits as batched Rust the
compact-model subset used by its resistor, capacitor and diode smoke
tests, with source locations preserved through includes and macro
expansions, `capsaicin-verilog-a-devices`, the resistor, capacitor and
diode blocks it generates from those smoke tests, `capsaicin-device-oracle`, which produces the reference
tables a device model must meet, and `capsaicin-bench`, the reference side
of the sweep benchmark, whose protocol
[`docs/benchmarks.md`](docs/benchmarks.md#the-sweep-benchmark) sets. Every
crate has a row in the "What exists" table of
[`docs/architecture.md`](docs/architecture.md). The first milestones are
below; no performance claim is made until one is measured and committed with
its method, which [`docs/benchmarks.md`](docs/benchmarks.md) sets.

## Why another simulator

ngspice is the reference open simulator and the oracle this project is
checked against. It is also a single-run, mostly scalar design: each
variant of a circuit is a separate process that parses the same PDK model
library, builds the same matrix structure and evaluates each transistor one
at a time. Three things are open to a new engine:

1. **Sweeps as one job.** A corner or Monte Carlo sweep shares the netlist,
   the model library, the matrix sparsity pattern and its symbolic
   factorization. Parse once, analyse once, run the variants in process.
2. **Blocked device evaluation.** Transistor model evaluation dominates
   analog transient runs. Evaluate instances of one model in fixed-width
   blocks (struct-of-arrays, one instance per SIMD lane), across instances
   in a circuit and across variants in a sweep.
3. **A batched solver interface.** The linear solver takes a batch of
   same-pattern matrices, so a CPU-parallel backend and, later, a GPU
   backend for sweeps and large post-layout netlists fit behind one
   interface.

A rewrite in Rust is not by itself a speedup, and this project does not
claim one. The published single-run numbers from comparable new engines are
modest. The case rests on the three items above, and each has to be
measured.

## Milestones

1. **Profile the reference.** Where ngspice spends its time on real open-PDK
   decks (parse, model evaluation, matrix solve), split by short and long
   runs. This decides the order of everything after it. The measurement
   tool is `capsaicin-profile`; its method and limits are in
   [`docs/profile.md`](docs/profile.md).
2. **Linear core.** Netlist subset parser, modified nodal analysis, sparse
   LU with a reusable symbolic phase, DC and transient on R/L/C and sources,
   checked against ngspice.
3. **First transistor model.** BSIM4, written from the published model
   documentation in batched form, checked against ngspice on sky130 and
   gf180mcu devices over bias, geometry and temperature.
4. **Sweep engine.** Corners and Monte Carlo as one in-process job.
5. **Compiled Verilog-A models** for the PDKs that need them (PSP, BSIM-CMG,
   HICUM/VBIC), once the interface licensing question in
   [`CONTRIBUTING.md`](CONTRIBUTING.md) is settled.
6. **GPU backend** for batched solves, if milestone 1 and 4 measurements
   justify it.

**Reviewed against the measured profile (2026-12-16).** The profile moves
none of these milestones: the review in
[`docs/roadmap-review.md`](docs/roadmap-review.md) keeps this order and
sets what each milestone is measured against. On the oracle a small PDK
deck's run is its library, a transient-dominated run is device evaluation,
and below a thousand equations the matrix is a small share of either. So
the GPU backend's case rests on the sweep benchmark that milestone 4
measures, and not on the profile's.

## Correctness

Every analysis and every device model is differentially tested against
ngspice, with tolerances and decks committed. A result that disagrees with
the reference is a bug here until shown otherwise. The reference is one
pinned build, [`tools/oracle/`](tools/oracle/README.md), the same in CI and
on every machine, and for PSP and BSIM-CMG, which ngspice has built no copy
of, the two models the same tooling compiles from pinned sources. The
comparison is made by
[`capsaicin-diff`](capsaicin-diff/README.md), which reads ngspice's raw
files and exits non-zero when a signal leaves its tolerance; it gates every
analysis added from here on.

## Deck corpus

[`corpus/`](corpus/README.md) holds the decks those checks run on: a pinned
manifest of self-authored microbenchmarks on ngspice's built-in models and on
the sky130, gf180mcu and IHP SG13G2 libraries, fetched at fixed revisions,
with the tool that materializes them and runs them under the oracle.

## Prior art

Projects worth studying, under the licence boundary in
[`CONTRIBUTING.md`](CONTRIBUTING.md) and recorded in
[`docs/sources.md`](docs/sources.md): ngspice, Xyce, VACASK and OpenVAF,
EEspice, and the Rust engines zams, electronsim and sindr. Solver
literature: KLU (Davis and Palamadai Natarajan), NICSLU, CKTSO, GLU.

## Documentation

- [`CONTRIBUTING.md`](CONTRIBUTING.md): the licence boundary, the spec
  route, and the rules for dependencies, claims and tests.
- [`CHANGELOG.md`](CHANGELOG.md): every change a release carries, by release.
- [`docs/architecture.md`](docs/architecture.md): the crate layout and the
  data-flow from netlist to results.
- [`docs/mna.md`](docs/mna.md): the MNA formulation, its sign conventions
  and the stamp table every element writes.
- [`docs/transient.md`](docs/transient.md) covers linear transient analysis,
  step control, source waveforms, initial conditions and the oracle checks,
  and the device path that gives a charged block its current over a
  prescribed waveform.
- [`docs/diode.md`](docs/diode.md): the SPICE junction diode, its
  parameters and where it leaves ngspice.
- [`docs/newton.md`](docs/newton.md): the Newton iteration of the DC
  operating point, its convergence criterion, device limiting, gmin
  stepping and source stepping, and how it is held to the oracle.
- [`docs/netlist-subset.md`](docs/netlist-subset.md): the SPICE subset the
  netlist parser reads, what was measured against the oracle, and where it
  differs.
- [`docs/benchmarks.md`](docs/benchmarks.md): the rules every published
  performance number follows, the sweep benchmark's protocol, and the
  results tables.
- [`docs/monte-carlo.md`](docs/monte-carlo.md): how the open PDKs express
  Monte Carlo variation, the counter-based sampling behind it and its
  acceptance test.
- [`docs/models.md`](docs/models.md): the single-device reference tables,
  how the oracle harness produces them, and the metric and tolerances a
  device model must meet.
- [`docs/solver.md`](docs/solver.md): the sparse LU behind the solver trait:
  the in-house left-looking LU and `faer`'s, measured on public
  circuit-simulation matrices and on the matrices of the corpus's linear
  decks, with the batched entry points.
- [`docs/verilog-a.md`](docs/verilog-a.md): the Verilog-A route study, with
  the measurement behind its recommendation.
- [`docs/osdi.md`](docs/osdi.md): the licence status of the OSDI
  interface and the routes for declaring it, for the maintainers to
  decide on.
- [`docs/sources.md`](docs/sources.md): the register of external sources,
  their licences and what may be opened.
- [`docs/bjt.md`](docs/bjt.md): the bipolar transistor, what it refuses and
  where it differs from ngspice.
- [`docs/bsim4.md`](docs/bsim4.md): which BSIM4 the sky130 and gf180mcu
  cards declare, the selectors they set, and what the oracle does with
  them.
- [`docs/licence-gate.md`](docs/licence-gate.md): the CI checks behind the
  licence boundary, and how to add a dependency.
- [`docs/sweeps.md`](docs/sweeps.md): the sweep job model, and what the runs
  of one sweep share.
- [`docs/profile.md`](docs/profile.md): how the phase-timing harness splits a
  deck's wall time, how the split was checked, where it stops being reliable,
  and the measured profile of ngspice over the deck corpus by size class.
- [`docs/profile/psp-compile.md`](docs/profile/psp-compile.md) records the
  compile time and memory of the generated PSP block before and after
  splitting its evaluation methods.
- [`docs/roadmap-review.md`](docs/roadmap-review.md): the milestones and
  epics read against the measured profile: the order it keeps, the measured
  target it sets each epic, and what the single-run target asks.
- [`docs/pdk-models.md`](docs/pdk-models.md): the device classes the open
  PDKs need, the compact model behind each, and the form each PDK ships it
  in.
- [`docs/modelcard.md`](docs/modelcard.md): how the PDK library reader
  resolves an instance to its bin and parameter set, and how it was
  checked against the oracle.
- [`docs/specs/`](docs/specs/README.md): behavioural specifications written
  under the spec route.

## Licence

MIT. See [`LICENSE`](LICENSE). Third-party crates, once there are any, are
listed with their licence texts in
[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
