# Sweeps: the job model

*Design note, 2026-12-15. Phase 1 of epic #20; the build issues implement
it. A decision is changed by editing this note before the build issue that
depends on it starts.*

A corner sweep and a Monte Carlo are the same job: one deck run under N sets
of values. This note defines what a job is, what its N runs share, where the
batch dimension runs through device evaluation and the linear solver, how
threads are used, what happens when runs need different time steps, and what
each run costs in memory. It settles the step-divergence question the epic
raised and names the interfaces the linear core (#12) and BSIM4 (#16) epics
must expose. It has no code and no measurements. Where a choice belongs to a
measurement, the note gives a default, what to measure and when to change.

Related notes: sampling in `docs/monte-carlo.md` (#22), the benchmark in
`docs/benchmarks.md` (#23), the solver in `docs/solver.md` (#15).

## Decisions

1. A **job** is one deck plus a sweep description. Its **variants** are the
   Cartesian product of the description's axes. A Monte Carlo sample is one
   variant.
2. Every variant is the same circuit with different numbers. Parse,
   flattening, the matrix pattern and the symbolic phase are computed once
   per job. Parameters, matrix values, factors, solution, device state and
   time-step history exist per variant.
3. The batch dimension is the variant. A **block** is W variants evaluated
   together, one per SIMD lane, and lanes never affect one another.
4. Threads pull blocks from a queue of ready variants. A variant's result
   depends only on the shared state and its own inputs and history, so
   outputs are identical for any thread count, block width or chunk size.
5. **Variants keep independent time steps.** Blocks are formed from
   whichever variants are ready, whatever their times, and disbanded after
   every trial step. No variant's step depends on another.
6. Memory is budgeted. The engine computes a variant's bytes before the run
   and processes variants in chunks that fit.

## 1. Terms

- **Deck**: the netlist and everything it includes. A valid ngspice deck.
- **Variant**: one run of the deck under one set of values.
- **Job**: a deck, a sweep description and the variants they define.
- **Binding**: a variant's inputs: axis values, sampled parameters, the
  circuit temperature and the library sections in force.
- **Shared state**: computed once per job, read-only during the run.
- **Variant state**: everything that differs between variants or changes
  while a variant runs.
- **Block, lane, W**: W variants processed together; a lane is one of them.
- **Pattern, values, symbolic phase, factors**: the linear core's terms. The
  pattern is the list of matrix entries; values are their numbers; the
  symbolic phase is the ordering and fill found from the pattern alone; the
  factors are one variant's LU.
- **Unit**: the work a block performs between two visits to the queue.
- **Standalone**: a job with one variant. Every variant must produce what a
  standalone run produces.

## 2. Describing a job

### 2.1 Axes

A sweep description is a list of axes. Each axis binds one kind of input:

| Axis | Values | Binds |
|---|---|---|
| Corner | the named sections of one `.lib` file | which section of that library is in force |
| Temperature | a list of temperatures | the circuit temperature (`.temp`) |
| Parameter | a list, `start stop step`, or `dec`/`oct` points | one named parameter |
| Monte Carlo | `count`, `seed`, which variation applies | the sampled parameters of sample k |

A corner is a tuple with one entry per corner axis. Parameter axes cover
supply and load grids: the deck writes `{vdd}` where the supply value goes
and the axis binds `vdd`. The first build binds `.param` names only; a
device or source quantity is swept by writing it as a parameter.

The variants are the Cartesian product of the axes in the order written,
with the Monte Carlo axis treated as last. With axis lengths L1 … Lk, the
coordinates of variant i are the mixed-radix digits of i, so sample k at
corner c is variant c · count + k, where c enumerates the other axes,
however the job is chunked or scheduled. The engine reports N before the
run and refuses it above a limit.

A value's precedence, weakest first: the deck's own, then the corner's
section, then the axis value. Monte Carlo draws are centered on what the
corner and the axes leave in force; #22 defines that. Every variant runs
the deck's analyses (`.op`, `.dc`, `.ac`, `.tran`).

### 2.2 Form

Recommended: a separate job file of dot-cards, read by the deck parser's
lexer so that errors carry file, line and column as deck errors do. The
exact grammar belongs to the build issue.

```
* corners.sweep
.sweep lib=sky130.lib.spice:tt,ss,ff,sf,fs
.sweep temp=-40,27,125
.sweep param=vdd 0.9 1.1 0.1
.sweep monte_carlo count=1000 seed=1 variation=all
```

The description is not written into the deck because the deck has to stay a
valid ngspice deck for the oracle. The reference runner derives one deck per
variant from the deck, the job file and the variant id by setting the
temperature, the `.lib` section and the parameters (#23).

## 3. Shared and per-variant state

### 3.1 What makes the structure shared

A matrix entry exists because elements share unknowns. Corner sections,
temperature and parameter values change the numbers in the entries, not
which entries exist, so flattening, the pattern and the symbolic phase are
the same for every variant. Three cases reach the edge of that argument:

- A swept width or length can move an instance into another bin, so it
  takes another model card. The card changes; the instance and its entries
  do not.
- An element whose existence depended on a swept quantity would change the
  pattern. The parser subset (#13) has no such construct, so a job cannot
  produce one.
- Two sections that set different model selectors would need different
  evaluation code in one block. The PDK corners change parameter values, not
  selectors. If a library breaks this, its devices also group by selector
  (§4.1); the pattern still holds.

### 3.2 The table

| State | Built in | Owner | Changes per |
|---|---|---|---|
| Parse trees of the deck and of every library section any corner selects | setup | shared | nothing |
| Parameter expressions as trees over named inputs | setup | shared | nothing |
| Flattened circuit: instances, unknown numbering, stamp slots | setup | shared | nothing |
| Pattern and symbolic phase | setup | shared | nothing |
| Analyses, save list, variant table | setup | shared | nothing |
| Bindings: axis values and sampled parameters | binding | variant | variant |
| Resolved model cards, and which card each instance uses | binding | variant | variant |
| Matrix values and right-hand side | run | variant | iteration |
| LU factors | run | variant | iteration |
| Solution, Newton update, convergence scratch | run | variant | iteration |
| Device state: charges, currents, previous terminal voltages, limiting | run | variant | iteration |
| Time, step size, integrator history, error estimate, breakpoints | run | variant | step |
| Saved waveforms and measurements | run | variant | step |
| Block scratch: transposed solution, parameters, device outputs | run | worker | unit |

### 3.3 Bindings

Every quantity the deck parameterizes is an expression tree over named
inputs. A tree that reaches no varying input is evaluated once at setup.
The others are evaluated per variant in topological order. A binding is a
pure function of the shared trees and the variant's inputs.

Resolved values are stored at two levels, because a full parameter set per
instance per variant would not fit (§7):

- **Cards**: one row of model parameters per variant and model card. Twenty
  cards with 250 parameters each are 5,000 doubles per variant.
- **Instances**: the few values that differ between instances of a card
  (geometry, multiplier, and mismatch parameters under Monte Carlo) and the
  index of the instance's card.

Which card an instance uses is a shared table, except where a swept
quantity reaches a bin boundary; the engine builds that table per variant.

## 4. The batch dimension

### 4.1 Items and blocks

An **item** is one instance under one variant. A block evaluates W items in
one call, one per lane. The evaluator is not told what an item is: in a
standalone run the items are W instances of one variant; in a job they are
one instance under W variants. The sweep uses the second as its default,
because the items then share geometry and selectors and differ only in
numbers, and because a circuit with one transistor still fills every lane.

A block's items come from one **model group**: same model, same selector
values. Items with different selectors take different paths through the
model and are not evaluated together.

### 4.2 One Newton iteration of a block

1. Transpose the block's W solution vectors into `[unknown][lane]` order.
2. For each model group, in card order, transpose the card and instance
   parameters to `[field][lane]`. This happens once per unit; the parameters
   do not change between a step's iterations.
3. Evaluate the groups. An instance reads its terminal voltages,
   parameters and state as contiguous lanes and writes currents, charges and
   conductances to block scratch. The evaluator never writes the matrix.
4. Assemble each variant from the scratch in instance order, with the linear
   elements and sources at that variant's time step.
5. `refactor_batch`, then `solve_batch`, over the block's variants.
6. Update each variant's solution and test its convergence.

### 4.3 Layout

Variant state lives in **home storage**, contiguous per variant:
`[variant][entry]`. A block owns only scratch, allocated once per worker.
A block is a list of W variant ids; forming or disbanding one moves no
variant state.

The evaluator's contract is contiguous lanes because every SIMD target can
load them, and a gather instruction is not available on every target. The
per-variant assembly then reads each device output once, in a fixed order,
which is also what makes its sums reproducible (§5).

A unit may keep a variant's trial state in block-local layout until it
commits, so what is transposed on every iteration is the solution alone,
n · W doubles.

### 4.4 Tails and status

The last block of a chunk holds r < W items. The engine copies its first
item into the spare lanes, so that every lane computes finite numbers, and
discards their outputs. The real lanes must produce the same numbers as in
a full block; that is the width invariance the model owes (§9).

Each item returns its own flags (limiting applied, non-finite result). A bad
sample is reported against its variant and reaches no other.

### 4.5 The solver's batch entry points

The sweep calls `analyze` once per job, and `refactor_batch` and
`solve_batch` once per Newton iteration on the block's variants. The batch
is the block: W value sets sharing one symbolic phase, each factored alone,
with no arithmetic between them. Solver parallelism is therefore across
variants (§5). An AC point is the assembly and the two solver calls with
complex values on the same pattern, batching the block's variants at every
frequency. The points of a `.dc` sweep enter the queue as operating-point
units like any other (§5).

## 5. Threading model

- **Setup** is single-threaded: parse, flatten, pattern, symbolic phase,
  variant table, memory plan. It is paid once per job, and its time is
  reported on its own because the benchmark times it (#23).
- **Binding** is parallel over variants; it is independent and pure.
- **Run**: a pool of T workers and a queue of ready variants. A variant is
  ready when it needs its next **unit**:
  - an operating-point iterate (`.op`, a point of `.dc`, the operating point
    before `.ac` or `.tran`), including gmin and source stepping;
  - a trial step in transient, with its own Newton loop;
  - an AC point at one frequency.

  A worker takes up to W ready variants of one unit kind, forms a block,
  runs the unit, and returns each lane to the queue with its new status, or
  removes it as finished or failed.
- **Ownership**: a variant is in at most one block. Shared state is
  immutable and scratch is per worker, so the queue is the only lock on the
  run path.
- **Solver**: the owning worker factors and solves the block's variants one
  after another. Parallelism inside a batch is a measured refinement (§10),
  not part of the first build.

A failed variant keeps its status and leaves the queue. The job completes
the others, reports failures by variant id and exits non-zero if there were
any, as N separate processes would.

A variant's result is independent of T, W and the chunk size because:

1. Its numbers come only from the shared state and its own inputs and
   history. No reduction crosses lanes, and no horizontal SIMD result feeds
   a lane's arithmetic; one may feed control flow, such as "every lane
   converged".
2. Within a variant, sums are formed in a fixed order whatever the thread:
   stamps in instance order, and the single-variant LU.
3. The pivot policy never reads the batch. No threshold is chosen from how
   other variants factored.
4. One implementation of each transcendental function serves every width,
   the scalar fallback included.
5. Nothing on the run path reads the clock to decide a number. A timeout
   may change grouping, and grouping changes no number.
6. A sample is a function of seed, k and parameter (#22), not of thread or
   queue order.

Identical here means on one binary and one host; across hosts the oracle
tolerances apply. Outputs are written by variant id, never in completion
order.

## 6. Diverging time steps

### 6.1 The problem

In transient analysis a variant chooses its step from its own local
truncation error and needs its own number of Newton iterations. Corners
differ in speed, and a few Monte Carlo samples are slow outliers. One step
for the whole job would make every variant pay the largest step count, and
a variant's waveform would depend on which variants shared its job.

### 6.2 Policies

| Policy | Step size | Work | Result depends on the job |
|---|---|---|---|
| A. Job in lockstep | one grid: the smallest step any variant asks for | N × the largest step count | yes |
| B. Independent steps; blocks from the ready queue | each variant its own | the sum of the variants' step counts, plus masked lanes (§6.4) | no |
| C. Groups in lockstep that split when they disagree | one per group | between A and B | yes, after the first split |

### 6.3 Decision: B

A block does not need its variants to agree on the time or the step. Every
lane carries its own time, step and integrator coefficients, so a trial
step of a block is W independent trial steps that share the evaluator and
the solver call. The queue therefore groups variants by readiness alone,
and a block is disbanded when its unit ends, because its lanes then decide
separately:

- **Accepted**: commit the point, choose the next step, requeue.
- **Rejected** (error too large) keeps the last committed point and
  requeues the variant with a shorter step. [Linear transient
  analysis](transient.md) scales it by the estimated error and order,
  with the retry factor bounded between 0.25 and 0.9.
- **Finished** (stop time reached) or **failed** (step below the floor,
  iteration limit): leave the queue with that status.

Breakpoints and time-step state (method history, error estimate,
consecutive rejections) are per variant, because a source's edge times can
depend on a swept parameter. Rollback copies nothing: the committed history
stays in home storage until a step is accepted, and the trial point lives in
block scratch until then.

What follows:

- A job outputs N waveforms on N time grids, which is also what N runs of
  the oracle produce. Comparing variants at one time is post-processing
  that interpolates each variant on its own grid.
- Rerunning one sample alone reproduces its result exactly, which is what
  debugging a failing sample needs.
- Only the Newton loop inside a trial step runs in lockstep (§6.4).

### 6.4 Iteration divergence inside a unit

Lanes iterate until all have converged. A converged lane is masked and its
state frozen, so its result is what it would be alone; the cost is the
block's largest iteration count. The engine counts **lane-iterations** and
**masked lane-iterations** and reports both.

Operating-point units are single iterations, so a variant that needs many
gmin or source steps regroups with other unconverged variants after each
one. A trial step keeps its loop whole: a step is a few iterations, and the
block's parameter scratch is built once per step. If masked lane-iterations
exceed a tenth of the total on the benchmark circuits, the step's loop is
split the same way (§10).

## 7. Memory per variant

With n unknowns, nnz matrix entries, m transistor instances and
f = nnz(L) + nnz(U) factor entries:

```
M_v = 8 · [ nnz + f              matrix values and factors
          + c_n · n              solution, update, rhs, convergence scratch
          + c_h · n              integrator history
          + s_dev · m            device state, model-declared
          + V                    bindings
          + cards · P            resolved model cards
          + n_saved · (P_t + 1)  saved waveforms
        ] bytes
```

f is known from the symbolic phase before anything runs. s_dev is declared
by the model, and grows if the model caches its bias-independent setup per
instance; the first build does not (§10). V is the number of varying
expressions and sampled parameters: a few hundred for process-only Monte
Carlo, and about the mismatch parameters per instance times m with
mismatch.

Illustrative arithmetic on assumed sizes, not a measurement: n = 10,000,
m = 5,000, nnz = 50,000, f = 300,000, s_dev = 40, c_n = 6, c_h = 4, V = 200,
cards · P = 5,000, 20 saved signals at 10,000 points.

| Part | Doubles |
|---|---|
| Factors | 300,000 |
| Device state | 200,000 |
| Saved waveforms | 200,020 |
| Vectors and history | 100,000 |
| Matrix values | 50,000 |
| Cards and bindings | 5,200 |
| M_v | 855,220 (6.8 MB) |

A thousand variants take 6.8 GB. Saving every unknown instead of 20 signals
would add 100,000,000 doubles (800 MB) per variant. Therefore:

- A variant saves only what the deck asks for. A Monte Carlo measurement
  (a delay, a peak) is reduced while the variant runs and stored as a few
  numbers.
- The engine computes M_v after the symbolic phase. The output term uses the
  save list and a hard cap on points per variant; a variant that would
  exceed the cap fails with an error, never a silent truncation.
- **Chunks.** When N · M_v exceeds the memory budget (a job option; the
  default is a share of physical memory), the engine runs the variants in
  chunks of C = floor((budget − shared − T · scratch) / M_v), rounded down
  to a multiple of W. A chunk changes when a variant runs, not its result,
  and its bindings are built when it starts.
- Scratch is per worker and bounded by the circuit: the transposed
  solution, the device outputs and, for one unit, the trial device state,
  n · W + m · W · (q + s_dev) doubles for q outputs per instance.

Complex factors take twice the bytes of real ones, so the plan sizes a
variant for the largest analysis in the deck.

## 8. How the build proves it

Tests that land with the engine, one per invariant:

1. **Standalone equivalence.** For every job in the test corpus, the job's
   N raw files are byte-identical to those of N standalone runs.
2. **Scheduling invariance.** The same job at (W, T, C) = (1, 1, N),
   (W_max, 1, N), (W_max, T_max, N) and (W_max, T_max, a small C), with
   W_max the widest block the host supports, gives byte-identical files.
3. **Oracle agreement.** Each variant agrees with ngspice on its derived
   deck within the committed tolerances, by `capsaicin-diff` (#11). A Monte
   Carlo agrees as a distribution (#22).
4. **Memory.** Measured peak growth per variant matches M_v, on one circuit
   per analysis.
5. **Accounting.** The job report states lane-iterations and masked
   lane-iterations, setup, binding and run times, and bytes per variant.
   These are what the protocol times (#23) and what §6.4 and §10 read.

## 9. Interfaces the other epics expose

Shapes, not signatures; the build issues own the final form.

### 9.1 Linear core (#12)

| Interface | Built in | What the sweep needs |
|---|---|---|
| Library with addressable sections | #13 | Each `.lib` file is parsed once and every section is kept under its name, so a corner is a selection and never a re-parse. |
| Parameter expressions as data | #13 | Every quantity a sweep can vary stays a tree over named inputs until a binding supplies them, and each tree's dependencies can be listed. |
| Pattern apart from values | #14 | Unknown count, nnz and stamp slots as one immutable value, the same for every variant; numeric values allocated from it by the caller, contiguous per variant, real or complex, with no allocation on a re-stamp. |
| Fixed stamp order | #14 | A slot's contributions are added in instance order on any thread. |
| Batch entry points | #15 | `analyze` once per job and shareable across threads; `refactor_batch` and `solve_batch` over caller-owned per-variant storage, a status per variant, no allocation, real and complex. |
| Batch independence | #15 | A variant's factors are the same whatever batch it sits in and whatever thread factors it, and equal those of the single-variant `refactor` and `solve`. |
| Factor size | #15 | nnz(L) + nnz(U) from the symbolic phase, for the memory plan. |

### 9.2 BSIM4 (#16)

| Interface | Built in | What the sweep needs |
|---|---|---|
| Card resolution as a pure function | #18 | The resolved parameters of a card from the corner selection and the temperature, laid out per variant as `[card][parameter]`; the bin chosen for an instance returned separately, so a swept width can change an instance's card without touching the pattern. |
| Block evaluator over items | #16, phase 2 | W independent items per call; inputs and outputs contiguous as `[field][lane]`; a masked tail; no allocation; no state outside its arguments, so any thread may call it with any corner. |
| Lane, width and path invariance | #16, phase 2 | An item's numbers do not depend on its lane, on W, or on the scalar fallback, which owes the single implementation of every transcendental function. |
| Declared state | #16, phase 2 | The per-item state length, read by the memory plan, with the trial state separate from the committed state so that a rejected step discards it. |
| Per-item status | #16, phase 2 | Flags per item (limiting applied, non-finite result) that reach the variant's report and nothing else. |
| Oracle at every width | #19 | The device harness compares a block against ngspice at W = 1 and at the largest W, so invariance is checked against the oracle and not only against capsaicin's own scalar path. |

## 10. Open questions and recommendations

| # | Question | Recommendation | Revisit when |
|---|---|---|---|
| 1 | Job description in the deck or in a separate file | Separate file (§2.2) | A user need shows that the extra file is a burden. |
| 2 | Device inputs: block scratch, or gathers from home storage | Scratch (§4.3) | The profile puts the transposes above the evaluator. |
| 3 | Split a trial step's Newton loop into per-iteration units | Keep it whole (§6.4) | Masked lane-iterations exceed a tenth of the total on the benchmark circuits. |
| 4 | Parallelize inside a solver batch | Inline (§5) | The profile shows idle workers on a job with fewer than T · W variants. |
| 5 | Cache the model's bias-independent setup per instance | None; recompute (§7) | The device harness (#19) has timed both forms per instance, and the cache pays for its bytes at a thousand variants. |
| 6 | `.dc` points as a batch dimension | No; they enter the queue as operating-point units | The profile shows `.dc` jobs dominated by their points. |
| 7 | A common time grid as job output | No; per-variant grids, interpolated in post-processing (§6.3) | A need appears with a definition that is reproducible. |
| 8 | GPU backend | Keep the seams: the solver trait and plain contiguous variant storage. No GPU code before the study | The epic's phase-2 study measures. |

Not decided here: the sampling algorithm (#22), the benchmark (#23), the
solver's internals (#15) and the model's internals (#16).
