# Benchmarks

No capsaicin-against-reference number has been published. This file holds
the rules every published number follows and the results table; a number
appears there only when it meets them. A claim in the README is repeated here with its
full conditions.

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

## Results

No results have been published.

The nine timings in the Record of [`docs/verilog-a.md`](verilog-a.md) are
out of scope for this table: they time three in-engine forms of a toy
model, with no circuit and no reference run, so the `Reference` and `Ratio`
columns have nothing to hold. They carry the eight fields in that
document's own Record.

The timings in [`docs/solver.md`](solver.md) are likewise out of scope for
this table: they time the sparse LU factorizations on the SuiteSparse
Matrix Collection matrices named there, with no circuit and no reference
simulator run. They carry the fields stated in that document.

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
