# Benchmarks

No capsaicin-against-reference number has been published. This file holds
the rules every published number follows and the results table; a number
appears there only when it meets them. A claim in the README is repeated here with its
full conditions. The harness that prints a run's fields is
`capsaicin-criterion` ([below](#the-harness)).

## What a published number carries

Every performance number in this repository, in the README, under `docs/`
or in a pull request that justifies an optimization, names:

1. **The circuit.** The deck, by its entry in `corpus/manifest.toml` or
   its path in the tree; its device and node counts; the analysis and its
   settings (sweep range, stop time and maximum step, frequency range).
2. **The hardware.** CPU model, core count and memory; for a GPU run, the
   GPU model. Any clock or governor setting that was fixed.
3. **The thread count.** How many threads each side ran with, and how that
   was fixed.
4. **The versions.** The pinned ngspice version and build options that
   `tools/oracle/ngspice --version` prints (#6); the capsaicin commit, and
   the rustc version and target-cpu flags where they are not the defaults.
5. **The command.** The exact command line, run from a clean checkout, with
   any environment it needs.
6. **What is timed.** Where the clock starts and stops, and whether
   start-up, parsing and output are inside the timed region.
7. **The repetitions.** How many runs, and the statistic reported: the
   median, with the minimum and maximum.
8. **The date.** The day the measurement ran.

## Comparing with the reference

ngspice is the oracle, and a comparison is only as good as the reference
run it measures against.

- Both sides run on the same host in the same session, on the same deck
  with the same settings.
- The reference is run the way a user runs it for that workload, at its
  best, and the arrangement is named: one process per variant, or one
  process driving the variants in its control language.
- Each side's time covers the same work. A time that includes the
  reference's start-up and parsing includes capsaicin's.
- Both absolute times are given. A ratio never stands alone.

## Measure before optimizing

An optimization lands with the same measurement before and after, from the
same command on the same host. SIMD, threading and GPU work follows a
committed profile that shows where the time is, never an estimate.

## The harness

Benchmarks run through [criterion] by `capsaicin-criterion`
([`capsaicin-criterion/README.md`](../capsaicin-criterion/README.md)), a workspace
crate. Its entry point prints the record of a run before criterion prints a
number: the eight fields above, one line each, read from the host, the
checkout and the pinned oracle. After the last benchmark it prints the
median, minimum and maximum per-iteration time of each benchmark's samples,
the statistic the protocol reports; criterion's own line is a mean with a
confidence interval. A field the host cannot answer prints as `unknown`, and
a reference that cannot be read prints as `unresolved` with the reason. A
run with either is not published.

The placeholder benchmark takes the dot product of two fixed vectors, with no
simulator code in the timed region. It is there to run the harness, and its
numbers go in no table. A run of it prints a record of this shape, with the
long fields cut here:

```
capsaicin benchmark record (docs/benchmarks.md)
  circuit:     none. The placeholder runs no deck: …
  hardware:    <CPU model>; <N> logical CPUs; <size> GiB memory; x86_64 linux <kernel>
  threads:     1: a plain iterator loop that starts no threads; …
  capsaicin:   <commit>
  rustc:       rustc <version>; target features: none beyond the baseline
  reference:   ngspice <version>; configure <options>; pin <url>
  command:     cargo bench -p capsaicin-criterion --bench placeholder
  timed:       the dot product alone, …
  repetitions: criterion samples each benchmark; …
  date:        <YYYY-MM-DD>
```

[criterion]: https://crates.io/crates/criterion

### Running it

From the root of the workspace:

```sh
cargo bench -p capsaicin-criterion --bench placeholder
```

The record's `command:` line is captured, not rebuilt: it is every argument
of the `cargo bench` process that started the benchmark, on both sides of any
`--`, behind the variables of that process's environment that change the build
(`RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_TARGET_*`, `CARGO_PROFILE_*`,
`CARGO_BUILD_*`, `CARGO_UNSTABLE_*`, `CARGO_INCREMENTAL`, the `RUSTC*`
overrides and `RUSTUP_TOOLCHAIN`, which is where `cargo +toolchain` arrives).
The line prints `unreproducible`, with the reason, where the parent is not
`cargo bench` (the binary run by hand, under another runner or through a cargo
alias), where the host does not let a process read its parent (only Linux
does), or where a value cannot be written on one line (several flags in
`CARGO_ENCODED_RUSTFLAGS`). Such a run is not published. The line is for the
directory the command was typed in and a POSIX shell. Cargo configuration
files are not part of it: one outside the checkout, such as
`$CARGO_HOME/config.toml`, has to be absent or the same where it is replayed.
The reference line asks `tools/oracle/ngspice --version`, which builds the
oracle on first use. `CRITERION_HOME` moves where criterion keeps its
samples.

`cargo bench` with no arguments also runs `bsim4_block`. Set the two PDK
directories as in [the CI commands](#in-ci) first. The `scalar_call` target
predates the harness and keeps the record of its own in
[`docs/verilog-a.md`](verilog-a.md).

### In CI

[`.github/workflows/bench.yml`](../.github/workflows/bench.yml) runs on every
pull request and on every push to `main`, on the two architectures of
`ci.yml`, with the samples cut to what a smoke test needs:

```sh
cargo bench -p capsaicin-criterion --bench placeholder -- --warm-up-time 1 --measurement-time 2 --sample-size 10
```

The BSIM4 smoke run fetches and selects the two corpus pins on each host.
It runs all eight workloads and checks every lane of both paths.

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
cargo bench -p capsaicin --bench bsim4_block -- --warm-up-time 0.1 --measurement-time 1 --sample-size 10
```

Before the benchmarks, the job replays a recorded command. This test
launches a bench target and a plain `cargo test` skips it.

```sh
cargo test -p capsaicin-criterion --test replay -- --ignored
```

The run proves that the harness builds and completes and that the record
prints. A time from it is not a measurement: a shared runner's hardware is
in no row of the results table and is not the same from one run to the next,
so no number from CI is published. On a pull request the run builds the
merge of the pull request into `main`, and the record names that merge
commit. The `cargo test` job of `ci.yml` runs no benchmark:
`cargo test --workspace` builds and runs no bench target, and
`capsaicin/tests/ci_workflow.rs` holds that job and the two benchmark
commands to this section.

### Adding a benchmark

1. Declare the target in the crate's `Cargo.toml` with `harness = false`, and
   make `capsaicin-criterion` a dev-dependency of that crate.
2. In `benches/<name>.rs`, call `capsaicin_criterion::run` once from `main` with
   a `Subject` whose three fields say what is measured, and the closure that
   registers the benchmarks on criterion.
3. Name the target in the command of `bench.yml`, so CI runs it. The test
   above fails until this document gives the same command.

A number leaves a transcript for the results table only when every field is
answered and the run meets the sections above: the harness prints the
record, it does not judge it.

## Results

No capsaicin-against-reference number has been published. The reference side
of the sweep benchmark has its baseline; it is below, under "Reference
baseline of the sweep benchmark".

The [BSIM4 block benchmark](profile/bsim4-block.md) compares the per-instance
cost of `Block::evaluate` with `Block::evaluate_scalar` on two pinned
cards. It records both paths and both run orders separately. Like the
other in-engine measurements below, it has no reference simulator timing.

The nine timings in the Record of [`docs/verilog-a.md`](verilog-a.md) are
out of scope for this table: they time three in-engine forms of a toy
model, with no circuit and no reference run, so the `Reference` and `Ratio`
columns have nothing to hold. They carry the eight fields in that
document's own Record.

The timings in [`docs/solver.md`](solver.md) are likewise out of scope for
this table: they time the sparse LU factorizations on the SuiteSparse
Matrix Collection matrices named there and on the DC operating-point
matrices of the corpus's linear decks, with no analysis run and no
reference simulator run. They carry the fields stated in that document.

| Date | Circuit | Hardware | Threads | capsaicin | Reference | Time (s) | Ratio | Command |
|---|---|---|---|---|---|---|---|---|

- **Threads** and **Time (s)** read `capsaicin / reference`. A time is the
  median of the stated number of runs, process start to exit, unless the
  row says otherwise.
- **capsaicin** is the commit. **Reference** is the pinned ngspice version,
  and for a sweep the arrangement it ran in.
- **Ratio** is the reference time divided by the capsaicin time; above 1
  means capsaicin was faster.

Phase timings of the reference go to `docs/profile.md` (#10) and the solver
comparison to `docs/solver.md` (#15); the same eight fields apply to every
number in them.

## The sweep benchmark

A sweep benchmark is a circuit, a job over it and an arrangement of the
reference. `capsaicin-bench` runs the reference side and writes one JSON
report per circuit, job and arrangement, holding the eight fields above; the
engine's side, when it exists, is run by the same tool into the same report,
so a row of the table is two files side by side. The method:

### The circuits

Two sky130 decks under `capsaicin-bench/benchmarks/sky130/`, on the sky130A
library that `2AMLogic/pdks` pins at the commit `tools/oracle/ngspice.lock`
names. Each is a valid ngspice deck with hooks: the `.lib` line whose section
is the corner, a `.temp` line, a `.param` line for the supply, and `.meas`
cards for what every variant reports.

| Deck | Circuit | Devices, unknowns | Analysis | Reports |
|---|---|---|---|---|
| `inverter.sp` | one inverter (nFET 0.5/0.15 µm, pFET 1.0/0.15 µm) into 5 fF, flipped twice by a pulse with 100 ps edges | 2 BSIM4, 12 equations | `.tran 10p 8n` | `vlow`, `vhigh`, `tpd_fall`, `tpd_rise` |
| `inverter-chain.sp` | 33 such inverters, each into 10 fF, flipped twice | 66 BSIM4, 236 equations | `.tran 20p 40n` | `vlow`, `vhigh`, `td_fall`, `td_rise` |

The inverter is the smallest analysis a real PDK circuit has, so what a
variant spends before its first timepoint is most of its time. The chain has
sixty times its analysis and still spends most of a variant on the library,
as the standalone column of the results shows. A circuit whose analysis
dominates the library needs thousands of devices; it is to come from the
corpus (#9), and until it does the table has no such row.

### The jobs

| Job | Variants | What each binds |
|---|---|---|
| `monte-carlo-1000.sweep` | 1,000 | one mismatch sample of section `tt_mm` at 27 °C and 1.8 V; sample k draws with seed 1 + k |
| `corners.sweep` | 45 | one of `tt, ss, ff, sf, fs`, one of −40, 27, 125 °C and one of 1.62, 1.8, 1.98 V |

### The two reference arrangements

- **processes**: one `ngspice -b -n` process per variant, as a user who runs
  a sweep from a shell has them, with every core busy: one process per
  physical core at a time, since the pinned oracle is built without OpenMP
  and its transient is one thread. Each derived deck ends in a control block
  that `setseed`s the sample, `reset`s, `run`s, measures with `meas` and
  prints `VARIANT <id> <values>`.
- **loop**: one process whose control block drives every variant. When a
  variant's deck differs from the one before it, the block `source`s it,
  which reads the deck and the library again; when only the seed differs, it
  `setseed`s and `reset`s, which evaluates the loaded deck again and reads
  nothing; then `run` and the same measurements. A Monte Carlo is therefore
  one library read and a thousand resets, and a corner grid is a library
  read per variant.

Two facts about the pinned oracle decide the second arrangement, each
measured with it: `reset` followed by `run` does not read a file again, and
`setseed` takes effect only at the next `reset`. So both arrangements seed
and reset before every sample, and for the same seed they print the same
figures of merit.

### What is timed

The clock is process start to exit, on the wall: start-up, reading the deck
and its library, the analysis, the measurements and the output are all
inside. For **processes** it starts before the first spawn and stops at the
last exit; for **loop** at the one spawn and the one exit. Writing the
derived decks happens before the clock and is not timed; on the engine's
side the clock will run from reading the job file to the last result written,
which is the same work. The oracle binary is called directly, without the
`tools/oracle/ngspice` wrapper, so that no wrapper start-up or version check
is charged to a variant.

### Repetitions

Three runs, the median with the minimum and the maximum, for every
measurement but one: the 1,000-process Monte Carlo runs once, since its
total is the sum of a thousand per-variant times whose median, minimum and
maximum the report gives on their own, and a host quiet enough to publish
does not move that sum between runs by more than the per-variant spread
already shows.

### Hardware reporting

The report reads the CPU model, the physical core count, the logical CPU
count, the memory and the kernel release from `/proc`, the frequency governor
of the first CPU where it is readable, and the one-minute load average when
the measurement starts and when it ends. A number is published with the
load average it saw; a run on a host whose load average was above one per
physical core was not alone and is not published.

### Fairness rules

1. Both arrangements run the same derived decks, the same oracle binary, the
   same job, on the same host in the same session, and both compute all N
   variants. A variant that prints no figures of merit fails the run
   (exit 3): a fast run that skipped variants is not a result.
2. The two arrangements must agree: the runner compares every variant's
   figures of merit and fails (exit 4) beyond `1e-9` relative. A sweep whose
   corners do not move the figures of merit, or whose samples are all one
   sample, is caught here before any time is read.
3. Every core busy means one process per physical core. A second process on
   a sibling hyperthread adds little to floating-point work, and the count
   is published with the number.
4. The loop arrangement runs on one core, so its wall time is not a
   like-for-like comparison with the process arrangement on a many-core
   host. The engine is compared with both, and the faster of the two for a
   job is the time to beat: for a Monte Carlo that is the loop, for a corner
   grid on more than one core the processes.
5. The reference's time includes its start-up and its library reading, so
   the engine's includes its parse, and nothing that is part of a user's
   run is taken out of either.
6. Both absolute times are given with every ratio, and a ratio is only
   between measurements whose reports name the same host, library, oracle
   and job.

### Reference baseline of the sweep benchmark

Measured 2026-12-15 on the two circuits and the two jobs, with the
deviations from the protocol listed below. Every variant produced its figures
of merit in every measurement. The two arrangements' figures of merit were
compared off-report, because no report carries an `agreement` block (see the
deviations): the `values` arrays of each row pair, compared variant by
variant, differ by at most 0 relative, with no variant outside `1e-9`, over
all 4 × (45 or 1,000) variants, and no two variants of a job are alike. The
reports, one per row, are committed under
`capsaicin-bench/benchmarks/baseline/sky130/`.

**Deviations from the protocol.** The baseline predates the runner's
`--arrangement both` measurement and does not satisfy fairness rules 1, 2 and
6 as written:

- Each of the eight reports is a separate single-arrangement invocation on a
  separate host of the same model, so a row pair was not measured on one host
  in one session (rule 1). The reports show the same CPU model, core counts and
  kernel on every host and a memory size within 20 KiB; the oracle is built
  from one pin, but its configure options are not in the reports (see
  Versions), and each host's oracle binary has its own digest.
- The runner compares arrangements only when both run in one invocation, so
  every report's `agreement` is `null` and the exit-4 check did not run
  (rule 2). The off-report comparison above stands in for it.
- A ratio is therefore between measurements on different hosts of one model,
  not on one host (rule 6). The ratios below are indicative at that grain; a
  ratio that is to be published as a result is re-measured with
  `--arrangement both` on one host, which also fills `agreement`.

- **Circuits**: `inverter.sp` (2 BSIM4 devices, 12 equations, `.tran 10p 8n`)
  and `inverter-chain.sp` (66 BSIM4 devices, 236 equations, `.tran 20p 40n`),
  on the sky130A library the pin names; the SHA-256 of its entry file
  `sky130.lib.spice` is `17c208a699228f5acb87bf59c09c22a4c4d3937b6766b4957737d34e8e075f64`.
- **Hardware**: one host per measurement, used by nothing else: Intel Xeon
  Platinum 8488C, 8 physical cores and 16 logical CPUs, 61.8 GiB of memory,
  Linux 7.0.0-1021-aws. No clock or governor setting was fixed. The
  one-minute load average was 1.3 to 4.4 when a measurement started, which is
  what the host's own setup leaves behind, and 6.1 to 6.7 when the
  eight-process arrangement ended, which is the eight processes themselves;
  the loop arrangement ended at 1.0.
- **Threads**: eight for `processes`, one process per physical core; one for
  `loop`. The oracle is built without OpenMP, so each of its processes is one
  thread.
- **Versions**: the pinned ngspice of `tools/oracle/`, built on each host from
  the pin with the configure options `tools/oracle/ngspice.lock` names, so the
  source is one and each host's binary has its own digest; capsaicin-bench in
  release mode, from the commit that holds these reports. The reports record
  the oracle's binary and its digest but not the pin or the configure options
  (`versions.pin` and `versions.configure` are `null`): their invocations
  named the built binary with `--ngspice` rather than the `tools/oracle/ngspice`
  wrapper that reports them. A run of the script as committed records both.
- **Command**: the recorded `command.argv` of each report, which has the form
  `capsaicin-bench --deck <deck> --job <job> --arrangement <name> --repeats <n>
  --ngspice <built oracle binary> --output <report>`, run on a host where the
  script had fetched and checked the pinned library. The committed
  `scripts/sweep-baseline.sh --deck <deck> --job <job> --arrangement <name>
  --repeats <n> --output <report>` runs the same measurement through the
  wrapper, with `SKY130_A` unset so that it fetches and checks the pinned
  library itself.
- **Timed region**: process start to exit, start-up, library reading,
  analysis, measurement and output inside; the derived decks written before.
- **Repetitions**: three, the median with the minimum and the maximum, except
  the 1,000-process Monte Carlo, which ran once.
- **Date**: 2026-12-15.

| Circuit | Job | Arrangement | Threads | Variants | Time (s), median (min–max) | One variant's process (s), median (min–max) | Report |
|---|---|---|---|---|---|---|---|
| `inverter.sp` | Monte Carlo, 1,000 samples | processes | 8 | 1,000 of 1,000 | 1170.4 (one run) | 9.34 (8.98–10.04) | `inverter/monte-carlo-1000.processes.json` |
| `inverter.sp` | Monte Carlo, 1,000 samples | loop | 1 | 1,000 of 1,000 | 71.2 (69.4–72.7) | | `inverter/monte-carlo-1000.loop.json` |
| `inverter.sp` | corners, 45 | processes | 8 | 45 of 45 | 55.2 (55.1–55.3) | 9.23 (9.10–9.32) | `inverter/corners.processes.json` |
| `inverter.sp` | corners, 45 | loop | 1 | 45 of 45 | 456.8 (456.2–457.1) | | `inverter/corners.loop.json` |
| `inverter-chain.sp` | Monte Carlo, 1,000 samples | processes | 8 | 1,000 of 1,000 | 1235.3 (one run) | 9.82 (9.61–10.29) | `inverter-chain/monte-carlo-1000.processes.json` |
| `inverter-chain.sp` | Monte Carlo, 1,000 samples | loop | 1 | 1,000 of 1,000 | 814.6 (795.7–817.9) | | `inverter-chain/monte-carlo-1000.loop.json` |
| `inverter-chain.sp` | corners, 45 | processes | 8 | 45 of 45 | 59.8 (59.4–60.2) | 10.02 (9.90–10.18) | `inverter-chain/corners.processes.json` |
| `inverter-chain.sp` | corners, 45 | loop | 1 | 45 of 45 | 466.9 (466.8–468.0) | | `inverter-chain/corners.loop.json` |

What one variant costs on its own, from the same reports: the first variant's
deck run once under the oracle's accounting.

| Deck | Alone (s) | Reading the deck and library (s) | Analysis (s) | Equations | Lines read |
|---|---|---|---|---|---|
| `inverter.sp` | 8.97 to 9.45 | 8.91 to 9.39 | 0.005 | 12 | 18 144 |
| `inverter-chain.sp` | 9.34 to 9.77 | 8.74 to 9.13 | 0.28 to 0.30 | 236 | 34 209 |

- **The library is the reference's sweep cost.** One process takes 9.0 to
  10.3 s whatever the circuit, and the oracle's own accounting puts 8.7 to
  9.4 s of that in reading sky130's library. The analysis is 0.05% of a
  variant for the inverter and 3% for the chain.
- **A Monte Carlo in one process is the time to beat.** The loop reads the
  library once and resets a thousand times. For the inverter that is 71.2 s,
  about 62 ms a sample after the read, where a thousand processes on eight
  cores take 1170.4 s: the loop is about 16 times faster than the processes (a cross-host ratio, see the deviations) the
  epic's criterion is stated against, and an engine that only shared the
  parse would still be even with it. For the chain a reset and a run cost
  0.8 s a sample, three times the analysis the accounting reports for a run
  on its own, so the loop takes 814.6 s and is only 1.5 times faster than the
  processes; the engine's case there is the batched evaluation, not the
  parse.
- **A corner grid is read per variant in one process.** Every corner is a
  `source`, so the loop takes 456.8 s against 55.2 s for the processes on
  eight cores.

