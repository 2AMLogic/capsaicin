# Benchmarks

No capsaicin-against-reference number has been published. This file holds
the rules every published number follows and the results table; a number
appears there only when it meets them. A claim in the README is repeated here with its
full conditions. The harness that prints a run's fields is
`capsaicin-bench` ([below](#the-harness)).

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

Benchmarks run through [criterion] by `capsaicin-bench`
([`capsaicin-bench/README.md`](../capsaicin-bench/README.md)), a workspace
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
  command:     cargo bench -p capsaicin-bench --bench placeholder
  timed:       the dot product alone, …
  repetitions: criterion samples each benchmark; …
  date:        <YYYY-MM-DD>
```

[criterion]: https://crates.io/crates/criterion

### Running it

From the root of the workspace:

```sh
cargo bench -p capsaicin-bench --bench placeholder
```

Criterion's arguments follow a `--`, and the record's `command:` line
repeats them: `-- --sample-size 10` cuts the samples. `RUSTFLAGS` is part of
the line when it is set, so a run built with `-C target-cpu=native` says so.
The reference line asks `tools/oracle/ngspice --version`, which builds the
oracle on first use. `CRITERION_HOME` moves where criterion keeps its
samples.

`cargo bench` with no arguments runs every bench target of the workspace. The
`scalar_call` target predates the harness and keeps the record of its own in
[`docs/verilog-a.md`](verilog-a.md).

### In CI

[`.github/workflows/bench.yml`](../.github/workflows/bench.yml) runs on every
pull request and on every push to `main`, on the two architectures of
`ci.yml`, with the samples cut to what a smoke test needs:

```sh
cargo bench -p capsaicin-bench --bench placeholder -- --warm-up-time 1 --measurement-time 2 --sample-size 10
```

The run proves that the harness builds and completes and that the record
prints. A time from it is not a measurement: a shared runner's hardware is
in no row of the results table and is not the same from one run to the next,
so no number from CI is published. On a pull request the run builds the
merge of the pull request into `main`, and the record names that merge
commit. The `cargo test` job of `ci.yml` runs no benchmark:
`cargo test --workspace` builds and runs no bench target, and
`capsaicin/tests/ci_workflow.rs` holds both that job and the command above to
this section.

### Adding a benchmark

1. Declare the target in the crate's `Cargo.toml` with `harness = false`, and
   make `capsaicin-bench` a dev-dependency of that crate.
2. In `benches/<name>.rs`, call `capsaicin_bench::run` once from `main` with
   the target's name, a `Subject` whose three fields say what is measured,
   and the closure that registers the benchmarks on criterion.
3. Name the target in the command of `bench.yml`, so CI runs it. The test
   above fails until this document gives the same command.

A number leaves a transcript for the results table only when every field is
answered and the run meets the sections above: the harness prints the
record, it does not judge it.

## Results

No results have been published.

The nine timings in the Record of [`docs/verilog-a.md`](verilog-a.md) are
out of scope for this table: they time three in-engine forms of a toy
model, with no circuit and no reference run, so the `Reference` and `Ratio`
columns have nothing to hold. They carry the eight fields in that
document's own Record.

| Date | Circuit | Hardware | Threads | capsaicin | Reference | Time (s) | Ratio | Command |
|---|---|---|---|---|---|---|---|---|

- **Threads** and **Time (s)** read `capsaicin / reference`. A time is the
  median of the stated number of runs, process start to exit, unless the
  row says otherwise.
- **capsaicin** is the commit. **Reference** is the pinned ngspice version,
  and for a sweep the arrangement it ran in.
- **Ratio** is the reference time divided by the capsaicin time; above 1
  means capsaicin was faster.

The sweep benchmark, with its circuits and its two reference arrangements,
is specified in #23 and added here. Phase timings of the reference go to
`docs/profile.md` (#10) and the solver comparison to `docs/solver.md`
(#15); the same eight fields apply to every number in them.
