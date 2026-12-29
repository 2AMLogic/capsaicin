# Architecture

**The library solves circuits in frequency, linear ones in time, and finds
DC operating points.** The `capsaicin` library assembles the system
([`mna.md`](mna.md)), solves AC analysis (`capsaicin::ac`), of a linear
circuit or around the operating point of a nonlinear one, and transient
analysis of a linear circuit ([`transient.md`](transient.md)), and runs the
Newton iteration for a circuit whose nonlinear devices are blocks
([`newton.md`](newton.md)).
No deck is parsed into device blocks and no production device model
exists. This document describes the layout that exists, the crate layout
the filed issues build towards, and the data-flow from netlist to results
that the engine is designed around. A stage is _planned_ until the issue
that builds it has landed; this file is updated as each one does, and
`capsaicin/tests/docs_architecture.rs` fails when a list here and the tree
disagree.

## Crate layout

What exists:

| Path | Contents |
|---|---|
| `Cargo.toml` | The workspace manifest. Its `members` list names every crate in it, and each has a row below. |
| `capsaicin/` | The `capsaicin` library crate: the flattened circuit, the numbered unknowns, the fixed MNA pattern and the element stamps (`src/mna/`, [`mna.md`](mna.md)); the sparse LU behind the solver trait (`src/solver/`, [`solver.md`](solver.md)), for real and complex values; the AC small-signal analysis over `dec`, `oct` and `lin` frequency grids, of a linear circuit and around the operating point of a nonlinear one (`src/ac/`, [below](#ac-analysis)), and transient analysis with error-controlled steps (`src/transient/`, [below](#transient-analysis)); the Newton iteration with device limiting, gmin stepping and source stepping, driven by device blocks (`src/newton/`, [`newton.md`](newton.md)); the first increment of the BSIM4 DC core, held to the oracle on its threshold voltage (`src/bsim4/`, [`bsim4.md`](bsim4.md#the-dc-core-feature-set-and-status)); the SPICE junction diode as a block (`src/diode/`, [`diode.md`](diode.md)); the Gummel-Poon bipolar transistor as a block (`src/bjt/`, [`bjt.md`](bjt.md)); the Monte Carlo sampling of [`monte-carlo.md`](monte-carlo.md) (`capsaicin::monte_carlo`); and the measurement harness behind [`verilog-a.md`](verilog-a.md), under `benches/` and outside the library. |
| `capsaicin-bench/` | The reference side of the sweep benchmark (`docs/benchmarks.md`): the job file, the derived decks, the two reference arrangements and the JSON report, with the benchmark decks under `benchmarks/`. |
| `capsaicin-corpus/` | The corpus tool: validates the manifest, materializes the PDK sources at their pins and verifies them, runs decks under the oracle, recounts their devices and nodes |
| `capsaicin-criterion/` | The criterion harness (#80): prints the record `docs/benchmarks.md` requires in front of every benchmark run, and the median, minimum and maximum of its samples after it ([`benchmarks.md`](benchmarks.md#the-harness)) |
| `capsaicin-diff/` | Raw-file reader and waveform comparator, with the CLI that gates every analysis |
| `capsaicin-netlist/` | The netlist parser for the linear subset: lexer, parameter expressions and the parser, with errors that name file, line and column ([`netlist-subset.md`](netlist-subset.md)). Its expression evaluator is the workspace's one; `capsaicin-modelcard` reads a library's expressions with it |
| `capsaicin-verilog-a/` | The Verilog-A compiler on the smoke-model subset: the source-aware lexer and the macro preprocessor, which turn Verilog-A text into tokens that keep their file, line and column through includes and expansions; the parser, which reads them into a syntax tree whose every node carries its first and last token; name resolution and lowering to a typed expression graph; differentiation, which splits each flow into a resistive part and a charge and takes the Jacobian; and the emitter (`src/emit.rs`, the `emit` example), which writes a model as the Rust of a `Block`, its charges beside its resistive part ([`verilog-a.md`](verilog-a.md)); with the configuration and the diagnostics of every stage |
| `capsaicin-verilog-a-devices/` | The devices the emitter generates from the smoke fixtures and commits under `src/generated/`: the resistor, the capacitor and the diode as blocks, with the support module they call (the constants of `$vt`, parameter binding and its errors, the chain-rule terms). Its tests regenerate the files and compare them byte for byte, hold each block to the compiler's own evaluation of its graph, in the operating point and, for the capacitor, over prescribed waveforms, and run five decks built on the blocks against the pinned oracle ([`verilog-a.md`](verilog-a.md#the-generated-devices)) |
| `capsaicin-profile/` | The phase-timing harness (#10): runs one deck under the oracle and prints, as JSON, where its wall time went; `corpus` runs every deck of the manifest under the pinned oracle into `docs/profile/corpus/`, and `summarize` derives the tables of the profile from those files again ([`profile.md`](profile.md)) |
| `capsaicin-modelcard/` | The PDK library reader (#18): `.model` cards and binned families, the `.lib` sections that hold a corner, and the wrappers around each device, resolved to one instance's bin and parameter set ([`modelcard.md`](modelcard.md)); its expressions are evaluated by `capsaicin-netlist`'s evaluator |
| `capsaicin-wasm/` | Zero-dependency `wasm32-wasip1` JSON runner driving `capsaicin::{bsim4, mna, newton, monte_carlo}` and `capsaicin-netlist` for the browser workbench |
| `device-oracle/` | Single-device oracle harness: reference tables of currents, conductances and capacitances from the pinned ngspice, and the comparison metric a model must meet ([`models.md`](models.md)) |
| `corpus/` | `manifest.toml` and the self-authored decks. The PDK model libraries are materialized outside the tree |
| `docs/` | This document, the other documents beside it (including `benchmarks.md`), each linked under [Related documents](#related-documents), the specifications under `specs/`, and the raw timing outputs of the corpus profile under `profile/` ([`profile.md`](profile.md)). |
| `site/` | Standalone interactive BSIM4 DC curve tracer, MNA sparsity, Newton convergence and Monte Carlo workbench (`scripts/build-site.sh` stages `site/dist/`) |
| `tools/oracle/` | The pinned ngspice oracle: the pin, and the script that provides it and prints what it resolved |

Planned, in the order the issues build them. Where an issue does not name
a crate, the stage is listed under `capsaicin` as its default home.

| Crate or directory | Holds | Issues |
|---|---|---|
| `capsaicin` | The solver trait and its batched entry points; DC, AC and transient analyses (linear AC and transient analyses have landed, #436 and #435, and AC around the operating point of a nonlinear circuit, #542, and transient analysis of circuits with device blocks, #541); BSIM4 in struct-of-arrays form; the sweep engine. The flattened circuit and MNA assembly with a fixed pattern have landed (#14) | #12, #14, #15, #16, #20 |
| `capsaicin-verilog-a/` | The rest of the Verilog-A compiler on the compact-model subset: the models #25's inventory adds ([`verilog-a.md`](verilog-a.md)). The lexer and the preprocessor (#276), the parser of the smoke-model subset (#277), name resolution and lowering (#278), differentiation (#279), code generation for the resistor and the diode (#280), `ddt` with the capacitor's charge (#281) and `while` loops (#524) have landed | #24, #27, #249 |

## Data-flow: one run

A single analysis moves a deck through seven stages. The third column says
how often a stage runs, which is what a sweep shares and what it repeats.

| Stage | In, out | Runs |
|---|---|---|
| 1. Parse | Netlist text and model libraries in; a parsed netlist out: elements, models, parameters and analyses, with errors that name file, line and column | Once per job |
| 2. Expand | The parsed netlist in; a flat list of instances and nodes out, every parameter resolved to a value | Once per job |
| 3. Build | The flat circuit in; the unknowns out (node voltages and branch currents), the fixed sparsity pattern of the MNA matrix, and one precomputed slot per matrix entry that a stamp writes to | Once per job |
| 4. Analyse | The pattern in; its symbolic factorization out: ordering, fill and block triangular form | Once per pattern |
| 5. Evaluate | Instance parameters and the present solution in; currents, charges and their derivatives out, one block of same-model instances per call | Every Newton iteration, every time step or frequency, every variant |
| 6. Solve | The stamps in, written to their slots; the assembled matrix and right-hand side out, then numeric LU and a solution | Every Newton iteration, every time step or frequency, every variant |
| 7. Report | The solutions in; results per signal, per sweep point, time step or frequency out | At the end of the run |

Stage 3 is [`mna.md`](mna.md) (#14): node and branch numbering, the
compressed sparse column pattern, and one slot per matrix entry that a
stamp writes to. Stages 4 and 6 are the solver trait (#15): `analyze` runs
once per pattern, `factor` runs once per value set to choose the pivots,
`refactor` and `solve` run per iteration without allocating, and
`factor_batch`, `refactor_batch` and `solve_batch` do the same for many
matrices that share the pattern ([`solver.md`](solver.md)). The pattern is
shared by real values (DC, transient) and complex values (AC); the solver
is used at both, over the same symbolic analysis.
The loop that runs stages 5 and 6 for the DC operating point is
[`newton.md`](newton.md): one `Block` call per model group per iteration,
then the stamps, the solve and the convergence test, with gmin stepping and
source stepping as the aids that find an operating point the direct
iteration does not.

The same path, drawn:

```
netlist + model libraries
   |  parse            once per job
   v
parsed netlist
   |  expand           once per job
   v
flat circuit
   |  build            once per job
   v
unknowns + fixed MNA pattern
   |  analyze          once per pattern
   v
symbolic factorization
   |  evaluate, stamp, refactor, solve
   |  once per Newton iteration, per time step or frequency, per variant
   v
solutions
   |  report
   v
results  -->  compared with the oracle by capsaicin-diff
```

## Data-flow: a sweep

A corner or Monte Carlo sweep is one job. Stages 1 to 4 run once. The
variants differ in parameter values (a corner, a sample, a temperature, a
supply) and in what they carry through the run (time-step history, output),
and in nothing else: nothing is re-parsed between variants. The batch
dimension enters at stage 5. One device block evaluates the same model
across instances and variants, and `refactor_batch` and `solve_batch`
factor and solve a batch of matrices that share one pattern.

How a job describes its variants, how diverging time steps are handled and
what memory each variant costs are set out in `docs/sweeps.md` (#21).

## AC analysis

`capsaicin::ac` solves the complex system of `Assembly::stamp_ac` at every
frequency of a grid. A linear circuit needs no operating point first:
`AcAnalysis::new` analyses its pattern, and refuses a circuit with nonlinear
instances. One with them is swept around an operating point it has converged
to: `AcAnalysis::around` takes the `OperatingPoint`, which records whether its
solution converged at the options' gmin with unscaled sources
(`is_converged`) and refuses one that did not, evaluates every block once at
the solution voltages into the conductances `dI_i/dV_j` and capacitances
`dQ_i/dV_j` of its instances, and keeps them; each frequency then stamps
them as `G + jωC` beside the linear stamps, the way the Newton iteration
stamps `G`, in the row of the current or charge and the column of the
voltage. In both cases `solve_at` restamps and refactors without
allocating, and `sweep` returns the node voltages and branch currents by the
oracle's names (`v(node)`, `i(element)`). Nothing reads an `.ac` card into it
yet: a caller passes the assembled circuit and a `FrequencyGrid`.

The grids follow the pinned oracle, measured by running it:

| Card | Points |
|---|---|
| `dec n start stop` | `floor(n * log10(stop / start))` equal ratios that end on `stop` |
| `oct n start stop` | The ratio `r = 2^(1/n)`, while a point is at most `stop * (1 + 0.001 r)`: the last can lie below `stop` or slightly above it |
| `lin n start stop` | `n` equally spaced points from `start` to `stop`; `n = 2` gives `start` alone, as in the oracle |

A range too narrow for one step, or with `stop` equal to `start`, gives one
point. No points, a stop below the start, and a logarithmic grid from zero are
typed errors, where the oracle substitutes defaults with a warning.

The three AC decks of the corpus that the parser reads and a deck with
controlled sources, a coupling and two excitations at nonzero phase are
compared with the oracle through `capsaicin-diff`
(`capsaicin/tests/ac_oracle.rs`): `atol = 1e-15` with `rtol = 1e-10`, and
`1e-9` for `lc-ladder-ac`, at the same frequencies to `1e-12`. So are three
decks with nonlinear devices under `capsaicin/tests/ac_decks/`, built from
the test blocks and swept around their operating points: a forward-biased
diode with a series resistor and a capacitor, at a second bias and
temperature, and a two-port transconductance matched by behavioural sources
the oracle differentiates exactly. The diode decks carry `.options
reltol=1e-6`, and are held to `rtol = 1e-5`: at the oracle's default
`reltol` its operating point lies 3e-6 V off the root, which the exponential
turns into 1e-4 on the conductance. The transconductor deck is held to the
`1e-10` of the linear decks.

## Transient analysis

`capsaicin::transient::TransientAnalysis` borrows the same linear assembly
as AC. A caller supplies a `Tran` card, source waveforms and initial
conditions. The netlist-to-analysis adapter lives in the differential tests.
Only the tests read these cards from a deck.

Each run owns its integration history, step proposal and reusable sparse
solver workspace. `step` returns a borrowed point at zero and then at each
accepted time. `run` collects the remaining points. Both methods start with
backward Euler and restart at source corners. A caller can request a cut
without a restart. The equations, error control and comparisons with the
pinned oracle are in [`transient.md`](transient.md).

`TransientAnalysis::with_blocks` runs the same controller on a circuit
whose nonlinear instances are device blocks
([`newton.md`](newton.md)), placed as the operating point places them
(`src/transient/blocks.rs`): the run starts at the nonlinear operating
point, each trial time point is the Newton iteration over the linear part
with its companion models and the blocks at their expansion points, and a
point the iteration does not solve is a rejected step. Only an accepted
point advances a block's history. The streaming step allocates nothing
here as well
([`transient.md`](transient.md#circuits-with-device-blocks)).

`capsaicin::transient::ChargeHistory` is the device end of that path: it
takes a `Block` that carries a charge, a `Block` whose `evaluate_charge`
writes charges and capacitances beside the resistive current
([`newton.md`](newton.md)), over a prescribed voltage waveform and gives
the terminal current at each trial point from the charge and the accepted
history, by the same companion equations (`src/transient/charge.rs`;
[`transient.md`](transient.md#the-device-path)).

## Checking it against the oracle

Every analysis and every device model is differentially tested against
ngspice. The pinned oracle under `tools/oracle/` (#6) runs the same deck,
`capsaicin-diff` (#11) aligns the two results and reports the maximum error
per signal against committed tolerances, and the deck comes from the corpus
(#9). A disagreement is a bug here until shown otherwise.

## Related documents

- [`CONTRIBUTING.md`](../CONTRIBUTING.md): the licence boundary and the
  spec route.
- [`docs/specs/`](specs/README.md): behavioural specifications written under
  the spec route.
- [`mna.md`](mna.md): the MNA formulation, its sign conventions and the
  stamp table.
- [`transient.md`](transient.md) gives the trapezoidal and Gear-2
  coefficients, local error control, breakpoints and oracle tests (#435).
- [`newton.md`](newton.md): the Newton iteration of the DC operating point,
  its convergence criterion, device limiting, gmin stepping and source
  stepping, and how it is held to the oracle (#123).
- [`diode.md`](diode.md): the SPICE junction diode, its parameters, the
  rules probed on the oracle and where it leaves it (#585).
- [`netlist-subset.md`](netlist-subset.md): the SPICE subset the netlist
  parser reads, what was measured against the oracle, and where it differs
  (#13).
- [`benchmarks.md`](benchmarks.md): the rules every published performance
  number follows.
- [`monte-carlo.md`](monte-carlo.md): how the open PDKs express Monte Carlo
  variation, the counter-based sampling behind it and its acceptance test.
- [`sources.md`](sources.md): the register of external sources.
- [`bjt.md`](bjt.md): the Gummel-Poon bipolar transistor, what it refuses and where it differs from the oracle.
- [`bsim4.md`](bsim4.md): which BSIM4 the sky130 and gf180mcu cards declare,
  the selectors they set, and what the oracle does with them.
- [`sweeps.md`](sweeps.md): the sweep job model, and what the runs of one
  sweep share (#21).
- [`profile.md`](profile.md): how the phase-timing harness splits a deck's
  wall time, how the split was checked, where it stops being reliable (#10),
  and the measured profile of the oracle over the deck corpus, by size class,
  with its raw outputs under `profile/` (#110).
- [`roadmap-review.md`](roadmap-review.md): the milestones and epics read
  against the measured profile: the order it keeps, the measured target it
  sets each epic, and what the single-run target asks (#111).
- [`models.md`](models.md): the single-device reference tables, how the
  oracle harness produces them, and the metric and tolerances a device
  model must meet (#19).
- [`verilog-a.md`](verilog-a.md): the Verilog-A route study, with the
  measurement behind its recommendation (#27).
- [`modelcard.md`](modelcard.md): how the PDK library reader resolves an
  instance to its bin and parameter set, and how it was checked against the
  oracle (#18).
- [`osdi.md`](osdi.md): the licence status of the OSDI interface and the
  routes for declaring it, for the maintainers to decide on.
- [`pdk-models.md`](pdk-models.md): the fact table of device models the
  open PDKs need, how each ships, the licence of its source and the
  Verilog-A features it uses (#24).
- [`licence-gate.md`](licence-gate.md): the CI checks behind the licence
  boundary, and how to add a dependency.
- [`solver.md`](solver.md): the sparse LU comparison and the solver trait
  (#15).
