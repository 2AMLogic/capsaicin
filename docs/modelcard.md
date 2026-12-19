# The model-card and library reader

`capsaicin-modelcard` reads what a PDK ships around each MOSFET and
resolves one instance of it. Before the BSIM4 model can be checked
against ngspice device by device, three things have to come off disk and
into numbers: the `.model` cards of a binned family, the `.lib` section
that holds a corner, and the parameter and subcircuit wrappers the PDK
puts between a deck and the device. This crate does that for sky130 and
gf180mcu, and checks itself against ngspice while doing it.

Nothing of a PDK is vendored. The libraries are read from an install of
[2AMLogic/pdks](https://github.com/2AMLogic/pdks), which pins both.

## Install the PDKs

```sh
git clone https://github.com/2AMLogic/pdks && cd pdks
./bootstrap.sh --pdk sky130,gf180mcu --prefix "$HOME/pdks"
. "$HOME/pdks/env.sh"     # sets PDK_ROOT and puts the pinned ngspice on PATH
```

`PDK_ROOT` is all the crate and its tests look for. The oracle is the
repository's pinned ngspice, `tools/oracle/ngspice` (#6), which builds
the release the PDKs' own `versions.lock` names: ngspice 47 from
`2AMLogic/pdks` `b48ea90`, configured `--enable-osdi --with-x=no
--with-readline=no --disable-openmp --disable-debug`. The PDK pins of
that same commit are open_pdks `f6eeac7` for sky130 (`sky130_fd_pr`
`403964dc`) and `gf180mcu_fd_pr` `b6866b82` for gf180mcu; every number
below was taken on them, on 2026-12-15. The install's `sky130_fd_pr`
revision is not the corpus's pin (`f62031a1`, recorded in
[`corpus/manifest.toml`](../corpus/manifest.toml), the single source of
the pin): this crate reads the install, so it names the install's
revision. The two print the same values on every pinned sky130 deck
([`bsim4.md`](bsim4.md#what-the-two-revisions-change-ngspice-47-2026-12-18)).

## Load a corner and resolve an instance

```rust
use capsaicin_modelcard::{Instance, Pdk, Pdks};

let pdks = Pdks::from_env()?;
let sky = pdks.library(Pdk::Sky130, "tt")?;
let gf = pdks.library(Pdk::Gf180mcu, "typical")?;

// sky130 sizes are micrometres, as its decks write them: its library
// sets `.option scale=1u`.
let fet = sky.resolve(&Instance::subckt("sky130_fd_pr__nfet_01v8").w(1.0).l(0.15))?;
assert_eq!(fet.bin, "sky130_fd_pr__nfet_01v8__model.62");
assert_eq!(fet.l, 1.5e-7);
assert_eq!(fet.param("vth0"), Some(0.031_881_430_43));

// gf180mcu sizes are metres. The 3.3 V devices are model families an M
// line names directly; the 5 V and 6 V devices are subcircuits.
let fet = gf.resolve(&Instance::mos("nfet_03v3").w(1e-6).l(2.8e-7))?;
assert_eq!(fet.bin, "nfet_03v3.4");
```

A library is loaded from entry points, which [`LibraryBuilder`] takes one
of two ways: a whole file, as `.include` reads it, or one `.lib` section
of a file, as `.lib "file" section` reads it. `Pdks::library` knows each
PDK's entry points: sky130 is one file with a section per corner;
gf180mcu is the global switches of `design.spice` followed by a corner
section. `Library::section_names` lists the sections a file defines.

An [`Instance`] goes in as a deck would write it. Parameters are given
in the library's own unit, micrometres for sky130 and metres for
gf180mcu; `scale()` says which. What comes out is in metres:
`ResolvedInstance::l` and `w` are the sizes the MOSFET sees, after
`.option scale` and after any wrapper derived them. `params` holds the
selected card's parameters evaluated, `instance_params` the MOSFET
line's parameters evaluated and scaled, `bin` the card's name, `path`
the subcircuits entered and `calls` their element names, so that
`ngspice_name("x1")` is the device `showmod` reports on.

`series` says how each of the MOSFET's four terminals reaches the
instance, in the order `d`, `g`, `s`, `b` ([`SeriesResistance`]): the port
it is wired to and the resistors on the way from the port
([`SeriesResistor`]). A resistor is a number of ohms, scaled away from
27 °C by its temperature coefficients `tc1` and `tc2` and with its
multiplier `m` divided out ([`Resistance::Fixed`]); or an expression that
reads the circuit temperature `temper` or the voltage `v(a, b)` between
two ports of the instance ([`Resistance::Expression`]), which keeps the
parameters the resolver bound for it and the ports it reads. Everything
else is evaluated where the resolver evaluates every expression, with
`temper` at 27 °C. [`SeriesResistance::ohms_at`] gives the sum at a
temperature and at potentials given for the ports; a path that reads no
port voltage never asks for them ([`SeriesResistance::reads_port_voltages`]
says which do). A terminal is `None` when the wrappers connect it
otherwise: a shared series resistor, a branch at an internal node, a
resistor with a model or with an expression that reads a node which is no
port of its subcircuit or sits behind a resistor, or a subcircuit in place
of the resistor, as gf180mcu's DSS devices have. An `M` line has no
wrapper, and all four are `None`. sky130's fifteen `aF` RF cells put a
gate, a drain and a source resistor around a standard wrapper, and
gf180mcu's 10 V asymmetric pair a drift resistor with temperature
coefficients and a resistor that reads the drain-to-source voltage and
`temper`;
[`bsim4.md`](bsim4.md#other-pinned-sky130-devices-ngspice-47-2026-12-17)
and [`bsim4.md`](bsim4.md#the-pinned-gf180mcu-10-v-asymmetric-pair-ngspice-47-2026-12-19)
hold them to the oracle through this field.

`resolve` stops at the first MOSFET the subcircuits hold. A cell that puts
wrappers back to back, as 57 per-cell files of the sky130 RF devices do,
holds more than one: [`Library::resolve_each`] returns every MOSFET below
the instance, in the order the subcircuits write them, each with its own
`calls`, `ngspice_name` and `series`. Each valid terminal path ends at a
port of the instance, which may be shared with other terminals or
independent resistor paths. When an enclosing wrapper adds a resistor
to a shared port, the path becomes `None` because the voltage drop
depends on the combined current. Each MOSFET's `wrapper` records the
elements encountered along its own branch. The BSIM4 comparison requires
a path to a port for every terminal of a subcircuit MOSFET.
[`bsim4.md`](bsim4.md#other-pinned-sky130-devices-ngspice-47-2026-12-17)
holds those cells to the oracle through this method.

What the reader accepts is the subset the two PDKs use: `.model`
cards with `name = value` pairs, `.subckt` definitions with defaults on
the header line or in `.param` statements of the body, element lines
`(a resistor, a capacitor or an inductor may carry its value as its own
letter's parameter, `rd 1 d r = {306*m}`, and then has two nodes and no
model)`, `.param`, `.include`, `.lib`/`.endl`, `.option scale`, `.endl`;
other dot-statements are counted and skipped. Continuation lines, `*`
comments and per-line `$` and `;` comments are handled. Values are
numbers with engineering suffixes or expressions in braces or quotes.
They are parsed and evaluated by the workspace's one expression
evaluator, `capsaicin-netlist`'s, which this crate depends on for it;
its grammar, number scanner and function table are measured against
ngspice in [`netlist-subset.md`](netlist-subset.md). This crate adds the
constants `pi`, `e`, `temper`, `time` and `hertz` (0 outside an
analysis), which ngspice's `.param` does not define, and `v(a, b)`, the
voltage between two ports of the instance that the expression of a
series resistor may read (`series`, above). Statistical
functions take their nominal value and
`ResolvedInstance::statistical` says whether the value depended on the
draw, written where it is evaluated or reached through a parameter of
the subcircuit or of a call on the way: gf180mcu's `fets_mm` draws
`mis_vth` in the body of its wrapper and reads it on the MOSFET line.
Definitions inside a `.subckt` belong to it; the last assignment to
a name is the one in effect, wherever a reference to it is written, as in
ngspice-47 (`tests/fixtures/mini/devices/alias.lib`), and they are looked up
there first, then in the subcircuits it is written in, then in the
library. Every error names its file, line and column.

`Library::mos_devices()` lists what can be resolved: each subcircuit
that holds a MOSFET, directly or through other subcircuits, and each
model family a top-level `M` line can name, with the family's bins and
their bounds.

## Bin selection

ngspice picks a bin two ways, depending on its parsing mode, and
[`BinRule`] follows each. Both rules were measured against ngspice-47 in
`tests/pdk_oracle.rs`; neither is documented by ngspice.

**Default mode** ([`BinRule::Ngspice`]). The bin is chosen on the total
width `w`. A card matches when `l` and `w` lie within its `lmin`,
`lmax`, `wmin`, `wmax`, widened by 1 nm, and the last matching card in
definition order wins. The 1 nm keeps a size written `0.7u` on the edge
it shares with a card whose bound is `7e-7`: measured on gf180mcu's
`nfet_06v0`, `l = 0.7009u` still takes the card with `lmax = 7e-7` and
`l = 0.7011u` the next. gf180mcu sets no mode and is read this way.

**HSPICE compatibility** ([`BinRule::Hspice`]), `set ngbehavior=hsa`,
which sky130's own `spinit` sets and which its RF devices need: they
are binned on the width per finger, `w / nf`, and with no `nf` to divide
by they fall outside every card. Under it, a family defined inside a
subcircuit (as every sky130 family is) is copied per instance, and the
tie at an edge depends on how the size reached the MOSFET line:

- as bare literals on the instance line, `x1 ... w=1 l=0.15`: the card
  with the largest `lmin`, then `wmin`, wins, the bin at or above the
  size, with bounds all but exact (a size 1e-13 m below an edge stays in
  the bin below; 1e-14 m below does not). `w = 1 l = 0.15 µm` takes
  `nfet_01v8__model.62`, whose `wmin` is 1 µm;
- through an expression, as a wrapper's `w = {2*w}` passes it: the last
  matching card wins, as in the default mode. The same `w = 1 l = 0.15`
  through `sky130_fd_pr__special_nfet_01v8` takes `.71`, whose `wmax`
  is 1 µm.

A family at the top level keeps the default rule under either mode. A
size written in braces on the instance line itself, `w={1}`, is also
binned the second way by ngspice; the reader takes every number it is
given as a literal and cannot be told otherwise.

`Pdks::library` reads sky130 with `Hspice` and gf180mcu with `Ngspice`.
A library loaded directly starts with `Ngspice`; `with_bin_rule`
switches it.

The oracle harness must run ngspice with the settings that go with the
rule. `tools/oracle/ngspice` runs its binary with `-n`, so that no
`.spiceinit` changes a result; the comparison here takes the verified
binary the script names (`--path`) and runs it the way the PDK's own
decks are run, in a directory holding the PDK's settings:
sky130's `spinit` lines (`ngbehavior=hsa`, `ng_nomodcheck`) and nothing
for gf180mcu. Without the first, sky130's RF devices fall outside every
card; without the second, ngspice stops on a parameter check in the
sky130 library (`Pclm` is not positive in one `nfet_01v8` card).

The BSIM4 comparison (`capsaicin/tests/bsim4_oracle.rs`) reads sky130 in
the default mode, as `update_expected.sh` runs the oracle there, except
for the decks that carry `* ngbehavior: hsa`: the sky130 cells binned on
the width per finger, which it reads with [`BinRule::Hspice`] from a
library of their own while the script runs their oracle from a
`.spiceinit` that selects the mode.

## What is checked against ngspice

`tests/pdk_oracle.rs` writes decks that load each PDK's library the way
its own example decks do, runs the pinned oracle on them, reads `showmod`
and `show` back, and compares. The tolerance is 1e-5 relative: ngspice
prints six significant digits. Without `PDK_ROOT`, or without the pinned
oracle built, these tests print why and pass.

- **Resolved parameters** (`resolved_parameters_match_ngspice`): 33
  instances of 23 devices across both PDKs, in the five MOS corners
  each, as subcircuit calls and as `M` lines. 46,234 values compared,
  all matching: every card parameter `showmod` prints, the instance
  parameters, and the bin, by its bounds.
- **Edges** (`bin_edges_match_ngspice_on_*`): 16 sizes on sky130 and
  19 on gf180mcu at or around bin edges, literal and through wrappers,
  both device forms: every one takes the bin ngspice takes.
- **Every model** (`tests/pdk_models.rs`): each bin of every MOSFET
  family resolves at its centre to that bin and no other, with every
  card parameter finite: sky130's 51 `.lib` sections (122 devices and
  1,372 bins in each of the 50 corner sections; 125 devices and 708 bins
  in `mc`) and gf180mcu's six MOS sections (16 devices, 110 bins each),
  69,968 resolutions.
  Two sky130 RF wrappers (`rf_nfet_g5v0d10v5_bm02w5p00`, `..._bm04w5p00`)
  have a default size outside the one card in their scope, which ngspice
  refuses too, so they are probed at their bin's centre `l`.
- **Nested multipliers** (`tests/multiplier_oracle.rs`): decks with no
  PDK in them, under `tests/fixtures/`, run as committed under the
  pinned oracle in the default mode and under `hsa`: the reader's
  `instance_params["m"]` against the value `print` reports, at the same
  tolerance, for every MOSFET below the instance. `stacked.sp` is the
  deck of #147, where the nested call carries an `m`, run once more with
  `m = 7` on its MOSFET line. The others are the shapes of a nested call
  without an `m`, listed under *A nested call without `m`* in
  [Notes for what comes next](#notes-for-what-comes-next):
  `pair.sp`, `sibling.sp`, `deep.sp`, `taker.sp`, `uncalled.sp`,
  `declared.sp`, `parameter.sp`, and `parameterless.sp`, which ngspice
  refuses, with `given.sp` as the same shape that it takes.
  `elsewhere.sp` records what the reader cannot see, a call
  with `m` in another instance of the deck. They need the oracle and no
  PDK; without the oracle they print why and pass.
- **Expressions** (`tests/expr_probes.rs`, without the PDKs): the
  expression probe decks of `capsaicin-netlist`, each read as a library
  and every parameter compared with the value ngspice printed for the
  deck: 182 values from eight decks, among them the inputs the two
  evaluators disagreed on before they became one (`1a`, `1mil`, `1µ`).
  `atan2` and `hypot` are the other two: ngspice's `.param` has no value
  for them, so both crates' values are held to the mathematical one and
  the oracle's refusal is on record.
- **Series resistances** (`tests/mini_library.rs`,
  `series_resistances_of_the_wrappers_are_resolved`): the hand-written
  library in the `aF` shape, without the PDKs: a resistor on each
  terminal written after the call it wraps, two resistors in series
  through a nested wrapper, a call whose nodes are not in the order of
  the MOSFET's terminals, the paths that are not one chain of plain
  resistors, and the DSS shape. The fifteen sky130 `aF` cells are held to
  the oracle end to end by the BSIM4 comparison
  ([`bsim4.md`](bsim4.md#other-pinned-sky130-devices-ngspice-47-2026-12-17)):
  their intrinsic quantities agree within `1.5e-6` below 125 °C, which
  they do only on the resistances the oracle applies.
- **Several MOSFETs below an instance** (`tests/mini_library.rs`,
  `every_mosfet_below_an_instance_is_resolved_in_order`): two calls of a
  wrapper side by side, and a cell in the shape of the sky130 per-cell
  files, its first call written drain at the source port and its ports in
  another order than the MOSFET's terminals: one resolution per MOSFET, in
  order, each named by its own call and wired to its own ports, and
  `resolve` the first of them. Additional fixtures check that a later bin
  error leaves the first lookup intact, a nested pair's shared resistor
  gives `None`, literal MOSFETs and independent resistor paths reach
  shared external ports, and sibling calls have separate wrapper lists.
  The 57 cells are held to the oracle end to end by the BSIM4 comparison
  ([`bsim4.md`](bsim4.md#other-pinned-sky130-devices-ngspice-47-2026-12-17)).

Three things `showmod` reports differently from the card, none a
disagreement: `tnom` is printed in Kelvin where the card has Celsius
(the test converts); `level`, `lintnoi` and `ngcon` are not printed.
`tests/mini_library.rs` covers the reader itself on a hand-written
library in both PDKs' shapes, and runs without the PDKs.

## Time to read a library

Measured on 2026-12-16 with `tests/timing.rs`, by the rules in
[`docs/benchmarks.md`](benchmarks.md):

- **What is read**: the `tt` section of sky130's `sky130.lib.spice`
  (170 files, 3,511 statements, 1,019 `.model` cards, 188 subcircuits)
  and the `typical` section of gf180mcu's `sm141064.spice` after
  `design.spice` (2 files, 1,795 statements, 40 cards, 15 subcircuits),
  at the pins above. A card carries 139 to 356 parameters.
- **Hardware**: one core of an Intel Xeon Platinum 8488C (16 threads,
  61 GB), shared with other work at a load average of 5.2; clocks as the
  host sets them.
- **Threads**: 1. Nothing in the crate spawns work.
- **Versions**: the pinned ngspice 47 above, which the reader is checked
  against; rustc 1.100.0; capsaicin 0.0.0 at the commit this document
  lands in; release profile, default target-cpu.
- **Command**, from a clean checkout with the PDKs installed:

  ```sh
  PDK_ROOT=... cargo test --release -p capsaicin-modelcard --test timing -- --ignored --nocapture
  ```

- **What is timed**: the call that loads the library, in process, after
  one untimed warm-up load has brought the files into the page cache;
  and one resolution of a bin at its centre, averaged over the family's
  bins. Process start-up is outside both clocks.
- **Repetitions**: 7 runs; the median, with the minimum and maximum.

| PDK corner | files | statements | cards | load | resolve, one bin |
|---|---|---|---|---|---|
| sky130 tt | 170 | 3,511 | 1,019 | 151.0 ms (149.6 to 152.9) | 91 µs (88 to 92) |
| gf180mcu typical | 2 | 1,795 | 40 | 16.3 ms (16.0 to 16.4) | 57 µs (56 to 57) |

A resolution was 81 µs (sky130) and 54 µs (gf180mcu) in the measurement
of 2026-12-15, before the library's expressions moved from this crate's
own evaluator to the shared one. That evaluator holds every identifier of
an expression to be defined, in the untaken branch of a `?:` too, as
ngspice does, and looks each one up.

There is no reference time beside them. ngspice does more than read a
library when it loads one, and a time that covers different work is not
a comparison.

## Notes for what comes next

- **BSIM3v3 cards.** Six of sky130's cards are level 49, the `special_*`
  latch and pass devices. They parse and resolve like the rest; BSIM4 is
  what the epic implements.
- **`m` on a subcircuit call.** When the subcircuit declares `m`, it is
  a parameter and the wrapper passes it on. When it does not, as with
  sky130's `nfet_01v8`, ngspice reads it as the call's multiplier: it is
  the `m` of each MOSFET written in that subcircuit. How that multiplier
  combines with a nested call's or MOSFET's own `m` depends on the mode
  (`tests/multiplier_oracle.rs`, ngspice-47). In the default mode the
  outermost explicit multiplier takes precedence, including `m=1`.
  Under `set ngbehavior=hsa` the factors multiply. For example,
  `xtop ... outer m=3` over `x0 ... leaf m=2` resolves to 3 in default
  mode and 6 under HSPICE compatibility. A nested wrapper that declares
  `m` binds the effective argument as a parameter, so expressions such
  as `w='m*1u'` use that value. `instance_params["m"]` holds the final
  nominal MOSFET multiplier. A draw contributes to `statistical` when
  it changes a resolved value.
- **A nested call without `m`** (#154). The outer call's `m` reaches a
  nested MOSFET only when the nested call's own line carries an `m`, and
  the result then also reaches its siblings, the other calls below the
  instance that go to the same subcircuit: a call without `m` takes the
  multiplier of the call above it when some call below the instance
  gives its subcircuit a multiplier, an `m` of its own on a call to that
  subcircuit, wherever below the instance that call is written. A
  sibling that calls another subcircuit takes nothing. Measured on
  ngspice-47 in both modes (`tests/multiplier_oracle.rs`):
  `xtop ... pair m=4` over two calls to `dev_n` that carry no `m`
  resolves both MOSFETs to 1; with `m=2` on one of the calls, to 4 and 4
  in the default mode and to 8 and 4 under HSPICE compatibility. A
  definition that no call below the instance reaches does not count. A
  call that takes none of the multiplier lets nothing through below it
  either: ngspice passes the multiplier in as a parameter `m`, which the
  subcircuit's expressions read, and a subcircuit that declares no
  parameter at all refuses it, `Mismatch: 0 formal but 1 actual params`,
  wherever in the wrapper the call is written and whether or not that
  subcircuit holds a MOSFET. The reader returns that error. The same
  subcircuit takes the multiplier when another call gives it one
  (`given.sp`: 3 and 3 in the default mode, 3 and 6 under HSPICE
  compatibility). One thing is
  beyond the reader, which is given a library and one instance: ngspice
  lets a call with `m` anywhere in the deck count, including one in
  another instance of the deck, so `elsewhere.sp` resolves to 4 under
  ngspice and to 1 here.
- **Wrappers with more than a MOSFET.** The gf180mcu DSS devices add
  source and drain resistors and a nested resistor subcircuit; sky130's
  20 V devices add a drift resistor and diodes. The reader resolves the
  MOSFET and lists the rest in `wrapper`.
- **Fixed geometries.** The sky130 MOS capacitors and RF devices take no
  `l` or `w`: they resolve with their own defaults to one bin of their
  family, and `mos_devices` says so by giving a wrapper that declares
  neither.
