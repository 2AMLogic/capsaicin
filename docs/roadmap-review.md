# Roadmap review: the milestones against the measured profile

Phase 2 of epic #8 asked, in
[#111](https://github.com/2AMLogic/capsaicin/issues/111), whether the
profile published in [`profile.md`](profile.md) moves any of the later
epics. This is the review: the milestones of `README.md` and the epics
they map to, as they stood on `main` at `85908ec` on 2026-12-16, read
against the tables of [`profile.md`](profile.md) § "The corpus profile"
in that commit.

The review adds no measurement. Every number below is a cell of a table
in `profile.md`, or arithmetic on such cells where the text says so, and
all of them carry the [provenance](#provenance) at the end.

Rows are named by their first cell. **Classes** is the pair of tables
under *Size classes* in § "Where the time goes" of `profile.md` (*all
phases*, or *inside the analysis*), **PDKs** the pair under *Process
design kits*, **deck** the table *Every deck*, and **check 5** and
**check 6** the tables under § "How the estimates were checked".

## Verdict

**No epic moves.** The profile supports the order of milestones 2 to 5,
the linear core (#12), BSIM4 (#16), the sweep engine (#20) and the
Verilog-A models (#24), and leaves the GPU backend last. What it changes
is what each is measured against, and it settles the half of the GPU
backend's condition that milestone 1 was to answer.

| Milestone | Epic | Verdict | Rows | What the rows say |
|---|---|---|---|---|
| 2 | Linear core (#12) | stays second | classes, all phases: `medium`, `large` | The matrix is 5.3% of the wall in `medium` and 26.4% in `large`; device evaluation 77.7% and 61.0%. |
| 3 | BSIM4 (#16) | stays third | PDKs, inside the analysis: `gf180mcu`, `sky130`; check 5 | `load` is 91.4% and 79.3% of the analysis; BSIM4 costs 697 to 890 ns per device and iteration. |
| 4 | Sweep engine (#20) | stays fourth | classes, all phases: `micro`, `small`, `medium` | `parse` is 99.4% and 98.1% of the wall of the two small classes; device evaluation is 77.7% of `medium`, the matrix 5.3%. |
| 5 | Verilog-A models (#24) | stays fifth | PDKs: `sg13g2` | Nine decks, 0.0597 s in all and 0.0117 s of analysis; no corpus deck runs a Verilog-A model. |
| 6 | GPU backend (studied in #20, phase 2) | stays last | classes, all phases: `medium`, `large`; deck: the two 201-stage BSIM4 rings | Factor and solve are 5.3% to 26.4% of a run, and 2.3% and 8.8% on the two rings. Milestone 1's measurement does not justify the backend alone. |

## Why each stays where it is

### The linear core (#12)

**Second, because every share is a share of a run.** No later epic has a
number of its own until a deck runs end to end here, which is this
epic's deliverable. The rows that concern its two open choices:

- **The sparse LU (#15) is a measured choice on the two `large` decks.**
  The matrix (`factor`, `solve`, `reorder`) is 5.3% of the wall in
  `medium` and 26.4% in `large`, and its share follows the structure and
  the solver rather than the size. In the deck table the banded
  `generic-rc-ladder-1000-tran-long`, on the oracle's default SPARSE
  1.3, spends 19.9 s of 88.0 s in factor and 17.4 s in solve (42.4%), and
  `generic-ring-osc-1001-tran-long`, which selects KLU, 10.4 s and
  6.45 s of 117 s (14.4%). Check 6's probe of that ring without
  `.options klu` reports 128.6 s of 138.3 s in factorization, a
  single-session figure that `profile.md` says is not re-derivable from
  the committed files. On the PDK transient decks the matrix is 2.3%
  (`gf180mcu-ring-osc-201-tran`) to 8.8% (`sky130-ring-osc-201-tran`) of
  the wall. So the comparison that decides #15 shows a difference on
  those two decks, and a slow solver is paid for at a thousand
  equations.
- **Transient is where the analysis time is.** The classes sum to
  0.109 s (`micro`), 0.149 s (`small`), 79.8 s (`medium`) and 206 s
  (`large`) of analysis (classes, inside the analysis), and in the deck
  table every `medium` and `large` deck but `generic-lc-ladder-ac` is a
  transient. Phase 2's order, operating point then transient then AC,
  stands.

### BSIM4 (#16)

**Third and ahead of the sweep engine, because device evaluation is the
run wherever a transient dominates.** In `medium` it is 77.7% of the
wall (classes, all phases: `load` 74.5, `truncation` 3.3) and 89.4% of
the analysis (`load` 85.6, `truncation` 3.8); inside the two PDKs'
analyses `load` is 91.4% (`gf180mcu`) and 79.3% (`sky130`). The cost
follows the model: 697 to 890 ns per BSIM4 device and iteration against
49 to 58 ns for a level-1 MOSFET (check 5). Two consequences for
phase 2:

- The block evaluator (#122) has the largest ceiling in the roadmap,
  and the ceiling is `load` and `truncation` together, 77.7% and not
  74.5%: the truncation timer is device evaluation that the step control
  asks for.
- `profile.md` cannot split `load` into model evaluation and matrix
  stamping. That the cost per device and iteration follows the model over
  two orders of magnitude (check 5) is its evidence that `load` is
  evaluation and not a fixed cost of stamping; how the 697 ns of a BSIM4
  iteration splits between the two is not known.

### The sweep engine (#20)

**Fourth, after BSIM4: the profile confirms the premise and splits the
payoff in two.**

- **Shared parse.** `parse` is 99.4% of `micro` and 98.1% of `small`
  (classes, all phases): for a small circuit on a PDK the run is the
  library. This half needs no batched evaluation, but it cannot run a
  PDK deck without a device model: a mismatch sample is a per-instance
  perturbation of BSIM4 model parameters
  ([`monte-carlo.md`](monte-carlo.md)), and both benchmark circuits of
  [`benchmarks.md`](benchmarks.md) are sky130 BSIM4. The `generic` micro
  decks read no library, and there the oracle's 2.1 to 2.8 ms of
  start-up is the cost. The gate of phase 2 on #16 stands.
- **Batched variants.** Where a transient dominates, a variant's time is
  device evaluation: 77.7% of `medium`, with the matrix at 5.3%. The
  epic's criterion is stated against one process per sample, and on a
  small PDK circuit that arrangement's time is a library read per
  sample: the nine sky130 micro decks of the deck table spend 4.63 to
  4.85 s of their 4.64 to 4.85 s in `parse`. A shared parse takes that
  away whatever the engine's devices cost, so the criterion does not
  measure the batched half. A deck whose variant time is analysis does,
  and the deck table supplies candidates:
  `gf180mcu-ring-osc-201-tran` spends 0.111 s of 45.1 s in `parse` and
  `gf180mcu-ring-osc-31-tran` 0.0331 s of 0.339 s.
  [`benchmarks.md`](benchmarks.md) asks for such a circuit and expects
  it to need thousands of devices; on gf180mcu, whose library is cheap,
  a few hundred do.

### The Verilog-A models (#24)

**Fifth: the profile cannot weigh them.** The `sg13g2` row is nine decks
of 4 to 10 ms, 0.0597 s in all, of which `parse` is 41.5% and start-up
38.1% (PDKs, all phases), with 0.0117 s of analysis (PDKs, inside the
analysis). Their HBTs run on the oracle's built-in VBIC, at 236 to
285 ns per device and iteration (check 5). SG13G2's PSP is Verilog-A
compiled to OSDI, which the pinned oracle does not load, and the corpus
has no ASAP7 deck, so neither model the epic has to compile has been
profiled. No row moves it up or down; its position rests on the route
decision phase 2 waits for ([`verilog-a.md`](verilog-a.md)).

### The GPU backend

**Last, on a narrower condition.** The README makes it conditional on
the measurements of milestones 1 and 4. Milestone 1's is this profile:
factor and solve are 5.3% of the wall in `medium` and 26.4% in `large`,
against device evaluation's 77.7% and 61.0% (classes, all phases), and
2.3% and 8.8% on the two 201-stage BSIM4 rings (deck). A backend that
carried only the solve would touch about a twentieth of a
transient-dominated run in the oracle's own time. Milestone 1's
measurement therefore does not justify a solve-only backend by itself.
The decision rests on the sweep benchmark of milestone 4, and what that
has to show is time in the whole batched work of a sweep, device
evaluation as much as the solve: where [`verilog-a.md`](verilog-a.md)
already puts a GPU, behind the batched device interface, beside the
solver seam [`sweeps.md`](sweeps.md) keeps. capsaicin's own solve share
will exceed the oracle's, because parse and device evaluation are the
shares the engine sets out to shrink; only the engine's profile can say
by how much.

## What the single-run target asks

The roadmap ([#28](https://github.com/2AMLogic/capsaicin/issues/28))
sets "at least 2x faster on a single run" and leaves it to the published
profile to decide whether the target stands. The profile cannot decide
that, since no capsaicin-against-reference time has been published
([`benchmarks.md`](benchmarks.md), Results), but it says what the target
asks for. In each class row, take the group of phases the engine sets
out to shorten and hold every other phase at the oracle's time: a run
half as long then needs that group `D / (D − 50)` times faster, where
`D` is the group's share in the row. This is arithmetic on the cited
cells, not a measurement.

| Class (classes, all phases) | The run is | `D` | Needed on that group | Held at the oracle's time |
|---|---|---|---|---|
| `micro`, 38 decks | the library | `parse` 99.4 | 2.0x | 0.6% |
| `small`, 9 decks | the library | `parse` 98.1 | 2.0x | 1.9% |
| `medium`, 7 decks | device evaluation | 77.7 | 2.8x | `parse` 12.9, matrix 5.3, remainder 3.9, the rest 0.1 |
| `large`, 2 decks | device evaluation | 61.0 | 5.5x | matrix 26.4, remainder 12.8 |

From the unrounded values in `profile/corpus/summary.json` the fourth
column reads 2.01x, 2.04x, 2.80x and 5.55x.

- **On 47 of the 56 decks the target is a library-reading target.** By
  time the `micro` row is the nine sky130 micro decks (42.7 s of its
  43.1 s, deck table summed) and the `small` row the two sky130 small
  decks (9.52 s of 9.68 s). The engine's library reader has a timing of
  its own with no reference beside it, because no reference time covered
  the same work ([`modelcard.md`](modelcard.md), "Time to read a
  library"). The profile supplies the oracle's side of a whole run, so
  the comparison to publish under the protocol is one run of a sky130
  micro deck, process start to exit, on both sides.
- **Where a transient dominates, the target asks 2.8x of device
  evaluation alone**, and less of it when the parse, the matrix or the
  remainder shorten as well.
- **At a thousand equations the target asks for more than the devices.**
  With device evaluation 2.8x faster, the `large` row is still only 1.6x
  shorter. With the remainder at the oracle's time it takes device
  evaluation and the matrix both 2.3x faster, or device evaluation alone
  5.5x; and the row is two `generic` decks, a level-1 MOSFET ring and an
  RC ladder, whose remainder, an eighth of the row, no sample attributes
  (check 6).

So the target stands as a target: the profile rules it out nowhere and
promises it nowhere. Two benchmarks decide it, a small sky130 deck by its
library reading and a BSIM4 ring by its batched device evaluation, and
neither can run before the engine has the core and a device model, in
the order the README has.

## What the profile could not decide

- **Scale.** The corpus has two decks above 500 devices and nothing
  between 403 and 2001; the "large post-layout netlists" of the README
  are unmeasured.
- **Inside `load` and the remainder.** Model evaluation and stamping
  share one timer, and the remainder of the large ring, 21.6 s of 117 s
  at 180 µs per accepted point, is on-CPU time that no sample attributes
  (check 6). Nothing here orders work inside those phases; the engine's
  own profile will have to.
- **A Verilog-A model.** No corpus deck runs one, so #24 is unweighed.
- **More than one thread or one oracle build.** The pinned oracle is
  built without OpenMP and every run had one thread; the timers are wall
  clock on a shared host, whose absolute times moved while the shares
  did not.

## Provenance

Every number above is quoted from, or computed by the arithmetic stated
beside it from, a table of [`profile.md`](profile.md) § "The corpus
profile", which carries the eight fields of
[`benchmarks.md`](benchmarks.md):

- **Circuit**: the 56 decks of `corpus/manifest.toml`, 22 `generic`,
  13 `sky130`, 12 `gf180mcu` and 9 `sg13g2`, each named with its devices
  and equations in the deck table.
- **Hardware**: Intel Xeon Platinum 8488C, 8 physical cores and 16
  logical CPUs, 61.8 GiB of memory, Linux 7.0.0-1018-aws; no clock or
  governor setting fixed; a shared host.
- **Threads**: one, in all 280 runs.
- **Reference version**: ngspice 47 (banner `ngspice-47`, created
  2026-12-15), built by `tools/oracle/ngspice` from the pin with
  `--disable-openmp`; every deck on its default SPARSE 1.3 solver but
  `generic-ring-osc-1001-tran-long`, on KLU.
- **Command**, from a clean checkout: `cargo run -p capsaicin-corpus --
  fetch` once, then `cargo run --release -p capsaicin-profile -- corpus
  --runs 5 --output docs/profile/corpus`. The tables are printed again,
  with no oracle, by `cargo run --release -p capsaicin-profile --
  summarize docs/profile/corpus`.
- **Timed region**: spawning the oracle binary to reaping it; start-up,
  library parse and output inside.
- **Repetitions**: five runs per deck; a deck's phases are the medians
  of its runs, and a class or PDK row adds its decks' medians.
- **Date**: 2026-12-15, 21:53 to 22:28 UTC.

[`modelcard.md`](modelcard.md) and [`benchmarks.md`](benchmarks.md) are
referred to, not quoted; their timings carry their own records.
