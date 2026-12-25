# Sparse LU: the measured choice and the solver trait

The linear core of a circuit simulator solves one linear system per Newton
iteration, per time step or frequency, per sweep variant, and every one of
those systems has the sparsity pattern of the same MNA matrix. So the solver
is organised around the pattern: analyse it once, factor a value set,
refactor it into the same storage as the values change, and do the same for a
batch of value sets at once. This document records the comparison that
chooses the solver behind that trait, the measurement behind it, and what
the measurement does not cover.

## The trait

[`capsaicin::solver::SparseLu`](../capsaicin/src/solver/mod.rs) is
implemented once per solver:

| Method | Runs | Allocates |
|---|---|---|
| `analyze(pattern)` | Once per pattern: ordering, block triangular form, symbolic factorization | Yes |
| `factor(symbolic, values)` | Once per value set: chooses the pivots, allocates the numeric factors and their workspace | Yes |
| `refactor(symbolic, numeric, values)` | Every Newton iteration, time step or frequency: numeric only, with the pivots of the last `factor` | No for the in-house solver; for `faer`, only while the pivot sequence is unchanged (see below) |
| `solve(numeric, rhs, out)` | After every refactorization and for every right-hand side | No |
| `factor_batch`, `refactor_batch`, `solve_batch` | The same for many value sets that share the pattern; a loop over the scalar methods today, the place a parallel backend goes later | As the scalar methods |

The values are one `SparseLu::Value` per entry of the pattern, in the order
of its `row_idx`; an entry may be an explicit zero, as an MNA slot is when
nothing stamps into it. `needs_new_pivots(numeric)` says whether a
refactorization has made the kept pivots unacceptable.

## Real and complex values

The in-house solver comes in two value types over one elimination:
`LeftLooking` (`f64`: DC, transient) and `ComplexLeftLooking`
(`mna::Complex`: AC). Both use the same symbolic analysis, which looks at the
pattern alone, and both keep their pivots and allocate nothing in `refactor`
and `solve`. `faer` stays real only here: `FaerLu` implements the trait for
`f64`, and no AC analysis can select it.

The pivot rule compares magnitudes. The magnitude of a complex entry is its
modulus `sqrt(re² + im²)`, formed with `hypot` so that it neither overflows
nor underflows: the matched diagonal is kept while its modulus is at least
`0.1` times the largest modulus of the reduced column. Pivot growth and
`needs_refactor()` use the same modulus. Complex division is R. L. Smith's
scaled method (Algorithm 116, CACM 5(8), 1962).

The AC analysis (`capsaicin::ac`) analyses the pattern once, and at each
frequency restamps and refactors. It calls `factor` again, for new pivots,
when `needs_new_pivots` says so or a kept pivot is exactly zero. A matrix that
a fresh factorization also finds singular, and a value or a solution that is
not finite, end the sweep in a typed error (`ac::AcError`). A matrix that is
singular only to round-off is not detected: its large solution is returned, as
a finite number.

A refactorization with the pivots of an earlier `factor` is only valid while
those pivots stay acceptable. The in-house solver reports this through
`Numeric::quality()`: the pivot growth, the largest magnitude in `U` over the
largest in the matrix, where `U` is the diagonal and the upper part of each
diagonal block together with the entries above a block once its rows have
eliminated them, and the `L` multipliers are left out; and the smallest
ratio of a pivot to the largest entry of its reduced column; when that
ratio falls below the threshold, `needs_refactor()` is true and a new
`factor` chooses new pivots.
`faer` does not expose the magnitudes of its factors, and its numeric
phase chooses pivots anew on every call, so neither check applies to it.
The residual, `solver::Residual`, is computed from the matrix and does not
depend on the solver.

## The two solvers

**The in-house left-looking LU** (`solver::left_looking::LeftLooking`) is
written from the publications in [`sources.md`](sources.md) and from no
solver's source. The pattern is permuted into block upper triangular form
(a maximum matching, then the strongly connected components of the matched
matrix); each diagonal block is ordered by minimum degree on its
symmetrized structure with its matched diagonal kept on the diagonal; and
every block is factored column by column: the reach of the column in the
graph of `L` gives its pattern, and the earlier columns in that reach reduce
its values. The pivot is the matched diagonal entry unless it falls below
`0.1` times the largest entry of the reduced column, in which case the
largest entry is taken. A refactorization keeps the pivots and the pattern
and redoes only the arithmetic. The minimum-degree ordering is the plain
algorithm with an explicit elimination graph; the approximate and multiple
variants are not implemented.

**`faer`'s sparse LU** (`solver::faer_lu::FaerLu`) is the permissively
licensed candidate, taken as `faier` 0.25 from crates.io (a fork of `faer`
0.24.4; imported under the name `faer`) with only its `std` and
`sparse-linalg` features, so it runs single-threaded. It sits behind the
`faer` cargo feature of `capsaicin`, which is off by default: `FaerLu` is
the only user of `faier` and `dyn-stack` and no analysis calls it, so a
default build compiles no third-party crate. Its tests, the `faer` half of
`capsaicin/tests/solver_alloc.rs` and the benchmark below need the feature
(`--features faer`, or `--features capsaicin/faer` in a `--workspace`
command), and CI enables it. It analyses the
pattern once (a COLAMD column ordering and a symbolic factorization that
predicts the fill for any row permutation) and then chooses simplicial or
supernodal factorization per pattern. Its numeric phase picks pivots afresh
on every call and reuses the numeric factors and the workspace. It allocates
nothing while the pivot sequence is unchanged, but may allocate (192 bytes
on a 4×4 example) when changed values alter it, until a `faier` release
fixes that ([faier#53](https://github.com/2AMLogic/faier/issues/53)). The
in-house solver keeps its pivots and never allocates in `refactor`.

## Method

Every number below is the median of the stated number of runs, with the
minimum in parentheses, on one thread, and carries the eight fields of
[`benchmarks.md`](benchmarks.md):

1. **Matrices.** Two groups, listed below with their size and entries: the
   public circuit-simulation matrices of the SuiteSparse Matrix Collection,
   and the matrices that the decks of this project's corpus assemble to.
   Every deck under `corpus/decks/generic/` was tried. The nine that the
   parser, the expander, the assembly and the solver accept are measured;
   the others are named under [The corpus decks](#the-corpus-decks) with
   the reason each was left out.
2. **Hardware.** Intel Xeon Platinum 8488C, 16 vCPUs (8 cores, 2 threads
   per core, 1 socket), 61 GiB of memory, Linux 7.0.0-1018-aws, a shared
   cloud host with other jobs running: the one-minute load average was 17.1,
   18.2 and 12.1 when the three commands started and 18.2, 12.1 and 16.1
   when they ended. That is more runnable work than physical cores, and it
   changed between commands, so compare absolute times with caution. The
   ratios for `scircuit` and `ASIC_320ks`, whose two solvers ran in separate
   processes, carry that difference. The host exposes no frequency governor
   and none was set.
3. **Thread count.** One thread per side: `faer` is built without `rayon`
   and runs with `Par::Seq`; the in-house solver has no threading.
4. **Versions.** `faer` is `faier` 0.25.2 from crates.io, with `dyn-stack`
   0.13.2; rustc 1.100.0 (0ef1bc386 2026-11-09) on the stable channel named
   by `rust-toolchain.toml`; the capsaicin commit is c289af7, 13bb419
   for the `rc-ladder-1000-tran-long` rows, and e182f99 with only the deck
   changed for the `lc-ladder-ac` rows (see
   [The corpus decks](#the-corpus-decks)); no
   `RUSTFLAGS`, so the x86-64 baseline.
5. **Command.** Listed under [Reproducing](#reproducing), from a clean
   checkout.
6. **What is timed.** Each phase on its own, with `Instant::now` around the
   one call: `analyze` from the pattern to the symbolic phase, `factor` from
   the values to the numeric factors including their allocation,
   `refactor` the same values into the existing factors, `solve` one
   right-hand side with the factors of the last refactorization. Reading a
   file, parsing and assembling a deck and stamping its matrix, the
   residual check and the batch methods' own checks are outside the timed
   regions. The right-hand side is the same deterministic vector for both
   solvers and for every matrix; a deck's own excitation is not used.
7. **Repetitions.** Seven runs per phase for the four public matrices up to
   105,676 rows, the corpus decks and the batch; three for the two larger
   public matrices; the median and the minimum are reported.
8. **Date.** 2026-12-24.

The public matrices:

| Matrix | Group | Rows | Entries | Kind |
|---|---|---:|---:|---|
| `fpga_dcop_06` | `Sandia` | 1,220 | 5,860 | Subsequent circuit simulation problem (an FPGA DC operating point) |
| `memplus` | `Hamm` | 17,758 | 126,150 | Circuit simulation problem |
| `bcircuit` | `Hamm` | 68,902 | 375,558 | Circuit simulation problem |
| `hcircuit` | `Hamm` | 105,676 | 513,072 | Circuit simulation problem |
| `scircuit` | `Hamm` | 170,998 | 958,936 | Circuit simulation problem |
| `ASIC_320ks` | `Sandia` | 321,671 | 1,827,807 | Circuit simulation problem |
| `oscil_dcop_01` to `oscil_dcop_53` | `Sandia` | 430 | 1,544 | A circuit simulation problem sequence: 53 value sets with one pattern, the batch case |

The entry counts are those the Matrix Market files hold, which is what the
benchmark reads; the collection's index lists fewer for some of them
(99,147 for `memplus`, 1,316,085 for `ASIC_320ks`).

### The corpus decks

The benchmark turns a deck into a matrix with its deck reader
(`capsaicin/benches/solver/deck.rs`). `capsaicin-netlist` parses and expands
the deck, `mna::Assembly` assembles its linear elements, and
`Assembly::stamp_dc` writes the DC operating point: resistors as
conductances, capacitors as open circuits, inductors as short circuits, the
independent sources at their DC values and the controlled sources at their
gains. The solvers take real values, so this is the real matrix of each
deck. An AC deck therefore contributes its DC system, in which every
capacitor is an open circuit, and a transient deck the system of its
operating point, not the companion-model matrix of its time steps. The
dimension is the deck's nodes plus its branch currents. The entry count is
that of the pattern, which keeps a slot for every stamp whether or not a
value lands in it: the matrix of `rlc-ringdown-tran` has four entries, and
the inductor's own is an explicit zero at DC.
`capsaicin/tests/solver_decks.rs` runs the same reader and holds this table
to the corpus.

| Deck | Elements | Nodes | Analysis | Unknowns | Entries |
|---|---:|---:|---|---:|---:|
| `rlc-ringdown-tran` | 4 | 1 | `.tran 10n 200u` | 2 | 4 |
| `rc-step-tran` | 3 | 2 | `.tran 1n 500n` | 3 | 6 |
| `rc-divider-op` | 4 | 3 | `.op` | 4 | 9 |
| `rlc-resonance-ac` | 5 | 3 | `.ac dec 50 100 100k` | 5 | 12 |
| `opamp-macro-tran` | 10 | 5 | `.tran 5u 3m` | 7 | 17 |
| `rc-ladder-ac` | 41 | 21 | `.ac dec 20 10 10meg` | 22 | 63 |
| `rc-ladder-40-tran` | 81 | 41 | `.tran 5n 500u` | 42 | 123 |
| `lc-ladder-ac` | 62 | 31 | `.ac lin 2000 100k 30meg` | 61 | 180 |
| `rc-ladder-1000-tran-long` | 2001 | 1001 | `.tran 10n 10m` | 1002 | 3003 |

The decks are under `corpus/decks/generic/`, and the element and node
counts are those `corpus/manifest.toml` records for them.

The two `rc-ladder-1000-tran-long` rows of
[Results](#the-corpus-decks-matrices) were measured on 2026-12-24 at
13bb419, where the parser reads that deck's `.save` card; apart from
those and the `lc-ladder-ac` rows, every number is from c289af7. The run
was on a host of the model Method names (Intel Xeon Platinum 8488C, 16 vCPUs, 61 GiB of memory, Linux
7.0.0-1018-aws), with the versions of Method, one thread per side and no
`RUSTFLAGS`. The one-minute load average was 9.7, 12.2 and 14.4 when the
command started and the same when it ended a second later. The command is
the decks-only one under [Reproducing](#reproducing),
`cargo bench --bench solver -- --decks ../corpus/decks/generic --repeats 7`,
which assembled eight decks and left out fourteen (`lc-ladder-ac` still
held its self-connected inductor). The invocation just
before it, at a one-minute load of 10.4, gave the in-house solver
5791.66 (5520.93), 90.83 (87.73), 31.63 (30.60) and 15.61 (15.43) µs and
`faer` 234.45 (228.49), 107.38 (104.18), 86.01 (82.77) and 11.45 (11.40)
µs for the four phases: `factor` of this deck is level between the two
solvers on this host, and each solver keeps its lead on the other three.

The other decks of that directory are not measured:

- `noise-rc-ac` is refused by the parser, which does not read its `.noise`
  card.
- The other twelve decks have a semiconductor or a switch element (`d`,
  `q`, `m` or `s`) that the parser refuses as outside the linear subset.
  Nonlinear devices are not covered.

The reader also refuses a deck whose matrix is singular, with the message
of the solver. A branch from a node to itself gives its unknown a zero row
and a zero column, and that is a defect in the circuit rather than a case
for the solver: `lc-ladder-ac` was refused with `Singular { column: 1 }`
while it held `L1 n1 n1 1u`. With that inductor removed it is measured
with the other decks below.

## Results

### The public matrices

Times in milliseconds, median (minimum). The relative residual is
`‖b − A x‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞)`. Pivot growth is reported for the
in-house solver only, as defined under [The trait](#the-trait).

| Matrix | Solver | `analyze` | `factor` | `refactor` | `solve` | Relative residual | Pivot growth |
|---|---|---:|---:|---:|---:|---:|---:|
| `fpga_dcop_06` | left-looking | 0.956 (0.918) | 0.281 (0.274) | 0.100 (0.078) | 0.015 (0.015) | 4.1e-18 | 1.00 |
| `fpga_dcop_06` | `faer` | 1.003 (0.946) | 0.443 (0.416) | 0.382 (0.348) | 0.019 (0.018) | 5.6e-18 | — |
| `memplus` | left-looking | 150.9 (143.8) | 16.25 (15.12) | 4.867 (4.214) | 0.646 (0.576) | 8.0e-18 | 0.20 |
| `memplus` | `faer` | 68.21 (65.56) | 1091 (1034) | 949.7 (917.1) | 19.28 (16.30) | 1.8e-17 | — |
| `bcircuit` | left-looking | 327.8 (322.3) | 452.2 (438.3) | 122.3 (119.3) | 3.766 (3.524) | 8.0e-19 | 1.00 |
| `bcircuit` | `faer` | 76.14 (73.67) | 112.5 (109.1) | 110.2 (102.7) | 2.831 (2.681) | 9.3e-19 | — |
| `hcircuit` | left-looking | 190.2 (175.3) | 60.42 (55.70) | 27.20 (25.54) | 2.646 (2.292) | 2.7e-18 | 11.31 |
| `hcircuit` | `faer` | 85.42 (82.78) | 394.9 (376.9) | 332.2 (318.5) | 20.72 (19.73) | 8.8e-19 | — |
| `scircuit` | left-looking | 1132 (1021) | 8099 (7693) | 2565 (2508) | 20.14 (18.75) | 2.9e-18 | 0.93 |
| `scircuit` | `faer` | 251.8 (237.8) | 265.1 (237.6) | 202.8 (199.3) | 24.44 (22.14) | 2.3e-18 | — |
| `ASIC_320ks` | left-looking | 22011 (21808) | 29634 (27855) | 11239 (11152) | 45.34 (42.37) | 1.6e-32 | 1.00 |
| `ASIC_320ks` | `faer` | 484.2 (447.8) | 87996 (85635) | 83420 (79932) | 417.4 (399.6) | 1.4e-32 | — |

### The corpus decks' matrices

Times in microseconds, median (minimum), for the decks listed under
[The corpus decks](#the-corpus-decks). No phase of the eight smaller
matrices takes more than about 30 µs, and none but `analyze` more than
8 µs; `rc-ladder-1000-tran-long` is the one matrix with a phase over
100 µs. The clock itself costs some tens of nanoseconds, so the smallest
figures are close to the floor of the method.

| Deck | Solver | `analyze` | `factor` | `refactor` | `solve` | Relative residual | Pivot growth |
|---|---|---:|---:|---:|---:|---:|---:|
| `rlc-ringdown-tran` | left-looking | 1.65 (1.57) | 0.80 (0.76) | 0.13 (0.11) | 0.07 (0.07) | 5.4e-18 | 1.00 |
| `rlc-ringdown-tran` | `faer` | 1.24 (1.16) | 0.96 (0.89) | 0.32 (0.30) | 0.21 (0.18) | 5.4e-18 | — |
| `rc-step-tran` | left-looking | 3.70 (3.32) | 1.67 (1.58) | 0.20 (0.16) | 0.13 (0.10) | 1.3e-20 | 1.00 |
| `rc-step-tran` | `faer` | 1.46 (1.41) | 1.38 (1.15) | 0.40 (0.36) | 0.21 (0.18) | 1.3e-20 | — |
| `rc-divider-op` | left-looking | 3.23 (2.80) | 1.66 (1.43) | 0.22 (0.18) | 0.09 (0.08) | 1.9e-20 | 1.00 |
| `rc-divider-op` | `faer` | 1.60 (1.51) | 1.50 (1.31) | 0.45 (0.39) | 0.21 (0.17) | 7.0e-21 | — |
| `rlc-resonance-ac` | left-looking | 3.72 (3.38) | 2.23 (2.02) | 0.29 (0.24) | 0.13 (0.11) | 2.2e-17 | 1.00 |
| `rlc-resonance-ac` | `faer` | 2.16 (2.08) | 2.02 (1.86) | 0.63 (0.58) | 0.24 (0.19) | 2.2e-17 | — |
| `opamp-macro-tran` | left-looking | 4.87 (4.64) | 4.94 (3.97) | 0.26 (0.22) | 0.23 (0.14) | 1.3e-17 | 1.00 |
| `opamp-macro-tran` | `faer` | 2.43 (2.14) | 2.17 (1.86) | 0.66 (0.64) | 0.25 (0.22) | 1.3e-17 | — |
| `rc-ladder-ac` | left-looking | 12.17 (10.92) | 5.88 (5.33) | 0.73 (0.68) | 0.43 (0.38) | 2.0e-19 | 1.00 |
| `rc-ladder-ac` | `faer` | 7.15 (6.73) | 4.35 (3.91) | 1.99 (1.88) | 0.43 (0.37) | 2.0e-19 | — |
| `rc-ladder-40-tran` | left-looking | 27.59 (25.48) | 7.43 (7.19) | 1.29 (1.10) | 0.71 (0.70) | 2.2e-19 | 1.00 |
| `rc-ladder-40-tran` | `faer` | 12.39 (11.74) | 7.28 (6.42) | 3.78 (3.29) | 0.57 (0.52) | 2.2e-19 | — |
| `lc-ladder-ac` | left-looking | 18.39 (17.11) | 5.99 (5.74) | 1.36 (1.29) | 0.84 (0.83) | 3.2e-17 | 2.00 |
| `lc-ladder-ac` | `faer` | 10.29 (9.68) | 6.42 (6.20) | 3.66 (3.56) | 0.73 (0.67) | 3.2e-17 | — |
| `rc-ladder-1000-tran-long` | left-looking | 4913.62 (4882.60) | 60.85 (59.33) | 18.48 (18.36) | 12.19 (12.13) | 3.5e-19 | 1.00 |
| `rc-ladder-1000-tran-long` | `faer` | 139.81 (135.95) | 55.15 (54.52) | 46.81 (46.52) | 9.78 (9.74) | 3.5e-19 | — |

The two `lc-ladder-ac` rows were measured later the same day, after the deck lost
the inductor that connected `n1` to itself. They come from the decks
command under [Reproducing](#reproducing), run alone on the same kind of
host as [Method](#method) with the same toolchain and `faer` version, at
the capsaicin commit e182f99 with only the deck changed; the solver and
the benchmark differ from c289af7, the commit of the other rows, only
by the argument checks added since, one of them a length check at the
top of `solve` inside its timed region. The one-minute load average was
5.1 when that invocation started and when it ended, against 12.1 to
18.2 for the other rows from c289af7, and in the same invocation every phase of the
other seven decks came out no slower than there (`rc-ladder-40-tran`,
left-looking: 16.3 against 27.6 µs for `analyze`, 0.86 against 1.29 µs
for `refactor`): on `analyze`, `factor` and `refactor` the shared decks
ran 1.2 to 2.7 times faster, so the two rows read lower than they would
beside the others. The same command was run five more times: four of
those invocations gave left-looking medians of 17.5 to 18.8 µs for
`analyze`, 5.95 to 6.33 for `factor`, 1.25 to 1.30 for `refactor` and
0.83 to 0.95 for `solve`, and `faer` medians of 8.4 to 10.5, 5.5 to 5.6,
3.0 to 3.2 and 0.51 to 0.54 µs, with `faer` ahead on `factor` in all four
and ahead on `solve` by 1.6 to 1.8 times; the fifth fell in a burst of
load, in which the decks ran up to twice as slow. The in-house solver
reports a pivot growth of 2.00 on this deck, the one above 1.00 in the
table, at a relative residual of 3.2e-17.

### The batch

53 value sets that share the 430-row pattern of the oscillator. Times in
milliseconds, median (minimum).

| Solver | `factor_batch` | `refactor_batch` | `solve_batch` | Worst relative residual |
|---|---:|---:|---:|---:|
| left-looking | 12.79 (12.53) | 2.894 (2.789) | 0.561 (0.528) | 9.4e-19 |
| `faer` | 8.554 (6.048) | 5.049 (4.906) | 0.379 (0.361) | 6.8e-19 |

## Decision

The decision rests on the columns that repeat inside a Newton loop,
`refactor` and `solve`, and it names every exception:

- `refactor`: the in-house solver takes less time on `fpga_dcop_06` (3.8
  times), `memplus` (195 times), `hcircuit` (12 times), `ASIC_320ks` (7.4
  times), the oscillator batch (1.7 times) and every corpus deck (2.0 to
  2.9 times); `faer` takes less on `bcircuit` (1.1 times) and `scircuit`
  (13 times).
- `solve`: the in-house solver on `memplus` (30 times), `hcircuit` (7.8
  times), `ASIC_320ks` (9.2 times), `fpga_dcop_06` (1.3 times) and
  `scircuit` (1.2 times); `faer` on `bcircuit` (1.3 times) and the batch
  (1.5 times). On the eight smaller corpus decks both solvers take 0.07 to
  0.84 µs, close to the floor of the method: the in-house solver is level
  or ahead on six and `faer` ahead on `rc-ladder-40-tran` (1.25 times) and
  `lc-ladder-ac` (1.15 times in the row of the table, 1.6 to 1.8 in the
  other four invocations). On `rc-ladder-1000-tran-long` they take 12.19
  and 9.78 µs, `faer` ahead by 1.25 times.
- `factor` (the first factorization with fresh pivots): the in-house solver
  is ahead on `memplus` (67 times), `hcircuit` (6.5 times), `ASIC_320ks`
  (3.0 times), `fpga_dcop_06` (1.6 times) and `rlc-ringdown-tran` (1.2
  times); `faer` on `bcircuit` (4.0 times), `scircuit` (31 times), the batch
  (1.5 times) and five corpus decks (1.1 to 2.3 times), about level on
  `rc-ladder-40-tran`, `rc-ladder-1000-tran-long` and `lc-ladder-ac` (the
  in-house solver ahead by 1.07 times in the row of the table, `faer` ahead
  in the other four invocations). The depth-first search that finds each
  column's pattern, done once per `factor`, is where the in-house solver
  loses these.
- `analyze`: `faer`'s COLAMD is faster on every matrix but `fpga_dcop_06`,
  where the two are level: by 2.2 times on `memplus` and `hcircuit`, 4.3
  times on `bcircuit`, 4.5 times on `scircuit` and 45 times on
  `ASIC_320ks`, where the plain minimum-degree ordering over an explicit
  elimination graph takes 1.1 s on `scircuit` and 22 s on `ASIC_320ks`;
  by 1.3 to 2.5 times on the eight smaller corpus decks; and by 35 times on
  `rc-ladder-1000-tran-long`. Analysis runs once per
  pattern, so this matters for a job of one variant and not for a sweep of
  thousands, and it is the first thing to replace.

Neither solver wins every matrix: `scircuit` goes to `faer` by a wide
margin and `bcircuit` on every column, `memplus`, `hcircuit` and
`ASIC_320ks` to the in-house solver on `refactor` and `solve`. The in-house
left-looking LU is the solver behind the trait by default because it takes
the per-iteration path on four of the six public matrices, on the batch and
on every corpus deck, because it keeps its pivots and reports their growth,
and because it is the one this project can change. `faer` stays behind the
same trait as the alternative a caller can pick per pattern and as the
reference the next changes to the in-house solver are measured against.

The corpus decks do not move that choice, and at their size they could not:
their matrices have 2 to 1,002 unknowns, where the smallest public matrix
has 1,220. Both solvers finish every phase of every deck in less than
110 µs, except the `analyze` of `rc-ladder-1000-tran-long`, which takes
the in-house solver 4.9 ms against `faer`'s 140 µs: the plain
minimum-degree ordering again, here on a banded matrix whose pivot growth
is 1.00. They are the baseline of the project's own circuits, and the
corpus has no linear deck between the sixty-one unknowns of
`lc-ladder-ac` and the 1,002 of `rc-ladder-1000-tran-long`, whose `.save`
card the parser has read since 13bb419.

Both solvers pass the same tests against dense LU, on random matrices whose
magnitudes span fourteen decades, and the counting allocator in
`capsaicin/tests/solver_alloc.rs` sees no allocation in either solver's
`refactor` or `solve`. The `faer` side of both runs with the `faer` feature
(`cargo test -p capsaicin --features faer`); without the flag, the same
command runs the in-house side alone.

## The real path before and after complex values

Adding the complex value type (#436) made the elimination generic over the
value, so the real path was measured again on both sides of the change. The
full benchmark of [Reproducing](#reproducing) gave no `factor`, `refactor` or
`solve` row of the in-house solver a consistent slowdown, except these two,
which were then rerun alternately, pinned to one core:

| Measurement | Runs | Before | After |
|---|---|---:|---:|
| `refactor_batch`, the 53 `oscil_dcop` value sets | 6 invocations each, 101 repeats, medians in ms | 1.42 to 1.44 | 1.47 to 1.49 |
| `solve`, `ASIC_320ks` | 2 invocations each, 3 repeats, medians in ms | 23.2 to 25.7 | 24.8 to 26.5 |

The batch refactorization is about 3% slower; the ranges of the `solve` row
overlap. Intel Core Ultra 7 155H, one thread, `taskset -c 0`, a shared host
at a one-minute load of about 4; rustc 1.100.1, no `RUSTFLAGS`, 2026-12-25;
before is commit f2ce73d, after is that commit with the change of #436. The
reference is the earlier commit, not another simulator. The command is
`solver --bench --dir <dir> --only left-looking`, with `--batch <oscil>
--repeats 101` for the first row, where `<dir>` holds `fpga_dcop_06.mtx`, and
`--repeats 3` for the second, where it holds `ASIC_320ks.mtx`.

## Findings the tests pin

- A refactorization with the same values reproduces the first factorization
  bit for bit, and a refactorization with new values has a residual at
  round-off while keeping the pattern and the pivots.
- The growth matrix whose LU with partial pivoting grows by the Fibonacci
  numbers reports a pivot growth above 1 with a residual of `1e-14`, and the
  ill-conditioned tridiagonal matrix with a condition number near `1e20`
  has a relative residual below `1e-12` and a reported growth: a small
  residual and a large growth are what a Newton loop needs to see together.
- Pivots that fall below the threshold after a refactorization are reported
  through `needs_refactor()`, and a fresh `factor` of the same values is
  clean again.
- The deck reader of the benchmark assembles `rc-divider-op` to the system
  written out by hand from the stamp table of
  [`mna.md`](mna.md), solves it to the hand-solved voltages, loads the
  nine decks of the table, and refuses a deck whose inductor connects a
  node to itself as singular (`capsaicin/tests/solver_decks.rs`).

- The complex solver solves hand-computed systems, among them one with a
  purely imaginary diagonal and one that needs a row exchange, reports an
  exactly singular one, and agrees with a dense complex elimination on 200
  random sparse systems of 2 to 60 unknowns with a relative residual below
  `1e-13` (`capsaicin/tests/solver_complex.rs`).
- A sweep does one symbolic analysis, and one whose pivots become
  unacceptable chooses new ones and stays below a relative residual of `1e-13`
  (`capsaicin/tests/ac_analysis.rs`).

## Findings observed, not pinned by a test

These two are true of the versions measured, but no test constructs them;
the first is exercised only by the batch benchmark and the second rests on
an observation.

- In a batch, a value set whose pivot is exactly zero under the pivots of
  another member fails with `FactorizeError::Singular`; the Newton loop
  factors that member afresh. The batch benchmark refactorizes every member
  with its own values for that reason.
- `faer` 0.25.2 factors the rank-one matrix `[[1, 1], [1, 1]]` without an
  error, where the in-house solver reports `Singular { column: 1 }`. A
  caller that relies on `faer` rejecting a singular matrix gets a solution
  of two NaNs and an infinite residual instead.

## Not covered

- **The transient and AC matrices of the corpus decks.** Each deck is
  measured at its DC operating point only (see
  [The corpus decks](#the-corpus-decks)): the companion-model matrix of a
  time step has the same pattern and other values, and the matrix of an AC
  analysis is complex and is not measured.
- **The decks left out of the table**, named under
  [The corpus decks](#the-corpus-decks), and the PDK decks under
  `corpus/decks/`, which read a model library and have nonlinear devices.
- **The time of the complex solver.** No benchmark of `ComplexLeftLooking`
  is reported here.
- **A threaded or GPU batch.** `factor_batch`, `refactor_batch` and
  `solve_batch` are sequential loops; the measurement that justifies a
  parallel backend is #23's.
- **The ordering and the kernel of the in-house solver.** AMD or COLAMD in
  place of the plain minimum degree, and supernodes or a column-count
  symbolic phase in place of the per-column depth-first search, are each a
  measured change to make after this baseline.
- **The reference simulator.** No time of ngspice on the corpus decks is
  reported: this is a comparison of two solvers behind one trait on one
  matrix each, not of a deck run end to end.

## Reproducing

From a clean checkout, with the matrices downloaded into a directory
outside the tree:

```sh
mkdir -p matrices matrices-large && cd matrices
base=https://suitesparse-collection-website.herokuapp.com/MM
for m in Sandia/fpga_dcop_06 Hamm/memplus Hamm/bcircuit Hamm/hcircuit; do
  n=${m#*/}
  curl -sSL "$base/$m.tar.gz" | tar xz --strip-components=1 "$n/$n.mtx"
done
cd ../matrices-large
for m in Hamm/scircuit Sandia/ASIC_320ks; do
  n=${m#*/}
  curl -sSL "$base/$m.tar.gz" | tar xz --strip-components=1 "$n/$n.mtx"
done
cd ../matrices
mkdir -p oscil && cd oscil
for i in $(seq -w 1 53); do
  n=oscil_dcop_$i
  curl -sSL "$base/Sandia/$n.tar.gz" | tar xz --strip-components=1 "$n/$n.mtx"
done
cd ../..
cd capsaicin
cargo bench --features capsaicin/faer --bench solver -- \
  --dir ../matrices --batch ../matrices/oscil \
  --decks ../corpus/decks/generic --repeats 7
cargo bench --features capsaicin/faer --bench solver -- \
  --dir ../matrices-large --repeats 3 --only left-looking
cargo bench --features capsaicin/faer --bench solver -- \
  --dir ../matrices-large --repeats 3 --only faer
```

`--features capsaicin/faer` enables the comparison solver, which the
`solver` benchmark requires: `cargo bench` skips it in a default build.
Cargo runs the benchmark with `capsaicin/` as its working directory, so the
paths are relative to it. The decks alone need nothing downloaded:
`cargo bench --features capsaicin/faer --bench solver -- --decks ../corpus/decks/generic --repeats 7`.
`matrices-large` holds the last two public matrices (`scircuit` and
`ASIC_320ks`); the first command times the other four, the batch
(`load_dir` reads every `.mtx` in the directory it is given,
non-recursively, so `oscil` is not picked up as a matrix) and the decks,
which the benchmark reads from the tree. The benchmark prints the tables
above; `--decks` also prints one `excluded:` line per deck it left out,
with the message of the stage that refused it. `--only` runs one solver,
which is how the two larger matrices were timed: the two commands took
about four and nine minutes on the loaded host of Method, most of it in the
factorizations and refactorizations of `ASIC_320ks`, so one process per
solver keeps each run short and its output apart.
