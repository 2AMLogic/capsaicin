# Verilog-A models: load compiled models, or compile to batched code

Route study for [epic #24](https://github.com/2AMLogic/capsaicin/issues/24):
which route takes the Verilog-A device models of SG13G2 and ASAP7 into
capsaicin. Facts and measurements are as of 2026-12-15. The recommendation
is for the maintainers to record; nothing here loads a compiled model.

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
  `capsaicin/src/study/modes.rs`; it is not any published interface.

### Models

Both are written in `capsaicin/src/study/toy.rs` for this study and are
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
| Workload | 4096 instances per block, biases and geometry from a fixed linear congruential sequence (`capsaicin/src/study/data.rs`), one thread |
| Hardware | AMD Ryzen AI Max+ 395 w/ Radeon 8060S, 16 cores and 32 threads, about 5.1 GHz during the runs, host load average about 4.7 |
| Toolchain | rustc 1.100.1, LLVM 23.1.5; `-C target-cpu=native` selects AVX-512, the default selects the x86-64 baseline (SSE2) |
| Reference version | none applies: the runs compare three in-engine forms of a toy model, and no device behaviour is claimed |
| Command | `RUSTFLAGS="-C target-cpu=native" cargo bench --bench scalar_call`, then the same without `RUSTFLAGS` |
| Date | 2026-12-15 |

Nanoseconds per instance evaluation, minimum of 15 rounds of at least
20 ms, first of three runs per configuration that agreed within 0.05 ns
on every batched row and within 0.75 ns on the others:

| Model | Form | AVX-512 | SSE2 | AVX-512, opaque over batched |
|---|---|---:|---:|---:|
| resistor | batched | 0.137 | 0.155 | 8.7 |
| resistor | scalar direct | 0.801 | 0.802 | |
| resistor | scalar opaque ABI | 1.189 | 1.128 | |
| toy MOSFET, arithmetic | batched | 0.983 | 3.562 | 7.8 |
| toy MOSFET, arithmetic | scalar direct | 7.898 | 8.007 | |
| toy MOSFET, arithmetic | scalar opaque ABI | 7.677 | 8.048 | |
| toy MOSFET, `exp` and `ln` | batched | 21.601 | 22.111 | 1.06 |
| toy MOSFET, `exp` and `ln` | scalar direct | 23.187 | 23.526 | |
| toy MOSFET, `exp` and `ln` | scalar opaque ABI | 22.914 | 23.315 | |

The emitted assembly matches the timings: with `-C target-cpu=native` the
batched loop of the arithmetic variant uses 512-bit `zmm` arithmetic, and
the batched loop of the `exp` variant stays scalar with a call to the C
math library per transcendental.

### Reading

- **A scalar call is cheap.** The opaque ABI costs 0.4 ns more than a
  direct call on the resistor, about two cycles, and that resistor figure
  moved between 0.80 ns and 1.19 ns across six runs while the direct call
  stayed at 0.80 ns. On either MOSFET the two scalar forms are within the
  run-to-run spread. Call overhead is not the cost of Route A.
- **What a per-instance call forbids is the cost.** Batched, the arithmetic
  toy MOSFET is eight times faster with AVX-512 and 2.2 times with SSE2,
  tracking the width of the vector registers. A loaded model cannot reach
  that, whatever compiler produced it.
- **The gain stops at the transcendentals.** One `exp` and one `ln_1p`
  cost about 20.6 ns per evaluation, 95% of the batched evaluation, and
  they stop the loop from vectorising: the batched form gains 6%. The
  arithmetic-only batched loop is 22 times faster than the same model
  with the two calls. Route B therefore needs vectorised `exp`, `ln` and
  `pow` before it delivers on a real model. No candidate library is
  evaluated here; one must meet the dependency rule in `CONTRIBUTING.md`.
- **The measurement is an upper bound for Route B.** The batched form was
  written by hand. A compiler's output has to be checked for the same
  vectorisation, and the measurement repeated, on the first model.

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
eight on vectorisable work. Its cost is bounded by the feature inventory
of #25, and the vector math it needs is a known prerequisite rather than a
risk.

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

### Staging

1. An oracle build with PSP and BSIM-CMG, pinned for CI (issue #6).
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

No copyleft simulator or compiler source was opened for this study.
