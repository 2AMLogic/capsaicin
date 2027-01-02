# BSIM4 block and scalar evaluation per instance

[Issue #16](https://github.com/2AMLogic/capsaicin/issues/16) asks whether
the block evaluator is measurably faster than its scalar path. On this
shared x86-64 host, **none of the eight workloads showed a lower block
median in both run orders**. The performance criterion remains open.

## Results on x86-64

The times are median **nanoseconds of thread CPU time per instance**, with
the minimum and maximum in parentheses. Each path has 60 samples per row.
The ratio divides the unrounded scalar median by the block median. A value
above one favours the block. The last column shows the same ratio for each
order separately.

| PDK | Instances | Scalar, ns | Block, ns | Scalar / block | Scalar first / block first |
|---|---:|---:|---:|---:|---:|
| gf180mcu | 2 | 5,432 (4,161–5,593) | 5,414 (4,045–5,592) | 1.003 | 1.013 / 0.991 |
| gf180mcu | 64 | 5,332 (4,786–5,584) | 5,383 (4,930–6,219) | 0.991 | 0.987 / 0.999 |
| gf180mcu | 1,024 | 5,447 (4,865–5,664) | 5,457 (5,228–6,047) | 0.998 | 0.996 / 0.994 |
| gf180mcu | 4,096 | 6,041 (5,468–6,222) | 6,053 (5,520–6,246) | 0.998 | 0.978 / 1.003 |
| sky130 | 2 | 12,021 (11,569–12,747) | 12,005 (11,099–12,333) | 1.001 | 1.004 / 0.999 |
| sky130 | 64 | 12,003 (10,596–12,958) | 12,020 (11,706–12,411) | 0.999 | 1.007 / 0.961 |
| sky130 | 1,024 | 11,527 (10,148–13,044) | 11,798 (10,135–13,184) | 0.977 | 0.974 / 1.007 |
| sky130 | 4,096 | 11,547 (10,333–12,940) | 11,357 (10,231–12,736) | 1.017 | 0.990 / 1.021 |

The pooled ratios range from 0.977 to 1.017. The sample ranges overlap
in all eight rows. In six rows the faster path changed between rounds.
The largest apparent block advantage, sky130 at 4,096 lanes, went from
0.990 with scalar first to 1.021 with block first. The other two rows,
gf180mcu at 64 and 1,024 lanes, favoured scalar in both rounds. These
observations leave small differences unresolved. They give no basis for a
speed claim about other cards, processors or whole-circuit simulation.

Across all 960 recorded samples, both paths accepted every lane and
produced the same bits in all 25 output fields.

## What ran

The [benchmark](../../capsaicin/benches/bsim4_block/main.rs) shares its
[inputs](../../capsaicin/benches/bsim4_block/workload.rs) with the
[single-lane profile](bsim4-eval.md#conditions). Each block holds identical
nMOS instances at 27 °C. The [corpus manifest](../../corpus/manifest.toml)
pins both revisions. The fetch command verifies the trees against their
recorded digests.

| PDK | Model | Corner | W/L (µm) | Supply (V) | Source revision |
|---|---|---|---|---:|---|
| gf180mcu | `nfet_03v3` | typical | 10/1 | 3.3 | `b6866b82e2bd560a29f3576c19106ff7b8b41b10` |
| sky130 | `sky130_fd_pr__nfet_01v8` | tt | 1/0.15 | 1.8 | `f62031a1be9aefe902d6d54cddd6f59b57627436` |

With `i = 0…63` and `f = i/64`, the terminal voltages in volts are
`D = Vdd f`, `G = Vdd (1 − 0.7 f)`, `S = 0` and `B = −0.3 f`.
At two lanes one iteration takes 32 calls on successive pairs of biases.
At the other sizes it takes one call with the sequence repeated across
lanes. Each path reads the same prebuilt block and voltage arrays and
writes to the same preallocated output buffers.

- **Timed baseline.** `Block::evaluate_scalar` at capsaicin
  [`eceba6ea`](https://github.com/2AMLogic/capsaicin/commit/eceba6ea9159f03686246e36bb355806635df0c3).
  The comparison uses `Block::evaluate` in that same binary, including its
  normal [pair dispatch and scalar fallback](../bsim4.md#the-block-evaluator).
  This measures DC device evaluation alone. There is no circuit solve.
- **Checks.** Before each run the other path fills a separate reference
  buffer for every input. After each iteration, including warm-up, the
  benchmark requires successful status in every lane on both paths and
  compares every `Field::ALL` value by bits, including signed zero. It checks
  all calls before reusing any buffer. The [existing deck checks](../bsim4.md#the-block-evaluator)
  use ngspice 47 for correctness. Its build options are
  `--enable-osdi --with-x=no --with-readline=no --disable-openmp --disable-debug`
  ([oracle pin](../../tools/oracle/ngspice.lock)). Neither path times ngspice.
- **Timing.** One thread pinned to logical CPU 6, in a single process.
  `CLOCK_THREAD_CPUTIME_ID` brackets the call loop for one iteration.
  Library loading, setup, allocation and validation are outside the interval.
  Thread CPU time excludes scheduling delays. Other activity can still
  affect caches, clock frequency and contention for a physical core.
- **Repetitions.** At each size, scalar then block in round one, block then
  scalar in round two. For each of the four runs Criterion targets 1 s of
  warm-up and 5 s of measurement, extending the run where needed to collect
  30 samples. Divide each sample’s total time by its iteration count and by
  `max(64, lanes)` to get time per instance. Both rounds contribute equally
  to the pooled median and range. All samples are kept.
- **Host and build.** 2027-01-02, Intel Xeon Platinum 8488C, x86-64 KVM
  guest with 8 cores, 16 logical CPUs and 30.8 GiB of RAM, Linux
  7.0.0-1021-aws. No clock or governor setting was fixed. The one-minute
  load average was 61.52 at the start and 30.90 at the end.
  Rust 1.101.0 (`4fe83d837`), default optimized Cargo bench profile,
  baseline x86-64 (SSE2), no extra target flags. No AArch64 measurement
  host was available. The [CI smoke runs](../benchmarks.md#in-ci) on both
  architectures contribute no timings here.

## Reproduce

Run from a clean checkout of the measured commit on Linux with the
[oracle prerequisites](../../tools/oracle/README.md), Git, curl, rustup,
util-linux and jq installed. If CPU 6 is unavailable, choose another
logical CPU in the `taskset` command.

```sh
rustup toolchain install 1.101.0 --profile minimal --no-self-update
export RUSTUP_TOOLCHAIN=1.101.0 CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0
unset RUSTC_WRAPPER RUSTFLAGS
tools/oracle/ngspice --version
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
export CRITERION_HOME="$(mktemp -d)"
taskset --cpu-list 6 cargo bench --locked -p capsaicin --bench bsim4_block -- --warm-up-time 1 --measurement-time 5 --sample-size 30
(cd "$CRITERION_HOME" && jq -c '{id: (input_filename | split("/")[0]), iters, times}' bsim4_*/new/sample.json > bsim4-block.jsonl)
```

The last command collects iteration counts and total nanoseconds from
the fresh Criterion directory. To check the table without retiming, run
the following from the checkout containing this report and its [published
samples](bsim4-block.jsonl) with Python 3.10 or later. Use
`"$CRITERION_HOME/bsim4-block.jsonl"` as the argument for a new run.

```sh
python3 - docs/profile/bsim4-block.jsonl <<'PY'
import json, sys
from statistics import median

rows = {}
with open(sys.argv[1]) as lines:
    for row in map(json.loads, lines):
        _, pdk, n, order, path = row["id"].split("_")
        pairs = zip(row["times"], row["iters"], strict=True)
        rows[pdk, int(n), order, path] = [t / k / max(64, int(n)) for t, k in pairs]

def stats(x):
    return f"{median(x):,.0f} ({min(x):,.0f}–{max(x):,.0f})"

for pdk in ("gf180mcu", "sky130"):
    for n in (2, 64, 1024, 4096):
        a, b = [(rows[pdk, n, r, "scalar"], rows[pdk, n, r, "block"]) for r in "12"]
        scalar, block = a[0] + b[0], a[1] + b[1]
        ratios = [median(s) / median(d) for s, d in [(scalar, block), a, b]]
        print(f"| {pdk} | {n:,} | {stats(scalar)} | {stats(block)} | "
              f"{ratios[0]:.3f} | {ratios[1]:.3f} / {ratios[2]:.3f} |")
PY
```
