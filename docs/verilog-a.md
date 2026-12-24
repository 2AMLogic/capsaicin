# Verilog-A models: load compiled models, or compile to batched code

Route study for [epic #24](https://github.com/2AMLogic/capsaicin/issues/24):
which route takes the Verilog-A device models of SG13G2 and ASAP7 into
capsaicin. Facts and measurements are as of 2026-12-15; the one later
measurement is dated where it stands. The recommendation is for the
maintainers to record; nothing here loads a compiled model.

## The question

IHP SG13G2 and ASU ASAP7 rely on compact models distributed as Verilog-A
(epic #24; issue #25 lists the models and their licences). A simulator can
take them in two ways:

- **Route A: load compiled models.** An external compiler turns each
  Verilog-A model into a shared object with a C interface, and the simulator
  loads it at run time and calls it once per instance.
- **Route B: compile to batched code.** A compiler written here turns each
  Verilog-A model into Rust that evaluates a block of instances at once.

The two differ in engineering cost, in per-instance evaluation speed, in
fit with the sweep engine and in licence exposure. This document takes them
in that order and recommends one route and a first model.

## Licence exposure

The rule is in [`CONTRIBUTING.md`](../CONTRIBUTING.md). Running a copyleft
program as a tool is allowed; copying or translating its code is not; a
new dependency must be permissively licensed.

**Route A** has three exposures.

1. The interface. The header that declares the compiled-model ABI sits in
   a GPL-3.0 repository with no licence text of its own. Whether capsaicin
   may declare that ABI, and how, is issue #26; it is open.
2. The compiler's run time in the compiled model. The compiler is GPL-3.0.
   Whether a model it compiles contains enough of the compiler's own run-time
   code to carry its licence is not established. This study did not open
   the compiler source and cannot answer it; a written statement from its
   maintainer would.
3. The model source. A compiled model is a work derived from the PDK's
   Verilog-A, under that source's licence. Issue #25 records those licences.

**Route B** has one: the model source, as in item 3, because generated Rust
is also derived from the Verilog-A. The compiler itself is written here from
the Verilog-AMS language reference manual, a published standard that the
`CONTRIBUTING.md` table lets anyone read. The simulator loads no third-party
code at run time.

Route B is the only route whose licence position is settled today.

## Engineering cost

| Part | Route A | Route B |
|---|---|---|
| Front end | none: the external compiler parses | a Verilog-A parser and name resolution for the analogue subset: large |
| Derivatives | none: the compiler differentiates | automatic differentiation of the expression graph: medium |
| Analog operators | none: the compiler lowers them | `ddt`, `limexp` and whatever #25's inventory adds: medium, grows with the inventory |
| Code generation | none | struct-of-arrays Rust, one instance per lane, emitted ahead of time: medium |
| Vector math | none | a vectorised `exp`, `ln` and `pow`, bought or written: required, see the measurement |
| Run time | a loader: dynamic loading, parameter binding, per-instance state: small | parameter binding, per-instance setup, transient integration of `ddt`: medium |
| Second evaluation path in the engine | yes: a scalar per-instance path beside the batched one | no |
| Differential test per model | yes, against a build of ngspice that has the model | the same |

Route A is small: a loader, behind two open licence questions. Route B is
a compiler; its cost is bounded by the subset #25 finds in the models,
which for compact models is expected to be algebra with contributions and
`ddt`, not the whole language. That expectation is to be checked against
#25 before phase 2 starts.

## Speed: one measurement

The question for speed is not what a call costs but what a per-instance
call forbids. A model called once per instance cannot be vectorised across
instances, and that is the whole of capsaicin's second thesis item. So the
measurement times the same toy model in three forms:

- **batched**: struct of arrays, every instance of a block in one loop;
- **scalar direct**: one in-crate call per instance, not inlined, which is
  how a simulator with built-in models evaluates a device;
- **scalar opaque ABI**: one call per instance through a function pointer
  and raw buffers, read from a descriptor at run time, which is the shape
  of a loaded model. The ABI is a stand-in written for this study in
  `capsaicin/benches/study/modes.rs`; it is not any published interface.

### Models

Both are written in `capsaicin/benches/study/toy.rs` for this study and are
MIT like the rest of the repository. They are derived from no compact
model and make no claim against the oracle.

- A **resistor**, `i = v / r`: the floor for what one evaluation can cost.
- A **toy n-MOSFET**: threshold with body effect, an overdrive, a smooth
  minimum for the triode-saturation join and channel-length modulation;
  returns the drain current and its three first derivatives. In one variant
  the overdrive is a hard maximum, so the model is arithmetic and two
  square roots. In the other it is a softplus, which adds one `exp` and
  one `ln_1p` per evaluation, the mix of a real compact model in
  miniature.

### Record

| Item | Value |
|---|---|
| Circuit | none: the toy resistor and toy n-MOSFET above, no deck and no analysis |
| Workload | 4096 instances per block, biases and geometry from a fixed linear congruential sequence (`capsaicin/src/study/data.rs` at `2216996`; see [after the move](#after-the-move-out-of-the-library)) |
| Hardware | Intel Xeon Platinum 8488C, 16 vCPUs (8 cores, 2 threads per core, 1 socket), 61 GiB memory, a shared cloud host with load average 5.0 to 5.4 during the runs; no clock or governor setting was fixed |
| Threads | one: the harness starts no threads and the process was not pinned to a core |
| Toolchain | rustc 1.100.0 (0ef1bc386 2026-11-09), LLVM 23.1.5; `-C target-cpu=native` selects AVX-512 (the "AVX-512" column), the default selects the x86-64 baseline, SSE2 only (the "SSE2" column) |
| capsaicin commit | `2216996` (the code measured; the commits after it change none of it until the move recorded [below](#after-the-move-out-of-the-library), which changes where it is compiled and not what it computes) |
| Reference version | none applies: the runs compare three in-engine forms of a toy model, and no device behaviour is claimed |
| Command | `RUSTFLAGS="-C target-cpu=native" cargo bench --bench scalar_call`, then the same without `RUSTFLAGS` |
| What is timed | one call that evaluates a whole 4096-instance block, already in memory; data generation and the packing into struct-of-arrays are outside the clock |
| Repetitions | three runs per configuration; each run times 15 rounds of at least 20 ms and the table reports the second run, as median (minimum to maximum) of its 15 rounds |
| Date | 2026-12-15 |

Nanoseconds per instance evaluation:

| Model | Form | AVX-512 | SSE2 |
|---|---|---:|---:|
| resistor | batched | 1.062 (1.045 to 1.152) | 0.726 (0.697 to 0.947) |
| resistor | scalar direct | 1.321 (1.276 to 2.119) | 1.492 (1.454 to 1.732) |
| resistor | scalar opaque ABI | 1.839 (1.809 to 1.921) | 1.206 (1.164 to 1.234) |
| toy MOSFET, arithmetic | batched | 3.167 (3.132 to 3.463) | 4.558 (4.409 to 4.898) |
| toy MOSFET, arithmetic | scalar direct | 9.261 (9.025 to 10.361) | 23.908 (22.988 to 28.721) |
| toy MOSFET, arithmetic | scalar opaque ABI | 9.456 (9.016 to 12.228) | 23.690 (23.315 to 24.412) |
| toy MOSFET, `exp` and `ln` | batched | 38.858 (37.756 to 48.322) | 38.516 (37.474 to 41.535) |
| toy MOSFET, `exp` and `ln` | scalar direct | 37.892 (36.721 to 40.708) | 38.863 (37.595 to 39.810) |
| toy MOSFET, `exp` and `ln` | scalar opaque ABI | 37.225 (36.514 to 42.329) | 40.218 (38.623 to 45.811) |

The three runs of each configuration are not identical: the AVX-512
batched arithmetic median is 3.348, 3.167 and 4.044 ns, and the scalar
direct median on the same model is 11.004, 9.261 and 9.346 ns, so the
ratio between them is 3.3, 2.9 and 2.3 on that host. The SSE2 ratio is
5.2 in all three. Across the three runs the AVX-512 medians of the `exp`
rows move by up to 15% and the other AVX-512 rows by up to 7%; the SSE2
`exp` scalar rows move by up to 38% (direct: 42.1, 38.9 and 53.8 ns) and
the other SSE2 rows by up to 5%.

The emitted code matches the batched timings on this build: `objdump` finds
512-bit `zmm` instructions in the batched arithmetic loop of the
`target-cpu=native` binary, and none in the default binary, which uses 128-bit
registers only. This was not examined for the `exp` loop; it calls the
C math library per transcendental in the source, and the timing agrees
with that.

### Reading

Medians of the second run, as in the table.

- **A scalar call is cheap.** The opaque ABI differs from a direct call by
  +0.5 ns on the resistor with AVX-512 and by -0.3 ns with SSE2; on the
  MOSFETs it is within -0.7 to +1.4 ns, inside the spread of the rounds.
  The measurement cannot separate call overhead from code layout, and
  overhead is not what separates the routes.
- **What a per-instance call forbids is the cost.** Batched, the arithmetic
  toy MOSFET is 2.9 times faster than a scalar call with AVX-512 (2.3 to
  3.3 across the three runs) and 5.2 times faster with SSE2. The batched
  loop is 1.4 times faster with AVX-512 than with SSE2, so the register
  width explains little of the gain here; most of it appears in the scalar
  form, which is 2.6 times slower on the baseline target than with
  `target-cpu=native`. That difference was not investigated. The resistor
  shows the same sign, 1.2 times with AVX-512 and 2.1 times with SSE2. A
  loaded model cannot reach the batched form, whatever compiler produced it.
- **The gain stops at the transcendentals.** One `exp` and one `ln_1p`
  cost about 35.7 ns per evaluation, 92% of the batched evaluation, and
  they stop the loop from vectorising: batched is within 5% of the scalar
  forms in either direction. The arithmetic-only batched loop is 12 times
  faster than the same model with the two calls (8.4 times with SSE2).
  Route B therefore needs vectorised `exp`, `ln` and `pow` before it
  delivers on a real model. No candidate library is evaluated here; one
  must meet the dependency rule in `CONTRIBUTING.md`.
- **The measurement is an upper bound for Route B.** The batched form was
  written by hand. A compiler's output has to be checked for the same
  vectorisation, and the measurement repeated, on the first model.

### After the move out of the library

The harness is not part of the `capsaicin` library API. Since 2026-12-24
(#400) it lives in `capsaicin/benches/study/`, beside its bench; before
that it was `capsaicin/src/study/`, the path in the record above. The
move changes the crate the code is compiled in, which can change what
the compiler inlines, so the measurement was repeated on both sides of
it. The code that runs is the same: `data.rs`, `driver.rs`, `timing.rs`
and `toy.rs` are byte-for-byte unchanged, and `modes.rs` loses two
readers of its output columns that only the tests called.

| Item | Value |
|---|---|
| Circuit | none, as above |
| capsaicin commits | `c8af506` (before the move) and the commit carrying this note (after it) |
| Hardware | AMD RYZEN AI MAX+ 395, 32 vCPUs (16 cores, 2 threads per core, 1 socket), 124 GiB memory, a shared cloud host with load average 2.2 to 4.3 during the runs; no clock or governor setting was fixed |
| Threads | one, as above |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25); the default target, the x86-64 baseline, SSE2 only. `target-cpu=native` was not repeated |
| Reference version | none applies, as above |
| Command | `cargo bench --bench scalar_call` |
| Repetitions | six runs per side, alternated, each run as above; the median of a run's 15 rounds is compared |
| Date | 2026-12-24 |

These numbers are that host's own and do not replace the table above,
which was measured on the host it names. Eight of the nine rows keep a
median within 4% on the two sides: within 1%, except resistor batched
(+3%, with runs from 0.15 to 0.18 ns on both sides) and toy MOSFET
arithmetic scalar direct (+1.6%, 8.0 to 8.2 ns). The ninth, resistor
scalar direct, fell from 1.00 to 0.80 ns, a fifth, outside the spread of
its runs on either side (0.996 to 1.006 ns before, 0.797 to 0.803 ns
after). The shift is in one row only. The reading above is not changed on
this host: the opaque ABI costs 0.4 ns more than the direct call on the
resistor (0.2 ns before the move), and the batched arithmetic toy MOSFET
is 2.2 to 2.3 times faster than a scalar call on both sides.

## Fit with the sweep engine

A sweep is V variants of one circuit with I instances of a model. Route B
evaluates I × V instances in blocks with the variant as one more column of
per-instance data, on SIMD now and on a GPU backend later, behind the one
batched device interface. Route A calls the model I × V times; the sweep
still parses and analyses once (thesis item 1), but blocked evaluation
(thesis item 2) is lost for every Verilog-A device, the engine carries a
scalar path beside the batched one, and a GPU backend cannot execute the
loaded machine code. The device share of a run grows as the solver gets
faster, so that loss grows with the rest of the project.

## Recommendation

**Take Route B: compile Verilog-A to batched Rust here, ahead of time,
for the compact-model subset.** It is the only route whose licence
position is settled, the only one that keeps every device behind one
batched interface, and the measurement shows the difference is a factor of
three to five on vectorisable arithmetic. Its cost is bounded by the
feature inventory of #25, and the vector math it needs is a known
prerequisite rather than a risk.

Route A stays the fallback, and only if all three hold: #26 clears the
interface, the compiler's run time in the compiled model is cleared in
writing, and coverage before speed is worth a scalar path in the engine.
Its cheapness is real, but it does not serve the thesis, and the
measurement shows it would buy no speed.

### First model

**PSP**, the MOSFET model SG13G2 uses, in its quasi-static form (#25
records the version). MOSFETs are the device class with the most instances
in the analog PDKs this project targets, and PSP is expected to be algebra
and contributions with `ddt`, exercising every part of the compiler:
functions, arrays of parameters, several transcendentals per evaluation
and derivatives for four terminals.

The pipeline is brought up first on the trivial models a PDK ships, a
resistor, a capacitor and a diode, which are in the same subset and whose
oracle runs today. They are smoke tests of the compiler, not supported
models.

Facts about the oracle found while writing this, dated 2026-12-15. The
ngspice installed on the worker, ngspice-47.1, rejects
`.model nch psp103` and `.model nch bsimcmg` with `could not find a valid
modelname`, and accepts `.model nch nmos level=14`; its binary contains
the OSDI loader. So the PSP differential test needs an oracle build with
PSP in it first. That is a prerequisite of epic #24's phase 2, and the
same holds for BSIM-CMG on ASAP7.

**Update, 2026-12-18 (#248).** The prerequisite is in place. The pinned
oracle is ngspice 47 from the release tarball, built with OSDI on, as
`tools/oracle/ngspice` provides it; it has neither model built in.
`tools/oracle/osdi` adds them: it compiles PSP 103.8.2, from the
`IHP-GmbH/IHP-Open-PDK` revision [`pdk-models.md`](pdk-models.md)
records, and BSIM-CMG 107.0.0, from the source and with the preparation
the pdks commit `tools/oracle/ngspice.lock` names, using OpenVAF-Reloaded
`v24.0.2mob` at the checksum the same commit records. The oracle loads the
two libraries with `pre_osdi`. The retrieval and build commands and the
licence boundary are in [`tools/oracle/README.md`](../tools/oracle/README.md);
the sources are registered in [`sources.md`](sources.md).

Two minimal decks, `tools/oracle/decks/psp103.sp.in` and
`tools/oracle/decks/bsimcmg.sp.in`, ride on it. Each puts two or three
n-channel devices on a card that sets no model parameter beyond the
selectors every ASAP7 card sets, sweeps the gate in five points and prints
the drain currents, and for BSIM-CMG the gate current, with 15 significant
digits. [`tools/oracle/expected/`](../tools/oracle/expected/) holds what
the oracle printed for each, and the Oracle workflow checks both decks on
every pull request, within 1e-9 relative, below a floor of 1e-12 A on
either side. What they establish is that the pinned oracle evaluates both
models and does it reproducibly; they make no claim about a PDK's cards,
and the device-oracle tables for SG13G2 and ASAP7 are still to come.

**One record on reproducibility.**

| Item | Value |
|---|---|
| Circuit | the two decks above, unmodified |
| Workload | 30 printed currents: three vectors of five sweep points per deck |
| Hardware | Intel Xeon Platinum 8488C, 16 vCPUs (8 cores, 2 threads per core, 1 socket), a shared cloud host |
| Threads | one: the oracle and the compiler run one process each, nothing is parallel |
| Toolchain | OpenVAF-Reloaded `v24.0.2mob`, `libLLVM.so.18.1`, on Ubuntu 24.04 |
| capsaicin commit | none of the engine: only the decks and `tools/oracle/`, which the command below runs |
| Reference version | the ngspice of `tools/oracle/ngspice.lock` (ngspice 47), built by the wrapper |
| Command | for each model, `tools/oracle/osdi`'s compile line once with `--target_cpu generic` and once with `--target_cpu native`; each deck run under `tools/oracle/ngspice -b` with each library; the printed tables compared |
| Result | the two builds gave the same 30 currents to every printed digit, for both decks |
| Date | 2026-12-18 |

The models are compiled for a generic CPU, so every x86-64 host runs the
same code. What the record does not cover is another math library, which
was not available on the host: the 1e-9 tolerance of the expected files
has no measured bound from another platform.

### Staging

1. An oracle build with PSP and BSIM-CMG, pinned for CI (issue #6). In
   place since 2026-12-18 (#248): `tools/oracle/osdi` and the Oracle
   workflow's second job, see "First model" above.
2. #25's feature inventory, which fixes the subset and can reorder the
   model queue: PSP, then BSIM-CMG for ASAP7, then the SG13G2 HBT model,
   whose transit-time physics leans hardest on `ddt`.
3. A vector math library for `exp`, `ln` and `pow`, chosen under the
   dependency rule, with the toy measurement repeated through it.
4. The compiler on the smoke-test models, differential-tested against the
   built-in oracle, then PSP.

## What would change this

- #25 finds that the models need language well beyond algebra and `ddt`
  (analog events, `transition`, heavy `generate`), making the subset
  compiler a much larger project than estimated.
- #26 clears the interface and the compiler's run-time question clears
  in writing, and coverage before speed becomes worth a scalar path.
- A first cut of the compiler cannot reach the hand-written batched
  speed on PSP's expression graph, after vector math.

## Reproducing the measurement

```
cargo test                                   # the three forms agree; derivatives match finite differences
RUSTFLAGS="-C target-cpu=native" cargo bench --bench scalar_call
cargo bench --bench scalar_call              # x86-64 baseline
```

Numbers move with the CPU, its clock and the compiler version. The table
above is one machine and one toolchain; a new number is a new row with
its own record.

## Sources

- `CONTRIBUTING.md`, licence table and the open questions, read
  2026-12-15.
- Issue #24 (epic), #25 (models and licences), #26 (the interface).
- ngspice-47.1 as installed on the worker, probed with the decks
  described above on 2026-12-15; run as a program only.
- The Accellera Verilog-AMS language reference manual, for Route B's
  front end. Not read for this study; it is the source of the subset once
  phase 2 starts.
- For the 2026-12-18 update: the OpenVAF-Reloaded binary release, run as a
  program; the PSP and BSIM-CMG Verilog-A at the revisions the oracle
  compiles, their headers read; and the pdks lock at the pinned commit. All
  registered in [`sources.md`](sources.md).

No copyleft simulator or compiler source was opened for this study, nor
for the update.
