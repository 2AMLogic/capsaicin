# Profiling the ngspice reference

Milestone 1 needs to know where ngspice spends its time on real decks before
any engine work is ordered against it. `capsaicin-profile` answers that for
one deck: it runs the deck under the pinned oracle, reads the oracle's own
accounting, and prints a JSON file that splits the wall time into phases.
This document says what each number means, how the split was checked, and
where it stops being reliable, then does the same for the corpus-wide
profile: where the oracle's time goes over the decks of
[`corpus/`](../corpus/README.md), by size class, with its raw outputs
committed ([The corpus profile](#the-corpus-profile)).

## Running it

```
cargo run -p capsaicin-profile -- path/to/deck.sp
cargo run --release -p capsaicin-profile -- corpus --runs 5 --output docs/profile/corpus
cargo run --release -p capsaicin-profile -- summarize docs/profile/corpus
```

The first form is one deck. `corpus` runs every deck of the corpus under
the pinned oracle and `summarize` re-derives the tables of the corpus
profile from what it wrote; both are in
[Running it over the corpus](#running-it-over-the-corpus).

The JSON goes to stdout (pretty-printed; `--compact` for one line,
`--output FILE` for a file). `--help` lists the options; the ones that
matter for a reproducible number are:

| Option | Effect |
|---|---|
| `--ngspice PATH` | Oracle executable. Default: `$CAPSAICIN_NGSPICE`, then `$NGSPICE`, else `ngspice` on `PATH`. |
| `--cwd DIR` | Working directory for the run. Default: the deck's directory, so relative `.include` and `.lib` paths and deck-written files behave as they do for a user. |
| `--no-spiceinit` | Passes `-n`: no `.spiceinit` is loaded. |
| `--min-coverage F` | Exit 4 when the named phases cover less than `F` of the wall time. Default 0.95, which is the 5% criterion below; `0` turns it off. |
| `--expect-version S` | Exit 5 unless the oracle's banner version contains `S`, for example `--expect-version ngspice-47`. |
| `--log FILE` | Keep the oracle's stdout and stderr. |

Exit codes: 0 the deck ran and coverage passed; 2 usage, deck or oracle not
found; 3 the oracle failed or printed no accounting block; 4 coverage below
the minimum; 5 version mismatch. A JSON file is written for every code but
2, so a failed run can be inspected.

## What the harness does

1. It runs `ngspice -b -D acct <deck>` with stdout and stderr on pipes and
   records when each chunk of stdout arrives. `-D acct` sets the variable
   that `.options acct` sets, so the deck is not edited; with it ngspice
   prints its accounting block at the end of a batch run. ngspice is not
   patched and no file it reads is changed.
2. Every millisecond a second thread reads `/proc/<pid>/stat`,
   `/proc/<pid>/schedstat` and `/proc/<pid>/io` of the oracle: whether it
   is running, its thread count, resident memory, CPU time and bytes read
   and written.
3. When the oracle exits, the harness collects its `rusage` with `wait4`:
   user and system CPU time, peak memory, page faults and context switches.
4. It reads the accounting block and the progress lines from stdout, derives
   the phases, and writes the report.
5. Batch mode runs only decks with a `.print`, `.plot`, `.fourier` or
   `.measure` line, or an analysis that a `.control` block runs itself. For
   a deck that batch mode refuses (`no simulations run!`), that runs only
   from a `.control` section, or that leaves the oracle exiting non-zero
   after an accounting block (a deck with `.op` and a `.dc` or `.ac` sweep
   and nothing printed runs its operating point alone), the
   harness runs it a second time as `ngspice -b -D acct -r /dev/null
   <deck>`, which makes ngspice run and print the accounting. The report
   says so in `mode` and `fallback`. A deck with a parse error is never
   rerun: with `-r /dev/null` ngspice 47 segfaults on such a deck.

The oracle is identified in the report by its banner (`version`,
`creation_date`), the SHA-256 of the executable it resolved to, and the
solver line it printed. The deck is identified by its SHA-256. The host is
described by CPU model, logical CPU count and kernel release. The `command`
array and `cwd` reproduce the run.

## What each number means

All phase times are seconds of wall clock, measured on the host that ran
the oracle, for a single-threaded run unless `run.peak_threads` says
otherwise.

### ngspice's accounting

With `acct` on, ngspice 47 prints a block of `label = value` lines after the
deck's output. The manual describes the option only as "causes accounting
and run time statistics to be printed"; the meanings below were established
by experiment on the pinned build (see "How the split was checked"):

* Every timer is wall clock. Time the oracle spends descheduled is charged
  to the phase that was running when it lost the CPU.
* `Netlist loading time`: reading the deck and everything it includes.
* `Subckt and Param expansion time`: preparing the deck. It **contains**
  `Netlist parsing time` (the pass that creates models and instances), so
  the two must not be added. Loading and preparation are sequential.
* `Total analysis time (seconds)`: everything from the start of the first
  analysis job to the end of the last, including circuit setup, device
  temperature setup, the DC operating point that precedes a transient, and
  every DC, transient, AC, noise, distortion, sensitivity, transfer-function
  and pole-zero job. A `.control` block's analyses count too.
* `Transient analysis time` and `AC analysis time`: those two jobs alone; the
  transient figure excludes its initial operating point. No other job has
  its own timer.
* `Matrix load time`: all device model evaluation and matrix stamping,
  summed over every iteration of every job. `Transient load time` and
  `AC load time` are the parts inside those jobs.
* `Matrix synchronize time`, `Matrix reorder time`, `Matrix factor time`,
  `Matrix solve time`: the same totals for the sparse matrix code; reorder
  is the symbolic ordering pass. Factor and solve also have transient and AC
  parts. The sync timer was 0 in every run seen.
* `Transient trunc time`: the local-truncation-error evaluation that the
  timestep control asks of the devices when it chooses the next step. It is
  device model evaluation in service of step control, not a matrix cost.
* `Total iterations`, `Transient iterations`, `Transient timepoints`,
  `Accepted timepoints`, `Rejected timepoints`: Newton iterations and
  transient steps.
* `Circuit Equations` and the non-zero counts: the size of the system.
  With the SPARSE solver `Circuit total non-zeroes` prints 0.
* `Total elapsed time (seconds)`: wall time from the end of process
  start-up to the accounting print, with three significant digits.

### The phases

The phases partition `run.wall_s`, the time from spawning the oracle to
reaping it. Their sum equals `wall_s`; `coverage` is the share outside
`other`.

| Phase | Definition |
|---|---|
| `parse` | Netlist and model-library loading plus preparation: `Netlist loading time + Subckt and Param expansion time`. |
| `setup` | `Total analysis time − Transient analysis time − AC analysis time`, minus all matrix work outside the transient and AC jobs. Circuit setup and device temperature setup, plus the iteration control of any DC or operating-point job; the matrix work of the operating point is in `load`, `factor`, `solve` and `reorder`. |
| `load` | `Matrix load time`: device model evaluation and stamping, all jobs. |
| `sync` | `Matrix synchronize time`. |
| `reorder` | `Matrix reorder time`. |
| `factor` | `Matrix factor time`: LU factorization, all jobs. |
| `solve` | `Matrix solve time`: triangular solves, all jobs. |
| `truncation` | `Transient trunc time`. |
| `analysis_other` | Transient and AC time not in their load, sync, factor, solve or truncation timers: Newton iteration control, convergence tests, integration, breakpoint handling and storing each accepted point. |
| `output` | From the end of the transient and AC jobs to the exit of the oracle: batch output (`.print` tables, `.fourier`, `.measure`), the raw file in fallback mode, any job that runs after the transient, and process shutdown. `null` when it cannot be separated from `other`. |
| `other` | Everything before the deck is read: `fork`, `exec`, dynamic linking, reading `spiceinit`, ngspice initialisation. When `output` is `null` it also holds the time after the last analysis. |

`output` and `other` come from one line ngspice writes on purpose: with
`acct` on, the transient analysis flushes stdout after it prints
`Initial Transient Solution`, which is the moment its operating point has
converged. The arrival time of that line, `markers_s.transient_start_s`, is
exact to the reader's wake-up (tens of microseconds). Everything the
accounting places before the transient (`setup`, `parse`) is subtracted
from it to give `other`; `Transient + AC` is added to it to give the start
of `output`. Without that line (no transient analysis, `.control` decks,
more than one transient) the two cannot be separated: `output` is `null`
and `notes` says why.

### The rest of the report

* `breakdown` repeats the parse, analysis, load, sync, reorder, factor and
  solve totals with their transient, AC and DC/operating-point parts.
* `counts` has the iteration, timepoint and equation counts and the
  `No. of Data Rows` values ngspice printed.
* `ngspice_accounting` holds every accounting value verbatim, as text.
* `markers_s` is when each progress line reached the harness, in seconds
  after the spawn. Lines before `Initial Transient Solution` share its
  arrival time: stdout is block-buffered on a pipe and ngspice does not
  flush it before that point.
* `checks` compares the predicted end of the transient and AC jobs
  (`transient_start_s + Transient + AC`) with the arrival of the last
  `No. of Data Rows` line. That line is written when the analysis ends but
  stays in the stdio buffer until 4096 bytes have accumulated, so the check
  is made only when at least one buffer of output follows the line, and
  `difference_s` is then an upper bound on the error.
* `run`: `wall_s`, `ngspice_elapsed_s`, user and system CPU time from
  `rusage`, `cpu_utilization` (CPU time over wall time, above 1 when the
  oracle's OpenMP load is active), `peak_threads`, `peak_rss_kb`, page
  faults, context switches, bytes read and written from `/proc`,
  `on_cpu_fraction` (the share of samples in which the main thread was
  running) and the sample count.
* `sampling` is what the process samples saw: `period_ms`, the median time
  between two samples, and, for a run with a transient marker, the
  transient interval from the marker's arrival to its predicted end, with
  the CPU time the process used between the samples nearest to each
  boundary (`cpu_s`; `cpu_clock` is `schedstat` in nanoseconds for a
  one-threaded run, else `ticks`), the samples inside it, the share of
  those in which the oracle was running, and the bytes it wrote. It is the
  cross-check of the corpus profile that needs no change to the oracle.
* `notes` lists every reason a number in this run is an estimate or
  unreliable.

## How the split was checked

Every number in this section carries the eight fields that
[`docs/benchmarks.md`](benchmarks.md) requires:

* **Circuit**: the self-authored decks under
  `capsaicin-profile/tests/decks/`, described with each table.
* **Hardware**: Intel Xeon Platinum 8488C (8 cores, 16 logical CPUs
  visible), 63 GB of memory, Linux 7.0.0-1018-aws. No clock or governor
  setting was fixed. The host was shared with other jobs, so absolute
  times moved by up to a quarter between sessions while the shares did
  not.
* **Threads**: one. `run.peak_threads` was 1 in every run. Nothing was
  fixed: these decks have no BSIM3 or BSIM4 device, and this oracle build
  has no OpenMP path for level-1 MOSFETs or for R, C and sources.
* **Versions**: ngspice 47 (banner `ngspice-47`, created 2026-11-13,
  compiled with KLU, OpenMP for BSIM3 and BSIM4, and XSPICE; the ngspice
  47 source release is the one pinned in `2AMLogic/pdks`
  `tools/versions.lock`), running the deck's default SPARSE 1.3 solver;
  the harness built with rustc 1.100.0 in release mode from this commit.
* **Command**: `cargo run --release -p capsaicin-profile --
  capsaicin-profile/tests/decks/<deck>` with `ngspice` on `PATH` and no
  `.spiceinit`; the probes are shown with their tables.
* **Timed region**: spawning the oracle to reaping it. Start-up, parsing
  and output are inside.
* **Repetitions**: five runs per deck, median of each phase, wall time
  as median with minimum and maximum. The probe tables are single runs
  and say so.
* **Date**: 2026-12-15.

### The timers are wall clock, and preparation contains parsing

One run each. The oracle was stopped with `SIGSTOP` for 0.5 s at four
points of a run of `inv_chain_medium.sp` and resumed. CPU time did not
change; only the open timer grew.

| Stopped at | Timer that grew | Before | After |
|---|---|---|---|
| 0.30 s, inside the transient | `Matrix load time` | 0.4717 | 0.9750 |
| 0.50 s, inside the transient | `Matrix load time` | 0.4717 | 0.9914 |
| 6 ms, between `Circuit:` and `Doing analysis` | `Subckt and Param expansion time` and `Netlist parsing time` | 0.0028, 0.0026 | 0.5033, 0.5031 |
| 2 ms, before `Circuit:` | none; harness wall grew by 0.5 s | | |

So: a descheduled oracle charges its wait to the phase it was running;
the parsing timer lies inside the preparation timer; and ngspice's own
clock starts after process initialisation, which is why start-up is only
visible from outside.

```
python3 - <<'EOF'
import os, pty, select, signal, subprocess, time
m, s = pty.openpty()
t0 = time.monotonic()
p = subprocess.Popen(["ngspice", "-b", "-D", "acct", "capsaicin-profile/tests/decks/inv_chain_medium.sp"],
                     stdout=s, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
os.close(s)
stopped = False
while os.wait4(p.pid, os.WNOHANG)[0] == 0:
    if not stopped and time.monotonic() - t0 >= 0.3:
        os.kill(p.pid, signal.SIGSTOP)
        time.sleep(0.5)
        os.kill(p.pid, signal.SIGCONT)
        stopped = True
    if select.select([m], [], [], 0.0005)[0]:
        try:
            os.read(m, 1 << 20)
        except OSError:
            pass
EOF
```

### The transient timer agrees with what the process wrote

One run. Under a pseudo-terminal, so that stdout is line-buffered and each
progress line arrives when it is written, `inv_chain_medium.sp` printed
`Initial Transient Solution` 0.0195 s after spawn and `No. of Data Rows`
0.9145 s after spawn: 0.8950 s from the start to the end of the transient
against `Transient analysis time = 0.894339`, a difference of 0.07%. In the
same run `Circuit:` to `Doing analysis` took 3.1 ms against a preparation
timer of 3.08 ms, and `No. of Data Rows` to the accounting line took
12.6 ms, which is the print phase on a terminal.

The harness's own `checks` field makes the same comparison on every run
with enough output; over the twenty runs of the four decks below,
`difference_s` was between +0.0001 and +0.0014 s.

### The phases sum to the wall time on three decks of different sizes

Five runs each. Three inverter chains of 100, 250 and 400 CMOS stages
(two level-1 MOSFETs and one 20 fF capacitor per stage; 105, 255 and 405
equations as ngspice counts them), each driven by an 80 ns period pulse so
that every stage switches, and each printing the last stage:

| Deck | Analysis | Accepted points | Iterations |
|---|---|---|---|
| `inv_chain_small.sp` | `.tran 1n 500n` | 3484 | 14348 |
| `inv_chain_medium.sp` | `.tran 0.5n 200n` | 3136 | 13213 |
| `inv_chain_large.sp` | `.tran 0.5n 150n` | 3782 | 16340 |

| Deck | Wall s, median (min–max) | parse | setup | load | reorder | factor | solve | truncation | analysis_other | output | other | Coverage |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `inv_chain_small.sp` | 0.3315 (0.3276–0.3487) | 0.0019 | 0.0005 | 0.2143 | 0.0001 | 0.0150 | 0.0196 | 0.0508 | 0.0217 | 0.0023 | 0.0033 | 99.0–99.1% |
| `inv_chain_medium.sp` | 0.7932 (0.7737–0.7979) | 0.0045 | 0.0014 | 0.5089 | 0.0003 | 0.0388 | 0.0492 | 0.1217 | 0.0542 | 0.0028 | 0.0032 | 99.5–99.6% |
| `inv_chain_large.sp` | 1.5386 (1.5095–1.5748) | 0.0069 | 0.0021 | 1.0134 | 0.0005 | 0.0716 | 0.0947 | 0.2399 | 0.1061 | 0.0026 | 0.0032 | 99.8% |

The phases are medians of five runs in seconds; `sync` was 0 in every run
and is left out. In each of the fifteen runs the phases summed to that
run's wall time to within 1 µs, and the part outside the named phases was
0.2% to 1.0% of the wall time (`other`, per run: small 0.9–1.0%, medium
0.4%, large 0.2%). The shares are stable across the three sizes: load 64
to 66%, truncation 15%, analysis remainder 7%, solve 6%, factor 5% for
these level-1 MOSFET chains.

An output-heavy deck shows the `output` phase. Five runs of
`rc_ladder_output_heavy.sp` (20 RC sections driven by a 1 MHz pulse, 23
equations, `.tran 5n 400u`, 98 013 accepted points, 200 029 iterations,
all 98 013 rows printed as 3.4 MB of `.print` output): wall 0.3801 s
median (0.3743–0.4161), of which `output` 0.0438 s (12%), `analysis_other`
0.1121 s (30%), `load` 0.0850 s, `factor` 0.0449 s, `solve` 0.0376 s,
`truncation` 0.0509 s, `parse` 0.0003 s and `other` 0.0033 s; coverage
98.5–99.2%. The per-point remainder, not the matrix work, is what a small
circuit with many timepoints spends its time on, and a large print table
is the second largest item.

The integration test
`three_decks_of_different_sizes_sum_to_within_five_percent_of_wall_time`
asserts the 5% criterion, the sum identity, the equation counts and the
`checks` bound on one run of each deck; it needs `ngspice` on `PATH` or in
`$NGSPICE` and skips otherwise.

### Under load the shares move

One run each. `inv_chain_medium.sp` pinned to one CPU with a busy loop on
the same CPU for one second: wall time 1.253 s against 0.746 s alone, CPU
time unchanged at 0.75 s. `Transient analysis time` grew by the full 0.51 s, as a
wall-clock timer must, but `Matrix load time` grew by 0.18 s, factor and
solve by 0.01 s and truncation by 0.05 s, leaving 0.26 s in the un-timed
remainder: the share of `analysis_other` went from 6% to 24%. A split from
a loaded host is wrong in its detail. Use runs whose
`run.cpu_utilization` is close to 1; the harness adds a note below 0.9.

### Why the harness reads a pipe

One run each. The same `rc_ladder_output_heavy.sp` run took 0.37 s with
stdout on a pipe or file and 0.84 s on a pseudo-terminal, because line
buffering turns the 98 013 printed rows into as many system calls. A terminal gives exact
arrival times for every progress line and was used above as an independent
check, but it distorts the output phase by a factor of ten or more on
print-heavy decks, so the harness measures through a pipe and takes its
one exact timestamp from the flush ngspice performs itself. In a quiet
session, running the oracle under the harness differed from running it
alone by about 2% or less of wall time on the four decks, within their
run-to-run spread. That comparison used a debug build of the harness; the
five-run table above used the release build.

## The corpus profile

Where ngspice's time goes over the whole deck corpus, measured with the
harness above. The decks are 55 of the 56 of
[`corpus/manifest.toml`](../corpus/README.md), four PDKs and every analysis
the corpus has, from a 2-device diode sweep to a 3004-device ring
oscillator; `generic-lc-ladder-ac` is the one left out, and
[Every deck](#every-deck) says why. The raw outputs are committed under
[`profile/corpus/`](profile/corpus/), and every table in this section is
printed by `capsaicin-profile summarize` from them.

### Running it over the corpus

```
cargo run -p capsaicin-corpus -- fetch
cargo run --release -p capsaicin-profile -- corpus --runs 5 --output docs/profile/corpus
cargo run --release -p capsaicin-profile -- summarize docs/profile/corpus
```

`corpus` finds and validates the manifest as `capsaicin-corpus` does
(`--manifest` overrides), resolves the oracle through the pinned wrapper
`tools/oracle/ngspice`, and measures the binary the wrapper verified: no
wrapper start-up or version check lands in a time. `--ngspice` names another
oracle.

The oracle is looked for in one order: `--ngspice`, then `$CAPSAICIN_NGSPICE`,
then `$NGSPICE` (a variable set to nothing names none), then the wrapper
(`capsaicin-bench` looks for it upwards from the working directory instead),
then `ngspice` on `PATH`. A script is
the wrapper when its `--version` names a release and the binary providing it,
as `tools/oracle/ngspice --version` does; the binary's banner must report
that release, and any other script is measured as the oracle it runs.
`capsaicin-bench` tells a wrapper from other scripts through the same code,
so the two report the same oracle for the same wrapper; it refuses the
other scripts, which it would time with the oracle.

Every verified deck runs `--runs` times (`--ci`, `--pdk` and `--only`
narrow the selection; only the PDK libraries of the selected decks must be
fetched), in manifest order, each repetition in a fresh directory under
`<corpus home>/profile/<id>/` (removed afterwards, and apart from the
`run/<id>` directory `capsaicin-corpus run` uses) with `-n` and the PDK
variables the corpus runner sets, by
the code path of the single-deck form with `--no-spiceinit` and no coverage
check. The output directory gets one file per deck, `<id>.json`, with the
deck's manifest entry, the oracle and its pin, the environment, the host and
one report per run, each on its own line; `summary.json` is derived from
those files alone. `summarize DIR` derives it again and prints the tables;
it needs no oracle, so the tables can be re-derived from a clean checkout.
The output directory must not already hold reports or a summary: a run
into it is refused with exit 2 before anything is run, so that two
selections cannot be pooled into one summary. `--replace` removes the
reports and summary of the earlier run first (after the selection has been
checked, and never a JSON file this command did not write); the published
directory is rerun with it. Exit codes of `corpus`: 0 when every run printed an accounting block and
exited 0, 1 when some did not (the files are still written), 2 for a usage
error, an invalid manifest or a missing corpus home.

### Provenance

Every number in this section carries the eight fields that
[`docs/benchmarks.md`](benchmarks.md) requires:

* **Circuit**: 55 of the 56 decks of `corpus/manifest.toml` as the campaign
  read it, SHA-256
  `ece5bd160324f5fdcdece256b40636c0e9039e3be35f741693e9e0abf150c931`, each
  pinned by the digest of its file: 21 on ngspice's built-in models
  (`generic`), 13 on sky130 and 12 on gf180mcu (BSIM4), 9 on IHP SG13G2
  (VBIC, diodes, MIM capacitors). Size classes are the manifest's, by the
  devices and nodes of the expanded netlist: `micro` up to 10 devices and
  12 nodes (38 decks), `small` up to 50 and 60 (9), `medium` up to 500 and
  600 (6), `large` above them (2: the 1001-stage ring oscillator, 3004
  devices and 1004 equations, and the 1000-section RC ladder, 2001 devices
  and 1003 equations). The deck table below names the analysis, devices and
  equations of each.
* **Hardware**: Intel Xeon Platinum 8488C, 8 physical cores and 16 logical
  CPUs, 61.8 GiB of memory, Linux 7.0.0-1018-aws. No clock or governor
  setting was fixed. The host was shared: the one-minute load average was
  2.9 when the first deck started and 8.9 when the last one finished, and the slowest of the
  RC ladder's five runs took 95.8 s against 87.6 s for the fastest while
  its oracle was on a CPU for 97.6% of its transient.
* **Threads**: one. The pinned oracle is built with `--disable-openmp`, and
  `run.peak_threads` was 1 in all 275 runs.
* **Versions**: ngspice 47 (banner `ngspice-47`, created 2026-12-15, binary
  SHA-256 `6837fca93ffbd825ac0a39620db4ba72838483ef0e1adc2a4f83cb49fe7bbbcb`),
  built by `tools/oracle/ngspice` from the pin, the `2AMLogic/pdks` commit
  `b48ea905a4907fc66611b4d087aa85b7dd883ae0` whose `tools/versions.lock`
  names the release and its source checksum, with `--enable-osdi --with-x=no
  --with-readline=no --disable-openmp --disable-debug`. Every deck ran the
  deck's default SPARSE 1.3 solver but `generic-ring-osc-1001-tran-long`,
  whose `.options klu` line selects KLU. The harness is `capsaicin-profile`
  from this commit, built with rustc 1.100.0 in release mode.
* **Command**: from a clean checkout, `cargo run -p capsaicin-corpus --
  fetch` once, then `cargo run --release -p capsaicin-profile -- corpus
  --runs 5 --output docs/profile/corpus`. Each file records that
  invocation; the campaign took 35 minutes on the host above.
* **Timed region**: spawning the oracle binary to reaping it, as for one
  deck; start-up, library parse and output are inside. The plain batch run
  that the harness reruns is not in any phase.
* **Repetitions**: five runs per deck, 275 in all. A deck's phases are the
  medians of its five runs and its wall time the median with minimum and
  maximum; a class or PDK row adds its decks' medians.
* **Date**: 2026-12-15, 21:53 to 22:28 UTC.

### How the corpus decks ran

* **Every deck but one runs in the harness's fallback mode.** No corpus deck
  has a `.print` line. Plain batch mode refused 41 of them (`no simulations
  run!`) and ran the other 13, each with a `.dc` or `.ac` sweep beside `.op`,
  through the operating point alone, printing an accounting block and
  exiting 1 (`fallback.reason: nonzero-exit`, a rerun the harness makes
  since this profile). Only
  `generic-rc-divider-op`, an `.op` and nothing else, ran in plain batch.
  The reruns are `ngspice -b -D acct -n -r /dev/null <deck>`, which is how
  `capsaicin-corpus run` runs a deck (`-r out.raw`), so the profile is of
  the corpus's own way of running. The raw file goes to `/dev/null`:
  `output` is its packing and the exit, at most 23 ms in any run and at most
  0.29% of any run at least 0.1 s long (0.27% at the median of
  `gf180mcu-ring-osc-31-tran`, the largest share of any such deck).
* **33 decks have no transient**, so no transient marker: 30 of the 38
  micro decks and 3 small. For them
  `output` is `null` and `other` holds start-up *and* the time after the
  analysis together. Their raw file is written in blocks as the analysis
  runs and at its end, so that time is small and is not separated.
* **The 5% criterion holds where it can.** Coverage is 99% or more for
  every sky130 deck and every transient deck of at least 0.3 s; 86 to 90%
  for the gf180mcu micro decks, whose 2.5 ms of start-up sits beside a 16
  to 20 ms parse; 44 to 73% for the SG13G2 decks; and 9 to 96% for the
  generic micro decks, where start-up is a tenth to nine tenths of the
  run. The coverage column of the deck table says which.

### Where the time goes

A class's share is the sum of its decks' phase medians over the sum of
their wall medians, so the two `large` decks carry 59% of the corpus's 350 s
and every sky130 deck carries its 4.6 to 6.8 s of library parse. The
within-the-analysis view divides by the oracle's `Total analysis time`
instead, which takes parse and start-up out. `–` is `output` for a deck
without a transient marker. The first table repeats the phases and adds the
two groups the profile is asked for: device evaluation is the two timers in
which devices are evaluated (`load` and `truncation`), and the matrix is
factorization and solve.

**Size classes, all phases.** Time-weighted shares in percent; the `Wall s`
columns are sums and medians of the decks' median wall times.

| Class | Decks | Wall s, sum | parse | setup | load | truncation | factor | solve | reorder | analysis remainder | output and start-up | device evaluation (load + truncation) | matrix (factor, solve, reorder) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| micro | 38 | 43.1 | 99.4 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.3 | 0.1 | 0.0 |
| small | 9 | 9.68 | 98.1 | 0.0 | 1.0 | 0.1 | 0.1 | 0.1 | 0.0 | 0.3 | 0.4 | 1.1 | 0.1 |
| medium | 6 | 91.7 | 12.9 | 0.0 | 74.5 | 3.3 | 3.2 | 2.1 | 0.0 | 3.9 | 0.1 | 77.7 | 5.3 |
| large | 2 | 205 | 0.0 | 0.0 | 45.1 | 15.9 | 14.8 | 11.6 | 0.0 | 12.8 | 0.0 | 61.0 | 26.4 |

| Class | Decks | Wall s, sum | Wall s, median deck | Wall s, min–max deck | parse | setup | load | truncation | factor | solve | reorder | analysis_other | output | other | Coverage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| micro | 38 | 43.1 | 0.0204 | 0.00267–4.85 | 99.4 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.3 | 99.7 |
| small | 9 | 9.68 | 0.0163 | 0.00306–4.80 | 98.1 | 0.0 | 1.0 | 0.1 | 0.1 | 0.1 | 0.0 | 0.3 | 0.1 | 0.2 | 99.8 |
| medium | 6 | 91.7 | 3.30 | 0.339–45.1 | 12.9 | 0.0 | 74.5 | 3.3 | 3.2 | 2.1 | 0.0 | 3.9 | 0.0 | 0.0 | 100.0 |
| large | 2 | 205 | 103 | 88.0–117 | 0.0 | 0.0 | 45.1 | 15.9 | 14.8 | 11.6 | 0.0 | 12.8 | 0.0 | 0.0 | 100.0 |

**Size classes inside the analysis.** Shares of the oracle's `Total
analysis time`; the remainder of a row is its `setup`.

| Class | Analysis s, sum | Decks without a marker | setup | load | truncation | factor | solve | reorder | analysis_other |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| micro | 0.109 | 30 | 9.8 | 38.8 | 7.3 | 5.6 | 5.0 | 0.2 | 33.3 |
| small | 0.149 | 3 | 0.7 | 63.5 | 8.6 | 4.9 | 4.0 | 0.1 | 18.2 |
| medium | 79.8 | 0 | 0.0 | 85.6 | 3.8 | 3.7 | 2.4 | 0.0 | 4.5 |
| large | 206 | 0 | 0.0 | 45.0 | 15.9 | 14.8 | 11.6 | 0.0 | 12.8 |

**Process design kits.** The same two views by PDK. The `generic` row is
dominated by the two long decks (207 of the corpus's 350 s), the gf180mcu
and sky130 rows each by their 201-stage ring, and the SG13G2 row is nine
decks of 4 to 10 ms, where start-up is 38% of the time.

| PDK | Decks | Wall s, sum | Wall s, median deck | Wall s, min–max deck | parse | setup | load | truncation | factor | solve | reorder | analysis_other | output | other | Coverage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| generic | 21 | 207 | 0.00426 | 0.00267–117 | 0.0 | 0.0 | 45.2 | 15.9 | 14.7 | 11.6 | 0.0 | 12.8 | 0.0 | 0.0 | 100.0 |
| gf180mcu | 12 | 45.7 | 0.0239 | 0.0198–45.1 | 0.7 | 0.0 | 90.7 | 3.1 | 1.4 | 0.9 | 0.0 | 3.0 | 0.0 | 0.1 | 99.9 |
| sg13g2 | 9 | 0.0597 | 0.00673 | 0.00396–0.00978 | 41.5 | 3.6 | 11.2 | 0.3 | 2.1 | 1.0 | 0.2 | 1.2 | 1.0 | 38.1 | 62.6 |
| sky130 | 13 | 96.5 | 4.77 | 4.64–39.2 | 66.1 | 0.0 | 26.8 | 1.3 | 2.2 | 1.4 | 0.0 | 2.1 | 0.0 | 0.1 | 99.9 |

| PDK | Analysis s, sum | Decks without a marker | setup | load | truncation | factor | solve | reorder | analysis_other |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| generic | 208 | 9 | 0.0 | 45.1 | 15.9 | 14.7 | 11.6 | 0.0 | 12.7 |
| gf180mcu | 45.3 | 8 | 0.0 | 91.4 | 3.2 | 1.4 | 0.9 | 0.0 | 3.1 |
| sg13g2 | 0.0117 | 7 | 18.4 | 57.2 | 1.5 | 10.7 | 5.1 | 1.0 | 6.1 |
| sky130 | 32.6 | 9 | 0.0 | 79.3 | 3.9 | 6.5 | 4.1 | 0.0 | 6.2 |


### Every deck

| Deck | Class | PDK | Analysis | Devices | Eq. | Mode | Wall s, median (min–max) | parse | setup | load | truncation | factor | solve | reorder | analysis_other | output | other | Coverage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| generic-bjt-amp-tran | small | generic | tran | 15 | 13 | rawfile-fallback | 0.0163 (0.0160–0.0167) | 0.000260 | 0.0000669 | 0.00492 | 0.00151 | 0.00110 | 0.000990 | 0.00000622 | 0.00480 | 0.000357 | 0.00217 | 86.7 |
| generic-bjt-gummel-dc | micro | generic | dc | 3 | 7 | rawfile-fallback | 0.00267 (0.00261–0.00298) | 0.000190 | 0.000147 | 0.0000794 | 0 | 0.0000170 | 0.0000159 | 0.00000275 | 0 | – | 0.00221 | 17.1 |
| generic-cascoded-mirror-op | micro | generic | op, dc | 8 | 6 | rawfile-fallback | 0.00277 (0.00267–0.00291) | 0.000265 | 0.000101 | 0.0000499 | 0 | 0.00000748 | 0.00000717 | 0.00000315 | 0 | – | 0.00235 | 15.7 |
| generic-diode-iv-dc | micro | generic | dc | 2 | 4 | rawfile-fallback | 0.00309 (0.00290–0.00321) | 0.000205 | 0.000245 | 0.000117 | 0 | 0.0000223 | 0.0000240 | 0.00000168 | 0 | – | 0.00249 | 20.4 |
| generic-diode-rectifier-tran | micro | generic | tran | 4 | 5 | rawfile-fallback | 0.0104 (0.0102–0.0108) | 0.000225 | 0.0000540 | 0.00217 | 0.000756 | 0.000448 | 0.000450 | 0.00000216 | 0.00368 | 0.000389 | 0.00228 | 78.3 |
| generic-inverter-level1-dc | micro | generic | dc, op | 4 | 6 | rawfile-fallback | 0.00328 (0.00317–0.00385) | 0.000229 | 0.000434 | 0.000248 | 0 | 0.0000450 | 0.0000518 | 0.00000236 | 0 | – | 0.00225 | 31.3 |
| generic-mos-level1-iv-dc | micro | generic | dc | 3 | 5 | rawfile-fallback | 0.00426 (0.00414–0.00449) | 0.000210 | 0.000862 | 0.000475 | 0 | 0.0000961 | 0.0000925 | 0.00000274 | 0 | – | 0.00254 | 40.4 |
| generic-noise-rc-ac | micro | generic | noise, ac | 5 | 6 | rawfile-fallback | 0.00287 (0.00268–0.00314) | 0.000203 | 0.000140 | 0.0000332 | 0 | 0.0000155 | 0.0000132 | 0.00000398 | 0.0000358 | – | 0.00240 | 15.9 |
| generic-opamp-macro-tran | micro | generic | tran | 10 | 8 | rawfile-fallback | 0.00394 (0.00372–0.00401) | 0.000225 | 0.0000533 | 0.000271 | 0.000114 | 0.0000823 | 0.0000763 | 0.00000410 | 0.000539 | 0.000186 | 0.00217 | 42.5 |
| generic-rc-divider-op | micro | generic | op | 4 | 5 | batch | 0.00282 (0.00268–0.00301) | 0.000207 | 0.0000501 | 0.00000177 | 0 | 0.000000481 | 0.000000466 | 0.00000263 | 0 | – | 0.00257 | 9.1 |
| generic-rc-ladder-1000-tran-long | large | generic | tran | 2001 | 1003 | rawfile-fallback | 88.0 (87.6–95.8) | 0.00504 | 0.000499 | 29.5 | 16.8 | 19.9 | 17.4 | 0.000101 | 4.58 | 0.000962 | 0.00236 | 100.0 |
| generic-rc-ladder-40-tran | medium | generic | tran | 81 | 43 | rawfile-fallback | 0.492 (0.491–0.505) | 0.000350 | 0.0000874 | 0.141 | 0.0818 | 0.0829 | 0.0708 | 0.00000777 | 0.113 | 0.000534 | 0.00230 | 99.5 |
| generic-rc-ladder-ac | small | generic | ac | 41 | 23 | rawfile-fallback | 0.00306 (0.00275–0.00417) | 0.000290 | 0.0000685 | 0.0000481 | 0 | 0.0000515 | 0.0000224 | 0.00000544 | 0.0000759 | – | 0.00246 | 18.2 |
| generic-rc-step-tran | micro | generic | tran | 3 | 4 | rawfile-fallback | 0.00358 (0.00340–0.00369) | 0.000208 | 0.0000487 | 0.000177 | 0.0000882 | 0.0000397 | 0.0000474 | 0.00000179 | 0.000474 | 0.000286 | 0.00225 | 37.9 |
| generic-ring-osc-1001-tran-long | large | generic | tran | 3004 | 1004 | rawfile-fallback | 117 (115–120) | 0.0162 | 0.0171 | 63.0 | 15.8 | 10.4 | 6.45 | 0.000612 | 21.6 | 0.000919 | 0.00232 | 100.0 |
| generic-ring-osc-101-tran | medium | generic | tran | 304 | 104 | rawfile-fallback | 1.50 (1.48–1.52) | 0.00176 | 0.000487 | 0.927 | 0.226 | 0.140 | 0.0878 | 0.000169 | 0.106 | 0.000589 | 0.00232 | 99.8 |
| generic-ring-osc-11-tran | small | generic | tran | 34 | 14 | rawfile-fallback | 0.0823 (0.0823–0.0888) | 0.000397 | 0.0000852 | 0.0503 | 0.00985 | 0.00457 | 0.00415 | 0.0000107 | 0.0105 | 0.000375 | 0.00240 | 97.1 |
| generic-rl-step-tran | micro | generic | tran | 5 | 7 | rawfile-fallback | 0.00621 (0.00606–0.00624) | 0.000254 | 0.0000539 | 0.00127 | 0.000288 | 0.000197 | 0.000182 | 0.00000304 | 0.00142 | 0.000287 | 0.00220 | 64.5 |
| generic-rlc-resonance-ac | micro | generic | ac | 5 | 6 | rawfile-fallback | 0.00298 (0.00274–0.00308) | 0.000210 | 0.0000506 | 0.0000300 | 0 | 0.0000142 | 0.0000127 | 0.00000327 | 0.0000621 | – | 0.00260 | 13.2 |
| generic-rlc-ringdown-tran | micro | generic | tran | 4 | 3 | rawfile-fallback | 0.0462 (0.0455–0.0477) | 0.000210 | 0.0000548 | 0.0152 | 0.00441 | 0.00208 | 0.00196 | 0.00000315 | 0.0197 | 0.000414 | 0.00218 | 95.4 |
| generic-switched-cap-tran | micro | generic | tran | 10 | 12 | rawfile-fallback | 0.0209 (0.0206–0.0214) | 0.000236 | 0.0000534 | 0.00428 | 0.00206 | 0.00144 | 0.00134 | 0.00000324 | 0.00913 | 0.000330 | 0.00218 | 89.5 |
| gf180mcu-diffpair-ac | micro | gf180mcu | ac, op | 8 | 10 | rawfile-fallback | 0.0234 (0.0213–0.0260) | 0.0195 | 0.000127 | 0.000152 | 0 | 0.0000259 | 0.0000201 | 0.00000458 | 0.000111 | – | 0.00321 | 86.1 |
| gf180mcu-inverter-6v0-vtc-dc | micro | gf180mcu | dc, op | 4 | 6 | rawfile-fallback | 0.0229 (0.0219–0.0240) | 0.0186 | 0.000360 | 0.000863 | 0 | 0.0000289 | 0.0000277 | 0.00000322 | 0 | – | 0.00306 | 86.7 |
| gf180mcu-inverter-delay-tran | small | gf180mcu | tran | 12 | 10 | rawfile-fallback | 0.0378 (0.0373–0.0381) | 0.0199 | 0.000108 | 0.0125 | 0.000571 | 0.000192 | 0.000158 | 0.00000553 | 0.00116 | 0.000615 | 0.00251 | 93.4 |
| gf180mcu-inverter-vtc-dc | micro | gf180mcu | dc, op | 4 | 6 | rawfile-fallback | 0.0245 (0.0229–0.0329) | 0.0203 | 0.000272 | 0.000564 | 0 | 0.0000187 | 0.0000179 | 0.00000305 | 0 | – | 0.00321 | 86.7 |
| gf180mcu-mimcap-rc-tran | micro | gf180mcu | tran | 4 | 6 | rawfile-fallback | 0.0246 (0.0240–0.0266) | 0.0188 | 0.0000977 | 0.00172 | 0.000196 | 0.0000946 | 0.0000826 | 0.00000273 | 0.000846 | 0.000489 | 0.00243 | 90.4 |
| gf180mcu-mirror-op | micro | gf180mcu | op, dc | 7 | 6 | rawfile-fallback | 0.0217 (0.0212–0.0267) | 0.0184 | 0.000139 | 0.000295 | 0 | 0.00000657 | 0.00000564 | 0.00000332 | 0 | – | 0.00284 | 86.9 |
| gf180mcu-nfet-idvd-dc | micro | gf180mcu | dc | 3 | 5 | rawfile-fallback | 0.0255 (0.0247–0.0296) | 0.0182 | 0.00116 | 0.00257 | 0 | 0.000136 | 0.000115 | 0.00000362 | 0 | – | 0.00302 | 88.2 |
| gf180mcu-nmos-cap-ac | micro | gf180mcu | ac | 3 | 5 | rawfile-fallback | 0.0210 (0.0201–0.0218) | 0.0178 | 0.0000819 | 0.0000456 | 0 | 0.00000657 | 0.00000618 | 0.00000244 | 0.0000443 | – | 0.00288 | 86.6 |
| gf180mcu-pfet-idvg-dc | micro | gf180mcu | dc | 5 | 7 | rawfile-fallback | 0.0222 (0.0216–0.0249) | 0.0185 | 0.000243 | 0.000519 | 0 | 0.0000230 | 0.0000180 | 0.00000254 | 0 | – | 0.00301 | 86.5 |
| gf180mcu-ring-osc-201-tran | medium | gf180mcu | tran | 403 | 204 | rawfile-fallback | 45.1 (44.2–47.7) | 0.111 | 0.000781 | 41.1 | 1.42 | 0.632 | 0.412 | 0.0000851 | 1.38 | 0.00117 | 0.00273 | 100.0 |
| gf180mcu-ring-osc-31-tran | medium | gf180mcu | tran | 63 | 34 | rawfile-fallback | 0.339 (0.323–0.342) | 0.0331 | 0.000166 | 0.277 | 0.00738 | 0.00476 | 0.00281 | 0.0000167 | 0.00804 | 0.000906 | 0.00251 | 99.3 |
| gf180mcu-vpnp-gummel-dc | micro | gf180mcu | dc | 3 | 8 | rawfile-fallback | 0.0198 (0.0191–0.0208) | 0.0164 | 0.000172 | 0.000101 | 0 | 0.0000220 | 0.0000171 | 0.00000414 | 0 | – | 0.00293 | 85.7 |
| sg13g2-diode-iv-dc | micro | sg13g2 | dc | 4 | 6 | rawfile-fallback | 0.00500 (0.00494–0.00557) | 0.00196 | 0.000273 | 0.000239 | 0 | 0.0000351 | 0.0000268 | 0.00000231 | 0 | – | 0.00248 | 49.8 |
| sg13g2-esd-diode-reverse-dc | micro | sg13g2 | dc | 3 | 5 | rawfile-fallback | 0.00552 (0.00522–0.00595) | 0.00189 | 0.000588 | 0.000390 | 0 | 0.0000836 | 0.0000632 | 0.00000210 | 0 | – | 0.00249 | 55.0 |
| sg13g2-hbt-cascode-ac | small | sg13g2 | ac, op | 14 | 29 | rawfile-fallback | 0.00711 (0.00656–0.0115) | 0.00345 | 0.000110 | 0.000288 | 0 | 0.000217 | 0.0000813 | 0.0000319 | 0.000184 | – | 0.00284 | 63.0 |
| sg13g2-hbt-diffpair-tran | small | sg13g2 | tran | 14 | 28 | rawfile-fallback | 0.00854 (0.00822–0.00890) | 0.00332 | 0.0000846 | 0.00173 | 0.000151 | 0.000294 | 0.000101 | 0.0000269 | 0.000335 | 0.000307 | 0.00236 | 73.1 |
| sg13g2-hbt-ft-ac | micro | sg13g2 | ac, op | 6 | 14 | rawfile-fallback | 0.00596 (0.00582–0.00606) | 0.00319 | 0.0000802 | 0.0000867 | 0 | 0.0000557 | 0.0000237 | 0.0000114 | 0.0000714 | – | 0.00244 | 59.1 |
| sg13g2-hbt-gummel-dc | micro | sg13g2 | dc | 6 | 14 | rawfile-fallback | 0.00673 (0.00655–0.00715) | 0.00316 | 0.000201 | 0.000637 | 0 | 0.0000853 | 0.0000467 | 0.00000908 | 0 | – | 0.00258 | 61.6 |
| sg13g2-hbt-mirror-op | small | sg13g2 | op, dc | 11 | 23 | rawfile-fallback | 0.00712 (0.00652–0.00767) | 0.00338 | 0.000191 | 0.000656 | 0 | 0.000119 | 0.0000385 | 0.0000219 | 0 | – | 0.00266 | 64.4 |
| sg13g2-hbt-output-dc | micro | sg13g2 | dc | 6 | 14 | rawfile-fallback | 0.00978 (0.00904–0.0105) | 0.00325 | 0.000555 | 0.00263 | 0 | 0.000349 | 0.000203 | 0.0000140 | 0 | – | 0.00265 | 73.0 |
| sg13g2-mimcap-rc-tran | micro | sg13g2 | tran | 4 | 5 | rawfile-fallback | 0.00396 (0.00387–0.00436) | 0.00116 | 0.0000627 | 0.0000446 | 0.0000226 | 0.0000134 | 0.0000125 | 0.00000293 | 0.000117 | 0.000298 | 0.00224 | 43.7 |
| sky130-diffpair-ac | micro | sky130 | ac, op | 8 | 22 | rawfile-fallback | 4.75 (4.53–4.87) | 4.74 | 0.000185 | 0.000173 | 0 | 0.0000609 | 0.0000363 | 0.0000138 | 0.000133 | – | 0.00679 | 99.9 |
| sky130-diode-iv-dc | micro | sky130 | dc | 3 | 5 | rawfile-fallback | 4.84 (4.69–4.90) | 4.83 | 0.000329 | 0.000157 | 0 | 0.0000341 | 0.0000255 | 0.00000259 | 0 | – | 0.00820 | 99.8 |
| sky130-inverter-delay-tran | small | sky130 | tran | 12 | 40 | rawfile-fallback | 4.72 (4.67–5.22) | 4.70 | 0.000195 | 0.00747 | 0.000429 | 0.000589 | 0.000299 | 0.0000283 | 0.000771 | 0.00450 | 0.00275 | 99.9 |
| sky130-inverter-vtc-dc | micro | sky130 | dc, op | 4 | 12 | rawfile-fallback | 4.70 (4.55–4.93) | 4.69 | 0.000308 | 0.000639 | 0 | 0.0000391 | 0.0000316 | 0.00000733 | 0 | – | 0.00711 | 99.8 |
| sky130-inverter-vtc-ss-dc | micro | sky130 | dc | 4 | 12 | rawfile-fallback | 4.77 (4.64–4.87) | 4.77 | 0.000303 | 0.000690 | 0 | 0.0000433 | 0.0000336 | 0.00000681 | 0 | – | 0.00803 | 99.8 |
| sky130-lvt-inverter-vtc-dc | micro | sky130 | dc, op | 4 | 12 | rawfile-fallback | 4.64 (4.61–4.95) | 4.63 | 0.000326 | 0.000687 | 0 | 0.0000424 | 0.0000357 | 0.00000776 | 0 | – | 0.00763 | 99.8 |
| sky130-mirror-op | micro | sky130 | op, dc | 7 | 21 | rawfile-fallback | 4.85 (4.55–4.93) | 4.85 | 0.000218 | 0.000290 | 0 | 0.0000174 | 0.0000112 | 0.0000121 | 0 | – | 0.00722 | 99.8 |
| sky130-nfet-g5v0-iv-dc | micro | sky130 | dc | 3 | 8 | rawfile-fallback | 4.85 (4.67–5.32) | 4.84 | 0.00108 | 0.00205 | 0 | 0.000171 | 0.000132 | 0.00000616 | 0 | – | 0.00770 | 99.8 |
| sky130-nfet-idvd-dc | micro | sky130 | dc | 4 | 10 | rawfile-fallback | 4.66 (4.55–4.97) | 4.65 | 0.000895 | 0.00177 | 0 | 0.000160 | 0.000121 | 0.00000727 | 0 | – | 0.00737 | 99.8 |
| sky130-pfet-idvg-dc | micro | sky130 | dc | 5 | 13 | rawfile-fallback | 4.67 (4.58–4.95) | 4.66 | 0.000299 | 0.000580 | 0 | 0.0000437 | 0.0000309 | 0.00000712 | 0 | – | 0.00714 | 99.8 |
| sky130-polyres-mimcap-tran | small | sky130 | tran | 15 | 11 | rawfile-fallback | 4.80 (4.74–5.12) | 4.76 | 0.000112 | 0.0168 | 0.000299 | 0.000191 | 0.000150 | 0.00000568 | 0.00930 | 0.00515 | 0.00283 | 99.9 |
| sky130-ring-osc-201-tran | medium | sky130 | tran | 403 | 1410 | rawfile-fallback | 39.2 (38.8–39.5) | 6.80 | 0.00688 | 25.7 | 1.26 | 2.10 | 1.33 | 0.00902 | 2.01 | 0.0230 | 0.00264 | 100.0 |
| sky130-ring-osc-31-tran | medium | sky130 | tran | 63 | 220 | rawfile-fallback | 5.09 (5.04–5.29) | 4.92 | 0.000628 | 0.139 | 0.00568 | 0.00925 | 0.00623 | 0.000234 | 0.00584 | 0.00558 | 0.00255 | 100.0 |

Medians of five runs, in seconds with three significant digits. `sync` was
0 in every run and is not shown. `reorder` is the symbolic ordering pass,
once per circuit. The plain batch runs that 54 decks were refused by are
not in the table: they are 0.3 ms longer than the rerun's `parse` plus
`other` at the median (below).

`generic-lc-ladder-ac` is not in the profile. The campaign ran it as it
was then, with `L1` connecting `n1` to itself: the oracle printed
`Warning: singular matrix: check node l1#branch` six times in each of the
five runs and reached the operating point by its `Transient op`
fallback. Its AC answer was that of the ladder without `L1`: `@l1[i]`
printed `0` after `op` and after `ac`, and the saved `v(n1)` and `v(n30)`
of the deck with and without `L1` differed by at most 8.3e-16 over the
sweep (ngspice 47 through `tools/oracle/ngspice -n -b`, a `.control`
section with `numdgt = 15`). The deck has since been corrected by
removing `L1`, and the corrected deck has not been run for this profile.
The earlier file was removed rather than left behind, because
`capsaicin-profile/tests/corpus.rs` holds every committed file to the
deck the manifest pins and to the campaign's one oracle binary, and the
wrapper's binary on the host that corrected the deck is another build of
the same release, with another SHA-256: a new file of this deck alone
would have failed that check. The deck returns with the next campaign
(`capsaicin-profile corpus --replace`).

### What is measured and what is estimated

| Phase | Where the number comes from | Status |
|---|---|---|
| `parse`, `load`, `sync`, `reorder`, `factor`, `solve`, `truncation` | One or two of the oracle's own timers, added | The oracle's accounting |
| `setup` | `Total analysis time` minus the transient and AC jobs, minus the matrix work outside them | **Estimate**: a residual of the oracle's timers; it holds circuit setup, device temperature setup and the iteration control of the operating-point and DC jobs |
| `analysis_other` | `Transient + AC` minus their load, sync, factor, solve and truncation timers | **Estimate**: a residual; it holds Newton iteration control, convergence tests, integration, breakpoints, the storing of accepted points and, in fallback mode, the raw file's packing |
| `output` | Wall time from the predicted end of the transient to the exit | Measured from outside the oracle; what is inside it is known by construction, not by a timer |
| `other` | The transient marker's arrival time minus the analysis before it and `parse`; without a marker, wall minus `parse` minus `Total analysis time` | **Estimate** of process start-up (plus the time after the analysis, without a marker) |
| Device evaluation against matrix stamping inside `load` | Not separable: the oracle has one timer for both | **Not available**; the per-device costs below are the evidence about it |
| Device evaluation, matrix | `load + truncation`, `factor + solve + reorder` | Sums of the oracle's timers |

### How the estimates were checked

The harness samples the oracle every 1.1 ms (1.08 ms at the median over
the runs): `/proc/<pid>/stat` for the state, the thread count and the
process's clock ticks, `/proc/<pid>/schedstat` for the main thread's CPU time in
nanoseconds, and `/proc/<pid>/io` for the bytes written. Each run's
`sampling` section says what the samples saw in the transient interval,
from the marker's arrival to its predicted end, which is the one interval
whose two boundaries are known from outside the oracle.

1. **The oracle was on a CPU.** Of the 100 runs at least 50 ms long, CPU
   time over wall time was 1.000 at the median and never below 0.975, and
   the oracle was running in 98% or more of every run's samples. No run
   was loaded by the harness's criterion (0.9). The oracle's timers are
   wall clock, so this is what makes them CPU time.
2. **The transient interval consumed its own wall time as CPU time.** Over
   the 40 runs with a transient interval at least 0.1 s long (0.16 s to
   120 s), CPU time between the bracketing samples over the wall time
   between them was 1.000 at the median, 0.976 at the least and 1.004 at
   the most, with the nanosecond counter in all 40. The least is the RC
   ladder run that met the load spike. So `analysis_other`, the residual
   inside the transient, is time the oracle spent running code, not
   waiting; what the code is, the samples cannot say.
3. **`parse` plus `other` reproduce an independent run's wall time.** Each
   fallback deck was first run in plain batch mode, which parses the deck
   and the library and then stops. Its wall time minus the rerun's `parse`
   plus `other` was 0.25 ms at the median over the 160 plain runs at
   most 1 s long that the oracle refused with `no simulations run!` (32
   decks, none on sky130; the refusal message and the exit), −11.5 ms to
   +5.5 ms; the extremes are reruns that met the host's load. The 45 runs
   of nine decks whose plain run went on to the operating point (`nonzero-exit`:
   0.47 ms at the median) are left out of this comparison, because that
   run did analysis work that the rerun's `parse` and `other` do not
   contain.
4. **`other` is process start-up.** An empty deck (a title line and
   `.end`), run five times with `capsaicin-profile --ngspice
   $(tools/oracle/ngspice --path) --no-spiceinit --min-coverage 0 empty.sp`,
   took 2.5 to 2.8 ms of wall time, of which `other` was 2.3 to 2.6 ms and
   `parse` 0.16 to 0.19 ms: the start-up the generic
   micro decks show (2.1 to 2.8 ms) is the oracle's own. The sky130 decks'
   `other` is 6.2 to 8.6 ms: exiting after holding the 96 MB library costs
   more.
5. **`load` is device evaluation, by its variation.** Dividing each deck's
   `load` by its Newton iterations and its devices gives a cost per device
   and iteration that follows the device model, over two orders of
   magnitude, which the fixed cost of stamping a matrix would not produce:

   | Devices | Deck | Devices, equations | Iterations | `load` per iteration | per device and iteration |
   |---|---|---|---|---|---|
   | BSIM4 | `gf180mcu-ring-osc-201-tran` | 403, 204 | 146 471 | 281 µs | 697 ns |
   | BSIM4 | `sky130-ring-osc-201-tran` | 403, 1410 | 71 595 | 359 µs | 890 ns |
   | BSIM4 | `gf180mcu-ring-osc-31-tran` | 63, 34 | 6 022 | 46.0 µs | 730 ns |
   | BSIM4 | `sky130-ring-osc-31-tran` | 63, 220 | 2 887 | 48.0 µs | 762 ns |
   | VBIC | `sg13g2-hbt-output-dc` | 6, 14 | 1 535 | 1.7 µs | 285 ns |
   | VBIC | `sg13g2-hbt-diffpair-tran` | 14, 28 | 523 | 3.3 µs | 236 ns |
   | level-1 MOSFET | `generic-ring-osc-101-tran` | 304, 104 | 61 768 | 15.0 µs | 49 ns |
   | level-1 MOSFET | `generic-ring-osc-1001-tran-long` | 3004, 1004 | 360 017 | 175 µs | 58 ns |
   | Gummel-Poon | `generic-bjt-amp-tran` | 15, 13 | 10 020 | 0.49 µs | 33 ns |
   | diode | `generic-diode-rectifier-tran` | 4, 5 | 8 435 | 0.26 µs | 64 ns |
   | R, C | `generic-rc-ladder-1000-tran-long` | 2001, 1003 | 2 000 033 | 14.7 µs | 7 ns |

   The device count is the manifest's, sources included, so the per-device
   figure of a deck with few devices is inflated by its fixed per-iteration
   cost; the table takes decks with at least 500 iterations. This is a
   consistency argument, not a measurement of stamping: how the 697 ns of a
   BSIM4 iteration splits between evaluating the model and writing its
   entries is not known here.
6. **The large ring's remainder is real, per-point and unattributed.**
   `analysis_other` is 18.5% of `generic-ring-osc-1001-tran-long`, 180 µs
   per accepted point against 5.3 µs on the 101-stage ring and 4.6 µs on
   the RC ladder of the same size. Six single-run probes on copies of the
   two decks (their `.tran`, `.save` or `.options` lines changed, nothing
   else), each under `--no-spiceinit --min-coverage 0` with the pinned
   oracle. `docs/profile/probes/make-probes.sh OUTDIR` writes the six decks
   and the empty deck of check 4 from the committed corpus decks by exactly
   those edits, and with `--run` profiles them. The reports of the session
   that produced the table were not kept, so the table and check 4's
   figures are not re-derivable from files in this repository: they are
   single-session figures, and a new run gives new numbers:

   | Probe | Points | `analysis_other` | per point | Other phases |
   |---|---|---|---|---|
   | the 1001-stage ring as committed, cut to `.tran 10p 12n` (KLU) | 1 208 | 0.221 s | 183 µs | factor 0.122 s |
   | the same, `.save` line removed | 1 208 | 0.239 s | 198 µs | 9.9 MB written |
   | the same, `.save v(x0)` alone | 1 208 | 0.204 s | 169 µs | 0.15 MB written |
   | the same, `.options klu` removed (SPARSE 1.3) | 1 208 | 0.567 s | 469 µs | factor 128.6 s of 138.3 s |
   | the 101-stage ring as committed (SPARSE 1.3) | 20 008 | 0.107 s | 5.3 µs | |
   | the 101-stage ring with `.options klu` added | 20 008 | 0.102 s | 5.1 µs | |

   So it does not depend on the run's length or on what is saved. On the
   101-stage ring the solver does not move it either (5.3 and 5.1 µs); on
   the 1001-stage ring the SPARSE run's 469 µs per point against KLU's
   183 µs says the solver does matter there, so the remainder is not shown
   to be independent of it. It grows faster than the circuit between 101 and 1001
   stages (35 times for 10 times the equations), where `load`, `truncation`,
   `factor` and `solve` grow 11 to 13 times. Check 2 says it is on-CPU time.
   Attributing it needs function-level sampling, which this host does not
   allow (see Limits).

### What the profile says

* **For a small circuit on a PDK, the run is the library.** `parse` is
  99.4% of the `micro` class's time and 98.1% of `small`. Eleven of the
  thirteen sky130 decks spend 4.6 to 4.9 s reading the library (63.3 MB,
  about 20 000 lines; the `tt` corner, but `sky130-inverter-vtc-ss-dc`
  selects `ss`) and 99.3 to 99.8% of their wall time there, whatever the
  analysis; the 31-stage ring spends 4.9 s of its 5.1 s (96.7%) and the
  201-stage ring 6.8 s of 39.2 s (17.3%); gf180mcu's micro decks spend 16 to 20 ms of
  their 20 to 26 ms (71 to 85%), SG13G2's 1.2 to 3.5 ms (29 to 54%). On
  the generic micro and small decks `parse` is 0.2 to 0.4 ms, under 10%.
* **A generic micro deck is process start-up.** The oracle takes 2.1 to
  2.8 ms to start and exit, and the analysis of those decks is 0.06 to
  1.5 ms on ten of the fourteen and 3.4 to 43 ms on the other four. For a
  sweep of such decks the process, not the circuit, is the cost.
* **Where a transient dominates, device evaluation is the run.** In
  `medium` `load` is 74.5% of the wall time and `truncation` 3.3%: 77.7%
  together, 89.4% of the analysis. The matrix work (`factor`, `solve`,
  `reorder`) is 5.3% of the wall time and 6.1% of the analysis; the
  remainder 3.9% and 4.5%; `setup` is 0.01%.
* **At 1000 equations the matrix is a quarter of the time and the
  remainder an eighth.** In `large` device evaluation is 61.0% (`load`
  45.1%, `truncation` 15.9%), the matrix 26.4%, the remainder 12.8%. The
  two decks differ: the RC ladder (SPARSE 1.3) spends 42.4% in factor and
  solve and 5.2% in the remainder; the ring (KLU) 14.4% and 18.5%.
* **The matrix share depends on the structure and the solver, not on the
  size.** The BSIM4 ring oscillators spend 2.3% (gf180mcu) and 8.8%
  (sky130) of a transient in factor and solve; the banded RC ladder 42.4%;
  and the 1001-stage ring with the oracle's default SPARSE 1.3 instead of
  KLU spends 93% of its time in factorization (the probe above), which is
  why the deck selects KLU.
* **Per device and iteration, the model is the cost**: BSIM4 700 to 890 ns,
  VBIC 240 to 290 ns, a level-1 MOSFET 50 to 60 ns, a diode 64 ns,
  a resistor or capacitor 7 to 9 ns (check 5).
* **Output is nothing here.** With the raw file on `/dev/null`, `output`
  is at most 23 ms a run. A deck that prints its results is another matter:
  the 98 013-row table of the method section above was 12% of its deck.

These are the measurements the roadmap review (#111) reads, in
[`roadmap-review.md`](roadmap-review.md); they order nothing by
themselves.

## Limits

* **No per-device or per-function sampling.** The oracle used here is a
  stripped executable and its host does not allow unprivileged
  `perf_event_open` (`perf_event_paranoid` is 4), so samples cannot be
  attributed to functions. `load` is every device and the stamping
  together; the split between MOSFET models, capacitors, sources and the
  matrix fill is not available from this harness. Where an unstripped
  oracle and `perf` are available, `perf record` on the same command is the
  cross-check for the load share.
* **Start-up and output need the transient marker.** Decks without a
  transient analysis, decks whose analysis runs from a `.control` section,
  and decks with more than one transient report `output: null` and put the
  time after the analysis into `other`. For those the 5% criterion fails
  by construction and says nothing about the run.
* **Short runs cannot meet 5%.** Process start-up is 3 to 4 ms here, so a
  deck that finishes in a few milliseconds has most of its wall time in
  `other`: `op_only.sp` covered 9% in one run. The criterion is meaningful
  from about 100 ms of wall time upwards.
* **What lands in the wrong phase.** DC and operating-point jobs run before
  the transient, so their iteration control is in `setup`; jobs that run
  after it (noise, distortion, sensitivity, transfer function, poles and
  zeros) are in `output`. With `acct` on ngspice prints the whole initial
  transient solution before the transient starts; for a circuit with
  hundreds of thousands of nodes that printing is in `setup`, and a note
  gives its size. Storing each accepted point is in `analysis_other`, not
  `output`.
* **Fallback mode changes what the deck does.** With `-r /dev/null`,
  ngspice ignores `.print`, `.plot` and `.fourier` lines, cannot evaluate
  `.measure`, runs the deck's own analyses after its `.control` section,
  and writes a raw file. The phases are right for that run, which is not
  quite the user's.
* **Decks the harness cannot profile.** A deck whose `.control` section
  quits, or that sets `.options noacct`, prints no accounting block; the
  report then has `status: no-accounting` or `failed` and no phases.
* **Built for ngspice 47's labels.** The parser matches the accounting
  labels and progress lines of ngspice 47; another release needs its
  fixtures re-captured under `tests/fixtures/`.
* **Thread count is part of the number.** This oracle build has OpenMP
  multithreading for BSIM3 and BSIM4 loads: a deck with those devices ran
  with up to 8 threads and `cpu_utilization` well above 1, while the
  level-1 MOSFET and passive decks here used one thread. `load` is elapsed
  time in both cases, so compare it between decks only at the same
  `run.peak_threads`.
* **Real model libraries go through the same path.** Probe decks built from
  the pinned `pdks` checkout (sky130 and gf180mcu inverter chains) ran
  unchanged through the harness, `.spiceinit` included; the corpus decks on
  the three PDK libraries are measured in the corpus profile above.
* **One run, one sample.** The harness reports one execution. Run it
  several times and take the median of each phase before quoting a number.
* **The corpus profile is one shared host in one session.** The load average
  rose from 2.9 to 8.9 while it ran. Among decks of at least 0.1 s the
  slowest run was 14% longer than the fastest (a sky130 sweep, 4.67 to
  5.32 s; the RC ladder 9.4%, 87.6 to 95.8 s); decks of a few milliseconds
  moved by up to three quarters (6.6 to 11.5 ms). One run had the oracle on
  a CPU for 97.6% of its transient. The shares stayed within 1.3 points of
  their medians on the long decks (the RC ladder's `load` 33.2 to 33.6%,
  its remainder 4.9 to 6.1%); absolute times carry the spread.
* **54 of the 55 profiled decks ran with the raw file on `/dev/null`.**
  `output` measures nothing a user sees there. A deck that prints its
  results is another matter: the 98 013-row table of the method section
  was 12% of its deck.
* **The corpus has two decks above 500 devices**, one per solver, and
  nothing between 403 and 2001 devices; the `large` class is those two.
* **No per-device attribution.** The pinned oracle is a stripped executable
  and `perf_event_open` is closed to unprivileged users on the host
  (`perf_event_paranoid` is 4), so `load` is every device and the stamping
  together, and the 18.5% remainder of the large ring is unattributed.
* **The committed outputs carry host paths** (the corpus home, the
  checkout, the oracle binary) and the oracle's notes and warnings as text;
  no deck or library text. Re-deriving the tables from them needs no host.
