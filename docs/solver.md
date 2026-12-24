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
largest in the matrix, and the smallest ratio of a pivot to the largest
entry of its reduced column; when that ratio falls below the threshold,
`needs_refactor()` is true and a new `factor` chooses new pivots.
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

1. **Matrices.** Public circuit-simulation matrices of the SuiteSparse
   Matrix Collection, listed below with their size and entries. The matrices
   from this project's deck corpus are not among them: on 2026-12-15 the
   corpus (#9), the parser (#13) and the MNA assembly (#14) are not on
   `main`, and the pinned ngspice has no command that writes its matrix, so
   no deck could be turned into a matrix. That measurement is the first item
   under [Not covered](#not-covered).
2. **Hardware.** Intel Xeon Platinum 8488C, 8 cores and 16 threads, 61 GB of
   memory, on an AWS shared worker with other jobs running. No clock or
   governor setting was fixed.
3. **Thread count.** One thread per side: `faer` is built without `rayon`
   and runs with `Par::Seq`; the in-house solver has no threading.
4. **Versions.** `faer` 0.24.4 from crates.io; rustc 1.100.0
   (0ef1bc386 2026-11-09) on the stable channel named by
   `rust-toolchain.toml`; the capsaicin commit is the one that adds this
   file; no `RUSTFLAGS`, so the x86-64 baseline.
5. **Command.** Listed under [Reproducing](#reproducing), from a clean
   checkout.
6. **What is timed.** Each phase on its own, with `Instant::now` around the
   one call: `analyze` from the pattern to the symbolic phase, `factor` from
   the values to the numeric factors including their allocation,
   `refactor` the same values into the existing factors, `solve` one
   right-hand side with the factors of the last refactorization. Reading the
   file, the residual check and the batch methods' own checks are outside
   the timed regions. The right-hand side is the same deterministic vector
   for both solvers.
7. **Repetitions.** Seven runs per phase for the matrices up to 105,676
   rows and for the batch, three for the two larger ones; the median and the
   minimum are reported.
8. **Date.** 2026-12-15.

**Caveat on the in-house `refactor` and `refactor_batch` figures.** They were
taken with a per-block debug lookup (`std::env::var`) inside
`LeftLooking::refactor`, which has since been removed. That lookup ran once
per diagonal block per refactorization (about 112 ns each), so the in-house
`refactor` and `refactor_batch` columns are upper bounds on the committed
code, most of all on matrices whose block triangular form is rich in small
blocks. The `faer` figures and every other column are unaffected. The
re-measurement is the second item under [Not covered](#not-covered).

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

## Results

Times in milliseconds, median (minimum). The relative residual is
`‖b − A x‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞)`. Pivot growth is reported for the
in-house solver only.

The Pivot growth column was measured before `max_abs_u` was corrected to
cover only the entries of `U` and the diagonal: it took the largest
magnitude over `U`, the diagonal and the `L` multipliers, so it can
overstate the growth of a matrix with small entries. It has not been
re-measured, and is not max |U| / max |A| as defined above until it is.
Timings and residuals are unaffected.

| Matrix | Solver | `analyze` | `factor` | `refactor` | `solve` | Relative residual | Pivot growth |
|---|---|---:|---:|---:|---:|---:|---:|
| `fpga_dcop_06` | left-looking | 0.879 (0.851) | 0.235 (0.226) | 0.059 (0.058) | 0.014 (0.014) | 4.8e-18 | 1.35 |
| `fpga_dcop_06` | `faer` | 0.810 (0.781) | 0.366 (0.331) | 0.313 (0.281) | 0.011 (0.010) | 6.4e-18 | — |
| `memplus` | left-looking | 111.0 (108.8) | 10.5 (10.1) | 3.29 (3.21) | 0.283 (0.261) | 1.2e-17 | 5.60 |
| `memplus` | `faer` | 40.9 (39.4) | 822.7 (813.4) | 765.7 (757.0) | 12.08 (11.99) | 2.0e-17 | — |
| `bcircuit` | left-looking | 283.1 (281.0) | 369.7 (367.7) | 128.5 (125.0) | 3.58 (3.43) | 8.0e-19 | 1.00 |
| `bcircuit` | `faer` | 53.2 (52.3) | 80.4 (77.8) | 67.3 (65.5) | 1.85 (1.74) | 1.3e-18 | — |
| `hcircuit` | left-looking | 159.2 (157.6) | 41.0 (40.4) | 12.1 (11.9) | 2.03 (1.96) | 3.0e-18 | 11.31 |
| `hcircuit` | `faer` | 55.0 (53.8) | 269.6 (258.3) | 230.5 (226.1) | 12.49 (11.02) | 1.0e-18 | — |
| `scircuit` | left-looking | 904.7 (902.0) | 6789 (6706) | 2621 (2594) | 18.65 (16.56) | 2.9e-18 | 0.93 |
| `scircuit` | `faer` | 210.9 (210.5) | 243.2 (232.4) | 184.6 (181.7) | 17.19 (16.01) | 2.5e-18 | — |
| `ASIC_320ks` | left-looking | 17876 (16426) | 24430 (24216) | 12173 (11984) | 37.29 (37.21) | 1.3e-32 | 1.00 |
| `ASIC_320ks` | `faer` | 387.2 (380.5) | 80081 (77284) | 82312 (79428) | 331.9 (331.9) | 9.2e-33 | — |

The batch: 53 value sets that share the 430-row pattern of the oscillator.

| Solver | `factor_batch` | `refactor_batch` | `solve_batch` | Worst relative residual |
|---|---:|---:|---:|---:|
| left-looking | 7.60 (7.24) | 1.84 (1.78) | 0.33 (0.32) | 9.4e-19 |
| `faer` | 5.14 (5.10) | 4.16 (4.04) | 0.21 (0.20) | 1.0e-18 |

## Decision

The decision rests on the columns that repeat inside a Newton loop,
`refactor` and `solve`, and it names every exception:

- `refactor`: the in-house solver takes less time on `fpga_dcop_06` (5
  times), `memplus` (230 times), `hcircuit` (19 times), `ASIC_320ks` (6.8
  times) and the oscillator batch (2.3 times); `faer` takes less on
  `bcircuit` (1.9 times) and `scircuit` (14 times).
- `solve`: the in-house solver on `memplus` (43 times), `hcircuit` (6 times)
  and `ASIC_320ks` (8.9 times); `faer` on `fpga_dcop_06` (1.3 times),
  `bcircuit` (1.9 times) and the batch (1.6 times); the same on `scircuit`.
- `factor` (the first factorization with fresh pivots): the in-house solver
  is ahead on `fpga_dcop_06`, `memplus`, `hcircuit` (6.6 times) and
  `ASIC_320ks`, `faer` on `bcircuit` (4.6 times) and `scircuit` (27.9
  times), where the depth-first search that finds each column's pattern,
  done once per `factor`, dominates.
- `analyze`: `faer`'s COLAMD is faster on every matrix: by 1.09 times on
  `fpga_dcop_06`, 2.7 times on `memplus`, 2.9 times on `hcircuit`, 5.3 times
  on `bcircuit`, 4.3 times on `scircuit` and 46 times on `ASIC_320ks`, where
  the plain minimum-degree ordering over an explicit elimination graph takes
  0.9 s on `scircuit` and 18 s on `ASIC_320ks`. Analysis runs once per pattern, so
  this matters for a job of one variant and not for a sweep of thousands,
  and it is the first thing to replace.

Neither solver wins every matrix: `bcircuit` and `scircuit` go to `faer` by
a wide margin, `memplus`, `hcircuit` and `ASIC_320ks` to the in-house solver
by a wider one. The in-house left-looking LU is the solver behind the trait
by default because it takes the per-iteration path on four of the six
matrices and on the batch, because it keeps its pivots and reports their
growth, and because it is the one this project can change. `faer` stays
behind the same trait as the alternative a caller can pick per pattern and
as the reference the next changes to the in-house solver are measured
against.

Both solvers pass the same tests against dense LU, on random matrices whose
magnitudes span fourteen decades, and the counting allocator in
`capsaicin/tests/solver_alloc.rs` sees no allocation in either solver's
`refactor` or `solve`. The `faer` side of both runs with the `faer` feature
(`cargo test -p capsaicin --features faer`); without the flag, the same
command runs the in-house side alone.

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

## Findings observed, not pinned by a test

These two are true of the versions measured, but no test constructs them;
the first is exercised only by the batch benchmark and the second rests on
an observation.

- In a batch, a value set whose pivot is exactly zero under the pivots of
  another member fails with `FactorizeError::Singular`; the Newton loop
  factors that member afresh. The batch benchmark refactorizes every member
  with its own values for that reason.
- `faer` 0.24.4 factors the rank-one matrix `[[1, 1], [1, 1]]` without an
  error, where the in-house solver reports `Singular { column: 1 }`. A
  caller that relies on `faer` rejecting a singular matrix gets a solution
  with a residual of order one instead.

## Not covered

- **Matrices from the deck corpus.** The first increment of this comparison
  waits on the parser and the MNA assembly; once they land, the same
  benchmark runs on corpus decks with their circuits named in the table.
- **A re-measurement of the in-house `refactor` and `refactor_batch`
  columns** without the removed debug lookup (see the caveat under
  [Method](#method)). The `refactor` decision below may narrow, and the
  `bcircuit` exception in particular may change; kept on #15's checklist.
- **A re-measurement of the Pivot growth column** with `max_abs_u` as
  corrected (see the note under [Results](#results)); until it is done the
  column is not max |U| / max |A| as defined above. Kept on #15's checklist.
- **Complex values** for AC analyses, which share the real pattern.
- **A threaded or GPU batch.** `factor_batch`, `refactor_batch` and
  `solve_batch` are sequential loops; the measurement that justifies a
  parallel backend is #23's.
- **The ordering and the kernel of the in-house solver.** AMD or COLAMD in
  place of the plain minimum degree, and supernodes or a column-count
  symbolic phase in place of the per-column depth-first search, are each a
  measured change to make after this baseline.
- **The reference simulator.** No time of ngspice on the same matrices is
  reported: this is a comparison of two solvers behind one trait, and a
  number against the oracle needs the oracle's own matrices (the item above).

## Reproducing

From a clean checkout, with the matrices downloaded into a directory outside
the tree:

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
cargo bench --features capsaicin/faer --bench solver -- \
  --dir matrices --batch matrices/oscil --repeats 7
cargo bench --features capsaicin/faer --bench solver -- \
  --dir matrices-large --repeats 3 --only left-looking
cargo bench --features capsaicin/faer --bench solver -- \
  --dir matrices-large --repeats 3 --only faer
```

`--features capsaicin/faer` enables the comparison solver, which the
`solver` benchmark requires: `cargo bench` skips it in a default build.
`matrices-large` holds the last two matrices (`scircuit` and `ASIC_320ks`);
the first command times the other four and the batch (`load_dir` reads every
`.mtx` in the directory it is given, non-recursively, so `oscil` is not
picked up as a matrix). The benchmark prints the tables above, in the
order of the matrix names. `--only` runs one solver, which is how the two
larger matrices were timed: the in-house solver takes half a minute per
phase and `faer` several minutes on `ASIC_320ks`, so one process per solver
kept each run inside its timeout.
