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
code at run time. So a block generated from the PSP source is written
outside the repository and never committed ([below](#the-psp-block)).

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
and the device-oracle tables for SG13G2 are still to come. ASAP7's cards
are compared under [ASAP7 r1p7 model cards](#asap7-r1p7-model-cards).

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
   built-in oracle, then PSP. In place since 2026-12-27 (#280) for the
   resistor and the diode, and (#281) for the capacitor, whose charge the
   block writes beside its resistive part and whose current in time a
   `ChargeHistory` gives: generated into `capsaicin-verilog-a-devices`,
   held to the graph and to five decks of the pinned oracle ("The generated
   devices" below).

## The token stream

**Status, 2026-12-19 (#276): the first stage of the compiler exists, as the
crate `capsaicin-verilog-a`.** It turns Verilog-A text into a stream of
tokens; since 2026-12-26 (#277) it also reads that stream into a syntax
tree for the smoke-model subset ("The syntax tree" below), and since
2026-12-27 (#278) it resolves the names of each module and lowers its
analog block to a typed expression graph ("Name resolution and the
expression graph" below), and since 2026-12-27 (#279) it differentiates
that graph: each flow into a resistive part and a charge, and their
Jacobian with respect to the voltages ("Derivatives" below), and since
2026-12-27 (#280) it emits the Rust device of a model with no charge, a
block the Newton iteration drives ("The generated devices" below). Since
2026-12-28 (#282) the parser and the name resolution read the pinned
quasi-static PSP 103.8.2: `psp103.va` parses with no diagnostic, every
name of its module resolves, and each construct the lowering does not
evaluate is a diagnostic that names it ("The constructs of the
quasi-static PSP" below).
The crate is written from
the Verilog-AMS language reference manual, version 2.4.0, the edition whose
`disciplines.vams` the PDKs copy ([`sources.md`](sources.md)). The LRM
refers the semantics of `` `define `` and `` `undef `` to IEEE Std 1364-2005,
which was not opened, so every rule below that it does not state is this
crate's own, and is marked as such.

### Tokens

Every token carries a span, a half-open byte range in one file, which
resolves to a 1-based line and column. A token that macro expansion copies
out of a definition keeps the span of the text it was written at, so it
points into the definition, and also carries the chain of invocations that
brought it to the stream: innermost first, each with the name of the macro
and the span of the `` `name `` that called it. An argument's tokens are
different: they are the caller's own text, so they keep the position they
were called at and record no invocation.

The token kinds, with the clause of the LRM each follows:

| Kind | Holds | From |
|---|---|---|
| `Ident` | a simple identifier, case preserved | 2.8 |
| `EscapedIdent` | an escaped identifier, without its backslash | 2.8.1 |
| `SystemIdent` | a system task or function name, with its `$` | 2.8.3 |
| `Keyword` | a reserved word of Annex B, 212 in this edition | 2.8.2, Annex B |
| `Integer` | a decimal integer such as `659` or `27_195_000` | 2.6.1 |
| `Real` | a real number such as `1.2`, `39e8`, `24.7K` or `1.3u` | 2.6.2 |
| `Based` | the base and digits of a based constant such as `'h 837FF`; a size before it is its own `Integer` | 2.6.1 |
| `String` | a string literal without its quotes, its escapes resolved | 2.7 |
| `Punct` | an operator or a punctuation character, longest match first, including `(*` and `*)` | 2.9, 4.2, A.8.6 |
| `Macro` | `` `name ``, before the preprocessor reads it | 2.8.4 |

The rules a reader of models meets:

- A real number takes a scale factor from Table 2-1 of the LRM, so `1n` is
  one token, and it needs a digit on each side of its decimal point:
  `.12` and `9.` are diagnostics, as the LRM makes them invalid.
- White space before the value of a based constant is allowed (`'h 837FF`),
  as clause 2.6.1 allows its parts to be separate tokens. The preprocessor
  resolves the digits after macro expansion, so a formal parameter or a
  macro invocation can supply them. When the base and digits come from
  separate source text, the token points to the digits. It carries their
  invocation chain if they came from a macro, or the base's invocation
  chain if a macro supplies the base and the caller supplies the digits.
- A comment does not nest; a string sits on one line; an escape sequence
  the LRM does not list stands for the escaped character itself.
- The contribution operator `<+` is one token, and `a*(b)` is a
  multiplication: `(*` opens an attribute only when the two are adjacent.

### Directives

The compiler directives are those of clause 10.1 of the LRM, with one
addition the models need. A directive takes effect where it is read and
stays in effect across files.

| Directive | What the preprocessor does |
|---|---|
| `` `include "file" `` | Reads the file where the tokens of the directive are, then continues after the directive. A relative name is looked up in the directory of the file where the `` `include `` token was written (the macro definition for an include in macro text), then in each configured include path, in order; the first that holds the file wins. No default extension is added (crate's rule) |
| `` `define `` | Defines or redefines a macro. Its text runs to the end of the logical line; a backslash before a newline continues the line, and the text of each continued line keeps its own position. A parameter list must touch the name: after a space the macro is object-like and the parentheses are part of its text (crate's rule, the convention of Verilog tools) |
| `` `undef `` | Forgets a macro. A predefined macro, the LRM's or the configuration's, is not forgotten (LRM clause 10.4), even after a source redefinition |
| `` `ifdef ``, `` `ifndef `` | Opens a conditional on whether a macro is defined. The branches are read token by token, so a conditional may open and close on one line, and one opened in macro text is closed in the file (crate's rule) |
| `` `elsif `` | The LRM lists it among the supported directives (clause 10.1), so it is implemented: it takes its branch when no earlier branch was taken and its macro is defined |
| `` `else ``, `` `endif `` | Close a conditional. Each conditional must close in the file that opened it (crate's rule); the note of that diagnostic names the include that read the file |

Macro text is checked where it is expanded: a lexical error in the text of a
`` `define `` is reported by each expansion that reaches it in an active
branch, and not at all if the macro is never expanded (crate's rule). A word
that touches a number in macro text is part of that spelling and is not
replaced, even if a formal argument has its name. A word that touches a base
is a digit of that literal, as the `d` of `8'hd` written with a formal `d`,
and is not replaced either; one separated from the base by white space
(`` 8'h d ``) supplies the digits. Passing a macro name as an
argument and calling the formal (`` `f(x) `` in the text of a macro with a
formal `f`) is not supported and is a diagnostic.

Text that a conditional skips is not read: it may use undefined macros and
name missing include files. Lexical errors in skipped text are ignored. An
unclosed block comment still reports an error because it can hide the
closing directive. A `` `define `` in skipped text is skipped whole,
so an `` `endif `` written in its text does not close the branch. A macro may
be defined in one file and used in any file read after it.

The directives of the LRM that the preprocessor does not implement, and what
it does with each:

| Directive | Policy | Reason |
|---|---|---|
| `` `timescale `` | ignored | it scales digital delays, which Verilog-A has no part of |
| `` `default_nettype ``, `` `celldefine ``, `` `endcelldefine ``, `` `unconnected_drive ``, `` `nounconnected_drive `` | ignored | they describe digital nets and library cells |
| `` `default_discipline `` | ignored | it applies to discrete signals only (LRM clause 10.2) |
| `` `resetall `` | ignored | every directive it would reset is itself ignored, and it does not forget macros |
| `` `pragma `` | ignored | implementation-specific by definition |
| `` `line `` | rejected | it would move the file and line a token reports; this preprocessor reports the physical position of every token |
| `` `begin_keywords ``, `` `end_keywords `` | rejected | the reserved words are those of Annex B, and do not change |
| `` `default_transition `` | rejected | it sets a default of the transition filter, which is outside the subset; a model that needs it says so here, rather than getting another default silently |

Names other tools define as directives and clause 10.1 does not list
(`` `undefineall ``, `` `__FILE__ ``, `` `__LINE__ ``, the `` `delay_mode_* ``
family and the two `` `default_* `` delay directives) are rejected by name
rather than read as the use of an undefined macro. Any other `` `name `` is a
macro usage. An ignored directive leaves no token: one that takes operands (`` `timescale ``,
`` `default_nettype ``, `` `default_discipline ``, `` `unconnected_drive ``,
`` `pragma ``) is dropped with the rest of its line, and one that takes none
(`` `celldefine ``, `` `endcelldefine ``, `` `resetall ``,
`` `nounconnected_drive ``) removes only itself. A rejected one is the
`unsupported_directive` diagnostic and the rest of its line is dropped.

### Macros

- An object-like macro expands to its text. A macro named in that text is
  expanded in turn, so one macro can stand for another, as far as the
  nesting limit.
- A function-like macro must be called with an argument list. Its actual
  arguments are collected before expansion, then each is expanded and
  substituted for its parameter. A comma separates arguments only outside
  nested parentheses, brackets, braces and attribute delimiters (`(* ... *)`).
  Each closing delimiter must match its opener (crate's rule). An argument
  may be empty and may span lines. A count that differs from the definition
  is the `wrong_argument_count` diagnostic.
- A formal argument is any word, a reserved word included: the LRM's grammar
  asks for a simple identifier, but the PSP sources name theirs `min` and
  `max`, which Annex B reserves, so the preprocessor substitutes a parameter
  wherever its word stands in the macro text, whatever token the lexer made
  of it (crate's rule).
- A macro used while its own text is being read, directly or through other
  macros, is the `recursive_macro` diagnostic, at the recursive use, with a
  note for each invocation on the way there.
- `` `" `` (a string in macro text) and ``` `` ``` (token pasting) are
  rejected: none of the seven models uses them.
- A `` `define `` met in macro text is a diagnostic: a macro cannot be
  expanded into a definition. `` `undef `` and `` `include `` may appear
  there.
- The LRM reserves macro names that begin with `__VAMS_` (clause 10.4): a
  `` `define `` of one is a diagnostic.

### Configuration

`Config` is public and `Config::default()` sets no include path and two
predefined macros:

- `` `__VAMS_ENABLE__ ``, which clause 10.5 of the LRM asks every Verilog-AMS
  implementation to define. It is always defined, whatever the
  configuration says.
- `` `__CAPSAICIN__ ``, this simulator's selector, the macro clause 10.5
  asks each simulator to document. It is documented here: a model selects
  text for capsaicin with `` `ifdef __CAPSAICIN__ ``.

`` `__VAMS_COMPACT_MODELING__ ``, which clause 10.5 defines only when a
simulator supports every compact-modelling extension, is not defined by
default: capsaicin does not support them all. A caller may configure it
(`-D__VAMS_COMPACT_MODELING__`) to select the text a model keeps for such a
simulator; what that text uses is still diagnosed where it is not supported.
A `` `define `` of it in a source stays `reserved_macro_name`.

`include_paths` are searched after the directory of the including file.
`defines` adds macros, as a `-D` option does, each with a name and a text
that may be empty; every configured macro is predefined, so `` `undef ``
has no effect on it. `limits` holds the sizes and depths a run may reach:

| Limit | Default | Diagnostic when exceeded |
|---|---|---|
| `max_include_depth` | 64 | files on one `include chain, the top-level file not counted |
| `max_file_bytes` | 16 MiB | bytes in one file |
| `max_total_bytes` | 64 MiB | bytes in every file of one run |
| `max_expansions` | 1,000,000 | macro expansions of one run |
| `max_expansion_depth` | 200 | macro calls nested in one another's argument lists |
| `max_expanded_tokens` | 4,000,000 | tokens that macro expansion puts into the stream |

Files are read through the `FileProvider` trait. `FsProvider` reads the file
system; `MemProvider` serves an in-memory tree, so a test needs no disk.
A run returns the token stream, or every diagnostic it collected, up to 100,
after which it stops.

### Diagnostics

Each diagnostic prints `file:line:column: error[kind]: message`, then one
indented note per macro invocation that led to its position, innermost
first. An unterminated conditional in an included file also reports the
include site. A run reports every diagnostic it can recover from, in the
order it met them.

| Kind | When | Message |
|---|---|---|
| `recursive_macro` | a macro is used while it is being expanded | `` recursive expansion of macro `LOOP: it is already being expanded `` |
| `missing_include` | no searched directory holds the file | `cannot find include file "nowhere.h" (searched: ., b)` |
| `include_cycle` | an include chain returns to a file it is reading | `` `include "a.va" is cyclic: a.va includes b.va includes a.va `` |
| `include_too_deep`, `expansion_too_deep`, `expansion_too_large`, `file_too_large` | a limit of the table above | names the limit |
| `unterminated_ifdef` | a file ends with a conditional open | `` `ifdef has no matching `endif before the end of the file `` |
| `stray_else`, `stray_elsif`, `stray_endif` | no conditional is open, a second `` `else ``, an `` `elsif `` after an `` `else `` | `` `else without a matching `ifdef or `ifndef `` |
| `wrong_argument_count` | a function-like macro is called with another number of arguments, or with no list | `` macro `PAIR takes 2 arguments, 1 given `` |
| `unclosed_argument_list` | an argument list never closes | `` macro `PAIR has no closing parenthesis for its argument list `` |
| `mismatched_argument_delimiter` | a closing delimiter does not match its opener | `` macro `PAIR expected ')' in its argument list, found ']' `` |
| `unsupported_directive` | a directive of the policy table that is rejected | `` `line is not supported: this preprocessor reports the physical file and line of every token `` |
| `undefined_macro` | a macro is used that is not defined | `` macro `NOPE is not defined `` |
| `malformed_directive` | a directive's operand is missing or of another kind | `` `ifdef needs a macro name, found ')' `` |
| `malformed_macro_definition` | a parameter list is not well formed, or a configured macro has a name that is not an identifier | `` the parameters of macro `M must be separated by commas, found the identifier 'b' `` |
| `directive_in_macro_text` | a `` `define `` in macro text | `` a `define cannot appear in macro text: expanded from `M` `` |
| `reserved_macro_name` | a `` `define `` of a name beginning with `__VAMS_` | `macro names beginning with __VAMS_ are reserved by the LRM (clause 10.4)` |
| `unsupported_macro_construct` | `` `" `` or ``` `` ``` in macro text | `` `" (a string in macro text) is not supported `` |
| `unexpected_char`, `invalid_identifier`, `malformed_number`, `invalid_escape`, `unterminated_string`, `unterminated_comment` | a lexical error | says what was needed |
| `io`, `invalid_utf8` | a file cannot be read, or is not UTF-8 | names the file and the error |

### The syntax tree

**Status, 2026-12-26 (#277): the second stage of the compiler exists, in the
same crate.** `Parser::default().parse(stream)` takes the token stream a
`Preprocessor` produced and returns a `SyntaxTree`, or every diagnostic of
the run. The tree is written from Annex A of the LRM for the shape of each
construct, clause 4.2 for the operators, clause 3.4 for parameters and
their ranges, clauses 3.6 and 3.12 for natures, disciplines and branches,
and clause 5 for the analog block. It records what was written and where;
it decides nothing about what it means.

The accepted subset, which is what the resistor, the capacitor and the
diode under `tests/fixtures/smoke/` need:

| Construct | Accepted | From |
|---|---|---|
| Top level | `nature`, `discipline` and `module` declarations in any order | A.1.2, A.1.6, A.1.7 |
| Nature | `nature Name [: Parent] [;]` with `name = value;` attributes; a parent is a nature or `discipline.potential` or `discipline.flow` | 3.6.1 |
| Discipline | `discipline Name [;]` with `potential N;`, `flow N;`, `domain discrete\|continuous;` and `aspect.attribute = value;` | 3.6.2 |
| Module header | `module` or `macromodule`, the name, then `(a, b)`, `(inout electrical a, input b)` or `()`, then `;`. A header that gives directions leaves no port declaration for the body. An omitted positional port is diagnosed. | A.1.3 |
| Ports | `inout`, `input`, `output` with an optional discipline and a list of names, in the header or in the body; a discipline followed by its nets (`electrical a, b;`) | A.2.1.2, 3.6.3 |
| Branches | `branch (p, n) a, b;`, `branch (p) a;` and `branch (<p>) a;` | 3.12 |
| Parameters | `parameter` and `localparam`, with an optional type (`integer`, `real`, `realtime`, `time`, `string`), defaults, and `from` and `exclude` ranges: `(lo:hi)`, `[lo:hi]` and the mixed forms, `exclude value`, and `-inf` and `inf` as interval bounds only | 3.4 |
| Variables | `real` and `integer` declarations with initialisers, at module level and at the head of a named block | 3.2, 5.3 |
| Attributes | `(* name = value, flag *)` before a module, a module item, a declaration or a statement; a reserved word can be an attribute name, as `units` is one of the standard attributes (crate's rule) | 2.9 |
| Analog functions | `analog function [real\|integer] name;`, `input` declarations, `real`, `integer` and parameter declarations, one statement and `endfunction` | 4.7, Syntax 4-5 |
| Analog block | `analog` and one statement: a block, an assignment, a contribution, an `if`, a `case` or a system task | 5.2 |
| Statements | `x = v;`, `V(a, b) <+ v;` (the left side an identifier, `potential` or `flow` of one branch or net, or of two nets), `begin ... end`, `begin : name ... end` with optional local declarations, `if (...) s else if (...) s else s`, `$strobe("...", x);`, `$warning("...", x);`, `$error("...", x);`, `$fatal(n, "...", x);`, `$finish(n);`, `$stop(n);`, `@(initial_step) s` ([VBIC 1.3](#vbic-13)), and a `;` that stands for no statement | A.6.4, 5.10, 9.7 |
| Case | `case (e) item {item} endcase`, at least one item, each `e {, e}: s` or `default: s`, the colon after `default` optional, and at most one `default` | 5.8.3, A.6.7 |
| Loops | `while (c) s`, the statement `s` any statement, loops included; an `else` after a loop binds to the nearest `if` | 5.9.1, A.6.8 |
| Aliases | `aliasparam name = parameter;` at module level, one alias per declaration, with attributes; `aliasparam name = $mfactor;` names a hierarchical parameter system function | 3.4.7, 9.18, A.2.1.1 |
| Expressions | numbers as written (a size before a based constant is part of it), strings, identifiers, every operator of Table 4-1 with the precedence of Table 4-3, parentheses, and `?:` | 4.2 |
| Calls | a call to an identifier (`V(a, b)`, a user-defined function), to a reserved word (`ddt`, `exp`, `white_noise`, `potential`, `flow`, every name of A.8.2 and Tables 4-14 and 4-15) or to a `$` function (`$temperature`, `$vt(300)`, `$simparam("gmin", 1e-12)`); a port probe `I(<p>)` (an identifier or `flow`) | A.8.2, 5.4.3 |

Rules a reader of the tree meets:

- A call keeps its callee and its arguments in the order they are written.
  Whether the callee of `V(a, b)` is an access function or a user-defined
  function follows from the declarations in scope (3.13.2), which the
  parser does not resolve; the tree keeps the name as written. A port
  probe `I(<p>)` is its own node, and cannot receive a contribution.
- Operators associate to the left, the conditional to the right, and a
  unary operator binds tighter than `**` (Table 4-3), so `-a ** b` is
  `(-a) ** b`. Parentheses are nodes of the tree, so what the model wrote
  is kept. Whether an operator is legal on real operands (Table 4-2) is
  for a later stage.
- In an `inout`, `input` or `output` declaration the discipline and the
  ports are all identifiers, so the first identifier is the discipline when
  a second one follows it before a comma: `inout electrical a, b` declares
  the ports `a` and `b` of `electrical`, and `inout a, b` declares the
  ports `a` and `b` with no discipline (crate's reading of A.2.1.2).
- A statement of the tree is one `if` for an `if`, `else if`, `else` chain:
  the arms are listed in order and the `else` is kept apart.
- A `case` statement keeps its items in source order and its `default`
  apart, so where the `default` was written is not kept: it has no effect.

Everything else in the language is a diagnostic (`unsupported_statement`
or `unsupported_construct`) and is skipped whole, so that one run reports
every problem it can find: `casex` and `casez`, the `for`, `repeat` and `forever`
loops, event and delay control, the
indirect contribution `V(a) : I(a) == v;`, `analog initial`, an `output` or
`inout` argument of an analog function, arrays and vector nets, hierarchical
names, concatenations,
attributes inside an expression, string variables, module instantiations,
`generate`, `specify`, and the top-level constructs the subset has no use
for (`connectrules`, `paramset`, `primitive`, `config`, `function`, `task`).
A string parameter is parsed; the list of strings a `from` or an `exclude`
of one can name (`'{ "NMOS", "PMOS" }`) does not pass the lexer, which
reports `malformed_number` for the apostrophe, so the parser never sees an
assignment pattern or a parameter array.

The site of a module, an item, a declaration or a statement starts at its own
first token, not at an attribute before it; each attribute has its own site.
A dangling attribute instance is diagnosed at its opening `(*`.

Every node of the tree carries a `Site`: the span of its first token, the
span of its last token, and the invocation its first token was expanded
from. The ends can be in different files when an `` `include `` falls
inside the construct, and in a macro definition and its caller when a macro
expansion does, so a site is two tokens and not one `Span`; `Site::span`
gives the one range that covers it when there is one. `SyntaxTree` owns the
files the preprocessor read, so `tree.position(&site)` is the
`path:line:column` of the first token and `tree.notes(&site)` the
invocations that led to it. A construct that came from a macro body points
into that body; an argument of the call keeps the position it was written
at and records no invocation.

The parser uses recursive descent. After `exclude (` it looks for the
interval separator, accounting for parentheses and conditionals, so
`exclude (1 + 1) * 2` keeps the whole expression as one value. Operators
are read by precedence climbing, so the recursion grows with the nesting of
parentheses, calls, unary operators and conditionals, not with the length
of an expression; blocks and statements nest in the same counter, which has
a limit, `Limits::max_nesting_depth` (default 200).

The tree of an expression can be higher than that recursion is deep: a chain
such as `a + b + c` is read by a loop and built one level higher at each
operator, and walking, printing, cloning, comparing or dropping a tree
recurses once per level. `Limits::max_expression_depth` (default 500) limits
the levels of one expression, so a chain of 499 operators is accepted and
one of 500 is `nesting_too_deep`. With the default limits no input can
exhaust the stack. A run collects at most 100 diagnostics, as the
preprocessor does.

The diagnostics of the parser:

| Kind | When | Message |
|---|---|---|
| `unexpected_token` | a token that cannot stand where it is, or a closing delimiter that does not match its opener | `` expected ')' to close the argument list opened at t.va:3:14, found ']' `` |
| `unexpected_eof` | the input ends inside a construct the parser has not finished | `` expected an expression, found the end of the input ``; `` expected 'end' to close the block opened at t.va:2:18 `` |
| `unsupported_statement` | a statement of the language the subset does not accept; the statement is skipped whole | `` the 'casex' statement is not supported `` |
| `unsupported_construct` | a construct of the language the subset does not accept | `` arrays are not supported `` |
| `nesting_too_deep` | deeper than `max_nesting_depth`, or an expression higher than `max_expression_depth` | `` nested deeper than the limit of 200 ``; `` expression deeper than the limit of 500 `` |

A diagnostic in text a macro brought to the stream carries the notes of
the token stream, naming each invocation on the way there. A malformed
contribution target is reported at the offending callee or terminal.

### Tests

`cargo test -p capsaicin-verilog-a` runs the unit tests of the lexer and
the parser and the integration suites over this repository's own files.
Those suites read no file outside `tests/fixtures/`, and every file there was
written for this repository: none is copied from a model or a PDK. One more
suite, ignored
unless `CAPSAICIN_VA_ROOT` names a checkout, runs the preprocessor over a
compact model the oracle compiles.

- `tests/fixtures.rs` reads the fixtures on disk. `nested_macros.va` has an
  object-like macro that expands to another macro; `function_macros.va` a
  function-like macro with three arguments,
  nested calls and an argument with commas inside parentheses;
  `continuation.va` a definition continued over four lines;
  `undef_redefine.va` an `` `undef `` followed by a redefinition;
  `conditionals.va` nested `` `ifdef `` in taken and untaken branches, read
  with three predefined selections. Each asserts the positions of the tokens
  a fixture produces, against positions found in the fixture's own text.
- `tests/fixtures/pdk/` is the smoke test of an include tree shaped like a
  PDK model directory: a top model that includes a `discipline.h` guarded by
  an `` `ifdef `` with its text in the `` `else `` branch, as the standard
  definition file is; a `constants.vams`; a `macros/` directory with a
  definition continued over lines, reached both through `..` from a sibling
  and through the include path from a cousin; and `nested/level1.va` to
  `level3.va`, three levels deep. The suite checks that the guard keeps the
  three readings of `discipline.h` to one declaration, that a token of a
  macro body points into that body under the right chain of invocations, and
  that a predefined selector picks a branch.
- `tests/preprocess.rs` and `tests/diagnostics.rs` use an in-memory tree:
  the first what the preprocessor accepts, the second the text of every
  diagnostic.
- `tests/smoke_models.rs` reads the three smoke-test models on disk,
  `tests/fixtures/smoke/resistor.va`, `capacitor.va` and `diode.va`, each
  with the disciplines of the self-authored `disciplines.va` it includes,
  through the preprocessor and the parser, and asserts the tree: ports in
  order with their direction and discipline, a named branch with its
  endpoints in order, parameters with their types, defaults and ranges,
  attributes, the statements of the analog block in order, and the
  position and the invocation note of a contribution that a macro wrote.
  The models are written for this repository and are no one's device.
- `tests/lower.rs` lowers the three smoke-test models on disk and checks
  the graph against hand-derived values: the resistor at several biases,
  resistance values, `count`, `tc1` and temperatures (it is `V / r` at the
  defaults), the diode exponential with `n` and `$vt` at several
  temperatures, with `k` and `q` stated in the test, and the capacitor,
  whose charge `c * V(p, n)` is the operand of `ddt` while the leak
  contribution stays outside it. Short modules written in the test cover a
  default that reads an earlier parameter and an override that reaches it,
  access functions declared with other names, statement order, branch
  direction and the sign of a reversed contribution, a named branch and
  its terminal pair, integer division, the merge of an `if`, the
  conditional operator, the conversions, the functions and based
  constants.
- `tests/derivatives.rs` splits and differentiates the three smoke-test
  models on disk through `Model::split_flows` and `Model::jacobian`, and
  short modules written in the test: the resistor's Jacobian is the series
  conductance `1 / (count * r * (1 + tc1 * (T - 273.15)))` at six biases,
  resistances, `count`, `tc1` and temperatures, exact against the graph and
  within one part in a million of a central difference; the diode's is
  `is / (n * vt) * exp(vd / (n * vt))` at six, within 1e-12 relative
  error of the analytic slope and within one part in a million of a
  central difference at five. At −1.5 V both samples round to `-is`,
  so only the analytic slope is checked there. The capacitor's
  charge is `c * V` with derivative `c` and its resistive part `leak * V`
  with derivative `leak`, exact, at four capacitances and leaks, and the
  same charge is found through a variable, a subtraction from zero, a
  constant scale, a division and a contribution against the branch. Each
  column and row of the terminal Jacobian sums to zero on the three
  models and on crossing branches over three nets, whose net currents are
  also within one part in a million of a difference taken on each net's
  potential. Short modules cover a `ddt` used as a factor, under another
  `ddt`, under a function or under a comparison (`FlowSplitError`, with the
  operating point still available); a derivative that follows the selected
  arm at the switching point and skips a singular or out-of-domain arm the
  value does not take; `abs`, `min` and `max` at zero and on a tie; a
  singular derivative refused and a constant one kept at zero; and integer,
  truth-valued and step results with derivative zero.
- `tests/lower_diagnostics.rs` is the text of every diagnostic of the
  lowering, each at a position found in the input's own text, including a
  diagnostic in text a macro brought, with its invocation notes, a run
  with several problems in source order and the limit of 100.
- `tests/loops.rs` lowers `while` loops written in the test and runs them
  through `Model::operating_point`: the shape of the loop in the graph,
  zero, one and several iterations against a hand-computed sum with the
  loop-carried values after exit, a condition that reads the carried
  value, a literal condition, the iteration bound at exactly
  `MAX_LOOP_ITERATIONS` and one iteration more, a loop behind a false
  condition and a body in error that no iteration reaches, a loop in a
  loop, a scaling loop under a conditional, the derivative through a loop
  against a central difference and the slope of a voltage-dependent
  carried value, a loop that reads `ddt`, the inspection of every node,
  and an `if` inside the body.
- `tests/case.rs` lowers `case` statements written in the test beside the
  `if` chains they stand for, and requires equal values and derivatives, or
  equal diagnostics: parameter and bias-dependent selectors, several
  expressions in an item, overlapping items, a missing `default`, definite
  assignment, and `ddt` and zero potential contributions under each kind of
  selector.
- `tests/parser.rs` is the tree of short inputs written in the test:
  ordered ports, the ANSI header, branches and their endpoints, parameter
  and variable declarations, every form of range with `inf`, statement
  order, `if` chains and named blocks, access functions and their argument
  order, the precedence and associativity of every operator, parentheses,
  calls to reserved words, identifiers and `$` functions, numbers as
  written, attributes, string parameters, natures and disciplines, and the
  sites of declarations, statements and expressions, including a construct
  that a macro wrote and one that an include split across two files.
- `tests/parser_diagnostics.rs` is the text of every diagnostic of the
  parser: a mismatched delimiter, a malformed declaration, the end of the
  input inside each construct, unsupported statements and constructs, a
  run with several problems in source order, the notes of a diagnostic in
  macro text, and the nesting limit. Two of its tests feed the parser
  every prefix of one token stream and 20,000 pseudo-random streams of
  tokens, and hold that it returns every time.
- `tests/pinned_models.rs`, with `--ignored`, reads the
  `libs.tech/verilog-a` directory of `IHP-Open-PDK` at the revision
  [`tools/oracle/osdi.lock`](../tools/oracle/osdi.lock) pins from
  `CAPSAICIN_VA_ROOT`. One test preprocesses the four top files of PSP
  103.8.2 and JUNCAP 200.6.2 and fails on the first diagnostic. The other
  parses `psp103.va` and holds the diagnostics of its lowering to a
  committed list, line for line: the constructs the lowering does not
  evaluate ("The constructs of the quasi-static PSP" below). Nothing of
  the model is committed.
- `examples/resolve.rs` reads one file through the whole front end from
  the command line, with the same options: it prints the diagnostics of
  the first stage that has any, or how many tokens and files the
  preprocessor read and what the module resolved to.

- `examples/preprocess.rs` does the same from the command line for any
  file: `cargo run -p capsaicin-verilog-a --example preprocess --
  -I<dir> [-Dname[=value]] <file>...` prints every diagnostic, or how many
  tokens and files a run produced.
- `examples/emit.rs` emits the Rust device of a module from the command
  line, as "The generated devices" below records; an error names the
  module, the construct and where it stands.
- The tests of the emitter are in the crate that holds its output,
  `capsaicin-verilog-a-devices`: `tests/generated.rs` regenerates the
  committed devices and compares them byte for byte, `tests/agreement.rs`
  holds each block to `Model::operating_point` and `Model::jacobian`,
  `tests/binding.rs` the binding and its errors, `tests/emitter.rs` every
  refusal, and `tests/oracle.rs` four decks against the pinned oracle.

**One check on a real model, 2026-12-19.** The fourteen Verilog-A and
`.include` files of `psp103/` at `e73adb4045731ddec21634146d536380057f6a26`,
with the Accellera `disciplines.vams` of version 2.4.0 as the `discipline.h`
they include, preprocess with no diagnostic: `psp103.va` gives 106,124
tokens from 11 files, `psp103_nqs.va` 145,107 from 12, `psp103t.va` 106,737
from 11 and `juncap200.va` 29,090 from 7, by the command above with
`-I` naming that directory. The files were fetched for the check and are
not in the repository. The run is what found the rule about reserved words
as formal arguments; it says nothing about how any other tool reads those
files, and no other model was run.

### Name resolution and the expression graph

**Status, 2026-12-27 (#278): the third stage of the compiler exists, in
the same crate.** `Lowerer::new().lower(&tree)` takes the `SyntaxTree` a
`Parser` produced and returns one `lower::Model` per module, or every
diagnostic of the run. A model holds the module's nets, ports, branches and
parameters with their identities, and a `graph::Graph`: the typed
expression graph of the parameter defaults and the analog block, in the
order its nodes were built, the input to automatic differentiation
("Derivatives" below). The stage is written from the Verilog-AMS LRM 2.4.0, clauses 3.2,
3.4, 3.6, 3.11, 3.12, 3.13, 4.2, 4.3, 4.4, 4.5, 5.4, 5.5, 5.6, 5.8, 7.3.2.1, 9.7, 9.15,
9.19 and Annex D.2 ([`sources.md`](sources.md)); every rule below that it does not
state is the crate's own and is marked so.

#### What resolves

The tree can contain several modules. Each module name must be unique.
Natures and disciplines have global scope (3.13.1), so a discipline can
refer to a nature declared later. A base nature must declare its `access`
identifier, `units` string and `abstol` attribute. A derived nature inherits
its access name and units, and may override `abstol` (3.6.1.2). This stage
checks that `abstol` is declared where required and valid, and leaves the
solver tolerances to the solver stage. A discipline can bind its potential and its flow once each
and declare its domain once. A discrete discipline cannot bind a nature
(3.6.2.2). The lowerer diagnoses a repeated binding at the second aspect
keyword and an unknown nature at its name. `abstol` takes a numeric
constant expression, and a user-defined nature attribute takes a numeric
constant expression or a string literal. The lowerer checks function arity,
operand types and evaluation of those numeric expressions. `ddt_nature`
and `idt_nature` name declared natures and default to the base nature
itself when omitted there. A derived nature can override either with a
nature that shares the base of the inherited target (3.6.1.2). A discipline
may override `abstol`, `ddt_nature` and `idt_nature` for an aspect it binds,
subject to the same restrictions (3.6.2.5).

| Name | Resolves to | Rule |
|---|---|---|
| Port of the header, `inout`, `input`, `output`, `electrical a, b;` | a net, with the discipline and direction the declarations give it | the same discipline twice is one declaration, another discipline is `duplicate_symbol`; a net used in a branch needs a discipline |
| `branch (p, n) b;` | a named branch over two nets, or a net and ground; `branch (<p>) b;` a port branch | the terminals are nets declared before the branch (crate's rule on order: nets are declared first) |
| `parameter`, `localparam` | a parameter with its keyword, type, default and ranges | the type follows the default when none is written (3.4.1); a default of the other numeric type is converted; `realtime` and `time` are not supported |
| `real`, `integer` at module level or at the head of a named block | a variable bound to a node of the graph | each assignment binds a new node, so a read sees the value current at its statement |
| `V(...)`, `I(...)` or the names the natures declare | the aspect of the discipline of the nets the access names | the access function names come from the `access` of the natures the discipline binds (4.4), never from the spelling: a parameter or variable of the same name keeps the module's namespace and makes that name unavailable (3.13.2) |
| `potential(...)`, `flow(...)` | the potential or the flow of the branch, whatever the names | the generic access functions of 5.5.1 |

A block is a scope: a name declared in a named block is not the module's,
and a name declared twice in one scope is `duplicate_symbol`. A block
name is a name of the enclosing scope (5.3.2, 6.7). A default, a
range bound and variable declaration initialiser are constant expressions
(3.2, 3.4, 5.3). `Model::operating_point` evaluates every initialiser,
including one whose value is overwritten before it is read. This applies inside named blocks too. Use a procedural
assignment to initialise a variable from a signal. A variable the analog
block never assigns keeps its declaration value, or zero of its type if
it has no initialiser (3.2). An analog variable can retain its value
between evaluations, including on re-entry to a named block (5.3.2). The
graph has no instance state, so a read that can see the value of an earlier
evaluation is `unsupported_operation` ("Retained values" below). Any other
read lowers. On a path of the instance that never assigns the variable it
reads the declaration value, or zero (3.2), in the interpreter and in the
generated block alike.
Environment functions
such as `$temperature` and `$vt` are diagnosed in constant expressions,
including `$vt(t)` with an explicit temperature, and so are the instance
inputs `$mfactor`, `$simparam`, `$param_given` and `$port_connected`: a
constant expression holds constant numbers and parameters only (3.4).

The one exception is `$simparam` in a parameter or `localparam` default, as
R3_CMC writes it, alone or inside an expression with constants and earlier
parameters. The default is resolved when the model is bound, from the
simulation parameters given there: `Model::parameter_values_with` in the
graph and `bind_with` in a generated block; `parameter_values` and `bind`
give none. A supplied value wins and an absent one takes the fallback. A
call with no fallback whose name is absent is an error only when its default
is used (not when the parameter is overridden or the arm is not taken):
`ParameterError::MissingSimparam` and `BindError::MissingSimparam` name the
parameter and the simulation parameter. A card value wins over the default,
the ranges apply to the resolved value and `$param_given` stays false for a
default. A range bound and a variable initialiser still refuse `$simparam`,
and the name and fallback refuse what any default refuses.

A bound value is fixed: it does not follow a later change of the simulation
parameters, such as a `gmin` step. To keep binding and evaluation
consistent, give evaluation the same ones, in `Inputs::simparams` or the
block's `simparams`.

`Model::parameter_values`
evaluates defaults in declaration order using the final values of earlier
parameters. An override reaches every default that reads it, including
string defaults. Binding reads only the requested defaults and range bounds. A value must belong to at least one `from`
interval when any are given and must avoid every `exclude` (3.4.2).
The lower bound of an interval must be smaller than the upper one. A
string parameter with numeric range syntax is a declaration error. The
parser does not yet support the string-list syntax of 3.4.2.

Limits of the crate's own, each an error and never a silently different
value:

- The graph is typed at lowering, so an override that would change the type
  of a parameter declared without one (3.4.1) is
  `ParameterError::TypeChange`.
- A parameter declared in a named block is private to it and cannot be
  overridden (5.3.2).
- A plain decimal integer assigned directly to a real or contributed to a
  flow converts to the nearest representable real. For example, both
  `4294967296` and `64'sh0000000100000000` convert to 4294967296.
  A direct integer assignment takes the low 32 bits. A decimal outside
  the finite real range in a real assignment, or outside the signed
  32-bit range in a compound expression or inferred default, receives
  `invalid_type` at the literal.
- A based literal assigned directly to an explicitly typed parameter or
  variable is converted at its own width and signedness (2.6.1).
  This conversion supports up to 128 bits and applies to a
  literal contributed directly to a flow as well. In compound expressions
  and inferred defaults the graph accepts signed 32-bit based literals.
  Other widths and unsigned operands receive `invalid_type` at the literal.
- Real modulus subtracts the product of the divisor and the quotient
  rounded toward zero (4.2.4). A zero real modulus divisor and an argument
  outside the domain of a function or of `**` (4.3) are `EvalError::Domain`.
  Verilog-AMS LRM 2.4.0, Table 4-14 requires a positive exponent for
  `pow(0.0, y)`. The graph and generated blocks extend that domain at
  `y = 0` and return 1, as the real `**` operator does. In ngspice 47
  with openvaf-r v24.0.2mob, a test current `pow(V(p,n), e)` with
  parameter `e = 0` measures 1 A at zero volts and 0 S in a DC transfer
  analysis. A negative exponent at a zero base remains a domain error.

#### The constructs of the quasi-static PSP

**Status, 2026-12-28 (#282, #522, #523, #524, #525).** The parser and the name
resolution read the module the oracle compiles, and the lowering reads it
with no diagnostic left. The input is `psp103.va` of
`IHP-GmbH/IHP-Open-PDK` at `e73adb4045731ddec21634146d536380057f6a26`
(`PSP_REF` in [`tools/oracle/osdi.lock`](../tools/oracle/osdi.lock)), the
top file of `ihp-sg13g2/libs.tech/verilog-a/psp103/`, with `psp103/` and
`mosvar/` of the same directory as its include paths and no define but the
preprocessor's own: the file defines `OPderiv` itself, and `__XYCE__`,
`NQSmodel`, `SelfHeating` and `insideADMS` stay undefined, which selects
the quasi-static module `PSP103VA` without self-heating. The command,
from a checkout of that revision, is

```sh
cargo run -p capsaicin-verilog-a --example resolve -- \
  -I<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/psp103 \
  -I<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/mosvar \
  <IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/psp103/psp103.va
```

and `tests/pinned_models.rs` holds its output to the committed list.

- **It parses with no diagnostic.** 106,124 tokens from 11 files, as
  before; `aliasparam` is a module item and `while` a statement of the
  tree, where each was a diagnostic that skipped the construct.
- **Every name resolves.** The two aliases name their parameters
  (`DTEMP` for `TRISE`, `TREF` for `TR`), the names of the loop's
  condition and body bind, and no diagnostic of the run is an unresolved
  name, a type error or a range problem.
- **No diagnostic remains.** The stress-scaling `while` loop (#524), the
  instance inputs and noise functions (#522), the 50 `ddx` calls (#523), and
  the seven zero potential contributions and the flow read `I(NOII)` (#525)
  lower. The other three top files (NQS, the self-heating module and JUNCAP)
  also parse cleanly. The same command reports only `unsupported_operation` and
  `implicit_equation` across those inputs. The pinned lowerer test covers
  the quasi-static module.
- **The 50 `ddx` calls lower (#523).** Each is the derivative of a
  variable assigned earlier, as `ddx(ids_i, V(GP))`, with respect to the
  potential of one of six nets, `BD`, `BP`, `BS`, `DI`, `GP` and `SI`: the
  probes are all node potentials to ground, read through the access
  function `V`, and none is a branch flow. Each becomes a subgraph of
  ordinary nodes ("Derivatives" below). Naming the net to differentiate
  with respect to needs no additional voltage input.

What each construct does:

| Construct | Parser | Name resolution |
|---|---|---|
| `aliasparam name = parameter;` | an item of the module, one alias per declaration, attributes allowed (3.4.7, A.2.1.1); in a block it is a diagnostic | the alias is a name of the module's scope, so any other declaration of that name is `duplicate_symbol`; the parameter it names is resolved once every module-level declaration is read, so either order of declaration works, several aliases may name one parameter, and a `localparam` or a string parameter can be named. An alias of an unknown name is `unknown_symbol`, of a net, a variable, a branch or another alias `invalid_declaration`. `Model::aliases` lists them and `Model::alias` gives the parameter |
| an alias in the equations | as written | `invalid_type`: the LRM asks the equations to name a parameter by its original name, not by its alias, so an alias has no value, cannot be assigned, and hides an access function of the same name as a parameter does. The message names the parameter |
| `aliasparam name = $mfactor;` | a hierarchical parameter system function is a legal target (3.4.7, 9.18); another system function is `invalid_declaration` | the alias names the multiplier of the instance, for overriding it: `Model::mfactor_aliases` lists them and a generated block takes the name for `$mfactor`. An alias of `$xposition`, `$yposition`, `$angle`, `$hflip` or `$vflip` is `unsupported_operation`: the function is not lowered, so neither is its alias |
| `while (c) s` | a statement (5.9.1, A.6.8) | lowered to a loop of the graph ("The graph" below): the test runs before each execution of the body, which runs zero, one or more times. A variable the body assigns is carried through it and is the loop's result after it. The loop assigns, for what follows it, what was assigned on entry and, when the first test holds, what the body assigns; a later read that a varying first test can leave unassigned is refused ("Retained values"). A contribution in the body or `ddt` in the condition or body is `unsupported_operation` where it stands (5.9, 4.5.15) |
| `ddx(expr, probe)` | a call to a reserved word | exactly two arguments; the first a numeric expression and the second a scalar node potential, a branch to ground such as `V(a)` or `potential(a)` (4.5.6, Syntax 4-3). The probe is resolved as any signal access is, but a net it names to ground gets no voltage input. The derivative lowers to a subgraph of ordinary nodes ("Derivatives" below). A branch flow is a probe the LRM allows and the graph has no input for: `unsupported_operation` at the probe. `V(a, b)` and a named branch over two nets are `invalid_type`. A `ddx` may stand in a conditional or a loop as it keeps no state (4.5.15). A completed loop can supply a value held fixed with respect to the probe. A live carried value or a loop that depends on the probe gives `unsupported_operation` at the `ddx` call. As an analog operator it makes a `&&`, `\|\|` or `?:` around it evaluate every operand (4.2.3). A real remainder under a `ddx` is `unsupported_operation` at the remainder |
| `white_noise(pwr [, name])`, `flicker_noise(pwr, exp [, name])` | calls to a reserved word | one or two, two or three arguments, whose names resolve; the optional name is a string literal (4.6.4). The source is zero: it is active in a small-signal noise analysis only (4.6.4), which the graph does not evaluate, and the nodes its arguments built are dropped after their names resolve |
| `$mfactor` | a system function | takes no argument, and is an input of the graph, `Input::Mfactor`, the multiplier of the instance (9.18), 1.0 for one instance. Every contribution to a branch flow is multiplied by it, as the simulator applies that scaling automatically and no model can turn it off (6.3.6); a model that multiplies by `$mfactor` itself is scaled twice, which the lowering does not detect |
| `$simparam(name [, fallback])` | a system function | one or two arguments; the first a string literal or a string parameter, the fallback a number (9.15). The call is a node that reads the simulation parameters of `Inputs`: a supplied value wins, an absent one takes the fallback, and a call naming an absent parameter with no fallback has no operating point, with `EvalError::MissingSimparam` naming it |
| `$param_given(p)` | a system function | one argument, the name of a parameter of the module; a net, a variable, a parameter of a named block or an alias is `invalid_type` and an unknown name `unknown_symbol` (9.19). The call is an input of the graph, `Input::Given`, that reads whether the instance overrides the parameter: 1 or 0, the same for an override equal to the default as for any other, and 0 for a `localparam` |
| `$port_connected(p)` | a system function | one argument, the name of a port of the module; a net that is not a port, a variable or a parameter is `invalid_type` and an unknown name `unknown_symbol` (9.19). The call is an input of the graph, `Input::Connected`, that reads whether the instance connects the port to a net: 1 or 0, and 1 for a port connected to a net nothing else touches, as the LRM says. The value is fixed at elaboration, so it cannot change during a simulation and may guard an analog operator (4.5.15) |
| `$strobe`, `$warning`, `$error` | system tasks | no effect on the graph or on any value or derivative. The first argument of `$strobe` is a format string literal, and the other arguments are lowered for the names they use; `$warning` and `$error` take the same form, or no argument at all (9.7.3). Nothing is printed: the block has no output channel |
| `$finish [ (n) ]`, `$stop [ (n) ]` | system tasks | at most one argument, a number, lowered for the names it uses (9.7.1, 9.7.2). The statement records a check that carries the task: a reached one ends the evaluation with `EvalError::Control`, which names `$finish` or `$stop` and the statement, and a reached `$stop` is the same result with the task named, as the simulator has no interactive mode to resume from |
| `$fatal [ (n [, message...]) ]` | a system task | no argument, a number, or a number then a message in the form of `$strobe` (9.7.3). Like `$finish`, and it ends the simulation as an implicit `$finish` does |
| `$simparam` in a parameter default | resolved at binding from the simulation parameters given there, else the fallback | lowers; a call with no fallback and no supplied name is a bind error |
| `$mfactor`, `$param_given`, `$port_connected` in a parameter default, a range bound or an initialiser, and `$simparam` in a range bound or an initialiser | as above | `invalid_declaration`: a constant expression holds constant numbers and parameters only (3.4), and these read the instance or the simulator. The value keeps its type as a deferred one, so the uses that follow still check |
| `V(a, b) <+ x` | a contribution | the branch is a potential source whose flow the circuit solves for ("Branches, voltages and contributions"). `V(a, b) <+ 0.0` whose flow nothing reads is a collapse instead. The emitter binds the final source type per instance ("The interface" below). A source type switched under a condition that can change, and an unread zero to ground, are `implicit_equation` |
| `I(NOII)` in an expression | a signal access | the retained flow of the branch, zero here because its noise contribution is zero outside noise analysis. A probe, a flow of a branch with no contribution, is `implicit_equation` ("Branches, voltages and contributions") |

In a parameter default `$mfactor`, `$param_given` and `$port_connected`
are refused, as `$temperature` is. The PSP uses each of the four in the
analog block alone.

**The instance inputs and the noise functions (#522).** `Inputs` carries
what an instance adds to the voltages and the parameters: `given`, whether
the instance overrides each parameter, as `$param_given` reads it (9.19);
`connected`, whether the instance connects each port to a net, in the order
of `Model::ports`, as `$port_connected` reads it (9.19); `mfactor`, the
multiplier of the instance (9.18), 1.0 for one; and `simparams`, the
simulation parameters `$simparam` reads by name (9.15).
`Inputs::new` gives none of them: nothing overridden, every port connected,
one instance, no simulation parameter. A `$simparam` call is one node, with the fallback for
operand; the fallback is evaluated whether or not the simulator supplies
the parameter, so an error in it is reported, and the derivative of the
call is zero when the parameter is supplied and the fallback's otherwise.
The simulation parameters can change during an analysis, as `gmin` does
under gmin stepping, so the node is not constant: it cannot condition an
analog operator (4.5.15) and cannot scale a `ddt` in the split. The
multiplier scales each contribution where it is made, so a flow, its
charge and both derivatives carry it exactly once, whether the model reads
`$mfactor` or not; `Model::contributions` holds the scaled values and
`Model::mfactor` the input node. A noise source lowers to the literal zero,
and the nodes its arguments built are dropped once their names resolved:
at an operating point and in the charges it adds nothing to any value or
derivative. Compiled models do not support small-signal noise analysis, so
the power and the exponent of a source are read for their names alone.

**The simulation control tasks and `$port_connected` (#549).** The LRM
counts five simulation control tasks for the analog context (9.7, Table
9-4). Two end the simulation: `$finish`, after the current solution is
complete (9.7.1), and `$fatal`, which is an implicit `$finish` (9.7.3).
One suspends it: `$stop`, at a converged timepoint, and the mechanism for
resuming is the implementation's (9.7.2). Two are non-fatal, a run-time
error and a run-time warning: `$error` and `$warning` (9.7.3). Nothing
here prints a message, so the non-fatal tasks and `$strobe` have no effect
at all. The three that stop or end are not dropped: the statement records
a check whose `control` names the task and its site, and the argument of
the task is the check's value, read for its errors alone as any reached
statement is. `Model::operating_point` and `Model::jacobian` return
`EvalError::Control` for a reached one, the interpreter's typed result;
`Model::controls` lists the checks outside every loop. A `$finish` under a
false condition, or the whole task in a lane that does not reach it, is
nothing. A generated block cannot end a simulation, so it marks the lane
invalid where the interpreter returns the error, and the circuit's
iteration then fails for that lane: that is what the caller of a compiled
device sees ("The generated devices" below). The LRM says a `$finish`
called during a rejected iteration has no effect and that `$stop`
suspends; neither is a distinction an evaluation can make, so each call
reports. `$port_connected(p)` is `Input::Connected`, the place of the port
in `Model::ports`: constant, as the LRM fixes the value at elaboration
(9.19), so it may guard an analog operator, and of derivative zero.

Before #523 lowered `ddx`, the module produced eight "may read a value
retained from a previous analog evaluation" diagnostics (`css`, `csd`,
`cgs`, `cgd`, `cds`, `cdd`, `cbs`, `cbd`) that were not retention: each
capacitance was assigned from a `ddx` that the lowering refused, so its
assignment bound nothing, and the read of it that followed in the same
evaluation looked unassigned. The resolver records the assignment even
when the expression has no graph node, and a conditional on that value
considers both paths; a numeric parameter default without a graph node
likewise retains its resolved type so that later expressions can check uses
of the parameter. Now that the `ddx` calls lower, each capacitance is a
node of the graph, and the pinned diagnostic list contains no
retained-value errors either way.

#### Retained values

A read is refused if some instance has two evaluations such that one
reaches the read before assigning the variable and the other assigns it.
The lowerer decides this from the conditions of the `if`, `case` and
`while` statements around each read and assignment (LRM 5.8, 5.9):

- A condition is **fixed for the instance** when it reads only parameters,
  `$param_given`, `$port_connected`, `$mfactor` and literals. It has the
  same truth in both evaluations. Any other condition, on a voltage,
  `$temperature`, `$vt` (whose constants the simulator supplies, so also
  with a literal argument), `$simparam`, a branch flow or a loop-carried
  variable, can differ between them.
- Two conditions are the same when their expressions lower to the same
  operations on the same values. `!`, `&&`, `||`, `?:`, a comparison with
  zero and the merge of an `if` are followed, so a condition that implies
  another in this boolean sense counts, and so does a guard that is
  constant through a variable (`initialized = 1; ... if (!initialized)`).
  Every read of one branch flow is the same value, negated when it runs
  against the branch.
- A lazily evaluated operand of `?:`, `&&` or `||` is read only under its
  condition. Where an analog operator makes all operands evaluate, it is
  read on the enclosing path. A `case` reads its item values in order up to
  the first match. This applies even when a later value has an analog operator.
- A truth value (0 or 1) compared with a literal is itself, its negation or
  a constant, so `case` items 0 and 1 of such a selector are exhaustive.
  When an integer parameter's range bounds fold to literals, a `case` is
  exhaustive if its items cover the allowed values after exclusions.
- Equality and inequality on the same operands are complementary, including
  when a real operand is NaN.
- An ordered comparison with a literal implies every weaker bound of the
  same direction on the same expression: `x > 2` implies `x > 1`.
- The first `while` test uses the assignments before the loop. Later tests
  also use assignments from the body. A condition on a loop-carried value
  can differ between the preceding iteration and the test.

Conditions whose relationship is unknown are treated as independent.

So a read lowers when every path to it has assigned the variable, including
by matching conditions, by every arm of an `if` chain or by a `case` that
covers every reachable selector value. It also lowers when the paths that
miss the assignment are fixed for the instance and never assign, as in
`if (mode != 0) x = 1.0;` or a `case` on a parameter with no `default`. It
is refused when the write depends on something that varies, when it follows
the read in the same evaluation, or when a parameter path reads and then
writes (`if (p) x = 2.0 * x;`) and the result is then read, which
accumulates.

A retained value that nothing observes is accepted (#567). A read of a
`real` variable in an assignment to that variable, reached through `+`,
`-`, `*`, unary signs and parentheses alone, as in `x = x * k;`, only
passes the old value on. The new value counts as assigned in this
evaluation where the old one did, and every later read is checked on that
basis. So `if (p) x = V(a); if (q) x = x * k; if (p) I(a) <+ x;` lowers:
with `p` false and `q` true, `x` accumulates, but no contribution, check or
output reads it. The same module with an unguarded read of `x` is refused,
at that read. Any other read of the old value is an ordinary one: an
argument of a call, a condition, a divisor or dividend, the right-hand side
of another variable's assignment, or an update of an `integer`. These can
decide something or raise an evaluation error. The crate has no output
variables, so a variable is observed only where the source reads it. A
module whose
conditions grow past the analysis bound of 262144 decision nodes refuses
the reads it could not decide.

#### Analog functions

A module's `analog function`s (4.7) return `real`, the default, or
`integer`, and take `input` arguments. A call is inlined into the graph:
the body is lowered as statements in a scope of its own, so the graph, the
derivatives (`ddx` of a call included) and the generated block have no
notion of a function, and they are those of the hand-inlined equations.

- The arguments resolve in the caller's scope and are converted to the
  types their declarations give them (4.7.3). Each formal takes its value
  from the supplied argument. An initialiser on its type declaration must
  be a valid constant expression and is never evaluated at a call. There
  must be as many arguments as the function declares.
- The return value is what was last assigned to the function's name, and
  zero if nothing was (4.7.2.1). Each call starts a local at its declared
  initial value, or at zero if it has no initialiser. This per-call lifetime
  is a capsaicin rule (#548).
- A body reads its arguments, its locals, the parameters of the module and
  other functions, declared before or after it, and the environment
  functions such as `$temperature` and `$vt`. A variable, net or branch of
  the module is `unknown_symbol`.
- An access function, a contribution, `ddt`, `ddx`, `idt`, a noise function
  and a named block in a body are `unsupported_operation` (4.7.1); so are
  recursion, direct or through other functions (4.7.3), and a parameter
  declared in a function, which is the crate's limit. A function is checked
  whether or not anything calls it.
- The statements of a function called in one operand of `?:`, `&&` or `||`
  are checked only when that operand is evaluated, as those of an `if` arm
  are. An operation holding `ddt`, `ddx` or `idt` evaluates every operand (4.2.3),
  so its calls are always checked; an operator in the arguments of a noise
  function, which are dropped, does not count. Those called in a `while`
  condition are checked at every test, the failing one included. Those
  called in a `case` value are checked only if no earlier value matched.
- A local's initialiser is one of the function's statements, checked only
  where the function is called. A call in the argument of a task that prints
  (`$strobe`, `$warning`, `$error`, the message of `$fatal`) checks nothing,
  as nothing evaluates what is only printed.
- The nearest declaration of a name decides what a call of it means: a
  module function named `V` hides that access function in calls, and a
  variable named as a function hides the function (3.13.2). The alias names
  of the module stay reserved inside a function (3.4.7).
- A call in a constant expression is `invalid_declaration` (crate's limit).
- Calls nest to at most 64 levels, and at most 10000 are inlined in a
  module's analog block, else `nesting_too_deep` (crate's limits).

The per-call rule differs from ngspice 47 with OpenVAF-r `v24.0.2mob`
when a function updates an initialised local. For example, `scaled(x)`
declares `real k = 3.0`, increments `k`, and returns `k*x`. At 0.5 V,
the graph, generated block and oracle each give 2 A for one call with
`x = 0.5`. With two successive calls at `x = 0.5` and `x = 1.0`, the
graph and block give 6 A (2 + 4). The oracle gives 7 A (2 + 5).
The same deck checks an identity function whose formal declares
`x = sqrt(k)` with module parameter `k = -1.0`. All three give 0.5 A.
Run the compiled fixture commands with `function_initializers` in place
of `flow_reads`. [Model](../capsaicin-verilog-a-devices/tests/compiled/function_initializers.va)
and [deck](../capsaicin-verilog-a-devices/tests/compiled/function_initializers.sp),
[reproduction commands](#against-the-oracle).

The generated block has the limits of the inlined equations: in particular
the emitter refuses a varying real converted to an `integer`, argument or
return value included, and an integer division by a varying divisor.

#### The constructs of BSIM-CMG 107.0.0

**Status, 2026-12-29 (#547, #548, #562, #567).** The input is `cmc_models/bsimcmg107/bsimcmg.va`
of `CedarEDA/CMC.jl` at `548cc7aec3fabcc6765b38eaa8ecef1b2630607a`, read
with stand-ins, not committed, for `disciplines.vams` and `constants.vams`
(the latter defining `M_PI` and `P_CELSIUS0`), through the `resolve`
example:

```sh
cargo run -p capsaicin-verilog-a --example resolve -- \
  -I <dir of the stand-ins> <CMC.jl>/cmc_models/bsimcmg107/bsimcmg.va
```

The run reports no diagnostic: the model lowers (#567). `CDSCDR_i` and
`VSAT1R_i`, the last two refused before, are assigned under `ASYMMOD != 0`,
multiplied in place under `CDSCDRN1 != 0` and `VSAT1RN1 != 0`, and read
otherwise only under `ASYMMOD != 0`. With `ASYMMOD = 0` and a nonzero factor
parameter the value still accumulates, unobserved ("Retained values").

Before #562 the run reported 28 variables. They sort as follows:

| Sort | Variables |
|---|---|
| every read follows an assignment on each path that reaches it (20) | `LeffCV_acc`, `T3`, `nVtm`, `beta`, `PTWGR_t`, `cdop`, `dvth_all`, `veseff`, `UC_t`, `RSDRR_t`, `RDDRR_t`, `Vdsat`, `VSAT1R_t`, `MEXPR_t`, `sid`, `PTWGR_i`, `PDIBL1R_i`, `MEXPR_i`, `UC_i`, `UC1_i` |
| a parameter path reads a variable it never assigns, so reads zero (6) | `Tcen0` (`QMTCENCVA_i < 0`), and `PHIBE_i`, `K1_i`, `K11_i`, `K1SAT_i`, `K1SAT1_i` (`BULKMOD = 0`) |
| retained value that nothing observes (2) | `CDSCDR_i`, `VSAT1R_i` |

The model's three zero potential contributions
(`bsimcmg_body.include` lines 3914, 3924 and 3932) stand under
`` `ifdef __NQSMOD1__ ``, `__NQSMOD2__` and `__RGATEMOD__`, which this
command does not define, so this run says nothing about them.

#### R3_CMC and MOSVAR

Run `tools/oracle/sg13-passives` from the repository root. It compiles
R3_CMC 1.1.2 and MOSVAR 1.3.0 from IHP-Open-PDK
`e73adb4045731ddec21634146d536380057f6a26` with openvaf-r and with the
capsaicin emitter. Both Rust blocks stay outside the repository. The
emitter carries opening line and block comments, including the IHP and
Si2 notices. The run also attaches the R3_CMC distribution's licence and
acknowledgment files. R3_CMC is the work of the Silicon Integration
Initiative's Compact Model Coalition, with modifications by IHP. MOSVAR's
developers include Arizona State University, Freescale Semiconductor and
the Silicon Integration Initiative.

The card-expansion deck binds the PDK's three typical resistor wrappers
and two varactor geometries. Both simulators receive the same expanded
arguments. All runs use −40, 27 and 125 °C.

- **R3_CMC.** Current at ±0.1 V and its differential conductance, from
  ngspice's transfer function and capsaicin's AC solve at zero frequency.
  The 1 × 2 µm `rsil` omits the thermal port with `sw_et=0`. The
  0.75 × 1.4 µm `rhigh` (`m=3`) and 1.2 × 3 µm `rppd` (`m=2`) use
  `sw_et=1` and solve the temperature rise at a free `dt` terminal with
  the PDK thermal conductances. A second run of the same `rhigh` sets
  `rthresh=1000` Ω to select the voltage-source equation at both ends.
  The three unmodified cards select the conductance equation.
- **MOSVAR.** A single device from the `sg13_hv_svaricap` card has
  `bi=10` mV and a grounded body. The 4 × 0.4 µm device has one copy
  and the 7 × 0.7 µm device has three. The DC gate and well currents,
  gate admittance and parallel capacitance (`Im(Y)/(2πf)`) are checked
  at −2, −0.5, 0, 0.5 and 2 V, once per frequency decade from 1 MHz to
  10 GHz. The transient integrates the internal nodes and charges with
  Gear-2 for a +2 to −2 V and a −2 to +2 V gate ramp over 200 ns. The two
  time grids are independently interpolated at 10 ns intervals from 10
  through 200 ns.
- **Batching.** Each mixed lane's currents, charges, conductances and
  capacitances match the corresponding singleton bit for bit, including
  the two end-resistance modes and both thermal-port connection settings.

The table gives the largest absolute difference from the live oracle on
2026-12-29, on an Intel Core Ultra 7 155H, Linux x86-64, one simulation
thread, pinned ngspice 47 and openvaf-r v24.0.2mob. A value passes when
its absolute difference is at most `absolute + relative × |reference|`.
The command rejects a 1% perturbation of the resistor conductance and
checks the live oracle against the [816 committed references](../tools/oracle/expected/sg13-passives.tsv).

| Observable | Absolute allowance | Relative allowance | Maximum absolute difference |
|---|---:|---:|---:|
| Resistor current (A) | 1e-15 | 1e-9 | 4.34e-18 |
| Resistor conductance (S) | 1e-14 | 1e-9 | 5.56e-17 |
| Temperature rise (K) | 1e-10 | 1e-9 | 2.23e-16 |
| Varactor DC gate current (A) | 1e-12 | 1e-9 | 0 |
| Varactor DC well current (A) | 1e-14 | 1e-9 | 2.78e-17 |
| Real gate admittance (S) | 2e-12 | 1e-9 | 9.10e-13 |
| Imaginary gate admittance (S) | 1e-16 | 1e-9 | 7.81e-18 |
| Parallel capacitance (F) | 1e-28 | 1e-9 | 7.58e-29 |
| Ramp current (A) | 1e-12 | 5e-4 | 1.64e-10 |

The ascending ramp was added to the command and its expected values
recorded on an Intel Xeon Platinum 8488C, Linux x86-64, with the same
pins and one simulation thread; the maxima above did not change.

The low-frequency real admittance approaches the roundoff of the gate
current through the milliohm series resistance. The ramp compares the
total source current, including the block conductance supplied by
`TransientAnalysis` (#586). The ascending ramp of the larger device at
−40 °C needs the current test's
[rounding allowance](newton.md): MOSVAR delays its inversion charge
through an internal node with `tau` = 0.1 s, whose companion conductance
`tau/h` is about 1e9 S at these steps
([#589](https://github.com/2AMLogic/capsaicin/issues/589)).

**Status, 2026-12-28 (#549).** The same front end reads `r3_cmc.va` and
`mosvar.va` of the same revision, at
`ihp-sg13g2/libs.tech/verilog-a/r3_cmc/` and `mosvar/`. The simulation
control tasks and `$port_connected` lower (#549): of the 25 diagnostics
`r3_cmc.va` gave at `2fc1b5a`, the 19 that were `$warning` (11), `$error`
(7), `$port_connected` (1) and of the 2 of `mosvar.va` the one that was
`$finish` are gone, and no diagnostic took their place. What remained,
out of that issue's scope, was `$simparam` in a parameter default
(`invalid_declaration`, four in R3_CMC, accepted since #564) and
contributions that fix a branch potential or the flow read of such a branch
(`implicit_equation`: two in R3_CMC, one in MOSVAR);
the status above says what is left now. The commands that resolve the two
files, from a checkout of that revision, are

```sh
cargo run -p capsaicin-verilog-a --example resolve -- \
  -I<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/r3_cmc \
  -I<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/mosvar \
  <IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/r3_cmc/r3_cmc.va
cargo run -p capsaicin-verilog-a --example resolve -- \
  -I<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/mosvar \
  <IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/mosvar/mosvar.va
```

#### The complete SG13G2 varactor

Run `tools/oracle/sg13-passives --keep` to compare the four-port
`sg13_hv_svaricap` at 27 °C. Both engines read the `mos_tt` section of
the pinned `cornerMOShv.lib`. The test uses `capsaicin-modelcard` for the
corner, ports and defaults, evaluates the wrapper expressions with
`capsaicin-netlist`, and connects two generated MOSVAR instances, a
`DiodeBlock` and the resistors and capacitors to the circuit solver.
For each geometry the run retains the capsaicin expansion in
`probe_*_nominal/capsaicin.txt`, beside ngspice's `cards.txt`. It checks
every element's ordered terminals and model name, all instance arguments,
and all 60 MOSVAR and 12 diode model arguments. Numeric arguments match
within 2e-13 relative with zero absolute allowance.

| Effective value | Small, capsaicin | Small, ngspice | Large, capsaicin | Large, ngspice |
|---|---:|---:|---:|---:|
| Each MOSVAR W × L (µm) | 4 × 0.4 | 4 × 0.4 | 7 × 0.7 | 7 × 0.7 |
| Each MOSVAR multiplier (`Nx × Ny`) | 1 | 1 | 3 | 3 |
| Diode area (m²) | 9.39330e-12 | 9.39330e-12 | 3.46695e-11 | 3.46695e-11 |
| Diode perimeter (µm) | 13.72 | 13.72 | 24.64 | 24.64 |
| Substrate resistance (Ω) | 280.587981 | 280.587981 | 190.904329 | 190.904329 |
| Gate coupling capacitance (fF) | 0.609580 | 0.609580 | 3.352940 | 3.352940 |
| Gate coupling series resistance (Ω) | 504.450 | 504.450 | 145.614286 | 145.614286 |
| Well resistance (Ω) | 41.890 | 41.890 | 79.384 | 79.384 |

The first MOSVAR connects to `gate` and the second to `other`. Each has
its own floating `bi` node. Both share the internal well `w0`, reached
from the external `well` through the well resistor. The substrate diode
has its anode at `w1`, behind the substrate resistance, and its cathode
at `well`. Both geometries bind `dta=0`, `swres=1`, `swigate=1`,
`toxo=6.945e-9` m and `vfbo=-0.04009` V.

The well resistance expression senses `V(well,sub)` through two unloaded
0.1 mΩ resistors. Its three voltage coefficients are zero in the nominal
card. With a 1 mA test injection at `w0`, ngspice's branch voltage divided
by its branch current gives the resistance in the table at **both −0.32 V
and +0.20 V**. A separate sensitivity probe sets `rwellvw=10` Ω/V on
the large instance. Using the same expression, both engines give 69.784 Ω
and 85.384 Ω at those voltages. All port comparisons use the nominal card.
[Resistance probe deck](../tools/oracle/decks/svaricap-probe.sp.in)

The drive reaches `gate` through 100 kΩ. Ideal sources hold `other` and
`sub` at 0 V. DC leakage at the gate and substrate is positive into the
device, measured as `-i(vdrive)` and `-i(vsub)`. At each well voltage
the drive takes −1, 0 and +1 V. The AC comparison uses the real and
imaginary parts of `-i(vdrive)/v(gate)` at 100 MHz and 1 GHz.
At +0.20 V well bias, sweeping the drive from −1 to +1 V raises the
100 MHz imaginary admittance from 3.04749 to 5.76446 µS on the small
device and from 22.4487 to 47.6953 µS on the large one in both engines.
The large device also runs a −1 to +1 V drive ramp over 200 ns with the
well at +0.20 V. Both engines start at the operating point, use Gear-2
with a 0.2 ns maximum step and interpolate gate current and the loaded
node voltage `v(gate)` at 10, 20, …, 200 ns.
[Port and ramp deck](../tools/oracle/decks/svaricap.sp.in)

| Observable | Absolute allowance | Relative allowance |
|---|---:|---:|
| DC gate current | 1e-12 A | 1e-9 |
| DC substrate current | 2e-17 A | 1e-5 |
| Real gate admittance | 2e-12 S | 1e-7 |
| Imaginary gate admittance | 1e-15 S | 1e-8 |
| Ramp gate current | 1e-12 A | 5e-4 |
| Ramp gate voltage | 1e-7 V | 1e-5 |

The allowed difference is the absolute allowance plus the relative
allowance times the magnitude of the ngspice value. The omission check
retains both MOSVARs with their expanded arguments, connects their common
body directly to `well`, and repeats the same loaded measurements. Each
row below must differ by more than its allowance. These values were
measured with the command above on an Intel Xeon Platinum 8488C,
Linux x86-64, one simulation thread, ngspice 47 and openvaf-r v24.0.2mob.

| Large geometry at +0.20 V well bias | Complete wrapper, ngspice | Compact pair alone, ngspice |
|---|---:|---:|
| Substrate leakage at −1 V drive | −2.1464e-13 A | 0 A |
| Imaginary gate admittance at −1 V drive, 100 MHz | 22.4487 µS | 20.3415 µS |
| Gate current at 100 ns | 0.527672 µA | 0.495931 µA |
| Gate voltage at 100 ns | −52.7672 mV | −49.5931 mV |

The card's geometry guidance is W = 3.74–9.74 µm, L = 0.30–0.80 µm,
`Nx` from 1 to 10, and `Ny=1`.
Coverage is limited to the two listed geometries, the typical corner,
`Ny=1`, zero temperature rise and the default initial-condition branch.
Other geometries, mismatch and statistical corners, explicit capacitor
initial conditions and time-varying well or substrate drives are untested.
The fixed well and substrate sources let the fixture evaluate the control
voltage once per circuit.

#### SG13G2 passive wrappers

`tools/oracle/sg13-wrappers` starts with the public passive wrappers in
the pinned PDK.
For one `X` line of `rsil`, `rhigh`, `rppd`, `cap_cmomi` or `cap_cmomf`,
`capsaicin-modelcard` reads the `res_typ` section of `cornerRES.lib` and
the `cap_typ` section of `cornerCAP.lib` at the revision `osdi.lock` pins,
and gives the model type, the node of each model port and every parameter
of the `N` line and the `.model` card
([`resolve_wrapper`](../capsaicin-modelcard/src/wrapper.rs)). The check
[builds each circuit from that](../capsaicin-verilog-a-devices/tests/sg13_wrappers/compare.rs);
ngspice runs the same `X` line, and its `listing expand` is the reference
for the binding. Type, card, element, nodes and parameter names must be
equal, and values within 1e-12 relative. An argument the wrapper does not
declare, an unknown selector, a value outside the model's range, a
mismatch draw, a conditional block or `.func` definition in the wrapper or
at the library's top level, a parameter that follows `temper`, or a
parameter the block does not have is an error. References to `pi`, `e`,
`time` and `hertz` require explicit parameter declarations. The resolver
reads `.inc` as `.include` and binds model assignments in a parenthesized
list following the model type. It reports unparsed card text at its source
location. Ground and nodes declared `.global` at the library's top level or
in the called wrapper keep their identities when a wrapper names them as
ports.

Coverage is nominal `res_typ` and `cap_typ` at -40, 27 and 125 °C:

| Wrapper | Arguments (others take the library's defaults) |
|---|---|
| `rsil` | `w=1u l=2u`; `w=2u l=5u m=2 sw_et=1` |
| `rhigh` | `w=0.75u l=1.4u m=3 b=1 sw_et=1`; none |
| `rppd` | `w=1.2u l=3u sw_et=1` |
| `cap_cmomi` | none; `w=10u l=60u mmin=2 feed=same m=2` |
| `cap_cmomf` | none; `w=12u l=30u mmin=2 mmax=4 m=3` |

A resistor is biased at -0.1, 0.1 and 0.8 V from port 1 to port 2 with its
substrate `bn` at -0.3 V. The currents of all three ports, their
differential conductances to each port (AC at 1 mHz) and the thermal node
are compared; the rise of the self-heated `rhigh` reaches 3.08 K, that of
`rsil` with `sw_et=1` 223 K. A MoM capacitor is held at (1, -0.3) V and
(-2, 3) V and excited at each port in turn at 1 MHz, 1, 10, 30, 50 and
100 GHz. The public `cap_cmomi` wrapper has two ports and ties the model's
`SUB` to ground, so the substrate is not a port a caller can drive:
capsaicin reads its current through a source of its own, and it is compared
with what ngspice's two port currents leave over.

The transient is one loaded circuit
([deck](../tools/oracle/decks/sg13-wrapper-ramp.sp.in)): a 0 to 1 V ramp
through 1 kOhm into `cap_cmomi` (`m=2` case), whose other port returns
through 50 Ohm, with `cap_cmomf` (`m=3` case) as a load. Source and port
currents and both port voltages are compared every 10 ps to 600 ps, both
simulators taking trapezoidal steps of at most 0.1 ps.

What the observables reach: resistor DC and conductance exercise the
resistive equations with end resistance, velocity saturation, temperature
coefficients and self-heating, and none of its capacitances or thermal
capacitance. MoM DC exercises the leakage conductances only. MoM AC solves
the series resistance, the capacitances and, for `cap_cmomi`, the
skin-effect and core inductances and the substrate network. The ramp
integrates those charges and `cap_cmomi`'s inductive fluxes, the latter a
small effect at these edges; the sensitivity of the AC comparison to the
inductance is what the [MoM comparison](../tools/oracle/mom-device)
measures. Corners, mismatch, `trise` and deck execution are not covered.

Measured on 2026-12-31 on Linux x86-64 (Intel Xeon Platinum 8488C), one
simulation thread, ngspice 47 and openvaf-r v24.0.2mob, with
`tools/oracle/sg13-wrappers`. A value passes when its difference is at
most `absolute + relative × scale`, the scale being the reference value,
for an AC component the magnitude of its complex current, and for the
substrate current the sum of the currents of that excitation.

| Observable | Absolute allowance | Relative allowance | Maximum absolute difference |
|---|---:|---:|---:|
| Resistor DC current (A) | 1e-15 | 1e-9 | 6.9e-17 |
| Resistor conductance (S) | 1e-14 | 1e-9 | 1.5e-16 |
| Temperature rise (K) | 1e-10 | 1e-9 | 5.7e-14 |
| MoM DC current (A) | 1e-15 | 1e-9 | 1.8e-16 |
| MoM AC current per 1 V (A) | 1e-18 | 1e-7 | 2.4e-15 |

The MoM DC floor is wider than the 2e-16 A of the MoM comparison: these
biases put 1 V and more on nodes joined by the model's series conductance,
and the measured 1.8e-16 A is that roundoff. A transient value is within
1e-6 of the largest magnitude its signal reaches; the largest measured
difference is 5.4e-8. The command also shows that swapped nodes, a changed
or missing parameter, a 1% change of a current or voltage, a nonfinite or
missing row, a transient that stops before the last compared time and a
narrower `rhigh` each fail.

#### VBIC 1.3

**Status, 2026-12-29 (#598).** The compiler reads the SG13G2 HBT model,
VBIC 1.3 at `ihp-sg13g2/libs.tech/verilog-a/vbic_1p3/` of IHP-Open-PDK
`e73adb4045731ddec21634146d536380057f6a26`, and writes its four-terminal
block, `vbic13_4t`. The source includes `disciplines.vams`, which is not
beside it: a copy of `mosvar/discipline.h` under that name, in `<include>`,
stands in. The command, from a checkout of that revision, with
`<capsaicin>` the root of this workspace:

```sh
cargo run --manifest-path <capsaicin>/Cargo.toml \
  -p capsaicin-verilog-a --example emit -- \
  -D__OPENVAF__ -D__VAMS_COMPACT_MODELING__ \
  --initial-simparam scale=1 --initial-simparam shrink=0 \
  --initial-simparam gmin=1e-12 --initial-simparam pnjmaxi=1 \
  -I<include> --module vbic13_4t \
  <IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/vbic_1p3/vbic_1p3.va
```

**Selected macros.** `__OPENVAF__` and `__VAMS_COMPACT_MODELING__` are the
ones openvaf-r v24.0.2mob predefines among those the source and its macro
files test, so both builds compile the same text. Under them the source
reads `$param_given` and `$simparam`, and has the parameter `type`; without
`__VAMS_COMPACT_MODELING__` its macros make every `$param_given` test true,
so the device is always npn. `__NGSPICE__` and `__XYCE__` are not selected.

**What the compiler refused.**

| Construct | Under | Now |
|---|---|---|
| `@(initial_step)` | every selection but `insideADMS` | lowers with the explicit initial simulator parameters above |
| the macro `__VAMS_COMPACT_MODELING__`, a reserved name | as a `-D` argument | a caller may configure it ([Configuration](#configuration)) |
| `$limit` (14 calls, 8 under `__XYCE__`) | `__NGSPICE__` or `__XYCE__` | `unsupported_operation`; without those macros the source assigns the voltages directly, so this selection does not need it |
| `@(initial_model)`, `@(initial_instance)` | `insideADMS` | `unsupported_statement`; they are not events of the LRM |

With the selection above there is no diagnostic, and `$vt` lowered already.
The PDK wrapper check below also compiles and runs the five-terminal
selection (`-DfiveTerminal`, `vbic13_5t`). The three-terminal selection
(`-DthreeTerminal`, `vbic13`) has emission coverage only.

**`@(initial_step)`.** The compiler reconstructs the initial values at
each evaluation because the generated block keeps no variables between
evaluations. Each variable assigned by an event must get all its assignments
within that same event. Expressions, including conditions, must depend
only on values fixed for the analysis. The compiler reports
`unsupported_operation` for competing assignments, signal reads,
contributions, system tasks, `ddt`, `idt`, nested initial events and
events enclosed by a loop or varying condition. An analysis list, an
event list and other event types produce `unsupported_statement`.

A literal-name `$simparam` inside the event needs an explicit analysis-start
value from `emit --initial-simparam NAME=VALUE` or
`Lowerer::lower_with_initial_simparams`. The compiler embeds this value
in the initializer. Outside the event, `$simparam` continues to read
its runtime inputs. For the oracle deck, `gmin` is 1e-12 and `scale`,
`shrink` and `pnjmaxi` take the model's fallbacks.

**Against the oracle.** `tools/oracle/sg13-hbt` generates the block outside
the repository, compiles it, and compares the four terminal currents with
ngspice 47 running the openvaf-r build of the same source
([`tools/oracle/README.md`](../tools/oracle/README.md)). The grid is DC at
27 °C, npn and pnp, `Vbe` in {-0.5, 0, 0.5, 0.65, 0.75, 0.85, 0.95} V and
`Vce` in {0, 0.2, 0.5, 1.0, 1.5} V (both signs reversed for pnp), with the
emitter and substrate at 0 V: 70 points, 280 currents. The tolerance is
1e-15 A plus 1e-9 relative. The model card is written in the script, not
taken from the PDK; it gives series resistances, quasi-saturation, Early
effect, high injection, depletion charge, the diodes, the parasitic
transistor and avalanche, with `sw_et=0`. On 2026-12-29 (Intel Core Ultra 7
155H, Linux x86-64, one simulation thread) the largest absolute difference
was 1.6e-16 A, in the collector current, and the largest share of the
allowance was 0.069.

##### SG13G2 HBT wrappers in DC

`Library::resolve_sg13_hbt` reads the local level-9 NPN card and the
three passives in each SG13G2 wrapper. Load the desired section with
`Library::load_section(path_to_cornerHBT_lib, "hbt_typ")`, pass the
wrapper as an `Instance::subckt` and specify the circuit temperature in °C.
Bind the returned arguments to `Vbic135tInstance` at that temperature in
kelvin. The card header identifies Rev. 1.15. The cards come from the
[corpus pin](../corpus/manifest.toml) at
`5cccb161f7492697cfa52eb14dc03beb00bdca9e`. The generated block and
OpenVAF use VBIC 1.3 from the [separate Verilog-A pin](../tools/oracle/osdi.lock)
at `e73adb4045731ddec21634146d536380057f6a26`.

| Wrapper inputs | Binding |
|---|---|
| `Nx` | Integer emitter count. The range is 1–10 for `npn13G2` and 1–4 for `npn13G2l` and `npn13G2v`, including their `_5t` forms. The card expressions scale the device. The Q line keeps `m=1`. |
| `le`, `El` | `le` in metres supplies the default `El` in µm. The long and high-voltage cards use `El` in the ranges 1–2.5 and 1–5 respectively. The regular device's card is independent of length. |
| `Ny`, `we` | All six wrappers declare these arguments. Their values reach no element or model expression at this pin. |
| `dtemp`, `selft`, `sw_nqs` | Q's `dtemp` binds to the instance's `trise`. The wrapper scales `rth` by `selft` (0 or 1). Positive `rth` enables `sw_et`. This DC binding accepts `sw_nqs=0`. |

The ports in order are collector, base, emitter and bulk, followed by
temperature rise on `_5t` wrappers. The block substrate reaches bulk through
the wrapper's parallel resistor and capacitor. Both wrapper shapes have a
thermal node with a 1 GΩ shunt to ground. On four-port wrappers this node is
private. With heating off, ngspice disconnects the Q from that node. The
binding grounds the VBIC 1.3 thermal port and leaves the wrapper shunt
connected. With a +5 K clamp the shunt then draws exactly 5 nW.

The resolver expands scalar corner and wrapper parameters, then evaluates
the model card at the requested temperature, including its direct use of
`temper` in `tf`. Scalar parameter definitions that read `temper` are
unsupported, including when the model reaches such a definition through
another parameter. The following names cover the model inputs in the
pinned cards.

| Level-9 card inputs | VBIC 1.3 binding |
|---|---|
| `rcx rci vo gamm hrcf rbx rbi re rs rbp` | Same names and units |
| `is nf nr ibei nei iben nen ibci nci ibcn ncn ibcip ncip ibcnp ncnp ibeip ibenp isp wsp nfp ikf ikr ikp vef ver avc1 avc2` | Same names and units |
| `cbeo cje pe me aje wbe cbco cjc pc mc ajc cjep cjcp ps ms ajs fc qco tf qtf xtf vtf itf tr td` | Same names and units |
| `tnom rth ea eaie eaic eais eane eanc eans xre xrs xvo xis xii xin tnf tavc kfn afn bfn` | Same names and units |
| `xrb`, `xrc` | `xrbx`, `xrcx`. These are the extrinsic resistance exponents that ngspice reports after loading the card. VBIC 1.3's unsuffixed parameters also affect internal resistances. |
| `cth` | `cth` with the 1e-12 J/K lower bound measured in ngspice's effective model |
| `level`, `vbe_max`, `vbc_max`, `vce_max` | Require level 9. The three voltage limits control native safe-operating-area warnings and have no DC equation in this binding. |

An unknown wrapper, Q-line or model argument produces an error, as do
unsupported geometry, a changed wrapper topology or parameters that depend
on a statistical draw. This includes both forms of ngspice's `limit()`,
even when the card reads the draw through a corner parameter. For example,
`.param vbic_is={limit(2,0.1,0.5)}` lets ngspice select 1.5 or 2.5 as
the saturation-current factor. The six pinned wrappers have unconditional
definitions and elements. The HBT resolver reports a definition or element
inside a wrapper's `.if` at its source location.
All six wrappers have deterministic DC coverage. The nominal four-port
wrapper also has the [charge and dynamics checks below](#sg13g2-hbt-forward-storage-and-dynamics).

ngspice 47 handles scalar `.param` definitions and direct model expressions
of `temper` differently. With `.param vbic_is={1+(temper-27)/100}`
after the `hbt_typ` library reference, `npn13g2` at Vce = 1 V and Vbe =
0.8 V retains its effective `is` of 1.2025e-17 A at both 27 and 75 °C.
Its collector currents (139.917 µA and 468.395 µA) match the unmodified
wrapper. The literal `.param vbic_is=1.48` instead produces an effective
`is` of 1.7797e-17 A at both temperatures. The oracle checks those scalar
overrides at both temperatures, including the native terminal currents
(1e-15 A plus 1e-9 relative) and effective saturation current (2e-14
relative). The resolver accepts the literal and diagnoses the definition
containing `temper` at either temperature, before it can silently change
the expanded card. The normal card's direct temperature-dependent `tf`
remains covered by the parameter comparison.

**Oracle measurements.** Run `tools/oracle/sg13-hbt` on Linux x86-64.
One reference runs the original wrappers in ngspice 47. The other uses
ngspice's expanded card and measured effective parameters to drive its
OpenVAF build of VBIC 1.3. The Rust block takes its arguments independently
from the model-card reader. The check compares every mapped argument and
the three passive values to 2e-14 relative, except `tf`, which ngspice
reports to six significant digits (5e-6 relative).

The check runs all six wrappers in `hbt_typ`, and `npn13G2_5t` also in
`hbt_bcs` and `hbt_wcs`, at 27 and 75 °C. Gummel points hold Vce at
1 V and use Vbe of 0.65, 0.75 and 0.82 V. Output points hold Vbe at
0.80 V and use Vce of 0.4, 0.8 and 1.4 V. Another point biases the bulk
at 0.65 V. A common-emitter stage feeds the collector from 1.3 V through
1 kΩ and the base from 0.85 V through 20 kΩ, so both voltages must be
solved. On five-port wrappers a 5000 K/W heat sink gives a measured
temperature rise. A separate +5 K clamp measures net power at that port.
Adding heat conducted through the shunt and active thermal resistance
gives the generated power.

Maximum absolute residuals on 2026-12-31, Intel Xeon Platinum 8488C,
Linux x86-64, one simulation thread, ngspice 47 and openvaf-r
v24.0.2mob. Each allowance is an absolute floor plus a fraction of the
reference magnitude. Positive electrical currents flow into the wrapper.

| Observable | Rust vs OpenVAF | Same-source allowance | Rust vs shipped level 9 | Level-9 allowance |
|---|---:|---:|---:|---:|
| Collector current (A) | 5.61e-15 | 1e-15 + 1e-9 rel | 2.06e-5 | 1e-15 + 0.006 rel |
| Base current (A) | 1.94e-16 | 1e-15 + 1e-9 rel | 6.33e-8 | 1e-15 + 0.004 rel |
| Emitter current (A) | 5.62e-15 | 1e-15 + 1e-9 rel | 2.06e-5 | 1e-15 + 0.006 rel |
| Substrate current (A) | 1.45e-16 | 1e-15 + 1e-9 rel | 6.48e-11 | 1e-13 + 0.006 rel |
| Base voltage (V) | 2.81e-13 | 1e-11 + 1e-9 rel | 2.18e-5 | 1e-10 + 3e-5 rel |
| Collector voltage (V) | 5.61e-12 | 1e-11 + 1e-9 rel | 1.69e-3 | 1e-10 + 0.003 rel |
| Temperature rise (K) | 2.01e-12 | 1e-10 + 1e-9 rel | 0.0335 | 1e-10 + 0.005 rel |
| Power into clamp (W) | 2.20e-17 | 1e-15 + 1e-9 rel | 9.95e-6 | 1e-15 + 0.03 rel |
| Generated power at clamp (W) | 2.09e-17 | 1e-15 + 1e-9 rel | 9.95e-6 | 1e-15 + 0.003 rel |

The two ngspice references themselves differ. At 75 °C on `npn13G2l`
with `Nx=2`, `le=1.5u`, Vce=1.4 V and Vbe=0.80 V, the native card
draws 1.52283 mA and OpenVAF draws 1.53122 mA (0.551% higher). At the
`hbt_wcs` clamp at 75 °C the net power differs by 2.67%. Heat conduction
nearly cancels generation there, and the difference is 0.256% of generated
power. These are the measured limits of substituting VBIC 1.3 for the
shipped model on this grid.

##### SG13G2 HBT forward storage and dynamics

Run `tools/oracle/sg13-hbt` on Linux x86-64 to reproduce the charge, AC and
switching checks alongside the DC grid. All dynamic cases use the four-port
`npn13G2` in `hbt_typ`, with Nx=Ny=1, le=0.96 µm, we=0.12 µm, m=1,
dtemp=0, sw_nqs=0 and selft=0. Emitter and bulk are grounded. The substrate
RC remains in circuit and the core temperature rise is zero. Each test runs
at 27 and 75 °C. The generated block uses the library reader. One ngspice 47
reference runs the native Rev. 1.15 wrapper at corpus revision
`5cccb161f7492697cfa52eb14dc03beb00bdca9e`. The other runs openvaf-r
v24.0.2mob's VBIC 1.3 at `e73adb4045731ddec21634146d536380057f6a26`
using the native simulator's expanded card and measured passives. The
command checks the two parameter bindings before comparing the signals.

**Stored charge.** At Vce=1 V, the oracle compares the signed intrinsic
base and emitter charges, positive into each node. For each row it checks
the partial derivative with respect to the intrinsic base, collector and
emitter voltages individually, with every other voltage held fixed.
A diagnostic OpenVAF build exposes the sums of branch charges at the two
nodes, their six `ddx` partials and the local forward transit time. It
adds read-only probes to a staged copy of the model and preserves the
upstream notices. AC and transient use the unmodified source.
[Charge probes](../tools/oracle/decks/sg13-hbt-probes.vams).

The generated test isolates forward storage by subtracting the intrinsic
base charge with `tf=0` at the same node voltages. Dividing by the DC
forward transport current (the `xf2` voltage at 1 V/A) gives the effective
transit time. Both temperatures cross the card's forward knee of 2.25 mA.
At the upper bias a control holds transit time at the measured value and
sets `xtf=qtf=0`. This preserves the operating-point charge, the derivative
of the transport current, and the other charge terms. The normal Jacobian
gate must distinguish the resulting derivative from the reference.

| Temperature | External Vbe | Intrinsic Vbei / Vbci (V) | Forward current | Effective transit time | ∂Qbi/∂Vbi | With transit time frozen |
|---|---:|---:|---:|---:|---:|---:|
| 27 °C | 0.75 V | 0.74932 / −0.24755 | 23.673 µA | 0.208000 ps | 3.2162 fF | — |
| 27 °C | 1.00 V | 0.90235 / 0.35626 | 3.4008 mA | 0.215364 ps | 22.9474 fF | 21.1567 fF |
| 75 °C | 0.75 V | 0.74669 / −0.23710 | 122.40 µA | 0.230775 ps | 3.9710 fF | — |
| 75 °C | 1.00 V | 0.88471 / 0.45367 | 4.2552 mA | 0.246634 ps | 28.6187 fF | 24.5890 fF |

For charge, capacitance and effective time the allowance is 3 ppm of the
absolute reference plus floors of 1e-23 C, 1e-25 F and 1e-20 s respectively.
The largest differences were 1.97e-21 C, 4.71e-20 F and 4.62e-19 s at
75 °C, where ngspice reports the effective card parameter `tf` to six
significant digits. The intrinsic-bias allowance is 1e-12 V plus 1 ppb.
The forward-current allowance is 1e-15 A plus 1 ppb.

**Current gain.** The ideal collector supply holds Vce=1 V and the base
source holds Vbe=0.92 V with a 1 V AC excitation. The test checks the DC
bias and compares the signed complex collector and base currents into the
device, `−i(Vc)` and `−i(Vb)`, at all 41 frequencies from 100 MHz to 1 THz
(10 intervals per decade). For each result, fT is the first downward
crossing of |Ic/Ib|=1, with linear interpolation of log gain in log
frequency. A sweep missing the bracket fails. [AC deck](../tools/oracle/decks/sg13-hbt-ac.sp.in).

| Temperature | DC Ib / Ic | fT bracket (GHz) | Generated fT (GHz) | OpenVAF fT (GHz) | Native fT (GHz) |
|---|---:|---:|---:|---:|---:|
| 27 °C | 2.73335 µA / 1.61900 mA | 398.107–501.187 | 414.203447 | 414.203447 | 414.203447 |
| 75 °C | 6.30549 µA / 2.35016 mA | 316.228–398.107 | 386.375024 | 386.375400 | 386.375400 |

**Switching.** A 1 V collector supply drives a 100 Ω load. The base drive,
through 100 Ω, is 0.72, 0.72, 0.90, 0.90, 0.72 and 0.72 V at 0, 20, 50,
90, 120 and 160 ps. The initial DC (Vb, Vc) is (0.719999, 0.999220) V at
27 °C and (0.719992, 0.994924) V at 75 °C. Both engines start there and
use Gear-2 with a 0.01 ps step ceiling, reltol=1e-7, vntol=1e-8 V and
abstol=1e-13 A. The gate compares the two endpoints and uses linear
interpolation onto the odd picoseconds 1–159 for interior samples, including
both edges. Ib and Ic are the negative base-drive and collector-supply
branch currents. [Switching deck](../tools/oracle/decks/sg13-hbt-switch.sp.in).

Maximum absolute residuals over both supported temperatures, measured
2026-12-31 on Linux x86-64, Intel Xeon Platinum 8488C, one simulation
thread. For a complex current the error is the magnitude of the phasor
difference. Relative allowances multiply the reference magnitude.

| Observable | Generated vs OpenVAF | Generated vs native level 9 | Allowance |
|---|---:|---:|---:|
| AC bias Vb, Vc | 0 V | 0 V | 1e-12 V |
| AC bias Ib, Ic | 2.89e-17 A | 6.25e-13 A | 1e-12 A + 1 ppb |
| AC Ic | 1.28e-8 A | 1.28e-8 A | 1e-13 A + 3 ppm |
| AC Ib | 6.35e-9 A | 6.35e-9 A | 1e-13 A + 3 ppm |
| fT | 376.64 kHz | 376.69 kHz | 3 ppm |
| Switching Vb | 4.87e-8 V | 1.89e-8 V | 5e-7 V |
| Switching Vc | 1.72e-7 V | 7.02e-8 V | 5e-7 V |
| Switching Ib | 4.87e-10 A | 1.89e-10 A | 1e-10 A + 0.05% |
| Switching Ic | 1.72e-9 A | 7.02e-10 A | 1e-10 A + 0.01% |

**Coverage boundary.** `tools/oracle/sg13-hbt --switch-load 300` drives
the collector deeper into saturation and applies the same gate. Both
references pass at 27 °C. At 75 °C and 91 ps the generated and native results differ by 3.13 mV at the
collector, 252 µV at the base, 10.44 µA in Ic and 2.52 µA in Ib. The
generated collector voltage stays within 0.041 µV of OpenVAF across this
trace. The 75 °C, 300 Ω native switch is outside the supported envelope.
Dynamic coverage is limited to the isothermal nominal wrapper on these grids.
Other geometries, corners, electrothermal dynamics and noise remain open.

#### Branches, voltages and contributions

A branch is directed from its first terminal to its second, ground when
there is one terminal (5.6.1.1). Each pair of nets with a branch potential
has one voltage input, in the direction of the named branch over those
nets when one is declared, else of the first reference:
`V(c, a)` is the negation of the node `V(a, c)` reads. There is one unnamed
branch between any two nets (5.4.1), besides any named ones; a named
branch and the terminal pair over its nets read the same voltage. A
contribution `I(a, b) <+ x` flows through the branch from `a` to `b`; a
contribution written against the direction of the unnamed branch is the
negation of its flow. Each executed contribution adds to the branch's
retained total in statement order (5.6.1.2). A model gives the flow of
each branch as a node (`Model::flows`) and the flow out
of each net as a node (`Model::currents`): the sum over the branches the
net is the first terminal of, less those it is the second terminal of.
The terminals of a named branch or a two-net access must be distinct
declared nets of compatible continuous disciplines (3.11.1). For each
aspect bound at both terminals, the natures must share a base or have
identical declared units. A derived nature inherits its base's units.
A branch has only the aspects both terminals bind (3.12). A flow-only
branch adds no voltage input. A nature-specific access must match the
access name at both terminals. Generic `potential` or `flow` on a named
branch can access a shared aspect with different access names. On an
unnamed two-net branch these generic functions require both nets to have
the same discipline (5.5.1). A named branch is checked where it is
declared, and a port branch names a port. A port branch has no voltage
(3.12.1). A direction declaration names a
port of the header, once, and the header lists each port once. Every header
port needs a direction, and ports of a
signal-flow discipline take `input` or `output` (1.3.4, 6.5.2.2).
A contribution cannot touch an `input` port (5.6.1).

**Reading a flow.** A branch is a source when a contribution assigns its
potential or its flow anywhere in the module (LRM 5.4.2.2). A read of a
flow source, `I(b)` or `flow(a, b)`, uses the complete equation of that
branch for the current evaluation, even when the read precedes its
contributions (see the oracle deck below). The result uses the direction
of the access and excludes parallel branches. Inside the model the read is
per instance. The circuit-facing contribution applies the multiplier once
(LRM 6.3.6). A dependency cycle between flow equations, or a flow the
circuit determines for a probe or a port branch,
produces a positioned `implicit_equation` diagnostic. So does a read in or
through a `while` loop if resolving the read would split the loop's
computations. A voltage input shared with an independent flow equation
can be evaluated before the loop, wherever the source first names it.
`ddx` of an expression that reads a flow is `unsupported_operation`: the
flow is a probe of its own, which `ddx` holds fixed (LRM 4.5.6), and the
graph keeps no node for it apart from its branch equation. The flow of a
potential source is the exception to all of this: it is an input of the
graph, read as it is, and `ddx` with respect to a potential holds it fixed.

**Potential sources.** A contribution to the potential makes the branch a
potential source (LRM 5.4.2.2). Contributions accumulate, and switching a
branch between flow and potential discards the previous value (5.6.1.3).
The flow of such a branch is an unknown of the circuit (`Model::unknowns`,
read as `Input::Flow`), with one equation: the branch potential less the
contributed potential, or where the branch ends as a flow source, the
unknown less the contributed flow. The contributed potential may read any
potential and any flow, its own branch's included, and may differentiate
them in time, as `V <+ L * ddt(I)` does. A read of the flow, `I(b)`, is the
unknown in the direction of the access, so it excludes parallel branches.
The unknown is the flow of one instance, and the circuit receives it times
`$mfactor`. Which source type a branch ends as may depend on parameters,
so that one block holds instances of both, and must not depend on anything
that can change during a simulation, which is a positioned
`implicit_equation` diagnostic.

**Shorts.** A potential source whose every contribution is a literal
`0.0` and whose flow nothing reads is not an unknown: its two nets are one
node. `Model::collapses` records the final condition per branch, and the
circuit chooses its unknowns before solving, so a condition that can change
during a simulation produces the same diagnostic kind, as does such a short
to ground, since a block has no terminal for the ground.

Two base natures cannot declare one access name, and a net or branch of
that name hides the access function (3.13.2). A pair
of nets of incompatible disciplines, a net with no discipline, a parameter as a terminal,
`V(a, a)` and a branch name given with two terminals are `invalid_branch`.

#### The graph

A node is one of: an input, `Input::Voltage(i)` for the `i`th voltage,
`Input::Parameter(i)` for the `i`th parameter, `Input::Temperature` for
`$temperature`, `Input::Given(i)` for `$param_given` of the `i`th
parameter, `Input::Connected(i)` for `$port_connected` of the `i`th port of
`Model::ports` or `Input::Mfactor` for `$mfactor`; an integer or a real
constant; a unary or binary operator
over the `UnaryOp` and `BinaryOp` of the tree, with parentheses gone;
`ToReal` or `ToInteger`, the conversions of 4.2.1; a call to a
mathematical `Function` of 4.3 (Tables 4-14 and 4-15, with `log` the
decimal logarithm) or to `$vt`; a `Select`, the conditional operator of
4.2.12; `Ddt`, the time derivative of 4.5.3; or `Simparam` and
`SimparamAbsent`, a call to `$simparam` (9.15) and whether the simulator
supplies none for it, as the call's derivative selects on. A `ddx` is no
kind of its own: it lowers to the derivative of its expression as ordinary
nodes of these kinds, appended after it ("Derivatives" below). For a net with
three or more signed branch terms, lowering emits a `NetSum` that rounds
their sum once. The same operation combines the resistive and charge terms after
the split. Source additions follow their written expression order.
Every node has a type, integer or real, a flag saying whether its value
can change during a simulation, and the `Site` of the construct it lowers.

- Integer and real arithmetic stay apart (4.2.1.3): if either operand of
  an arithmetic, relational or logical operator is real both become real,
  with the conversion an explicit node; `7 / 2` is the integer `3` and
  `7 / 2.0` is the real `3.5`; integers are 32-bit two's complement and
  wrap (3.2). `&`, `|`, `^`, `^~`, `<<` and `>>` need integer operands
  (Table 4-2); `~` too. A real assigned to an integer variable or
  parameter is rounded to the nearest integer, away from zero at one half
  (4.2.1.1).
- A comparison or logical result is an integer in the graph, while the
  reference compiler types it as a boolean. Where the two readings differ
  the source is refused as `unsupported_operation`: `~` of such a result,
  and `?:`, `==` or `!=` pairing one with an integer other than the literals
  `0` and `1`. Parentheses and unary `+` do not change the kind; an integer
  variable or parameter, or arithmetic, makes an integer of it.
- `abs`, `min` and `max` keep an integer result when every argument is an
  integer; every other function converts its arguments to real (4.3.1).
  Their derivatives at the discontinuity follow the equivalences of 4.3.1
  ("Derivatives" below).
- `$vt` is `k * t / q` at the temperature `t` written, or `$temperature`
  when none is (9.15). `graph::Constants` holds `k` and `q`; its default
  is the selection Annex D.2 of the LRM makes when no
  `PHYSICAL_CONSTANTS_*` macro is defined, the NIST 1998 values
  `P_K = 1.3806503e-23` and `P_Q = 1.602176462e-19`. An `Inputs` can carry
  others, as an oracle build does.
- A variable assigned in a statement reads, from then on, the node of that
  statement: each contribution has the value current at its statement.
- An `if` lowers each arm from the preceding variable bindings and branch
  flows, then merges the results with a `Select` on the condition. Within
  each arm the incoming flow takes each contribution in statement order.
  `Model::contributions` lets callers inspect contribution expressions,
  with each `if` grouped into one entry per branch.
  An `else if` is reached only when the earlier conditions are zero
  (5.8.1).
- A `case` (5.8.3) lowers as the `if` chain it stands for: one arm per item,
  in source order, whose condition is `selector == e` for each of the item's
  expressions joined by short-circuiting `||`, and the `default` as the final
  `else`. The selector is lowered once. The search stops at the first match
  even when an expression contains an analog operator. Within each expression
  the evaluation rules of 4.2.3 apply. If no item matches, only the `default`
  runs, if present. Every rule of an
  `if` follows: a selector and expressions made of literals and parameters
  admit `ddt` and zero potential contributions in the arms, one that can
  change does not, and without a `default` a variable assigned only in the
  items is not definitely assigned, even where the items list every value
  the selector's range allows. A truth value compared with an integer is
  refused, as for `==`.
- `ddt` takes one operand, a real. It cannot stand in an `if` or a `?:`
  whose condition can change during the simulation (4.5.15, 5.8.1); with a
  condition made of literals and parameters it lowers to a `Select` over
  the `Ddt`. A flow that reads `ddt` is split into a resistive part and a
  charge before it is differentiated ("Derivatives" below).
- A `while` loop (5.9.1) is a `Carried` placeholder for each variable in
  scope that its body assigns, the nodes of its condition and its body,
  and a `Loop` node that closes them; a `LoopResult` follows for each
  carried variable. The condition and the body read a carried variable
  through its placeholder, whose value at each test is the value the
  variable had on entry to the loop, or after the last executed
  iteration. Each carried variable's entry value and the value the body
  leaves it with are operands of the loop, and the statements of the body
  are its checks, run once per iteration. The loop runs at most
  `MAX_LOOP_ITERATIONS`, 10 000, iterations at one operating point; one
  whose test is still true then is `EvalError::IterationBound` at the
  loop. The loop's own value is the number of iterations it executed.
  A loop in a loop carries its own variables, and reads the outer loop's
  through the outer placeholders. A variable the body declares is local to
  the loop; a read of it in the body before an assignment is refused as
  any such read is. After the loop a carried variable is the loop's
  result, unless the first test is a literal false, when it keeps its
  entry value. A contribution in the body and `ddt` in the condition or
  the body are diagnostics where they stand, so neither reaches the graph.
- `Graph::evaluate` gives every node its value at an operating point, an
  `Inputs`: the voltage of each pair of nets, the value of each parameter,
  the temperature and the constants, and the instance inputs above. It is
  the operating-point value,
  where `ddt` is zero (4.5.3: "In DC analysis, ddt() returns zero (0)")
  and a reached `ddt` still evaluates its operand, so an error there is
  reported,
  and the inspection of all nodes includes both arms of a `Select`.
  It runs each loop when the first node of its body is reached, and the
  nodes of the body then show the values they take at the exit test, with
  the carried variables at the values they leave the loop with: a body
  that leaves its domain there is an error of the inspection only, as an
  unselected arm of a `Select` is.
  `Model::operating_point` evaluates reached conditions, assignments and
  contributions in statement order before reading flows and currents.
  It executes only the selected path through each `if`, and runs a loop
  when the statement check of its node is reached, so a loop behind a
  false condition never runs, nor does a body in error that no iteration
  reaches. For `&&`, `||` and `?:`,
  `Node::short_circuit` records whether the source expression may skip
  operands (4.2.3). When it contains `ddt`, all operands of the operation
  are evaluated, so a division by zero alongside `ddt` is observable even
  in the unselected arm of a ternary. An integer division or remainder
  by zero, a real outside the integer range on conversion, a missing or
  mistyped input and an operator with no value each return an `EvalError`.
  A reached contribution that makes its branch flow NaN or infinite returns
  `EvalError::NonFiniteFlow` at the contribution site (7.3.2.1). An overflow
  while summing the terminal current also returns `NonFiniteFlow`.
  Real `min` and `max` select the second operand on a tie or an unordered
  comparison, following the conditional expressions in 4.3.1.

#### Derivatives

**Status, 2026-12-27 (#279): the derivative stage exists, in the same
crate.** `Model::jacobian(&mut self, &inputs)` returns the operating
point of `Model::operating_point` with the derivative, with respect to
every voltage input, of the resistive part and of the charge of each
branch flow (`Jacobian::flows`) and of each net current
(`Jacobian::currents`). It also returns the terminal Jacobian over the
nets. `Jacobian::conductance[i][j]` is the derivative of
the resistive current out of net `i` with respect to the potential of net
`j`, and `Jacobian::capacitance[i][j]` that of the charge out of net `i`.
A voltage input is the potential of its first net less that of its second,
or of its first net alone over ground. To compute column `j`, the
forward-mode evaluator seeds each probe with the signed change caused by
raising net `j` and differentiates the net currents along that direction.
`Graph::tangents` exposes the value and derivative of every node along a
caller-supplied direction. `Model::jacobian` takes `&mut self` because the
split can append nodes. For code generation, `Model::split_flows`
populates `Model::flow_parts` and `Model::current_parts` with
`FlowParts { resistive, charge }`, the two optional node IDs of each
contributing flow. Both methods refresh the parts from the current roots
and reuse decompositions already computed in the same graph. Every rule
below is the crate's own except where it cites the LRM.

- **The split of a flow.** A simulator stamps the resistive current and
  the charge of a branch apart, so a flow is written `g + ddt(q)` with `g`
  and `q` free of `ddt`, and its derivative with respect to the voltages is
  `dg/dV + d/dt (dq/dV)`. The split follows a `ddt` through addition,
  subtraction, negation, multiplication and division by a value that
  cannot change during a simulation (a literal, a parameter, `$vt` at the
  simulation temperature: a node whose `constant` flag is set), and a
  `Select` on such a value. A varying condition cannot enclose a `ddt`
  (4.5.15), but its arms can read a variable assigned one earlier.
  The split keeps a common charge unconditional when both arms carry
  the same expression, even if they build it separately. For example,
  with `z = ddt(c * V)`, a choice between `2.0*z + V` and `2.0*z - V`
  selects the resistive part and keeps `2.0*(c * V)` as the charge.
  The comparison uses the operations, ordered operands, literals and
  inputs, so distinct parameter inputs remain distinct even when their
  defaults coincide. A varying condition that switches the charge gives
  `FlowSplitError`. On `capacitor.va` the flow `ddt(c * V) + leak * V`
  gives the charge `c * V` and the resistive part `leak * V`, both existing
  nodes; a `ddt` reached through a variable, a subtraction from zero, a
  constant scale or a contribution written against the branch gives the
  same charge up to that sign or scale. Any other use of `ddt` is
  `FlowSplitError`, naming the flow and the node that combines the `ddt`:
  a product with a voltage (`V(p, n) * ddt(x)`), `ddt(x) * ddt(y)`, the
  `ddt` of an expression that reads `ddt`, a function of a `ddt` such as
  `abs(ddt(x))` or `exp(ddt(x))`, a `ddt` under a comparison, and a scale
  by a variable that reads a voltage. Nothing is dropped: `Model::jacobian`
  returns `JacobianError::Split` for such a model, while its operating
  point, where `ddt` is zero, is still `Model::operating_point`'s. Only the
  flows and the nodes they read are split, so an assignment that reads
  `ddt` in such a form and that no flow reads keeps its value and does not
  stand in the way of the flows.
- **Integer and truth values.** An integer node has derivative zero,
  whatever its operands: a comparison, a logical or bitwise operation,
  `abs`, `min` and `max` over integers, a conversion by `ToInteger`, and
  the integer arms of a `Select`. An integer depends on the voltages only
  through step functions. `ToReal` passes the zero on. `floor` and `ceil`
  are real-valued steps and have derivative zero too. So an integer
  parameter scales a voltage as a constant does (`count * V` has
  derivative `count`), and `integer k; k = V(p, n)` contributes no
  derivative through `k`.
- **Piecewise behaviour.** A `Select` has the derivative of the arm its
  condition selects at the operating point, the arm the value takes, and
  the other arm is not differentiated: as `Model::operating_point` does not
  evaluate it, a singular point or an argument outside its domain there
  changes nothing. `abs`, `min` and `max` are their equivalences of LRM
  4.3.1 at the discontinuity, `(x > 0) ? x : -x`, `(x < y) ? x : y` and
  `(x > y) ? x : y`: at zero `abs` takes the negation, so `abs(V)` has
  derivative `-1` at `V = 0`, and on a tie `min` and `max` take the second
  operand's derivative, as the value does.
- **Singular points.** The derivative is the chain rule over the operands,
  and a term whose operand has derivative zero is left out. A
  subexpression that reads no voltage input therefore keeps derivative zero
  at a singular point: `sqrt(c)` for a parameter `c` that is zero, `acosh(1.0)`,
  `hypot(0.0, 0.0)` and `atan2(0.0, 0.0)` all have derivative zero, and so
  does `sqrt(V - V)`. Where an operand does vary and the function has no
  finite derivative there, the derivative is NaN or infinity: `sqrt(0)`,
  `ln(0)`, `pow(0, y)` for `0 < y < 1`, `pow(-1, V)`, `atan2` at `(0, 0)`
  and `hypot` at the origin. At `atan2(y, x)` with `y = 0` and `x < 0`,
  a nonzero derivative of `y` crosses the jump between −π and π.
  A constant zero ordinate has zero slope there. `Model::jacobian` returns
  `EvalError::NonFiniteDerivative` at the part of the flow, so no entry that
  is not a number is returned; `Graph::tangents` returns it as it is, for
  inspection. `pow(x, y)` is differentiated as `y * x ** (y - 1)` in `x`
  and `x ** y * ln(x)` in `y`. At a zero base and a positive exponent the
  exponent partial is zero, since the value stays zero. The base partial
  is 0 for `pow(0, 2.0)` and 1 for `pow(0, 1.0)`.
  At `(0, 0)` both `pow` and real `**` have base partial zero because
  a fixed zero exponent gives 1 for every base. The exponent partial is
  undefined. In separate one-device probes with ngspice 47 and
  openvaf-r v24.0.2mob, `pow(b, V(p,n))` with real parameter `b = 0`
  gives 1 A at 0 V and 0 A at 1 nV. Literal `pow(0.0, V(p,n))`
  gives 0 A at both biases. Both probes give 0 S at 0 V.
  Capsaicin uses the same power value for either spelling. If the
  exponent varies with the probe, the value jumps at zero and the
  Jacobian reports `NonFiniteDerivative`, even for the stationary
  exponent `v*v`, where `v = V(p,n)`. The dependence check follows
  the selected expression and treats a loop that reads the probe
  conservatively. A zero parameter multiplying the exponent makes it
  fixed for that instance. For example, `pow(b, k*sqrt(abs(v)))` with
  `b = k = 0` gives 1 A and 0 S, including at 0 V. The complete
  product `v * pow(0.0, v*v)` has a removable singularity. At zero
  bias its current and conductance are both zero, as in the literal-base
  oracle deck.
  The product and quotient rules,
  `atan`, `atan2` and `hypot` use a common binary scale for sums of products
  and recover the rounding error of one product with a fused multiply-add.
  `atan(x)` uses the same derivative as `atan2(x, 1.0)`, so the two slopes
  cancel exactly, including when the squared radius would overflow.
  The quotient uses `(x' * y - y' * x) / y²` so cancellation preserves
  the residual without feeding the rounded quotient back into the slope.
  The scale stays separate through the final division.
- **Cancellation.** A derivative is carried as a sum of binary64
  components and rounded only where it is reported. Sums, subtraction, sign
  changes, a selection (`Select`, `abs`, `min`, `max`) and a net sum keep
  every component, and a chain rule applies its local factor to each of
  them. A small term survives the cancellation of a larger one, within a
  branch or between branches. This covers derivatives only: values, and so
  the local factors, are binary64 at every node, and a quotient keeps only
  the leading part of its remainder. A product, quotient, power, `log`,
  `atan`, `atan2` or `hypot` rule whose leading intermediate overflows or underflows
  uses a separately scaled formula on the rounded operand derivatives.
- **Real remainder.** For `x % y`, let `q = trunc(x / y)`, using the same
  division as the value. Where `q` is zero the slope is `x'`, whatever
  `y'` is, including a singular one. Between other wraps the slope is
  `x' - q * y'`, and a nonfinite one is reported as
  `EvalError::NonFiniteDerivative`. At a nonzero integral value of `x / y`,
  the graph recognizes a fixed ratio when the operands are the same
  expression up to sign, or one is the other multiplied or divided by
  the corresponding constant. Thus `x % x` has slope zero even when `x'`
  is singular, and `x % (x / 3.0)` has slope zero at a quotient of three
  despite rounding in the division. Otherwise, any nonzero residual
  `x' - q * y'` crosses the wrap, however small it is relative to the
  two slopes. The tangent is NaN and the Jacobian reports
  `EvalError::NonFiniteDerivative`. For `V % 1.0` the slope is one at zero
  (the quotient truncates to zero on both sides) and is undefined at 1 V.
  A nonfinite flow still gives `EvalError::NonFiniteFlow` at the operating
  point before differentiation.
- **Loops.** A loop is differentiated by running it: each iteration takes
  the derivative of each carried variable through the body, as the chain
  rule gives it, so the derivative of a result is that of the iterations
  that ran. It is the derivative of the loop where a small change of the
  inputs leaves the number of iterations unchanged; at a bias where the
  change would add or remove one, the function has no derivative, and
  the graph gives the slope of the iterations that ran at that bias, as a
  `Select` gives the slope of the arm it selects at its switching point.
  A flow that reads a loop whose body reads `ddt` cannot be split, as any
  other use of `ddt` outside the charge of a flow: `FlowSplitError` names
  the loop's result. This forward-mode rule is used for Jacobians.
- **Charges.** `ddt` is zero at the operating point, so no flow shows that
  its charge is undefined. `Model::jacobian` therefore reads every selected
  charge of a flow or a net current and returns it in
  `FlowJacobian::charge_value` (coulombs for an electrical current). A
  purely resistive flow has zero charge. A charge that is NaN or infinity
  gives `EvalError::NonFiniteCharge`, with or without a voltage input.
- **`ddt` itself** has no derivative with respect to the voltages at an
  operating point: its value there is zero (4.5.3), and its derivative
  would be the time derivative of the derivative of its argument.
  Differentiating a node that reads `ddt` is `EvalError::Ddt`, which
  `Graph::tangents` returns wherever a `ddt` stands in the graph.
- **`ddx`.** `ddx(expr, V(a))` is "the partial derivative of its first
  argument with respect to the unknown indicated by the second argument,
  holding all other unknowns fixed" (4.5.6), computed symbolically: the
  lowering applies the chain rule to the nodes of `expr` once, as a
  subgraph of ordinary nodes (`src/derivative.rs`). A voltage input
  changes along the direction that raises the potential of `a` by `+1`,
  `-1` or nothing as `a` is its first terminal, its second terminal or
  neither, and each operation combines the derivatives of its operands by
  the rules above wherever they are structural. An integer node has
  derivative zero. A node whose derivative is zero by construction
  contributes no node, so `ddx(V(a, b), V(c))` and `ddx(sqrt(c), V(a))`
  are the literal `0.0` ("If the expression does not depend explicitly on
  the unknown, then ddx() returns zero (0)", 4.5.6), and derivative nodes
  over literals alone are folded, so `V(a) - V(a)` keeps no derivative
  under a `sqrt`, as the forward mode keeps none. `abs`, `min` and `max`
  are a `Select` on the comparison of 4.3.1. `pow(x, y)` is
  `y * x ** (y - 1)` in `x` and `x ** y * ln(x)` in `y`, each under a
  `Select` that gives zero where the term vanishes. The base term is
  zero at `y == 0`. At `x == 0`, the exponent term is zero for `y > 0`
  or when the bound exponent is independent of the probe.
  `ddt(x)` has derivative `ddt(dx/da)`, so `ddx(ddt(q), V(a))` is a flow
  whose charge is `dq/dV(a)`. The forward mode refuses it as it refuses
  any `ddt`. The real remainder has no derivative here. A `%` over reals
  under a `ddx` is `unsupported_operation` at the remainder. A `Select`
  keeps its condition and takes the derivative of each arm, so a `ddx`
  inside an `if` is the derivative of the selected arm. A completed loop
  can supply a coefficient held fixed with respect to the probe. This
  requires the loop's entry values, test, updates and checks to be
  independent of that probe. When the derivative would need a live
  carried value or a probe-dependent loop, the lowerer reports
  `unsupported_operation` at the `ddx` call. The probe is
  resolved as any access is, its checks included, but a net it names to
  ground gets no voltage input: the derivative reads the inputs the
  expression already reads, and a later read of `V(a)` as a value gives
  the branch its input. A subexpression that two `ddx` calls with one
  probe read is differentiated once. The derivative is then a value like
  any other, and the rules of this section apply to it again: the Jacobian
  of a flow that reads a `ddx` is the second derivative of the expression,
  so `I(p, n) <+ ddx(V(p, n) ** 2, V(p))` has flow `2 * V(p, n)` and
  conductance 2; a nested `ddx` is one order further; a derivative that is
  not finite is reported as any non-finite flow or Jacobian entry is; and
  the emitter writes the subgraph without a rule of its own. The tests
  hold hand-derived values exactly for the linear cases and to one part
  in a million for the functions, the Jacobians to one part in a million
  against central differences, and the generated blocks to the graph,
  exactly in their currents and within a relative `1e-12` in their
  conductances (`tests/lower.rs`, `tests/derivatives.rs`, and
  `tests/compiled.rs` of the generated crate).
- **Conservation.** The currents out of a model sum to zero, so each column
  of the terminal Jacobian sums to zero over the nets; and when no branch
  goes to ground, a common shift of every potential changes no branch
  voltage, so each row sums to zero too. A branch to ground carries the
  difference to ground instead, and its column sums to that current.
  In a terminal column, probes that share the moving net vary together
  inside each branch expression. For example, moving `p` gives zero slope
  to `V(p,n) - V(p,c)`, so a much smaller term added to that difference
  survives. The net sum then combines the signed branch slopes. On
  `resistor.va` and `diode.va` the Jacobian is `1 / R` and
  `is / (n * vt) * exp(vd / (n * vt))`, the conductance from `p` to `n` and
  its negation back, with no charge; on `capacitor.va` the capacitance is
  `c` and the conductance `leak`, each with its negation.

#### What is a diagnostic

Nothing the parser accepts is dropped without one. `$strobe`, `$warning`
and `$error` have no effect on the graph: a format must be a string
literal, and the other arguments are lowered for the names they use;
`$finish`, `$fatal` and `$stop` record the check that ends the evaluation
where they are reached ("What resolves" above). The
attributes of a module, an item, a declaration or a statement (`desc`,
`units`, `abstol`) are kept by the tree; an attribute of a port or a net
reads the parameters declared before it. The lowering diagnostics are listed
below.

| Kind | When | Message |
|---|---|---|
| `unknown_symbol` | a name no declaration binds; a variable, net or branch of the module named in an analog function; a call of an undeclared function; a name that is neither an access function of the discipline nor a supported function; an undeclared discipline or nature | `'x' is not declared`; `'Q' is neither an access function of the discipline 'electrical' (V for the potential and I for the flow) nor a supported function` |
| `duplicate_symbol` | a name declared twice in one scope; a nature or a discipline declared twice; a net with two disciplines | `'x' is declared twice in one scope` |
| `invalid_declaration` | a nonconstant parameter default, range bound or variable initialiser, `$temperature`, `$vt`, `$mfactor`, `$param_given` and `$port_connected` in one included, and `$simparam` in a range bound or variable initialiser; numeric range syntax on a string parameter; a derived nature that declares `access` or `units`; a discipline that binds one nature to both aspects or overrides an unbound one; an `abstol` that is not a numeric constant or cannot be evaluated, or a `ddt_nature` or `idt_nature` that is not a name; a nature that derives from itself | `a parameter default must be a constant expression: 'v' is a variable (LRM 3.4)` |
| `invalid_branch` | a terminal or a branch reference that names no branch; terminals of incompatible disciplines; a net with no discipline; a generic access to an absent aspect; a contribution touching an `input` port | `'x' is not a net or a branch` |
| `invalid_type` | a string in arithmetic or as the default of a numeric parameter; a bitwise operator over a real; a parameter that is assigned; a wrong number of arguments, or a wrong argument form: a `$strobe`, `$warning`, `$error` or `$fatal` message that does not start with a string literal, a string where `$finish`, `$stop` or `$fatal` take their number, or a name that is not a port in `$port_connected`; a based constant with an unknown digit or an unsupported width or signedness | `the operator '&' needs integer operands (LRM Table 4-2)` |
| `unsupported_operation` | an analog operator other than `ddt`, `ddx` and `idt` (`limexp`, `transition`); `idt` in a loop, an analog function or a conditional whose condition can change, or with an argument that reads `ddt`; a noise function other than `white_noise` and `flicker_noise` (`noise_table`, `noise_table_log`); a system task other than `$strobe`, `$warning`, `$error`, `$fatal`, `$finish` and `$stop` (`$display`, `$info`); a system function other than `$temperature`, `$vt`, `$mfactor`, `$simparam`, `$param_given` and `$port_connected`; a reduction operator, an arithmetic shift or a case equality in an analog expression; a `time` or `realtime` parameter; `ddt` in a conditional whose condition can change; a `ddx` with respect to a branch flow, or of a real remainder; a net of a discrete discipline | `'limexp' is not supported: the lowering reads the mathematical functions of LRM 4.3, ddt, ddx and idt`; `ddx with respect to the branch flow I(a, b) is not supported: a flow is not an input of the graph, so there is no derivative with respect to one; differentiate with respect to the potential of a net, as V(a) (LRM 4.5.6)` |
| `implicit_equation` | a flow read in an expression (`I(a, b)`, `flow(a, b)`) where nothing contributes to the branch anywhere, a probe; a port probe `I(<p>)` and a port branch's flow; a source type that switches between potential and flow, or to or from a short, under a condition that can change during the simulation; a zero potential contribution to ground whose flow nothing reads; a circular dependency between flow source equations | `a flow such as I(a, b) cannot be read in an expression: nothing contributes to the branch anywhere in the module, so it is a probe whose flow the circuit determines, and that needs an implicit equation`; `the branch changes between a potential and a flow source under a condition that can change during the simulation: the switch must be decided when the instance binds` |

The circuit determines a probe's flow (5.4.2.1), and a probe is refused.
The flow of a potential source is not a probe: the resistor of the LRM,
`V(path) <+ r * I(path)`, lowers, its flow an unknown of the circuit
(`Model::unknowns`), and so does the flow source of this repository's
resistor fixture, `I(res) <+ V(res) / r`, which adds no unknown.

A run reports the same problem at the same place once, keeps the invocation chain for every distinct macro expansion
at that place and stops at 100 distinct diagnostics.

### The generated devices

**Status, 2026-12-27 (#280, #281): the fifth stage of the compiler exists,
the emitter.** `capsaicin_verilog_a::emit(&mut model, source)` writes a
model that the derivative stage can split as the text of one Rust module: a
device block that implements `capsaicin::newton::Block`, the batched
interface the Newton iteration drives ([`newton.md`](newton.md)), and, when
its flows carry charges, the charge interface beside it (below). The smoke
resistor, the smoke capacitor and the smoke diode are generated from their
fixtures into the crate `capsaicin-verilog-a-devices`, under
`src/generated/`, and committed there. They are tests of the compiler, not
supported device models. The command, from the repository root:

```
cargo run -p capsaicin-verilog-a --example emit -- --module smoke_diode \
    capsaicin-verilog-a/tests/fixtures/smoke/diode.va \
  | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/smoke_diode.rs
```

`--module` names the module when the file holds several; without it the file
must hold exactly one. `-I<dir>` and `-Dname[=value]` are the
preprocessor options. Both joined and separate operands work. The header
records the options and source path as Bash arguments.
The same model, source path and preprocessor arguments give byte-identical
output. The toolchain's `rustfmt` lays it out, and
`tests/generated.rs` of the generated crate runs the same two steps for every
committed file and fails on a difference, and the header of each file has
its command.

#### The interface

One module gives three types, named after it in upper camel case
(`smoke_diode` gives `SmokeDiode`):

- **The block**, `SmokeDiode`. `Block::terminals()` is the number of the
  module's terminals, its ports and then its internal nodes, `PORTS` the
  number of the ports and `TERMINAL_NAMES` the name of every terminal;
  `PARAMETERS` names the parameters an instance binds, in the order of the
  module, and
  `NOT_OVERRIDABLE` those that are `localparam`; `MULTIPLIER_NAMES` the
  names that override the multiplier of the instance, `$mfactor` and each
  alias of it the module declares (6.3.6, 9.18); `lanes()` is the number of
  instances the block holds a column for. Its `constants` field is public:
  the `k` and `q` of `$vt`, the LRM's selection by default. Its `simparams`
  field is public too: the simulation parameters `$simparam` reads (9.15),
  as `Vec<Simparam>`, empty until the circuit supplies them. Parameters
  bound earlier keep their values when it changes.
- **The columns**, `SmokeDiodeColumns`: the per-instance data as a struct
  of arrays, one public `Vec` per overridable numeric parameter, one for
  temperature and one for the multiplier, with one entry per lane, a
  `Vec<bool>` per parameter some `$param_given` reads, whether the lane
  overrides it, and a `Vec<bool>` per port some `$port_connected` reads,
  whether the lane connects it (9.19). `SmokeDiode::new(columns)` checks that every column
  has the length of the temperature column and every value of every lane
  against the ranges of its parameter, and gives the block. A string
  parameter has no column unless `$simparam` names it, as no expression
  reads it.
- **The instance**, `SmokeDiodeInstance`: the value of each overridable
  parameter, the temperature in kelvin and the multiplier `mfactor`, with a
  `bool` per parameter `$param_given` reads and a public `bool` per port
  `$port_connected` reads, `<port>_connected`. `SmokeDiodeInstance::bind(temperature,
  &[(name, value)])` evaluates the defaults in declaration order with the
  overrides applied by name, checks every value and gives the instance;
  `SmokeDiode::from_instances(&[instance])` gives a block of a list of them.
  A module with `$simparam` in a default also has
  `bind_with(temperature, &[(name, value)], &simparams)`; `bind` is it with
  none. The columns carry every overridable value, so only a `localparam`
  derived from `$simparam` needs them there: an instance keeps what it was
  bound with, from which `from_instances` derives the `localparam` again
  from the current public values, and `new_with(columns, simparams)`
  computes it from the given ones and sets them on the block.
  `bind` counts every port connected, as a terminal of a block always
  connects to a node of the circuit; a caller that instantiates the model
  with a port left open sets the instance's flag to `false` before
  `from_instances`, or fills the column itself.

The first `PORTS` terminals of the block are the ports of the module, in
its order. The remaining terminals are the internal nets used by the
equations, gmin stamps or statement checks, in declaration order. A
private net mentioned only by a discarded voltage read or a short adds
no terminal. `Block::ports` states
how many leading terminals are ports, and `TERMINAL_NAMES` names every
terminal. A terminal reads its net's potential and writes into it the
current out of the net as [`Model::currents`] gives it, positive into the
device as `Block` asks. The circuit connects other devices to the ports
alone and solves for the potential of an internal node as for any node.
A module with no internal node has ports only.

**Flows.** The last `FLOWS` terminals, which `Block::flows` states, are the
flows of the potential sources, named `flow(b)` or `flow(a, b)`. The
circuit connects each to a name of its own, which nothing else touches and
which is not the ground: its value there is the flow in amperes. The block
writes the residual of the flow's equation into that row, in volts for a
potential source, and the charge the equation differentiates. The iteration
weighs the unknown with `abstol` and the residual with `vntol`, and the
operating point, the transient analysis and AC stamp the rows as any other.
The block places no gmin across a potential source.

The conductance `dI_i/dV_j` is
`Jacobian::conductance[net i][net j]`.

**Shorts.** A branch shorts its two terminals when the final source type
is a zero potential contribution. The block decides this as it binds
each instance, using its parameter values, override flags and multiplier
when the condition reads them. A simulation parameter can change during
an analysis, so it cannot decide a short. Each pair in `Block::shorts(lane)`
identifies two terminals that must share a circuit node. The pair is
symmetric and the circuit chooses the shared node before assembly. The
short then has zero voltage drop and needs no additional unknown.
A chain of active shorts through eliminated private nets still joins the
retained terminals at its ends. A check such as `sqrt(1 - V(x)*V(x))`
requires a value for `x` even when its result is discarded. Reading
a private net supplies no Kirchhoff current equation for it. If the
net has no stamp of its own and no short can supply its potential,
the emitter diagnoses the voltage probe. Otherwise instance binding
checks that the active shorts connect the probe-only net to a port
or stamped net and reports the probe position if they do not.
A read that a parameter-bound condition skips for that instance needs no
connection, and binding ties the unused terminal to terminal 0 so that it
adds no unknown. For example, in `if (en) if (V(p,n) > 0)` a lane with
`en=0` skips the inner check at every bias. Loop bodies and their guarded
statements follow the same rule. For `i = start; while (i < count)`, binding
uses `start < count` to decide whether the body can execute. A discarded
assignment inside the body needs a private voltage only if its value or
guard can affect the result or report an error. Binding allows either path
when the lane's parameters leave the test undecided. Voltages and the
physical constants used by `$vt` become available when the block evaluates.
`OperatingPoint::block` returns a setup error if either terminal is
missing or the terminals connect to distinct nodes.

**The charge.** When any terminal current of the module has a charge, as the
capacitor's has `c * V(p, n)`, the block implements the charge interface of
`Block` too, and otherwise not: `has_charge()` is `true`, and
`evaluate_charge(v, &mut Charges)` writes, in the `[field][lane]` layout
of `Linearized`, the charge into each terminal `Q_i`, in coulombs, which is
the `charge_value` of `Jacobian::currents[net i]`, and the capacitances
`dQ_i/dV_j`, in farads, which are `Jacobian::capacitance[net i][net j]`.
A terminal whose current has no charge has zero charge and capacitances. No
`gmin` enters the charge. The resistor and the diode keep `has_charge()`
at its default of `false`, and their `evaluate_charge` is the default,
which clears its output.

The charge and the resistive part are what a simulator stamps apart. In a
direct current the time derivative of a charge is zero (4.5.3), so
`evaluate` is the operating point and writes the resistive part alone; in
time, [`capsaicin::transient::ChargeHistory`](transient.md#the-device-path)
takes the two at each trial point and gives the terminal current from the
charge and the history of the accepted points. Its semantics, which
[`transient.md`](transient.md#the-device-path) states in full: the rule is
backward Euler, the trapezoidal rule or Gear-2, the companion equations the
linear analysis integrates by; the initial history is the charge at the
initial voltage with a zero derivative, as `ddt` is zero at an operating
point, and two backward Euler steps are taken before order two, from the
initial point and again after a `restart`, which a caller makes at a
breakpoint; and only an accepted trial advances the history, so the trials
of one time point, however many and however long, read the same history.
`tests/charge.rs` holds the charge to the graph; `tests/transient.rs` runs
the device path.

[`Model::currents`]: https://docs.rs/capsaicin-verilog-a/latest/capsaicin_verilog_a/lower/struct.Model.html

#### Binding

`bind` follows `Model::parameter_values` (3.4): each default is evaluated
with the final values of the parameters declared before it, so an override
reaches the defaults that read it; an override is converted to the
parameter's type, an integer as a real and a real rounded to the nearest
integer and away from zero at one half for an integer parameter, and a real
that fits no 32-bit integer is of the wrong type (4.2.1); a value must lie
in a `from` interval when any is given and in no `exclude` (3.4.2); and a
`localparam` is not overridden. The multiplier binds beside the parameters:
an override named `$mfactor` or one of `MULTIPLIER_NAMES` gives it, as a
positive real (Table 9-29 of the LRM), and it is 1.0 when none does; a
name given twice, a value that is not a positive finite real, and a column
of the wrong length are errors naming `$mfactor`. Whether a lane overrides
a parameter is what `bind` saw in its overrides and what `new` reads from
the `given` columns: an override equal to the default counts, and a
`localparam` is never overridden. A parameter alias other than one of the
multiplier does not bind by name, as before. A parameter of a named block is private to
it and has no name here. Every error, a `BindError` of
`capsaicin_verilog_a_devices`, names the parameter: an unknown name, a name
given twice, a wrong type, a value out of range, an interval whose lower
bound is not smaller than its upper bound, a default with no value of its
type, a column of the wrong length, and a value that is not finite. The
last rule is the emitter's own, stricter than the graph's, where an infinite
value passes a range that does not stop it: the block refuses it, so that
no value but a finite one reaches `evaluate`. The same check runs in `new`
and in `bind`. Both require a finite instance temperature and derive
numeric `localparam` and named-block parameters from the preceding values.
Those derived parameters have private storage and their ranges are checked
even when the analog block does not read them. An override skips evaluation
of its default. The override names are the names in the model. When two
names would produce the same Rust field (including the instance's
`temperature`), the emitter appends underscores to distinguish them.

#### What `evaluate` does

For each lane, the block writes the value of every node the terminal currents
read, one `let` per node, then the derivative of every real node with
respect to the potential of each terminal, by the rules of "Derivatives"
above in plain `f64` arithmetic, one `let` per node and terminal; then the
currents and the conductances in the `[field][lane]` layout of
[`Linearized`]. Nothing walks the graph at evaluation time, and no lane
reads another, so every lane of a block equals the same instance evaluated
alone, to the bit; the loop groups lanes in no fixed width, so there is no
partially occupied last block to check.

**`while` loops.** A loop of the graph is a Rust `loop` per lane. The
variables it carries and the derivatives a root keeps are locals.
They are mutable when the body updates their values. The test of the loop
follows its condition, as three `if`s in the order the
interpreter runs them: a condition in error marks the lane invalid and
leaves the loop, a false condition leaves it, and a true one past
`MAX_LOOP_ITERATIONS`, 10 000, iterations marks the lane invalid and
leaves it. The body then evaluates as the straight-line code does, the
statements of the body are checked at its end as the block's are, and the
carried locals take their updated values before the next iteration. The
nodes of the body that do not change from one iteration to the next,
which read no placeholder, are written once before the loop opens, as the
entry values of the carried variables are. A lane whose first test is
false leaves the loop at once, so a body that no iteration reaches is
never evaluated; the other lanes of the same block run on. The loop's
node is the count of iterations after the loop, and its result reads the
carried local. `tests/compiled.rs` holds the lanes of three loop modules
to the graph and to hand-computed values, among them a lane that finishes
at the bound and one that needs an iteration more, which marks that lane
alone invalid while a terminating lane beside it keeps its values.

`evaluate_charge` is written the
same way from the nodes the terminal charges read: the values and derivatives
of the charge's expression, then the charges and the capacitances in a
`Charges`. In `evaluate`, the current of a flow at an operating point is its
resistive part, the part `ddt` does not read, while the errors are those of
the flow as the source wrote it, with `ddt` zero: an expression outside its
domain invalidates the lane there as it does in `Model::operating_point`,
also in an arm a conditional does not select, and so does a flow that is not
finite there, such as `ddt(q) / 0.0`. A charge that is merely not finite
does not, as the operating point does not see it. In `evaluate_charge` the charge must be finite too, as
`Model::jacobian` requires, and a capacitance that is not finite shows in
the output. `tests/compiled.rs` compiles a module whose charge
`cap * sqrt(V)` is infinite in its derivative at zero volts and outside its
domain below, and compares the lanes with the graph.

[`Linearized`]: https://docs.rs/capsaicin/latest/capsaicin/newton/struct.Linearized.html

The derivative rules the generated code keeps: an integer node has
derivative zero; a term of the chain rule whose operand has derivative zero
is left out at run time (the `term` and `over` functions of the generated
crate's `support` module), so a partial that is infinite at a singular point
reaches no sum whose other operand does not vary; a select takes the
derivative of the arm its condition selects, as the value takes the arm;
`min`, `max` and `abs` follow their equivalences of 4.3.1 at the
discontinuity; `pow` and `atan2` keep their special cases (`x ** 0`, `0 ** y`
at `y = 0`, and the jump across the negative real axis). Each emitted node
stores its slope as one binary64 value. Within a product, quotient, power,
base-ten logarithm, `hypot` or `atan2`, the block uses the graph's scaled
scalar arithmetic. For example, the quotient rule keeps the scale of
`x' y - y' x` through both divisions by `y`. At a terminal sum, the block
uses the graph's accumulator for signed currents, slopes and gmin stamps,
rounding after cancellation. Across the
biases, parameters, temperatures and constant selections in `tests/agreement.rs`
(2026-12-27), the largest difference from the graph was one unit in the last
place. The test uses a relative tolerance of 1e-12.

**The instance inputs.** `Input::Mfactor` reads `columns.mfactor[lane]`,
`Input::Given` a `given` column and `Input::Connected` a `<port>_connected`
column, so the block scales each contribution and selects on
`$param_given` and on `$port_connected` as the graph does, lane by lane. A
`$simparam` call reads `self.simparams` by its literal or by the string
parameter of the lane: `support::simparameter` gives the supplied value or
the fallback, and a call with no fallback and no supplied parameter marks
the lane invalid, as the graph refuses the operating point; a supplied
parameter has derivative zero and a fallback keeps its own.
A string `localparam` that names a simulation parameter is followed to its
text, or to the string parameter that gives it. A block with a call that
writes no fallback also has `missing_simparameter(v, lane)`, which repeats
the lane's evaluation and names the parameter the lane reaches and lacks.
Inside nested loops it checks the condition at each test and the guarded
statements on each executed iteration.

**The simulation control tasks.** A reached `$finish`, `$fatal` or `$stop`
marks the lane invalid, under its guard, as a statement in error does: the
block has no channel to end or suspend a simulation, and this is what the
caller sees, the circuit's iteration failing for that lane with no
operating point, where the interpreter returns `EvalError::Control` naming
the task. The task's argument is read for its errors alone, under the same
guard. `$warning`, `$error` and `$strobe` compile to nothing: the block
prints no message. The generated device `controlled` of
`tests/compiled/models.va` holds one lane per task and the test
`a_reached_simulation_control_task_marks_the_lane_invalid` compares each
with the graph.

A `ddx` needs no rule of its own: the lowering has written it as ordinary
nodes (`src/derivative.rs`), whose values the block computes like any
other and whose derivatives the rules above give, one order up. The probe
of a `ddx` identifies the net for differentiation without adding a voltage
input to the block. The same
`tests/compiled.rs` compiles four modules with a `ddx`, one of them a
`ddx` of a `ddt`, and compares their currents, conductances, charges and
capacitances with the graph: the currents exactly, and the conductances and
capacitances, which are second derivatives, within a relative `1e-12`.

The block tracks domain errors separately from floating-point values.
A reached assignment or condition carries its operand errors even when the
result is unused or a later operation returns a finite number. The graph's
statement guards, selects and short-circuit logical operators determine
which errors reach the output. A reached branch assignment must also be
finite. On error the block marks the affected lane non-finite, retaining
any infinity or NaN it already computed. Other lanes are evaluated normally.
`tests/compiled.rs` compiles additional modules and compares the resulting
currents, conductances, charges, capacitances and per-lane error status
with the graph.

**gmin.** `Block::evaluate` receives a gmin, "the conductance the device
places across its nonlinear branches" ([`block.rs`]). The Verilog-A source
has no gmin term and the LRM names none. The oracle adds none to a compiled
model's branches: the model receives the oracle's `gmin` only if it asks for
it through `$simparam`. So the solution of a circuit holds no gmin across a
generated block's branches, at an operating point, in AC or in transient,
whatever the circuit's `gmin` is. A built-in device's junction, and a
hand-written block, keep it.

The block still has a place to put gmin, because gmin stepping needs one: the
forward decks below converge through it, as the block's gmin gives the step a
circuit to converge. A generated block with such a branch answers `true` to
`Block::gmin_only_while_stepping`, and the analyses then hand it zero in place
of the circuit's own `gmin`, and the raised value on the steps above it.

What `evaluate` does with the value it is handed: it places `gmin` across
every branch the module contributes a flow to and that has a voltage:
`gmin m v` into the current of the branch's first terminal and out of its
second, and `gmin m` in the conductance between the two terminals of either
sign, where `m` is the multiplier of the lane: the block is as many instances
as the multiplier says, and each carries its shunt. A branch to the ground,
`I(a) <+ ...`, takes `gmin m v` into its first terminal and `gmin m` into
that terminal's conductance, and nothing for the ground. A branch whose flow
carries a charge is one of these: the capacitor's branch takes `gmin m v`
into its resistive current and `gmin m` into its conductances, and gmin adds
nothing to its charge. At `gmin = 0` the block is the graph.

A node that only such branches and capacitors reach has no DC path, and the
operating point reports the singular circuit rather than holding the node
through `gmin`. [Transient startup](transient.md#circuits-with-device-blocks)
can use charge balance to initialize such a node. `tests/agreement.rs` and
`tests/charge.rs` state what `evaluate` does, and `tests/gmin_oracle.rs`
holds the solved currents and capacitive divider voltages to the oracle.

[`block.rs`]: https://github.com/2AMLogic/capsaicin/blob/main/capsaicin/src/newton/block.rs

**The constants of `$vt`.** The block computes `$vt` from its `constants`,
which default to the LRM's selection (Annex D.2, NIST 1998). The pinned
oracle agrees with the CODATA 2014 `k` and `q` to rounding, 3.2e-5 from the
LRM's values. Measured on 2026-12-27 at 0.6 V, 27 °C, `is = 1e-14`, `n = 1`:
the oracle's diode draws 1.18719629558707e-4 A; the fixture's equation with
gmin draws 1.18719629558707e-4 A with CODATA 2014, 1.1871580608070e-4 A with
the LRM's constants and 1.1871869479193e-4 A with CODATA 2018. A
differential deck against the oracle therefore sets `block.constants =
Constants::CODATA_2014`, and `tests/agreement.rs` checks the block against
the graph at all three selections. The oracle's manual does not state its
constants; the measurement does.

#### What is refused

A construct the emitter does not support is an error that names the module,
the construct and where it stands; nothing is dropped. `EmitError` is
`Split` when the derivative stage cannot split a flow, a `ddt` combined
with a voltage, with another `ddt`, with a function or with a comparison,
and `Unsupported` for the rest:

- a `ddt` that no flow reads, as in an assignment no contribution uses:
  the emitter writes a `ddt` only as the charge of a flow, which the
  split separates first, and such a value has no form at an operating
  point;
- an error that a `ddt` decides: a domain test or a `**` whose argument
  reads a `ddt`, or a condition that reads a `ddt` and decides whether an
  evaluation that can fail is reached. `evaluate` holds `ddt` at zero and
  has no history, so it cannot report that error in a transient step;
- a port that is not `inout`; a module with no port;
- a collapse whose condition reads a branch voltage, which the lowering
  refuses and the emitter names again: a short is bound per instance,
  before any voltage is known;
- the integer `/`, `%` and `**`, whose zero divisor or negative exponent has
  a value only as an error, and the block returns none;
- the real `%`, whose derivative at a wrap is decided by a comparison of
  expressions in the graph, which the emitted code does not carry;
- a real converted to an integer that is not a literal, as a varying real
  may fit no 32-bit integer and the block returns no error.

#### Against the oracle

Five operating-point decks built on the generated devices are compared
with the pinned oracle in `tests/oracle_decks/` of
`capsaicin-verilog-a-devices`, on the pattern of
`capsaicin/tests/newton_decks`: the deck, its `.expected` file as
`update_expected.sh` prints it with 15 digits, the oracle's own
convergence criterion as the committed tolerance (`reltol` 1e-3, `vntol`
1e-6, `abstol` 1e-12), and a tenth of it as the margin a real disagreement
shows through. `tests/oracle.rs` builds each circuit here with the blocks,
solves it at the default tolerances and again at 1e-12, and compares.

| Deck | Circuit | The oracle's element | The block's lanes |
|---|---|---|---|
| `smoke_resistor_temperature` | 5 V over two resistors of 1 kOhm and 2.5 kOhm at 77 °C, `tc1 = 0.01` | `.model r(tc1=0.01 tnom=0)` | two, both at 350.15 K |
| `smoke_diode_forward` | a diode through 1 kOhm from 5 V at 27 °C | the built-in diode, `is = 1e-14`, `n = 1` | one, at 300.15 K |
| `smoke_diode_reverse` | a diode of `is = 1n` through 1 kOhm from −1 V | a behavioural source with the fixture's equation | one, at 300.15 K |
| `smoke_diode_hot` | a diode through 1 kOhm from 5 V at 77 °C | a behavioural source with the fixture's equation at 350.15 K | one, at 350.15 K |
| `smoke_selector_case` | four selectors, one per item of the fixture's two `case` statements, three in forward and one in reverse bias, at 27 °C | behavioural sources with the fixture's equations as ternaries | four, at 300.15 K |

The `retention` fixture in `capsaicin-verilog-a-devices/tests/compiled/`
compares the current and conductance of nine instances from "Retained values",
an unobserved accumulation included, with `retention.expected` within 1e-12 relative, in both the graph and the
generated block. `retention.sp` prints them with the commands below and
`retention` in place of `flow_reads`.

The freshly compiled `flow_reads` fixture in
`capsaicin-verilog-a-devices/tests/compiled/` compares three output
currents against `flow_reads.expected` within 1e-12 relative. The
pinned OpenVAF-r and ngspice give 3 mA at each output with multiplier 1
and 9 mA with multiplier 3. From the repository root, run the following
with `openvaf-r` on `PATH` at the release `tools/oracle/osdi --version`
reports.

```sh
fixture=capsaicin-verilog-a-devices/tests/compiled
out=target/flow-read-oracle
mkdir -p "$out"
openvaf-r --target_cpu generic -I capsaicin-verilog-a/tests/fixtures/smoke \
  -o "$out/flow_reads.osdi" "$fixture/flow_reads.va"
cp "$fixture/flow_reads.sp" "$out/"
(cd "$out" && ../../tools/oracle/ngspice -b flow_reads.sp)
cargo test -p capsaicin-verilog-a-devices --test compiled
```

The companion `loop_flow.va` and `loop_flow.sp` use the same commands with
`loop_flow` in place of `flow_reads`. A loop and a forward flow equation
share the input `V(k)`. At 1 V the oracle gives 1 mA at each flow output
and 2 mA at the loop output with either declaration order. The compiled
test checks each current to 1e-15 A and each slope with respect to `k`
to 1e-15 S.

Run the same commands with `probe_guards` to compare the guarded private
voltage reads. The deck covers nested and loop checks with both settings of
`en`, a `$vt` guard, counted loops with zero and two iterations, and a
discarded voltage read. At 2 V and zero gmin, ngspice gives 2 mA for nine
instances. The tenth uses the final loop-carried voltage, which starts at
2 V and increases by 1 V twice, giving 4 mA. The compiled tests use an absolute
tolerance of 1e-15 A.

The capacitor has one transient deck, in `tests/transient_decks/` beside
them, which `tests/transient_oracle.rs` compares:

| Deck | Circuit | The oracle's element | The block's lanes |
|---|---|---|---|
| `smoke_capacitor_tran` | a PWL source, flat, ramping to 1 V over 1 ns, flat, ramping down and flat, over 5 ns | the built-in capacitor of 1 pF in parallel with 1 GOhm | one, `c = 1p` and `leak = 1n`, at 300.15 K |

Its `.expected` file, written by the `update_expected.sh` of its
directory, holds the oracle's own time points with the voltage of `p` and
the current of the source, and the committed tolerance, `reltol` 1e-9 and
`abstol` 1e-15 A, far below the oracle's own circuit tolerances: on a ramp
every rule is exact for a charge linear in time, so the comparison is of
rounding. Three more conventions make the oracle and the fixture describe
the same device in time, and the deck's header and the test's state them:

- **Current sign.** `i(v1)` is the current into the source's `p`
  terminal, so a capacitor charging from the source gives a negative
  `i(v1)`: the test compares `-i(v1)` with the block's current into `p`.
  The oracle exposes no charge of its built-in capacitor through
  `@c1[...]` (the vectors `@c1[charge]` and `@c1[q]` have zero length),
  so the charge is held to the analytic `c v` in `tests/charge.rs`.
- **Time alignment.** The oracle prints its internal time points, and the
  block is driven with the oracle's own `(time, voltage)` pairs: nothing is
  interpolated. The oracle restarts at order one at every corner of the
  waveform, its breakpoints, and the device path calls `restart` after the
  point at each corner of the deck's `PWL`.
- **The leak.** The fixture's `leak` is a conductance in parallel with
  the charge; the oracle's deck puts a 1 GOhm resistor beside its
  capacitor, and `leak = 1n` is its inverse. On the plateaus the current
  is the leak's, 1 nA at 1 V, and the oracle's solved node voltage there
  differs from the printed one in the twelfth digit, which is the largest
  difference the comparison sees.

Three conventions make the oracle and the fixture describe the same device,
and each deck's header states it:

- **Resistor nominal temperature.** The fixture applies `tc1` relative to
  273.15 K; the oracle's resistor model applies it relative to `tnom`, and
  takes `tnom` in degrees Celsius, so the same device is `tnom=0`. Measured
  on 2026-12-27: `tc1=0.01` at 77 °C reads a 1 kOhm resistor as 1.5 kOhm
  with the default `tnom`, as −961.5 Ohm with `tnom=273.15`, which it takes
  as 273.15 °C, and as 1.77 kOhm with `tnom=0`, which is the fixture's
  value.
- **gmin.** The built-in diode carries `v GMIN`; the solved block carries
  none. The reverse deck sets `.options gmin=0` and the solve here sets the
  circuit's gmin to zero; in the forward deck the diode is in forward bias,
  where the `v GMIN` term is below the oracle's tolerance.
- **Diode reverse region.** Below about −3 n vt the built-in diode has
  another expression than the fixture's ideal exponential (manual, section
  7.2.2; [`newton.md`](newton.md) and `capsaicin/tests/common/mod.rs` record
  it), so the forward deck, in the region the two share, uses the built-in
  diode, and the reverse and hot decks a behavioural source that evaluates
  the fixture's own equation, with `$vt` written from the CODATA 2014
  constants. The hot deck is the one that shows `$temperature` reaching
  `$vt`: the oracle's diode would change `is` with its own temperature
  model, which the fixture has not.

**One record, 2026-12-27.**

| Item | Value |
|---|---|
| Circuit | the four decks above, unmodified |
| Workload | one operating point per deck, two observables each |
| Hardware | a shared cloud host with 8 vCPUs; nothing is timed |
| Threads | one |
| Toolchain | rustc 1.100.0; `rustfmt` of the same toolchain |
| Reference version | the ngspice of `tools/oracle/ngspice.lock` (ngspice 47), built by the wrapper |
| Command | `NGSPICE=tools/oracle/ngspice tests/oracle_decks/update_expected.sh` in `capsaicin-verilog-a-devices`, then `cargo test -p capsaicin-verilog-a-devices --test oracle` |
| Result | every observable within the oracle's criterion at both solve tolerances; the largest margin a tenth of it: `v(a)` of the forward deck is 4.9e-3 of the tolerance away, `i(v1)` of the resistor deck 3.7e-6, and the hot deck agrees to 1.4e-9 relative, being the same equation on both sides. The forward and hot decks converge by gmin stepping, the direct path running out of iterations as the block has no limiter; the reverse and resistor decks directly |
| Date | 2026-12-27 |

**One record of the transient deck, 2026-12-27 (#281).**

| Item | Value |
|---|---|
| Circuit | the transient deck above, unmodified: `.tran 0.1n 5n`, 77 points |
| Workload | the capacitor's current at every oracle point, under each of the three rules |
| Hardware | a shared cloud host with 8 vCPUs; nothing is timed |
| Threads | one |
| Toolchain | rustc 1.100.0; `rustfmt` of the same toolchain |
| Reference version | the ngspice of `tools/oracle/ngspice.lock` (ngspice 47), built by the wrapper |
| Command | `NGSPICE="$(git rev-parse --show-toplevel)/tools/oracle/ngspice" tests/transient_decks/update_expected.sh` in `capsaicin-verilog-a-devices`, then `cargo test -p capsaicin-verilog-a-devices --test transient_oracle` |
| Result | every current within the committed tolerance under every rule, and within a tenth of it: the largest margin is 6.4e-3 of the tolerance under Gear-2 and 5.3e-4 under backward Euler and the trapezoidal rule, on the plateaus |
| Date | 2026-12-27 |

The blocks list no limiter: a Verilog-A model cannot declare one, and the
limiting of a junction is the simulator's ([`newton.md`](newton.md)). A deck
whose direct path would need it converges through the stepping aids.

**Noise.** A compiled model does not support small-signal noise analysis:
`white_noise` and `flicker_noise` are zero in `evaluate` and
`evaluate_charge`, as they are in every analysis but a noise analysis
(4.6.4), and the power and exponent the source reads are not evaluated.
The noise contribution of a circuit is not computed here.

#### The time integral `idt`

The five forms of 4.5.4 (Table 4-18) lower: `idt(x)`, `idt(x, ic)`,
`idt(x, ic, assert)`, `idt(x, ic, assert, abstol)` and
`idt(x, ic, assert, nature)`. A nature stands for its own `abstol`, or the
nearest one along its declared parents, a discipline's override included.
The `abstol` expression is sampled at the start of each
analysis and that value is kept (4.5.14): the operating point samples it at
its initial guess, a transient at its initial point. An active one that is
not positive and finite, or has no value, is a diagnostic when it reads no
input, in a statement known to run, and otherwise fails the analysis at the
sample (`Reason::InvalidTolerance`). After the sample the expression is
ignored, errors included, those in the analog functions it calls too. In an untaken arm it is ignored, as are errors of the reset
there.

Each occurrence adds an internal terminal to the block, named `idt#0`,
`idt#1` and so on, whose potential `y` is the integral. A circuit gives it a
node, as it does any internal node. Its current is the residual of the
equation, with no `gmin` and no multiplier:

| Analysis | Reset nonzero | Reset zero or absent |
|---|---|---|
| DC and the initial point, with `ic` | `y - ic` | `y - ic` |
| DC and the initial point, without `ic` | — | `-x` |
| AC and transient | `y - ic` | `ddt(y) - x` |

The DC forms are what `Block::evaluate` writes and the others
`Block::evaluate_dynamic`, which AC and the time points after the initial
one use. The charge `y` goes through the same companion as any charge
(trapezoidal or Gear-2); where the reset holds `y`, `Charges` marks the
integral held and its companion stays out. In a conditional on literals and
parameters, the integral of an untaken arm is zero.

In a transient:

- A reset that engages or releases in a step longer than the step ceiling
  times `1e-9`, times `reltol / 1e-3` where `reltol` is below `1e-3`, rejects
  the step. The search also ends where no shorter step reaches an earlier
  representable time. A release also
  rejects a shorter step, down to the ceiling times `10 eps`, while the `ic`
  at its end differs from the held value by more than `reltol` and `vntol`
  allow. The step
  that switches it is taken without an error estimate and restarts the rule
  at order one, as a breakpoint does. A released integral keeps the value of
  the point before the switch. Its error is within that tolerance unless
  `ic` jumps at the release or the search reaches its limit first.
- The integrand's `abstol`, when given, is the tolerance of the equation's
  residual, and times the step that of `y`. Without one the solver's own
  tolerances apply.
- Under `uic`, `y` starts at `ic`, evaluated at the `.ic` voltages, and at
  zero without one. An `ic` that reads another integral starts from that
  one's initial value, and the values are passed on until a pass changes
  none beyond rounding; initial conditions that do not settle so fail the run.
  Each run starts its own history.

Limits:

- Without `ic`, the circuit must drive `x` to zero at DC. If it does not, the
  operating point fails with a singular Jacobian. It also does when the
  derivative of `x` with respect to `y` vanishes at the initial guess, as
  `x = in - y^3` from zero.
- A reset that reads the integral's own value, such as a self-resetting ramp,
  has no solution at the switching point, and the transient fails there.
- Event control is not parsed, so the LRM's ramp generator, which resets
  from `@(timer)`, does not lower.
- The full PSP non-quasi-static module is generated and compared only where
  [`tools/oracle/sg13-nqs`](../tools/oracle/README.md#sg13g2-non-quasi-static-psp-wrappers)
  does, in DC and AC (#662); it is not compared in transient (#250).

`guards.va` holds the release of a reset, initial conditions that read
another integral, untaken arms and tolerances that read inputs.
`follower.va` drives a potential contribution with an integral and is held
to its analytic solution. The fixtures `integrator.va`, `reset.va`,
`equilibrium.va` and `dual.va` under
`capsaicin-verilog-a/tests/fixtures/smoke/` are held by
`capsaicin-verilog-a-devices/tests/idt.rs` against the decks in
`tests/idt_decks`, which compile the same files with the pinned
OpenVAF-Reloaded and run them in ngspice-47. Regenerate them, from
`capsaicin-verilog-a-devices`, with
`OPENVAF=<openvaf-r> NGSPICE=../tools/oracle/ngspice tests/idt_decks/update_expected.sh`,
and compare with `cargo test -p capsaicin-verilog-a-devices --test idt`.
Recorded 2026-12-29. The comparisons are to `1e-5` relative in AC, and in
transient to `1e-4` V without a reset (largest measured difference `6e-7` V)
and `2e-3` V with one (`4.4e-4` V), leaving out the 3 us about each switch.

**The reference does not implement the reset.** OpenVAF-Reloaded v24.0.2mob
compiles `idt` with `assert`, but in ngspice-47 the reset fixture reads 0 V
while the reset is active where `ic` is due, its AC response there is
`0.25 - jw 0.25` where `d ic` is `0.25`, and the dual fixture's transient
aborts with `Timestep too small` at the switching time. The reset cases are
therefore compared with circuits of ngspice's own elements that solve the
same equations (`reset_held_ac.sp`, `reset_tran_*.sp`, `dual_tran_*.sp`),
beside the direct tests of the LRM's behaviour.

#### Internal nodes, shorts and the flow read

**Status, 2026-12-28 (#525).** Three synthetic modules of
`tests/compiled/models.va`, compiled with the freshly emitted devices by
`tests/compiled.rs`, hold the generated block to what the lowering
records. The tests compare the results with a hand-built circuit,
closed-form currents and conductances, or the graph.

- `bypass`: the internal node `m` shorts to `p` only in the lane where
  the instance overrides `r` with its default value and the multiplier exceeds one.
  With `gmin = 0.25`, the current into the ground branch is
  `1.25 * $mfactor * V(m)`. The test checks the current and conductance
  exactly in all three lanes.
- `series`: a resistance `r` from `p` to an internal node `m`, which
  `V(p, m) <+ 0.0` shorts where `r` is zero, and 2 ohms from `m` to `n`.
  Two instances, one shorted and one of 1 kOhm, are one block, and the
  circuit gives the shorted instance's `m` the node of its `p`. Solved
  from 5 V through 1 kOhm loads at `reltol` 1e-12 with no gmin, every
  potential and the source's current agree with the hand-built circuit of
  five resistors and with the closed form, `v(a) = 5 * 1000 / 1002`,
  `v(b) = 5 * 1002 / 2002` and `v(c) = 5 * 1000 / 2002`, within 1e-12
  relative; the two circuits have as many unknowns, so the short leaves
  none. Placing the shorted lane on the instance with distinct nodes for
  `p` and `m` produces a setup error that identifies the instance and both
  terminals.
- `sense`: three named branches from an internal node `x` to the ground, a
  flow source `I(src) <+ 1u * V(src)`, a conductance and a charge
  `ddt(c * V(cap))`, and a read `I(p, x) <+ gain * I(src)`. The block is
  the graph at three biases, `gain` bound to −2 so that the sign is seen.
  Under each integration rule, with `V(x)` ramping by 0.5 V per
  nanosecond and then settling, the current into `p` is the read alone,
  `gain * 1u * V(x)`, at every point: the charge branch carries 0.5 mA on
  the ramps and none of it is read, while the current into `x` carries it
  as a capacitor of `c` driven the same way does, within 1e-15 relative.

#### The PSP block

**Status, 2026-12-29 (#284).** The quasi-static module emits, and its
block is held to the oracle over [a matrix](#the-matrix) of polarity, card,
geometry, temperature and bias, in currents, conductances and capacitances. The Rust is derived from the PSP source, so
it is never committed ([above](#licence-exposure)):
[`tools/oracle/psp-device`](../tools/oracle/README.md#the-psp-block) writes
it outside the repository, compiles it with its comparison, runs the
comparison and removes the crate; CI runs it with `--check`.

- **It emits with no diagnostic and no refusal.** From the checkout
  `tools/oracle/osdi --source` provides, with `psp103/` and `mosvar/` as
  its include paths and no define but the preprocessor's own, the `emit`
  example writes about 197,000 lines, 9.6 MB, which `rustfmt` lays out as
  214,929 lines.
  No construct of the module reaches a refusal of "What is
  refused" above.
- **The header names where the block comes from.** For a model whose
  source is pinned outside the repository, `emit_pinned` writes, in place
  of the regeneration instruction of a committed device, the repository
  `IHP-GmbH/IHP-Open-PDK`, the revision `PSP_REF` names, the command that
  writes the file again, and the block of `//` lines each file the
  preprocessor read opens with, each block once: the ownership notices of the
  PSP files and the Accellera statement of `discipline.h`. The CMC in-code
  statement, with its disclaimer and conditions, stands in
  `releasenotesPSP103.8.2.txt`; the command reads it from the checkout and
  passes it with `--notice`, and `--check` looks for it in the header. The
  `emit` example takes the three as `--repository`, `--revision` and
  `--command`, which go together.
- **The bytes are the same from any checkout.** The command runs the
  emitter from the root of the source checkout with every path relative to
  it, and hands `rustfmt` a configuration file of its own, so that no
  `rustfmt.toml` above the working directory applies. `--check` generates
  a second block from a copy of the source in another directory and fails
  on a difference in the bytes.
- **What the command sets for itself.** The crate is built on the dev
  profile with debug information off, the quickest of its builds; the
  environment's `CARGO_PROFILE_DEV_DEBUG` and `CARGO_PROFILE_TEST_DEBUG`,
  which override the profile of a manifest, are set to `0`. The block also
  builds optimized and with debug information
  ([`profile/psp-compile.md`](profile/psp-compile.md)). The comparison makes
  no speed claim.
- **Long methods are cut.** `evaluate` and `evaluate_charge` of this module
  are too long for rustc as one function each, so the emitter writes each as
  a sequence of `#[inline(never)]` methods that pass values through arrays
  ([`profile/psp-compile.md`](profile/psp-compile.md)). Each split method
  reserves its arrays in thread-local storage. Current and charge evaluation
  can reuse them across lanes and calls without allocating, and threads
  evaluating the same block have separate arrays. A shorter body, as of the
  smoke devices, is one method.

The comparisons are in `tests/psp_block/` of
`capsaicin-verilog-a-devices`, compiled against the crate. `matrix.rs` holds
the block to [the matrix](#the-matrix). `compare.rs` builds
`tools/oracle/decks/psp103.sp.in` with the block and holds the block to
`tools/oracle/expected/psp103.txt` by the rule of
`tools/oracle/test-osdi.sh`, and to itself:

- the fifteen drain currents of the deck, within the expected file's
  `reltol` 1e-9, a point passing unchecked only when both magnitudes are
  below its floor of 1e-12 A;
- the same fifteen with the model's `gmin` simulation parameter omitted,
  within that `reltol` plus an absolute allowance of 1e-11 A, which covers
  the gmin term below;
- the currents, and the charges, of every terminal of the device summing
  to zero, within 1e-12 of the sum of their magnitudes;
- every conductance and every capacitance against a central difference of
  its current or charge with a step of 1e-6 V, within 1e-7 of the largest
  of its kind at the point;
- a lane of a block of seven instances that differ in polarity, card,
  geometry, multiplier and temperature equal to the instance evaluated
  alone, to the bit, in currents, charges, conductances and capacitances;
  and
  the deck solved to the same currents and terminal voltages with its three
  devices in one block and in three.

Two conventions reconcile the deck, as those of the smoke decks do:

- **gmin.** The oracle passes its `gmin` to the compiled model through
  `$simparam("gmin", 0.0)`, and the model places it inside the device. The
  faithful comparison therefore carries `gmin` in the block's `simparams`;
  the circuit's own `gmin` is in no solution of a generated block. Without
  the simulation parameter the currents differ from the oracle's by the
  model's term, of the order of `gmin * V`.
- **`$vt` constants.** The oracle's compiled model agrees with
  `Constants::CODATA_2014`, as its built-in diode does.

**One record of `compare.rs`, 2026-12-28.**

| Item | Value |
|---|---|
| Circuit | `tools/oracle/decks/psp103.sp.in`, unmodified: three devices at five gate points |
| Workload | the operating point of the deck at each gate voltage, and the block's currents, charges and derivatives at each |
| Hardware | a shared cloud host with 8 vCPUs; nothing is timed |
| Threads | one |
| Toolchain | rustc 1.101.0; `rustfmt` of the same toolchain; the dev profile with debug information off |
| Reference version | the ngspice of `tools/oracle/ngspice.lock` (ngspice 47), with the PSP 103.8.2 model OpenVAF-r v24.0.2mob compiled, as `tools/oracle/expected/psp103.txt` records |
| Command | `tools/oracle/psp-device --check`, from the repository root |
| Result | every current within the expected file's tolerance, the largest difference 9.0e-4 of it at `i(vdb)` and `vga = 0.3 V`, which is 9.0e-13 relative; every point by the direct iteration in 3 iterations at `reltol` 1e-12. The terminal currents and charges sum to zero within 7.0e-17 and 4.0e-17 of their magnitudes; the conductances are within 6.7e-4 of the finite-difference tolerance and the capacitances within 9.0e-3; a lane of a mixed block and the instance alone differ by nothing, as the deck's currents and terminal voltages do between one block and three |
| Date | 2026-12-28 |

##### The matrix

`tools/oracle/psp-matrix` records, and `matrix.rs` compares, 480 points: every
combination of four cards, five geometries, three temperatures and eight
biases.

| Axis | Values | Why |
|---|---|---|
| Polarity | n- and p-channel (`type` = 1, -1); the p-channel biases are the n-channel ones negated | both are used, and the sign handling differs |
| Card | the model's defaults; and a card that turns on what the defaults leave off: gate current, impact ionisation, GIDL, junctions (`swjuncap=3`), overlap and fringe capacitances, and gate, source/drain and bulk resistances | the default card has no gate current and shorts every internal node; the second reaches those branches and the elimination of internal nodes. Its values are chosen here to switch effects on. They come from no PDK and describe no process |
| Geometry (W/L, µm) | 1/0.13; 1/10 (long); 0.15/0.13 (narrow); 10/0.13 with `as`, `ad`, `ps`, `pd` (wide); 1/0.13 with `m=4` | the ends of channel length and width, where the global model's scaling terms act, explicit junction areas, and the multiplier |
| Temperature | -40, 27, 125 °C | the industrial and automotive range, and the oracle's nominal |
| Bias (n-channel `vd`, `vg`, `vb`; V) | off 1.2, 0, 0; sub 1.2, 0.3, 0; lin 0.05, 1.2, 0; sat 1.2, 1.2, 0; rbb 1.2, 0.9, -0.6; rev -0.3, 0.9, 0; zero 0, 1.2, 0; acc 1.2, -0.6, 0 | off, subthreshold, linear and saturation at a 1.2 V supply; reverse body bias; reversed `Vds`, small enough that the forward junction stays moderate; `Vds` = 0, where source/drain symmetry is exercised; accumulation, where GIDL and overlap capacitance act |

**Observables.** The DC solve supplies the terminal currents. The AC solve
linearizes each model at that operating point and eliminates its internal
nodes. With the custom card's resistances, the resulting four-port
admittance `Y` depends on frequency.

| Observable | Oracle | Block | Relative tolerance | Near-zero floor |
|---|---|---|---|---|
| Current into each of d, g, s, b | Minus the current of the port's voltage source in DC | Same branch current from capsaicin's operating point | 1e-3 | 1e-12 A |
| Conductance `G_ij` = Re `Y_ij` | Minus the real AC current of port i's source for a 1 V excitation of port j at 1 MHz | Same branch current from capsaicin's AC solve | 1e-3 | 1e-14 S |
| Capacitance `C_ij` = Im `Y_ij` / (2π × 1 MHz) | Imaginary part of the same current, divided by angular frequency | Same extraction | 1e-3 | 1e-18 F |

Both comparisons use the default tolerances and metric in
[`models.md`](models.md#the-metric-and-tolerances). When **both magnitudes**
are at or below the floor, the entry passes. Otherwise the absolute
difference divided by the larger magnitude must be at most 1e-3. Each
comparison checks that perturbing a large entry in each class by ten relative
tolerances fails, as does perturbing a near-zero entry by ten floors. A 5%
change to `Ggs` at `pc narrow 27 rev` also fails. Its reference magnitude
of 1.11e-14 S lies just above the conductance floor.

**Resolving the gate diagonal.** Four copies each drive one AC port at +1 V.
For the gate-to-gate entry, a fifth copy holds the gate at AC ground and
drives drain, source and bulk at −1 V. The device sees the same voltage
differences. With a +1 V gate drive, the external and internal gate
voltages are both close to 1 V. Extracting the tiny real current through
the custom card's gate resistance loses precision in their subtraction.
Grounding the gate removes this subtraction. The other entries keep their
single-port excitations.

The pinned oracle gives the following `Ggg` in siemens. The last column
uses three independently driven ports. A common shift of all four port
voltages leaves the gate current unchanged, so the four entries in its
admittance row sum to zero.

| Custom n-channel point | +1 V gate | Grounded gate | −(`Ggd` + `Ggs` + `Ggb`) |
|---|---:|---:|---:|
| `mult -40 off` | 2.353673e-14 | 2.360317e-14 | 2.360317e-14 |
| `mult 27 sub` | 3.308465e-14 | 3.302806e-14 | 3.302806e-14 |
| `narrow 27 rbb` | 1.115774e-14 | 1.115334e-14 | 1.115334e-14 |

To repeat the two direct measurements with the circuit and oracle below,
add `print i(vnc_mult_g_g) i(vnc_narrow_g_g)` after the AC command at the
three named points in a scratch copy of the deck. The committed prints
already include the grounded-gate currents (`_gg_g`) and the three other
gate-row entries. `matrix.rs` checks the row identity across the matrix.

**Absolute charge is not compared.** AC analysis shows `dQ/dV` and the oracle
prints no terminal charge here, so a constant offset in a terminal charge would
not be seen. It would not change any current, in DC, AC or transient, which
depend on differences of charge. Charge differences across large voltage steps
are not integrated either.

**Mixed blocks.** The generated block evaluates one lane at a time, so there is
no evaluation width and no incomplete final block. `compare.rs` compares a
block of seven unlike instances lane by lane with single evaluation: the
largest differences in currents, charges, conductances and capacitances are
all zero.

**One record of the matrix, 2026-12-29.**

| Item | Value |
|---|---|
| Circuit | `tools/oracle/decks/psp103-matrix.sp.in`: 480 points |
| Hardware | Intel Xeon Platinum 8488C, x86-64, 16 logical CPUs |
| Threads | One per solve, Rust tests run serially |
| Toolchain | rustc 1.101.0, dev profile with debug information off |
| Reference version | ngspice 47 of `tools/oracle/ngspice.lock`, PSP 103.8.2 compiled by OpenVAF-r v24.0.2mob |
| Command | `tools/oracle/psp-matrix && RUST_TEST_THREADS=1 tools/oracle/psp-device --check` |
| Currents | 1,920 entries, 744 at or below the floor, worst relative error 2.64e-5 |
| Conductances | 7,680 entries, 1,720 at or below the floor, worst relative error 2.49e-6 |
| Capacitances | 7,680 entries, 970 at or below the floor, worst relative error 3.83e-12 |

##### Not supported or not validated

- **Non-quasi-static** (`psp103_nqs.va`) is not part of this matrix; SG13G2's
  cards of it are compared by `tools/oracle/sg13-nqs`. **Self-heating**
  (`psp103t.va`) is not generated.
- **Noise:** not compared, and capsaicin has no noise analysis for the block.
- **Transient:** none in the matrix. One SG13G2 inverter is compared
  ([library devices and a circuit](../tools/oracle/README.md#sg13g2-psp-library-devices-and-inverter)).
- **Parameters:** only the two cards above, in the matrix. Binning (`swgeo=2`), the local
  model (`swgeo=0`), edge transistors, stress and well proximity, and `dta`
  are not exercised.
- **Outside the ranges above** in geometry, temperature or bias, including
  junction breakdown and frequencies other than 1 MHz.
- **SG13G2 library cards** are outside the matrix.
  [`tools/oracle/sg13-psp`](../tools/oracle/README.md#sg13g2-psp-library-devices-and-inverter)
  compares the quasi-static MOSFET, clamp and MOS capacitor wrappers and an
  inverter (#661), and lists the cases it leaves. Their non-quasi-static
  cards are compared by
  [`tools/oracle/sg13-nqs`](../tools/oracle/README.md#sg13g2-non-quasi-static-psp-wrappers).

#### The BSIM-CMG DC block

`tools/oracle/bsimcmg-device --check` compares a generated block with live
ngspice 47 and openvaf-r v24.0.2mob. Both compilers read `prepared/bsimcmg.va`
from the University of California, Berkeley BSIM-CMG 107.0.0 model, distributed
in `CedarEDA/CMC.jl` at `548cc7aec3fabcc6765b38eaa8ecef1b2630607a`.
The common preparation verifies the twelve input digests and runs
`ngspice/bsimcmg107/prepare.sh` from `2AMLogic/pdks` at
`b48ea905a4907fc66611b4d087aa85b7dd883ae0`. It tags the instance parameters
and spells the inclusive lower bound of `EOTACC` as `1e-10`. The Rust header
records both revisions, the generating command and the source notices.
For each run the OSDI helper verifies the installed model and copies it into
the run directory under the install lock. Every deck loads that copy,
including when another worktree rebuilds the cache.
OpenVAF supplies its standard includes. For Rust the repository supplies its
smoke fixture's electrical discipline and the two constants the model uses
(`M_PI` and `P_CELSIUS0 = 273.15`).

**Cards and bias grid.** Both polarities use one compiled topology with
the four ports drain, gate, source and bulk (`e` in the model), and internal
nodes `di` and `si`. The entry point defines `__RDSMOD__`. The preprocessor
omits the gate-resistance, non-quasi-static and thermal nodes, so both
cards require **RGATEMOD = NQSMOD = SHMOD = 0**. The emission command fixes
these selectors with `--require-integer`. The generated instance binder and
block constructors check the restrictions along with the model's parameter
ranges. For each polarity the run tries 1 on each selector twice, first in a
card passed to `BsimcmgInstance::bind`, then in a previously bound instance
passed as the second lane of `Bsimcmg::from_instances`. The other settings
are ordinary model parameters.
[Oracle deck](../tools/oracle/decks/bsimcmg-device.sp.in)

| Setting | n-channel | p-channel |
|---|---|---|
| DEVTYPE | 1 | 0 |
| Gate biases (V) | 0, 0.35, 0.7 | 0, −0.35, −0.7 |
| Drain biases (V) | 0.05, 0.7 | −0.05, −0.7 |

The original DC grid is the Cartesian product in the table at 27 °C.
The extended grid below adds an accumulation point and a second temperature.
Source and bulk stay at 0 V. Both devices have one fin, one finger, length
20 nm, source and drain junction areas of 1e-15 m², and one square of
50 Ω sheet resistance at each end. The cards enable GEOMOD, BULKMOD,
IGCMOD, IGBMOD and GIDLMOD at 1. They set IIMOD, RDSMOD, RGEOMOD, COREMOD,
CGEOMOD and CAPMOD to 0, and NSEG to 5. All other parameters take the
model defaults. Newton starts the internal nodes at their external port
biases.

**Observables.** Each terminal has its own grounded voltage source. Current
into the device is the negative of its source branch current. For every
ordered pair of ports, ngspice `tf i(vrow) vcol` gives the small-signal DC
slope with the other three source voltages fixed. The Rust runner solves the
operating point, then excites each source by one volt at zero frequency and
reads all four branch currents. Both solves include the 50 Ω access resistances
and let `di` and `si` respond. On the extended grid this gives 448 external
DC slopes and 112 terminal currents, all with the same sign.
[Rust comparison driver](../capsaicin-verilog-a-devices/tests/bsimcmg_block/compare.rs)

Each of the 560 values must be present, finite and satisfy
`|Rust − ngspice| ≤ absolute + 1e-7 × |ngspice|`. For drain and source rows
the absolute allowance is 1e-17 A (current) or 1e-17 S (slope), accounting
for roundoff across the access resistances. For gate and bulk rows it is
1e-24 A or 1e-24 S. The largest absolute differences on the extended grid
were 2.45e-18 A and 6.94e-18 S.

**Build cost of the original DC driver.** Revision `03e01b60` records the
2026-12-29 run. The command above built the fresh external crate and
comparison executable in **10.95 s**, with **742.2 MiB** peak RSS.
The host ran Ubuntu 24.04.5 x86-64 on an AMD Ryzen AI Max+ 395 (16 cores,
32 hardware threads, 124 GiB RAM). The compiler and Cargo were both 1.101.0
(LLVM 23.1.8). The build used one Cargo job, one codegen unit,
`opt-level=0`, `debug=0` and incremental compilation off. The measurement
covers the crate and its Rust dependencies from a clean target directory,
from the Cargo launch to its exit. Peak RSS is the largest process reported
by `wait4` for that build. Source preparation, emission and the single-threaded
DC comparisons run outside the timed interval.

#### ASAP7 r1p7 model cards

`tools/oracle/bsimcmg-device --check --asap7` also binds the original TT, FF and SS HSPICE cards from
`The-OpenROAD-Project/asap7_pdk_r1p7` at `58d72c9d291e186a77468586ab0c43d8a21eda6a`.
The runner checks out `2AMLogic/pdks` at `b48ea905a4907fc66611b4d087aa85b7dd883ae0`
from [ngspice.lock](../tools/oracle/ngspice.lock). That revision's `pdks/asap7/upstream.lock`
selects the PDK commit. The runner checks both revisions and verifies the
three original files and their BSD licence against `pdks/asap7/models.sha256`.
It runs the sibling's `ngspice/asap7/adapt-models.sh`, which checks the three
adapted cards against `adapted.sha256`. Both checkouts and the adapted files
live beside the generated block in the external run directory.

For Rust, `capsaicin_modelcard::Asap7Corner::read(pdk, corner)` reads the
original multiline cards with literal decimal or scientific-notation values.
Each corner contains `nmos` and `pmos` versions of
`lvt`, `rvt`, `slvt` and `sram`. Names ignore case. The reader consumes
`level=72` and `version=107` and maps the model type to `DEVTYPE` (1 for
n-channel, 0 for p-channel). `instance_parameters(model, length, fins)` passes
the numeric assignments to the generated binder, including `QMTCENCV=0` on
FF `pmos_lvt`. Each instance supplies its own `L` in metres and `NFIN`.
Its length takes precedence over the 21 nm card value. Fin thickness
(`TFIN`) remains 6.5, 7 and 6 nm for TT, FF and SS, respectively. Fin pitch
(`FPITCH`) is 27 nm throughout. All 24 pairs bind to the six-node block
with `NQSMOD=RGATEMOD=SHMOD=0`. The adapted cards retain `version=107`.
The runner accepts ngspice's corresponding ignored-parameter warning.

The DC check uses the sibling example's 20 nm length and three fins in both
solvers, with source and bulk at 0 V and device temperature 27 °C. At TT the
drain and gate are both +0.7 V on `nmos_rvt` and −0.7 V on `pmos_rvt`.
ngspice 47 loads the pinned BSIM-CMG 107.0.0 OSDI model. Current into
each terminal is the negative of its bias source's branch current.
[Four-terminal DC deck](../tools/oracle/decks/asap7-dc.sp.in)

Each signed current must be finite and agree within
`absolute floor + 1e-7 × |ngspice current|`. The table gives the absolute
floors and the measured differences with drain and gate both driven, in
amperes. The bulk floor resolves the small bulk currents at that bias.

| Terminal | Absolute floor (A) | TT nmos_rvt difference (A) | TT pmos_rvt difference (A) |
|---|---:|---:|---:|
| Drain | 1e-17 | 5.83e-14 | 1.21e-13 |
| Gate | 1e-24 | 0 | 1.01e-28 |
| Source | 1e-17 | 6.78e-20 | 1.36e-20 |
| Bulk | 1e-100 | 3.49e-105 | 2.79e-104 |

The DC check also grounds the drain on both cards, first with the gate
driven as above and then with the gate grounded. These points exercise
`pow(vdsx, DVTP1)` with the card default `DVTP1 = 0` and the smoothed
intrinsic drain-source bias rounded to zero. At zero drain-source bias,
ngspice measures gate currents of +2.228296216e-12 A (n-channel, +0.7 V
gate) and −5.292802891e-13 A (p-channel, −0.7 V gate). All four terminal
currents pass the same tolerances as the driven-drain case. With all ports
grounded, both solvers give exactly zero on every terminal of both cards.

##### The 24-pair grid

The same command then runs all eight cards at TT, FF and SS over one grid,
declared by `cases()` in [asap7.py](../tools/oracle/asap7.py). Each case runs
[the port deck](../tools/oracle/decks/asap7-ports.sp.in) in ngspice and the
generated block through
[the comparison driver](../capsaicin-verilog-a-devices/tests/bsimcmg_block/compare.rs).
Both sides set only `L` and `NFIN` on the instance. Every other instance and
model value is the card's or the model's default (`NF`, `NRS` and `NRD`
included). The selectors the cards set are listed in
[pdk-models.md §2](pdk-models.md#2-asap7); `NQSMOD=RGATEMOD=SHMOD=0` among
them are what the six-node block supports.

| Axis | Values | Reason |
|---|---|---|
| Length | 20 nm, 21 nm | the sibling example and the card `l`; the model accepts `L ≥ 1 nm` |
| Fins | 1, 3 | the single-fin device and the sibling example; the model accepts `NFIN > 0` |
| Temperature | 25 °C, 100 °C | 25 °C is the nominal temperature (card `tnom = 25`); 100 °C is a hot point |
| Off | \|Vd\| = 0.7 V, \|Vg\| = 0 V | 0.7 V is the sibling example's supply |
| Subthreshold | \|Vd\| = 0.7 V, \|Vg\| = 0.1 V | at TT, 21 nm, one fin, 25 °C the eight cards draw 3e-11 to 9e-8 A here, against 3e-5 to 5e-5 A in saturation |
| Linear | \|Vd\| = 0.05 V, \|Vg\| = 0.7 V | the synthetic grid's low drain bias |
| Saturation | \|Vd\| = 0.7 V, \|Vg\| = 0.7 V | |
| Accumulation (extra) | \|Vd\| = 0.7 V, Vg = ∓0.7 V (n/p) | the synthetic grid's accumulation point |
| Reverse (extra) | Vd = ∓0.05 V (n/p), \|Vg\| = 0.7 V | drain and source exchange roles |

A p-channel card reverses both voltages. Source and bulk are at 0 V. The
four core biases run over the Cartesian product of length, fins and
temperature: 24 pairs × 32 = **768 core cases**. The two extra biases run at
21 nm, one fin and both temperatures: 96 cases. **864 cases are declared and
864 executed**. The runner checks each pair's physical inputs against the
required geometry, temperature and bias combinations, and checks the region
name against the signed voltages. A missing or repeated operating point, a
missing or unexpected measurement file, or a repeated or nonfinite result
fails the command.

Each case compares 4 terminal currents, 16 DC conductances and the 16
complex admittances at 1, 10, 100 and 1000 MHz, real and imaginary parts
separately. It also checks the 36 charge partials against ±1 µV central
differences and the sum of the six charges against zero, as described under
[BSIM-CMG charge, AC and switching](#bsim-cmg-charge-ac-and-switching).
Every card and corner pair has an imaginary reference component above 1e-20 S.

**Tolerances.** The rule is `|Rust − ngspice| ≤ absolute + relative × |ngspice|`
(for charge partials, the central difference is the reference).

| Observable | Absolute | Relative | Largest absolute difference |
|---|---:|---:|---:|
| Drain current | 5e-13 A | 1e-7 | 3.41e-13 A |
| Source current | 1e-17 A | 1e-7 | 1.76e-19 A |
| Gate current | 1e-24 A | 1e-7 | 1.08e-24 A, over gate and bulk |
| Bulk current | 1e-100 A | 1e-7 | included in the gate row |
| Gdd, Gss | 5e-13 S | 1e-7 | 2.27e-13 S |
| Re(Ydd), Re(Yss) | 5e-13 S | 1e-7 | 2.27e-13 S |
| Off-diagonal drain and source rows, DC conductance | 1e-17 S | 1e-7 | 6.51e-19 S |
| Off-diagonal drain and source rows, real admittance | 1e-17 S | 1e-7 | 6.78e-19 S |
| Gate and bulk rows, DC conductance | 1e-24 S | 1e-7 | 3.58e-23 S |
| Gate and bulk rows, real admittance | 1e-17 S | 1e-7 | 3.58e-23 S |
| Imaginary admittance, all rows | 1e-20 S | 1e-7 | 1.27e-21 S |
| Six-terminal charge sum | 1e-30 C | 0 | 1.23e-32 C |
| Charge partial | 1e-26 F | 1e-6 | 5.96e-26 F |

**Access-resistance roundoff.** The cards set `rshs = rshd = 0`, which the
model raises to a 1 mΩ access resistance. At |Vd| = 0.7 V the drain
current subtracts two terms near 1000 S × 0.7 V = 700 A. The drain and
source diagonal conductances eliminate internal nodes from entries near
1000 S. One unit in the last place at either magnitude is 2^-43, or about
1.14e-13 A or S. Only Id, Gdd, Gss, Re(Ydd) and Re(Yss) needed more than
the 1e-17 absolute floor. The largest difference was three such steps.
A diagnostic run, separate from the grid above, replaced `rshs = 0` with
`rshs = 50 nrs = 1` (and `rshd` likewise) in the original and adapted cards.
All 864 cases then passed with 1e-17 A and S floors on those rows, with
largest differences of 5.92e-18 A and 6.94e-18 S. On the original cards
the 5e-13 floor limits sensitivity for the five entries above. For example,
at SS `nmos_sram`, 21 nm, one fin and 25 °C in the off state, ngspice gives
Is = −3.98e-13 A and Gsd = −2.85e-13 S. The 1e-17 floors on those entries
allow the regression check to detect either value being replaced with zero.

The same resolution sets the iteration's current tolerance: both sides use
`abstol = 1e-12` A on the grid, with `reltol = 1e-11` and `vntol = 1e-12` V.
With `abstol = 1e-16` A the Rust solve does not converge at, for one, TT
`nmos_rvt`, 20 nm, three fins, 25 °C in saturation.

The grid does not cover `NQSMOD`, `RGATEMOD` or `SHMOD` other than 0, noise,
or transient response. The inverter below is the transient comparison on the
real cards. The largest differences above are from the command at the start of
this section on x86-64 Linux.

##### The complementary inverter

`tools/oracle/bsimcmg-device --check --asap7` also solves an inverter of
`nmos_rvt` and `pmos_rvt` in the engine and in ngspice. The
[deck](../tools/oracle/decks/asap7-inverter.sp.in) and the circuit in
[the comparison driver](../capsaicin-verilog-a-devices/tests/bsimcmg_block/compare.rs)
are written independently and hold the same nets and values. Both transistors
are lanes of one generated block, each with its own `di` and `si`.

| Setting | Value | Source |
|---|---|---|
| Corner | TT | the pinned `7nm_TT_160803.pm` cards |
| Nets, `d g s b` | n-channel `out in 0 0`, p-channel `out in vdd vdd` | |
| `L`, `NFIN` (both) | 20 nm, 3 | the inverter of `ngspice/asap7/example.sp.in` in the pinned `2AMLogic/pdks`; BSIM-CMG 107.0.0 declares `L` in `[1 nm, ∞)` and `NFIN` in `(0, ∞)` |
| Supply | 0.7 V | the same example |
| Temperature | 25 °C | the cards' `tnom` |

**Starting state.** At the DC tolerances below, Newton reaches its
iteration limit from an all-zero guess at the first input point. The Rust
DC sweep therefore starts from the low-input state, with `vdd`, `out`,
both internal drains and the p-channel internal source at 0.7 V.
The p-channel device starts at exactly zero intrinsic drain-source bias.
Later DC points continue from the preceding solution. The Rust transient
converges from the default all-zero guess. Both ngspice analyses run
without a `.nodeset`.

**DC.** `Vin` runs from 0 to 0.7 V in 12.5 mV steps, 57 points, with
`reltol = 1e-9`, `abstol = 1e-12` A and `vntol = 1e-10` V on both sides
(`gmin = 0` in the engine). Both outputs must reach within 1 % of each rail,
and every input point must be present.

**Transient.** The input is `PWL(0 0 20p 0 30p 0.7 80p 0.7 90p 0 140p 0)`,
the load 1 fF from `out` to ground, the step ceiling 0.05 ps and the method
Gear 2, with `reltol = 1e-5`, `abstol = 1e-12` A and `vntol = 1e-8` V on both
sides. Each side is interpolated linearly to the same 140 times, the midpoints
of a 1 ps raster, which avoids the current steps at the PWL corners. A time
without a sample on both sides of it, or a step above the ceiling, fails.
`V(out)` must be high at 19.5 ps, low at 79.5 ps and high at 139.5 ps.

`I(vdd)` is the current the supply delivers into the circuit and `I(vin)` the
current the input source delivers into the two gates: each is minus the
source's branch current. The rule is
`|Rust − ngspice| ≤ absolute + relative × |ngspice|`.

| Analysis | Signal | Absolute | Relative | Largest absolute difference |
|---|---|---:|---:|---:|
| DC | `V(out)` | 2e-8 V | 1e-7 | 2.51e-9 V |
| DC | `I(vdd)` | 2e-12 A | 1e-6 | 3.90e-13 A |
| Transient | `V(in)` | 1e-10 V | 0 | 1.11e-16 V |
| Transient | `V(out)` | 2e-5 V | 2e-5 | 6.41e-6 V |
| Transient | `I(vin)` | 3e-9 A | 1e-4 | 5.86e-10 A |
| Transient | `I(vdd)` | 3e-9 A | 1e-4 | 6.53e-10 A |

The DC current floor covers the access-resistance roundoff described above,
steps of about 1.1e-13 A. Not covered: the FF and SS corners, the other
threshold variants, other geometries, supplies, temperatures and loads, more
than one stage, and noise.

#### BSIM-CMG charge, AC and switching

Reproduce the measurements from the repository root with the pinned ngspice
47 and BSIM-CMG 107.0.0 preparation described above.

```sh
tools/oracle/bsimcmg-device --check
```

**External admittance.** At both 27 °C and 77 °C, each polarity runs the six
DC biases above and one accumulation point. Representative n-channel
`(Vd, Vg)` pairs in volts are `(0.7, −0.7)` in accumulation, `(0.7, 0)` in
subthreshold, `(0.05, 0.7)` in the linear region and `(0.7, 0.7)` in
saturation. The p-channel card reverses both voltages. At each of the 28
operating points in the full grid, one external source at a time drives +1 V AC while the
other three have zero AC amplitude. The four negative source currents give
one column of the complex admittance matrix in siemens, with `di` and `si`
free to respond. Each of the 16 entries is compared at 1, 10, 100 and
1000 MHz. The largest imaginary reference magnitudes were 3.92e-7 S
(n-channel) and 4.07e-7 S (p-channel). Each polarity must produce at least
one imaginary reference component above its absolute floor.

**Fixed-voltage charge.** At each operating point, the driver takes all six
solved node voltages. For each column it perturbs just that voltage by
±1 µV and leaves the other five fixed. For every row it compares the
generated analytic capacitance with `(Q_plus − Q_minus) / (2 µV)`. This
checks 1,008 partial derivatives over the grid. The conservation check
sums the unperturbed charges on `d, g, s, e, di, si` (`e` connects to `b`).

**Switching circuit.** A 5 kΩ resistor pulls the n-channel drain up to
0.7 V. The source and bulk are grounded and the device supplies the circuit
capacitance. At 27 °C the gate starts at 0 V, rises linearly to 0.7 V over
20–60 ps, holds through 100 ps, falls to 0 V over 100–140 ps and stays
there through 180 ps. Both solvers start from the operating point and use
Gear-2 with a 0.25 ps step ceiling, `reltol = 1e-5`, `vntol = 1e-8` V and
`abstol = 1e-13` A. The instance and model settings come from the n-channel
port deck, including the model defaults `DVTP0 = DVTP1 = 0`. [Switching deck](../tools/oracle/decks/bsimcmg-switch.sp.in)

The driver compares gate voltage, solved drain voltage and current into
the gate (`−i(vg)`) at 36 common times from 2.5 through 177.5 ps, spaced
5 ps apart. These times sample the plateaus and both ramps clear of the
current jumps at their corners. Each waveform is interpolated linearly
between adjacent accepted times. Both grids must increase, respect the
step ceiling to roundoff and bracket all samples.

**Pass rules and measured residuals.** Every observable must be present
and finite. The bound is `|measured − reference| ≤ absolute + relative ×
|reference|`. The charge sum has a zero reference and the charge partials
use the central difference. AC and transient use live ngspice.

| Observable | Absolute allowance | Relative allowance | Largest absolute residual |
|---|---:|---:|---:|
| Real admittance | 1e-17 S | 1e-7 | 6.94e-18 S |
| Imaginary admittance | 1e-20 S | 1e-7 | 1.59e-22 S |
| Six-terminal charge sum | 1e-30 C | 0 | 3.71e-33 C |
| Charge partial | 1e-26 F | 1e-6 | 8.16e-27 F |
| Gate voltage | 1e-10 V | 0 | 1.39e-16 V |
| Drain voltage | 1e-6 V | 2e-5 | 3.38e-6 V |
| Gate current | 2e-11 A | 1e-4 | 3.81e-11 A |

#### The MoM capacitor blocks

**Status, 2026-12-29 (#568).** `cap_cmomi` and `cap_cmomf` of the pinned
SG13G2 PDK emit with no diagnostic, and their blocks are held to the oracle
in DC, AC and a transient ramp. No change to the front end or the emitter was
needed beyond #563. The Rust is derived from the sources and is never
committed: [`tools/oracle/mom-device`](../tools/oracle/README.md#the-mom-capacitor-blocks)
writes both blocks outside the repository, compiles them with their
comparison and removes the crate; CI runs it with `--check`.

```sh
tools/oracle/mom-device --check
```

**Headers.** Both sources include `disciplines.vams` and `constants.vams`,
which the PDK does not ship under those names. The command copies the two
model files at their pinned relative paths into each staging directory,
with `mosvar/discipline.h` as `disciplines.vams` (a verbatim
copy of the Accellera file, which its terms allow, [`sources.md`](sources.md))
and [`tools/oracle/include/constants.vams`](../tools/oracle/include/constants.vams)
as `constants.vams`. The latter is written in this repository and defines
`M_TWO_PI`, the one constant the two sources use; it is not a copy of the
Accellera file.

**Instances.** `cap_cmomi` (9 unknowns: three ports, four internal nodes and
the flows of the two inductive branches) runs six: every `feed` code, layer
counts 2 to 5, bottom metals 1 to 4 and multipliers 1 to 4. `cap_cmomf` runs
three, with multipliers 1 to 3. The decks
[`cap_cmomi.sp.in`](../tools/oracle/decks/cap_cmomi.sp.in) and
[`cap_cmomf.sp.in`](../tools/oracle/decks/cap_cmomf.sp.in) state them.

| Check | Tolerance | Largest measured: `cap_cmomi` | `cap_cmomf` |
|---|---|---|---|
| DC port currents | 1e-9 relative plus 2e-16 A | 2.8e-17 A | 2e-16 relative |
| AC port currents, 1 MHz to 100 GHz | 1e-7 of the complex magnitude | 7.4e-9, at 1 MHz | 2.8e-15 |
| Transient ramp, every port current and V(PLUS) | 1e-4 of the vector's peak | 8.2e-6 | 1.1e-7 |
| `dI/dV`, `dQ/dV` against central differences | 1e-7 of the largest of the equation | 2.6e-13 | 2.5e-14 |
| Currents and charges summed over the nodes | 1e-12 of their magnitudes | 5.5e-17 | 0 |
| A lane against the instance alone | bit identity | equal | equal |

Measured on 2026-12-29 on x86-64 Linux, against the oracle
[`tools/oracle/ngspice.lock`](../tools/oracle/ngspice.lock) pins. The DC and
1 MHz AC differences are roundoff: an ampere-scale conductance in series with
picoampere leakage turns one unit in the last place of a node voltage into
about 1e-17 A. Without the charges of its two flow equations, the series
inductances, `cap_cmomi` leaves the oracle's AC response by 1.1e-4 at 1 GHz
and by 77 % at 100 GHz, so the AC points do hold the inductance.

**gmin.** Neither model reads `gmin`, and the oracle adds none to a compiled
model's branches. A generated block takes the circuit's `gmin` only while gmin
stepping raises it, so the comparison runs DC, AC and transient at the default
`gmin`. A 1 pS term across the branches would put the substrate current of
`cap_cmomi` off by 1 pS times `V(PLUS)`.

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
  front end. Not read for this study. Read on 2026-12-19, in its version
  2.4.0, for the token stream of #276 ("The token stream" above), and on
  2026-12-26 for the syntax tree of #277 ("The syntax tree" above), on
  2026-12-27 for name resolution and the expression graph of #278 ("Name
  resolution and the expression graph" above) and for the derivative stage
  of #279 ("Derivatives" above). The emitter of #280 and the charge path of
  #281 are written from the rules of #279 and the derivative stage, and
  read no new part of the manual: [`sources.md`](sources.md) has the
  rows.
- For the 2026-12-18 update: the OpenVAF-Reloaded binary release, run as a
  program; the PSP and BSIM-CMG Verilog-A at the revisions the oracle
  compiles, their headers read; and the pdks lock at the pinned commit. All
  registered in [`sources.md`](sources.md).
- For the PSP block (#526): the same PSP source, at the revision
  `tools/oracle/osdi.lock` pins, run through the emitter and read for the
  notices its header carries; the oracle's expected file, which
  `tools/oracle/test-osdi.sh` had confirmed. Registered in
  [`sources.md`](sources.md).

No copyleft simulator or compiler source was opened for this study, nor
for the update. Nor for the token stream. Nor for the syntax tree. Nor for
name resolution and the expression graph. Nor for the derivatives, the
emitter or the charge. Nor for the PSP block.
