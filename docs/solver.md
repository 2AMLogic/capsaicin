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

The values are one `f64` per entry of the pattern, in the order of its
`row_idx`; an entry may be an explicit zero, as an MNA slot is when nothing
stamps into it. Real values only: complex values for AC share the pattern
and are not implemented yet.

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
`sparse-linalg` features, so it runs single-threaded. It analyses the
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
   Every deck under `corpus/decks/generic/` was tried. The seven that the
   parser, the expander, the assembly and the solver accept are measured;
   the others are named under [The corpus decks](#the-corpus-decks) with
   the reason each was left out.
2. **Hardware.** AMD Ryzen AI Max+ 395, 16 cores and 32 threads, 124 GiB of
   memory, Linux 7.0.0-44-generic, on a shared worker with other jobs
   running: the one-minute load average was 11.2, 10.8 and 17.1 when the
   three commands started and 10.8, 17.1 and 22.8 when they ended, of 32
   logical CPUs. No clock or governor setting was fixed; the governor was
   `powersave`.
3. **Thread count.** One thread per side: `faer` is built without `rayon`
   and runs with `Par::Seq`; the in-house solver has no threading.
4. **Versions.** `faer` is `faier` 0.25.2 from crates.io, with `dyn-stack`
   0.13.2; rustc 1.100.1 (20ddd0171 2026-11-25) on the stable channel named
   by `rust-toolchain.toml`; the capsaicin commit is 8284236, whose
   `capsaicin/src/solver/`, `capsaicin/benches/solver.rs`,
   `capsaicin/benches/solver/` and `Cargo.lock` are those of the commit
   that adds this revision of the tables; no `RUSTFLAGS`, so the x86-64
   baseline.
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

The decks are under `corpus/decks/generic/`, and the element and node
counts are those `corpus/manifest.toml` records for them.

The other decks of that directory are not measured:

- `lc-ladder-ac` assembles, but its inductor `L1` connects `n1` to itself
  (`L1 n1 n1 1u`), so the branch unknown of `L1` has a zero row and a zero
  column and the matrix is singular: the in-house solver refuses it with
  `Singular { column: 1 }`.
- `noise-rc-ac` is refused by the parser, which does not read its `.noise`
  card.
- `rc-ladder-1000-tran-long`, the largest linear deck of the corpus with
  1,002 unknowns, is refused by the parser, which does not read its `.save`
  card. It becomes a row of the tables when the parser reads that card;
  the benchmark needs no change for it.
- The other fourteen decks have a semiconductor or a switch element (`d`,
  `q`, `m` or `s`) that the parser refuses as outside the linear subset.
  Nonlinear devices are not covered.

## Results

### The public matrices

Times in milliseconds, median (minimum). The relative residual is
`‖b − A x‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞)`. Pivot growth is reported for the
in-house solver only, as defined under [The trait](#the-trait).

| Matrix | Solver | `analyze` | `factor` | `refactor` | `solve` | Relative residual | Pivot growth |
|---|---|---:|---:|---:|---:|---:|---:|
| `fpga_dcop_06` | left-looking | 0.566 (0.534) | 0.172 (0.163) | 0.038 (0.037) | 0.010 (0.010) | 4.1e-18 | 1.00 |
| `fpga_dcop_06` | `faer` | 0.399 (0.382) | 0.187 (0.150) | 0.116 (0.103) | 0.007 (0.007) | 5.6e-18 | — |
| `memplus` | left-looking | 76.57 (76.05) | 6.196 (6.126) | 1.903 (1.885) | 0.150 (0.142) | 8.0e-18 | 0.20 |
| `memplus` | `faer` | 25.21 (24.77) | 420.7 (408.3) | 389.3 (388.6) | 9.819 (9.702) | 1.8e-17 | — |
| `bcircuit` | left-looking | 179.3 (175.4) | 227.0 (225.7) | 76.89 (76.15) | 4.303 (4.228) | 8.0e-19 | 1.00 |
| `bcircuit` | `faer` | 30.56 (30.02) | 50.58 (48.91) | 44.09 (43.75) | 0.938 (0.885) | 9.3e-19 | — |
| `hcircuit` | left-looking | 107.4 (102.2) | 34.77 (33.26) | 12.84 (12.11) | 1.568 (1.324) | 2.7e-18 | 11.31 |
| `hcircuit` | `faer` | 33.89 (32.37) | 149.0 (143.3) | 123.6 (123.1) | 11.43 (11.10) | 8.8e-19 | — |
| `scircuit` | left-looking | 770.2 (732.5) | 4526 (4461) | 1806 (1793) | 17.60 (17.50) | 2.9e-18 | 0.93 |
| `scircuit` | `faer` | 138.4 (136.9) | 137.5 (125.6) | 114.0 (111.7) | 15.37 (15.27) | 2.3e-18 | — |
| `ASIC_320ks` | left-looking | 11516 (10836) | 14542 (14147) | 8101 (7589) | 24.69 (23.81) | 1.6e-32 | 1.00 |
| `ASIC_320ks` | `faer` | 301.2 (295.5) | 19609 (19416) | 19228 (19055) | 175.0 (174.1) | 1.4e-32 | — |

### The corpus decks' matrices

Times in microseconds, median (minimum), for the decks listed under
[The corpus decks](#the-corpus-decks). No phase of these matrices takes
more than about 10 µs, and the clock itself costs some tens of
nanoseconds, so the smallest figures are close to the floor of the method.

| Deck | Solver | `analyze` | `factor` | `refactor` | `solve` | Relative residual | Pivot growth |
|---|---|---:|---:|---:|---:|---:|---:|
| `rlc-ringdown-tran` | left-looking | 0.63 (0.60) | 0.30 (0.26) | 0.04 (0.04) | 0.05 (0.04) | 5.4e-18 | 1.00 |
| `rlc-ringdown-tran` | `faer` | 0.41 (0.36) | 0.31 (0.29) | 0.08 (0.07) | 0.06 (0.06) | 5.4e-18 | — |
| `rc-step-tran` | left-looking | 1.20 (1.13) | 0.56 (0.52) | 0.06 (0.06) | 0.05 (0.04) | 1.3e-20 | 1.00 |
| `rc-step-tran` | `faer` | 0.42 (0.40) | 0.45 (0.35) | 0.09 (0.09) | 0.07 (0.05) | 1.3e-20 | — |
| `rc-divider-op` | left-looking | 1.28 (1.22) | 0.73 (0.59) | 0.09 (0.07) | 0.06 (0.05) | 1.9e-20 | 1.00 |
| `rc-divider-op` | `faer` | 0.62 (0.52) | 0.46 (0.39) | 0.13 (0.12) | 0.07 (0.06) | 7.0e-21 | — |
| `rlc-resonance-ac` | left-looking | 1.47 (1.41) | 0.81 (0.68) | 0.10 (0.08) | 0.07 (0.06) | 2.2e-17 | 1.00 |
| `rlc-resonance-ac` | `faer` | 0.64 (0.60) | 0.60 (0.52) | 0.15 (0.14) | 0.07 (0.06) | 2.2e-17 | — |
| `opamp-macro-tran` | left-looking | 2.01 (1.80) | 2.06 (1.80) | 0.14 (0.11) | 0.07 (0.07) | 1.3e-17 | 1.00 |
| `opamp-macro-tran` | `faer` | 1.04 (0.83) | 0.94 (0.58) | 0.25 (0.21) | 0.11 (0.07) | 1.3e-17 | — |
| `rc-ladder-ac` | left-looking | 4.74 (3.97) | 2.10 (1.93) | 0.26 (0.25) | 0.20 (0.20) | 2.0e-19 | 1.00 |
| `rc-ladder-ac` | `faer` | 2.57 (2.42) | 1.27 (1.19) | 0.65 (0.61) | 0.21 (0.19) | 2.0e-19 | — |
| `rc-ladder-40-tran` | left-looking | 10.22 (9.53) | 3.23 (2.94) | 0.48 (0.46) | 0.37 (0.37) | 2.2e-19 | 1.00 |
| `rc-ladder-40-tran` | `faer` | 4.47 (4.26) | 2.30 (2.18) | 1.25 (1.22) | 0.37 (0.35) | 2.2e-19 | — |

### The batch

53 value sets that share the 430-row pattern of the oscillator. Times in
milliseconds, median (minimum).

| Solver | `factor_batch` | `refactor_batch` | `solve_batch` | Worst relative residual |
|---|---:|---:|---:|---:|
| left-looking | 4.180 (4.020) | 0.982 (0.953) | 0.197 (0.190) | 9.4e-19 |
| `faer` | 2.318 (2.268) | 1.985 (1.967) | 0.142 (0.139) | 6.8e-19 |

## Decision

The decision rests on the columns that repeat inside a Newton loop,
`refactor` and `solve`, and it names every exception:

- `refactor`: the in-house solver takes less time on `fpga_dcop_06` (3.1
  times), `memplus` (205 times), `hcircuit` (9.6 times), `ASIC_320ks` (2.4
  times), the oscillator batch (2.0 times) and every corpus deck (1.4 to
  2.6 times); `faer` takes less on `bcircuit` (1.7 times) and `scircuit`
  (15.8 times).
- `solve`: the in-house solver on `memplus` (65 times), `hcircuit` (7.3
  times) and `ASIC_320ks` (7.1 times); `faer` on `fpga_dcop_06` (about 1.4
  times), `bcircuit` (4.6 times) and the batch (1.4 times); the same on
  `scircuit` (1.1 times) and on the corpus decks, where both solvers take
  0.05 to 0.4 µs.
- `factor` (the first factorization with fresh pivots): the in-house solver
  is ahead on `memplus` (68 times), `hcircuit` (4.3 times) and
  `ASIC_320ks` (1.3 times), and about level on `fpga_dcop_06` (1.1 times);
  `faer` on `bcircuit` (4.5 times), `scircuit` (33 times), the batch (1.8
  times) and six of the seven corpus decks (1.2 to 2.2 times), the same
  on `rlc-ringdown-tran`. The depth-first search that finds each column's
  pattern, done once per `factor`, is where the in-house solver loses
  these.
- `analyze`: `faer`'s COLAMD is faster on every matrix: by 1.4 times on
  `fpga_dcop_06`, 3.0 times on `memplus`, 3.2 times on `hcircuit`, 5.9
  times on `bcircuit`, 5.6 times on `scircuit` and 38 times on
  `ASIC_320ks`, where the plain minimum-degree ordering over an explicit
  elimination graph takes 0.77 s on `scircuit` and 11.5 s on `ASIC_320ks`;
  and by 1.5 to 2.9 times on the corpus decks. Analysis runs once per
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
their matrices have 2 to 42 unknowns, where the smallest public matrix has
1,220, and both solvers finish every phase of every deck in about 10 µs or
less. They are the baseline of the project's own circuits, and their largest
row is waiting on the parser: `rc-ladder-1000-tran-long` has 1,002
unknowns, and the corpus has no linear deck between that and the forty-two
of `rc-ladder-40-tran`.

Both solvers pass the same tests against dense LU, on random matrices whose
magnitudes span fourteen decades, and the counting allocator in
`capsaicin/tests/solver_alloc.rs` sees no allocation in either solver's
`refactor` or `solve`.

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
  [`mna.md`](mna.md), solves it to the hand-solved voltages, and refuses
  `lc-ladder-ac` as singular (`capsaicin/tests/solver_decks.rs`).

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
  analysis is complex.
- **The decks left out of the table**, named under
  [The corpus decks](#the-corpus-decks), and the PDK decks under
  `corpus/decks/`, which read a model library and have nonlinear devices.
- **Complex values** for AC analyses, which share the real pattern.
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
cargo bench --bench solver -- \
  --dir ../matrices --batch ../matrices/oscil \
  --decks ../corpus/decks/generic --repeats 7
cargo bench --bench solver -- \
  --dir ../matrices-large --repeats 3 --only left-looking
cargo bench --bench solver -- \
  --dir ../matrices-large --repeats 3 --only faer
```

Cargo runs the benchmark with `capsaicin/` as its working directory, so the
paths are relative to it. The decks alone need nothing downloaded:
`cargo bench --bench solver -- --decks ../corpus/decks/generic --repeats 7`.
`matrices-large` holds the last two public matrices (`scircuit` and
`ASIC_320ks`); the first command times the other four, the batch
(`load_dir` reads every `.mtx` in the directory it is given,
non-recursively, so `oscil` is not picked up as a matrix) and the decks,
which the benchmark reads from the tree. The benchmark prints the tables
above; `--decks` also prints one `excluded:` line per deck it left out,
with the message of the stage that refused it. `--only` runs one solver,
which is how the two larger matrices were timed: each of the two commands
took about two minutes, most of it in the three factorizations and three
refactorizations of `ASIC_320ks`, so one process per solver keeps each run
short and its output apart.
