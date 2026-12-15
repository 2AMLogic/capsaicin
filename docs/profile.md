# Profiling the ngspice reference

Milestone 1 needs to know where ngspice spends its time on real decks before
any engine work is ordered against it. `capsaicin-profile` answers that for
one deck: it runs the deck under the pinned oracle, reads the oracle's own
accounting, and prints a JSON file that splits the wall time into phases.
This document says what each number means, how the split was checked, and
where it stops being reliable. The corpus-wide profile, by deck size class,
is added here once the corpus exists; this file starts with the method.

## Running it

```
cargo run -p capsaicin-profile -- path/to/deck.sp
```

The JSON goes to stdout (pretty-printed; `--compact` for one line,
`--output FILE` for a file). `--help` lists the options; the ones that
matter for a reproducible number are:

| Option | Effect |
|---|---|
| `--ngspice PATH` | Oracle executable. Default: `$NGSPICE`, else `ngspice` on `PATH`. |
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
2. Every millisecond a second thread reads `/proc/<pid>/stat` and
   `/proc/<pid>/io` of the oracle: whether it is running, its thread count,
   resident memory and bytes read and written.
3. When the oracle exits, the harness collects its `rusage` with `wait4`:
   user and system CPU time, peak memory, page faults and context switches.
4. It reads the accounting block and the progress lines from stdout, derives
   the phases, and writes the report.
5. Batch mode runs only decks with a `.print`, `.plot`, `.fourier` or
   `.measure` line, or an analysis that a `.control` block runs itself. For
   a deck that batch mode refuses (`no simulations run!`) or that runs only
   from a `.control` section, the harness runs it a second time as
   `ngspice -b -D acct -r /dev/null <deck>`, which makes ngspice run and
   print the accounting. The report says so in `mode` and `fallback`. A
   deck with a parse error is never rerun: with `-r /dev/null` ngspice 47
   segfaults on such a deck.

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
* `notes` lists every reason a number in this run is an estimate or
  unreliable.

## How the split was checked

Environment for every number in this section: the oracle on the worker
that produced them (`ngspice-47p1` install, banner `ngspice-47`, created
2026-11-13, compiled with KLU, OpenMP and XSPICE; the pin is the ngspice 47
source release in `2AMLogic/pdks` `tools/versions.lock`), SPARSE 1.3
solver, one thread; Linux 7.0.0-1018-aws on an Intel Xeon Platinum 8488C
(16 logical CPUs visible) that other jobs shared, so absolute times moved
by up to a quarter between sessions while the shares did not. The decks are
the self-authored ones under `capsaicin-profile/tests/decks/`; the commands
are the harness and the probe snippet shown with each table.

### The timers are wall clock, and preparation contains parsing

The oracle was stopped with `SIGSTOP` for 0.5 s at four points of a run of
`inv_chain_medium.sp` and resumed. CPU time did not change; only the open
timer grew.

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

Run under a pseudo-terminal, so that stdout is line-buffered and each
progress line arrives when it is written, `inv_chain_medium.sp` printed
`Initial Transient Solution` 0.0195 s after spawn and `No. of Data Rows`
0.9145 s after spawn: 0.8950 s from the start to the end of the transient
against `Transient analysis time = 0.894339`, a difference of 0.07%. In the
same run `Circuit:` to `Doing analysis` took 3.1 ms against a preparation
timer of 3.08 ms, and `No. of Data Rows` to the accounting line took
12.6 ms, which is the print phase on a terminal.

The harness's own `checks` field makes the same comparison on every run
with enough output; on the four decks below `difference_s` was between
+0.0001 and +0.0012 s.

### The phases sum to the wall time on three decks of different sizes

`capsaicin-profile <deck>` on three inverter chains of 100, 250 and 400
stages (105, 255 and 405 equations), each driven so that every stage
switches:

| Deck | Wall s | parse | setup | load | reorder | factor | solve | truncation | analysis_other | output | other | Coverage |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `inv_chain_small.sp` | 0.3231 | 0.0019 | 0.0005 | 0.2093 | 0.0001 | 0.0147 | 0.0194 | 0.0499 | 0.0214 | 0.0024 | 0.0035 | 98.9% |
| `inv_chain_medium.sp` | 0.7383 | 0.0044 | 0.0014 | 0.4783 | 0.0003 | 0.0373 | 0.0478 | 0.1136 | 0.0495 | 0.0022 | 0.0034 | 99.5% |
| `inv_chain_large.sp` | 1.4763 | 0.0068 | 0.0021 | 0.9672 | 0.0005 | 0.0738 | 0.0934 | 0.2251 | 0.1015 | 0.0025 | 0.0033 | 99.8% |

Each row sums to its wall time to within 1 µs and the part outside the
named phases is 0.2% to 1.1%. The shares are stable across the three sizes:
load 65%, truncation 15%, analysis remainder 7%, solve 6%, factor 5% for
these level-1 MOSFET chains. An output-heavy deck shows the `output` phase:
`rc_ladder_output_heavy.sp` (23 equations, 98 013 printed rows) spent 43 ms
of 368 ms in `output` and 30% of its wall time in `analysis_other`, the
per-point overhead that dominates a small circuit with many timepoints.

The integration test `three_decks_of_different_sizes_sum_to_within_five_percent_of_wall_time`
asserts the 5% criterion, the sum identity, the equation counts and the
`checks` bound on every run; it needs `ngspice` on `PATH` or in `$NGSPICE`
and skips otherwise.

### Under load the shares move

`inv_chain_medium.sp` pinned to one CPU with a busy loop on the same CPU
for one second: wall time 1.253 s against 0.746 s alone, CPU time unchanged
at 0.75 s. `Transient analysis time` grew by the full 0.51 s, as a
wall-clock timer must, but `Matrix load time` grew by 0.18 s, factor and
solve by 0.01 s and truncation by 0.05 s, leaving 0.26 s in the un-timed
remainder: the share of `analysis_other` went from 6% to 24%. A split from
a loaded host is wrong in its detail. Use runs whose
`run.cpu_utilization` is close to 1; the harness adds a note below 0.9.

### Why the harness reads a pipe

The same `rc_ladder_output_heavy.sp` run took 0.37 s with stdout on a pipe
or file and 0.84 s on a pseudo-terminal, because line buffering turns the
98 013 printed rows into as many system calls. A terminal gives exact
arrival times for every progress line and was used above as an independent
check, but it distorts the output phase by a factor of ten or more on
print-heavy decks, so the harness measures through a pipe and takes its
one exact timestamp from the flush ngspice performs itself. In a quiet
session, running the oracle under the harness differed from running it
alone by about 2% or less of wall time on all four decks, within their
run-to-run spread.

## Limits

* **No per-device or per-function sampling.** The pinned oracle is a
  stripped executable and the workers do not allow unprivileged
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
  `other`: `op_only.sp` covered 9%. The criterion is meaningful from about
  100 ms of wall time upwards.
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
  unchanged through the harness, `.spiceinit` included; their numbers are
  not quoted here because those decks are not in this repository and
  belong to the corpus profile.
* **One run, one sample.** The harness reports one execution. Run it
  several times and take the median of each phase before quoting a number.
