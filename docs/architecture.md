# Architecture

**Status: nothing runs yet.** The `capsaicin` library crate holds one
stage of the engine, the assembly of a linear circuit's system
([`mna.md`](mna.md)); nothing parses a deck or solves the system. This
document describes the layout that exists, the crate layout the filed
issues build towards, and the data-flow from netlist to results that the
engine is designed around. A stage is _planned_ until the issue that builds
it has landed; this file is updated as each one does.

## Crate layout

What exists:

| Path | Contents |
|---|---|
| `Cargo.toml` | The workspace, with one member: `capsaicin`. |
| `capsaicin/` | The `capsaicin` library crate: the flattened circuit, the numbered unknowns, the fixed MNA pattern and the element stamps (`src/mna/`, [`mna.md`](mna.md)), and the Verilog-A route study's measurement harness (`src/study/`). |
| `docs/` | This document, `benchmarks.md`, `mna.md`, `sources.md`, `bsim4.md` and the specifications under `specs/`. |

Planned, in the order the issues build them. Where an issue does not name
a crate, the stage is listed under `capsaicin` as its default home.

| Crate or directory | Holds | Issues |
|---|---|---|
| `capsaicin-netlist` | Lexer and parser for the SPICE subset; `.model` cards, binned model families and `.lib` sections | #13, #18 |
| `capsaicin` | The solver trait and its batched entry points; DC, AC and transient analyses; BSIM4 in struct-of-arrays form; the sweep engine. The flattened circuit and MNA assembly with a fixed pattern have landed (#14) | #12, #15, #16, #20 |
| `capsaicin-diff` | Raw-file reader and waveform comparator, with the CLI that gates every analysis | #11 |
| `device-oracle` | Single-device oracle harness: reference tables of currents, conductances and capacitances from the pinned ngspice, and the comparison metric a model must meet | #19 |
| `tools/oracle/` | The pinned ngspice oracle: the pin, and the script that provides it and prints what it resolved | #6 |
| `capsaicin-corpus` | The corpus tool: validates the manifest, materializes the PDK sources at their pins and verifies them, runs decks under the oracle, recounts their devices and nodes | #9 |
| `corpus/` | `manifest.toml` and the self-authored decks. The PDK model libraries are materialized outside the tree | #9 |
| undecided | Compiled Verilog-A models, by the route the study selects | #24, #27 |

The phase-timing harness (#10) and the single-device oracle harness (#19)
are tools whose home is fixed when they land.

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
once per pattern, `refactor` and `solve` run per iteration, and
`refactor_batch` and `solve_batch` do the same for many matrices that share
the pattern. Real values (DC, transient) and complex values (AC) share the
pattern.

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
- [`benchmarks.md`](benchmarks.md): the rules every published performance
  number follows.
- [`sources.md`](sources.md): the register of external sources.
- Planned: `sweeps.md` (#21), `solver.md` (#15), `profile.md` (#10) and
  `models.md` (#19).
