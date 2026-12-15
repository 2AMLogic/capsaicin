# capsaicin-bench

The reference side of the sweep benchmark. A job file's axes over a benchmark
deck define N variants; `capsaicin-bench` derives one deck per variant, runs
them under the pinned ngspice oracle in the two reference arrangements of
[`docs/benchmarks.md`](../docs/benchmarks.md#the-sweep-benchmark), and reports
the timings as JSON with everything a published number has to carry.

```
cargo run -p capsaicin-bench -- variants --job capsaicin-bench/benchmarks/sky130/corners.sweep
cargo run -p capsaicin-bench -- run --deck capsaicin-bench/benchmarks/sky130/inverter.sp \
    --job capsaicin-bench/benchmarks/sky130/corners.sweep --library $SKY130_A/libs.tech/ngspice/sky130.lib.spice
cargo run -p capsaicin-bench -- derive --deck ... --job ... --variant 7
```

`scripts/sweep-baseline.sh` wraps `run` with everything a baseline needs on a
fresh host: the oracle from its pin, a toolchain when the host has none, and
the pinned sky130A library when `SKY130_A` is unset.

## The deck and its hooks

A benchmark deck is a valid ngspice deck that runs on its own. The lines a
sweep rewrites are its hooks:

- the `.lib` line of the swept library, whose section is the corner;
- the `.temp` line;
- a `.param` line defining each swept parameter;
- the `.meas` cards, the figures of merit every variant reports.

The deck carries no `.control` block: the runner supplies it. A relative
`.lib` path is resolved against the deck's directory, or replaced by
`--library`. The decks are in [`benchmarks/`](benchmarks); each puts sky130A
beside itself by convention, so a symbolic link is enough to run one alone.

## The job file

Dot-cards, one axis per line, as `docs/sweeps.md` proposes:

```
.sweep lib=sky130.lib.spice:tt,ss,ff,sf,fs
.sweep temp=-40,27,125
.sweep param=vdd 1.62 1.8 1.98
.sweep param=cl from=5 to=10 step=5
.sweep monte_carlo count=1000 seed=1 variation=mismatch
```

The variants are the Cartesian product of the axes in order, the Monte Carlo
axis last: sample k at corner c is variant `c * count + k` and draws with
seed `seed + k`.

## The arrangements

- **processes**: one `ngspice -b -n` process per variant, one per physical
  core at a time. Each derived deck ends in a control block that seeds the
  sample, `reset`s, `run`s, measures and prints `VARIANT <id> <values>`. The
  clock runs from the first spawn to the last exit.
- **loop**: one process whose control block drives every variant: a `source`
  when the variant's deck differs from the one before it, which reads the
  library again, and a `setseed` with a `reset` when only the seed changes;
  then `run` and the measurements. The clock runs from spawn to exit.

Both print one `VARIANT` line per variant. A variant that prints none fails
the run (exit 3), and a disagreement between the arrangements beyond `1e-9`
relative fails it too (exit 4). The report holds, besides the timings with
their median, minimum and maximum: the deck and library digests, the analysis
and figures of merit, the axes and variant count, the CPU model, physical and
logical core counts, memory, kernel and load average, the oracle's banner,
digest, configure options and pin, the command line, and one run of the first
variant on its own, split by the oracle's accounting into reading the deck
and library and running the analysis.
