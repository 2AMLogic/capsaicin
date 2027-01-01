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

Where a relative reference inside the library is looked up was measured
on ngspice 47 (2026-12-16). The loader uses the same candidate order as
the [netlist parser](netlist-subset.md#includes-and-libraries). It starts
with the working directory, then tries the directories in the order it
first read them. The first regular file or directory ends the search.
An unreadable file reports a read error. A directory acts as an empty
`.include` and adds its parent to the search. A `.lib` reference to a
directory reports the missing section and names the directory. If no
candidate matches, the error names the path beside the file carrying the
card. The loader starts from a library entry point. A deck run from
outside its own directory gives the oracle an additional search
directory between the working directory and the library entry point.

For each entry point or referenced section, the loader resolves the
active `.include` chain before opening its `.lib file section` references.
Directories discovered through a section become available to later
section references. Definitions are applied in card order.
Filesystem lookup traverses each path as written, including parent
components and symbolic links. When a whole-file `.include` opens a
symbolic link, the link's directory joins the search. When a `.lib`
card opens a section through the same link, the target's directory
joins the search. Both forms use the resolved file path to cache parsed
cards and detect recursive reads.

The measurement, in the oracle's default mode, from a working directory
holding no copy and with the deck given by an absolute path: the deck
reads `root.spice` beside it, which reads `devices/nmos.lib`, whose card
names `more.sp`; the copy beside the deck sets `v = 3` and the copy in
`devices/` sets `v = 5`; the observables are `v(o)` of `V1 o 0 {v}` and
the threshold of a `.model` card in the file, which agreed throughout.
The entry card was `.lib root.spice tt` or `.include root.spice` and the
nested card `.lib "more.sp" inner` or `.include "more.sp"`; all four
pairs gave:

| Where `more.sp` is | Oracle |
|---|---|
| Beside the deck and the entry file only | 3 V |
| Beside `nmos.lib` only | 5 V |
| In both | 3 V |

A copy in the working directory (`v = 9`) was read before any other,
alone or beside both. Two files below the entry, with the card in
`devices/sub/b.spice` read through `nmos.lib`, the copies beside the
entry file, beside `nmos.lib` and beside `b.spice` were read in that
order; two entry points in two directories, as gf180mcu is loaded, read
the copy beside the one read first; and a copy beside the entry file
with mode 000 was an error although the one beside `nmos.lib` was
readable. With the deck in a directory of its own, the oracle read a copy
beside the deck before the one beside `nmos.lib`.

With the deck in its own working directory, an absolute include of
`lib/root.sp` set `v = 3`, included `other/seed.sp` to discover
`lib/other/`, then read `models`. With an empty `lib/models/` directory
and a regular `lib/other/models` setting `v = 5`, ngspice 47 gave 3 V for
`.include models` and reported a missing section for `.lib models tt`.
Without the directory both cards gave 5 V, with the parameter inside
`tt` for the section case. A sibling reference after
`.include sub/models` also found a file under `lib/sub/` when
`lib/sub/models/` was a directory.

In a second measurement, the deck sat in the working directory and read
the entry file by absolute path. With `a/more.sp` setting `v = 3` and
`b/more.sp` setting `v = 5`, a `.lib "a/first.lib" tt` followed by an
`.include "b/second.lib"` that reads `more.sp` gave 5 V. Changing the
first card to an `.include` of a whole file in `a/` gave 3 V. A section
reference also found its target when the target sat only in a directory
introduced by a later `.include`.
The loader searches includes in the selected section. In a separate
oracle case, an include in an inactive section also introduced a
directory that a later section could search.

With sibling `work/` and `lib/` directories, `../more.sp` read the
parent's copy (7 V) even with `work/more.sp` present (9 V). With
`lib/link` pointing into `actual/sub/`, `link/../more.sp` read
`actual/more.sp` (7 V). A reference to `missing/../more.sp` failed
when `missing/` was absent. The modelcard tests covering these lookups
are in `src/library.rs` and `tests/include_search.rs`.

An [`Instance`] goes in as a deck would write it. Parameters are given
in the library's own unit, micrometres for sky130 and metres for
gf180mcu; `scale()` says which. What comes out is in metres:
`ResolvedInstance::l` and `w` are the sizes the MOSFET sees, after
`.option scale` and after any wrapper derived them (an `N` line's
parameters are not scaled, as in ngspice). `params` holds the
selected card's parameters evaluated, `instance_params` the MOSFET
line's parameters evaluated and scaled, `bin` the card's name, `path`
the subcircuits entered and `calls` their element names, so that
`ngspice_name("x1")` is the device `showmod` reports on:
`m.x1.xcore.mdev_n` through a wrapper. A call into a subcircuit defined
inside the one it is written in is written `m.<call>`, as ngspice names
it: `dev_n_scoped` of the mini fixtures defines `leaf` and calls it as
`xcore`, and its MOSFET is `m.x1.m.xcore.m0`. `local_calls` says which
calls take that letter: one that enters a subcircuit defined directly
inside the one it is written in, unless a later call enters a subcircuit
defined in a scope that holds the first one's subcircuit two or more
levels down. A call into a subcircuit defined further out takes the
letter off the calls nested inside that scope, and a call into a
top-level subcircuit takes it off every call above it.
`model_scope`
records the depth of the call declaring the selected card, or zero for a
library-global card. The resolver evaluates bin bounds and model parameters
with the bindings at that depth. A global model therefore reads the
library globals even when a wrapper defines a parameter of the same name.
The MOSFET line reads the bindings at its own call depth.
`ngspice_model_name("x1")` gives its expanded model
name: the instance path of the call whose subcircuit declares the card, a
colon and the bin, as ngspice names it; the card's name alone for a
library-global card, whether reached through a wrapper or named by an `M`
line. A card declared in the wrapper `x1` calls is `x1:card.8`, one
declared in a wrapper that one calls is `x1.xinner:card.8`, and the calls
below the declaring one stay out. The spelling is held to the oracle
under *What is checked against ngspice*.

`series` says how each of the MOSFET's four terminals reaches the
instance, in the order `d`, `g`, `s`, `b` ([`SeriesResistance`]): the port
it is wired to and the resistors on the way from the port
([`SeriesResistor`]). A resistor is a number of ohms, scaled away from
27 °C by its temperature coefficients `tc1` and `tc2` ([`Resistance::Fixed`]);
or an expression that
reads the circuit temperature `temper` or the voltage `v(a, b)` between
two nodes ([`Resistance::Expression`]), which keeps the parameters the
resolver bound for it and the nodes it reads. A node named by digits
alone is a name, as the ports of gf180mcu's resistor subcircuits are.
Both forms divide the resistance by the effective element multiplier. A
call's implicit `m` applies to resistors in its subcircuit. If a resistor
also has an explicit `m`, ngspice's default mode uses the call's value for
a fixed resistor
and the line's value for a behavioural resistor. A resistance expression
that reads `time` or `hertz` uses the behavioural multiplier even at the
DC operating point, where both variables are zero. In HSPICE compatibility
mode the factors multiply. A subcircuit that declares `m` binds it as an
ordinary parameter (`tests/multiplier_oracle.rs`).

A parameter in the resistance expression is the number it
was bound to, or, when the expression it is defined by follows `temper` in
its own text or through a parameter it reads, that expression over its own
parameters ([`Binding::Temperature`]), so that the caller evaluates it at
the temperature it asks for. Everything else is evaluated where the
resolver evaluates every expression, with `temper` at 27 °C.
[`SeriesResistance::ohms_at`] gives the sum at a temperature and at
potentials given for the ports; a path that reads no node never asks for
them ([`SeriesResistance::reads_port_voltages`] says which do). The
resistor next to the MOSFET may read the voltage at the MOSFET's terminal,
which [`SeriesResistance::ohms_at`] asks `port` for under
[`SeriesResistance::TERMINAL`] ([`SeriesResistance::reads_terminal`] says
which do): its potential is known once the MOSFET's biases are solved, so
the caller iterates. Capacitors carry no DC current. A diode at an internal
node breaks the independent path. A caller that has measured negligible
current through a particular diode can pass its defining subcircuit and
element name to `Library::resolve_each_with_open_diodes`. If different
scopes define subcircuits with that name, the resolver returns an error
before following any terminal path. A terminal is `None` when the wrappers
connect it otherwise: a shared series resistor, a branch at an internal
node, ground (`0` or ngspice's default alias `gnd`), a node declared with
`.global` in the loaded library, a resistor with a model, or a call that
is no series link. A call to a subcircuit that is a series link is one
step on the way: one resistor between two of its ports, and nothing beside
it but diodes and capacitors, each on a port away from the MOSFET's side,
which is the shape of the blocks of gf180mcu's `_dss` FETs, `nplus_u_m1`,
`pplus_u_m1`, `nplus_u_m2` and `pplus_u_m2`. The call's line carries no
multiplier. Its arguments and local defaults shadow the enclosing call's
parameters. A free parameter in the link reads the nearest enclosing
binding, then falls back to the library globals. The multiplier of the
call above follows the rules of any call without `m`
(a declared `m` takes it as a parameter, a callee some call gives a
multiplier keeps it on the resistor, any other takes it as a parameter
that multiplies nothing). Ports of the callee wired to the MOSFET's node,
a resistor end on a global node, and a diode on the far node when the
way goes on through another resistor leave the path `None`; a diode on
the far node that is the wrapper's port marks the port shared. Opening
a diode by its defining subcircuit and element name removes its branch
from these checks inside the link as well. The resistor's `v(a, b)` is
answered at the call's nodes, the MOSFET's terminal among them. A
resistor expression can read a local port or, for
the resistor next to the MOSFET, its terminal. Reading ground or a global
node leaves the path `None`, even if the node name also appears in the
subcircuit's port list. An `M`
line has no wrapper, and all four are `None`. sky130's fifteen `aF` RF cells
put a gate, a drain and a source resistor around a standard wrapper;
gf180mcu's 10 V asymmetric pair has a drift resistor with temperature
coefficients and a resistor that reads the drain-to-source voltage and
`temper`; sky130's 20 V n-channel devices a drift resistor that reads
the ports, the temperature through its parameters and the voltage at the
MOSFET's drain; and gf180mcu's `_dss` FETs a resistor subcircuit on the
drain and on the source;
[`bsim4.md`](bsim4.md#other-pinned-sky130-devices-ngspice-47-2026-12-17),
[`bsim4.md`](bsim4.md#the-pinned-gf180mcu-10-v-asymmetric-pair-ngspice-47-2026-12-19),
[`bsim4.md`](bsim4.md#the-pinned-sky130-20-v-devices-ngspice-47-2026-12-19)
and
[`bsim4.md`](bsim4.md#the-pinned-gf180mcu-5-v-wrappers-and-the-_dss-fets-ngspice-47-2026-12-21)
hold them to the oracle through this field.

`Library::resolve_diodes` lists the `D` elements a subcircuit writes itself,
each with its two nodes (a port, ground or an internal node), its line's
parameters and its card's, for a caller that puts them in a circuit. Values
are as written: `.option scale` is not applied.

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
model)`, `.param`, `.global`, `.include`, `.lib`/`.endl`, `.option scale`, `.endl`;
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
series resistor may read (`series`, above). `temper` is the circuit
temperature, 27 °C where the resolver evaluates and the temperature asked
of [`SeriesResistance::ohms_at`] for a series resistor: a parameter of
that name, in the subcircuit, at the root, a default on the header or an
argument of the call, does not replace it, as in ngspice. The other
built-ins, `pi`, `e`, `time` and `hertz`, a parameter of the scope does
replace (and is waited for when read above its declaration), as ngspice
reads a `.param` of that name on a MOSFET line
(`tests/temper_oracle.rs`). Statistical functions take their nominal value and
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

## PSP wrappers

IHP SG13G2's MOSFETs are subcircuits around an `N` element on a `psp103va`
card, chosen by `.if` blocks. The reader evaluates `.if`, `.elseif` and
`.else` inside a subcircuit for each instance. A `.param`, `.model` or
`.subckt` inside such a block loads, and resolving that subcircuit is an
error. An `.if` outside every subcircuit is not evaluated and leaves a
warning.

A condition is read as ngspice reads it when it expands the deck: its names
are parameters and nothing else. A parameter named `temper` is read like any
other, and `temper`, `pi`, `e`, `time` or `hertz` with no parameter of that
name is an error. In a value, `temper` stays the circuit temperature.

An `N` line whose model nothing defines is an error. On a PSP card, a line
may leave `w` or `l` to the card, and the card to PSP's default of 10 µm,
when the family has one card; a card without `type` is n-channel. A
parameter on the line that is not one of PSP's instance parameters
([`PSP103_INSTANCE_PARAMETERS`]) is an error, as in ngspice.

`Library::resolve_psp` returns the card and the `N` line's effective
values, the polarity, the port each terminal is wired to, the multiplier
and the instance parameters that no evaluated condition, nor the line taken
or its card, reads. `.option scale` does not scale the `N` line's
parameters: ngspice applies it to its own MOSFETs, not to a compiled
model's.
`PspDevice::arguments` pairs the values with the parameter names a compiled
model declares, and lists those it does not declare;
`PspDevice::complete_arguments` makes such a parameter an error. The clamp
(`nmoscl_2`, `nmoscl_4`) and MOS capacitor (`sg13_moscap_n`,
`sg13_moscap_p`) wrappers bind the same way, their terminals wired to two
ports. `rfmode=1`
selects a card of the non-quasi-static model, `pspnqs103va`, which binds to
the block of `PSPNQS103VA` rather than `PSP103VA`: the caller reads the
card's kind from `resolved.kind`. The four MOSFET wrappers and both clamps
are checked that way
([non-quasi-static wrappers](../tools/oracle/README.md#sg13g2-non-quasi-static-psp-wrappers));
the MOS capacitor wrappers have no `rfmode`. What is checked
against ngspice is in
[the oracle's README](../tools/oracle/README.md#sg13g2-mosfet-wrappers)
and, for wider cases,
[its library devices section](../tools/oracle/README.md#sg13g2-psp-library-devices-and-inverter).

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
`.spiceinit` changes a result; the comparison here identifies its oracle
the way `capsaicin-device-oracle` does, so a path naming the script gives
the verified binary it provides, and runs that binary the way the PDK's
own decks are run, in a directory holding the PDK's settings:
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
  deck: 184 values from nine decks, among them the inputs the two
  evaluators disagreed on before they became one (`1a`, `1mil`, `1µ`).
  `atan2` and `hypot` are the other two: ngspice's `.param` has no value
  for them, so both crates' values are held to the mathematical one and
  the oracle's refusal is on record.
- **The circuit temperature** (`tests/temper_oracle.rs`): decks with no
  PDK under `tests/fixtures/`, run as committed under the pinned oracle.
  ngspice-47 reads `temper` as the circuit temperature, whatever
  parameter bears that name. With `w = {temper*1u}` on the MOSFET, a
  `.param temper = 7` in its subcircuit (`temper_local.sp`, the deck of
  #411), one at the root (`temper_global.sp`), a default `temper = 7`
  on the header and a default of 5 that its call overrides with 7
  (`temper_header.sp`) each print `2.700000e-05`, and under
  `.temp 125`, `1.250000e-04`: the reader, which resolves at 27 °C,
  gives the same width. `temper` alone: with a local `.param` named
  `pi`, `e`, `time` or `hertz` set to 7, `w = {name*1u}` prints
  `7.000000e-06` for each (`builtin_names.sp`), and the reader lets the
  parameter replace the built-in too. `temper_resistor.sp` measures a
  series resistor whose expression reads `temper` under a local
  parameter of that name, from the drop it leaves at the current it
  carries: 10 Ω, and 10.98 Ω under `.temp 125`, which are what
  [`SeriesResistance::ohms_at`] gives at those two temperatures. A call
  that passes `temper = 7` to a subcircuit that declares none is
  refused, `Mismatch: 0 formal but 1 actual params`; the message is
  not held to the oracle. They need the oracle and no PDK; without the
  oracle they print why and pass.
- **Expanded model names** (`tests/mini_library.rs`,
  `expanded_model_names_are_what_ngspice_resolves`): the spelling
  `ngspice_model_name` gives, not only that two devices differ. ngspice-47
  resolves `@<model>[vth0]` only through the expanded name of a MOSFET's
  selected bin, its sibling bin included in the refusal, so on decks of
  the mini fixtures every name the reader gives must resolve to its
  card's `vth0` and every misspelling must be refused. Measured on
  2026-12-21 with `ngspice -b -o deck.out deck.spice`: a card declared in
  the wrapper called, `@x1:dev_n__model.0[vth0] = 3.200000e-01`; one
  declared a call further in, `@x3.xinner:dev_n__model.1[vth0] =
  3.000000e-01`; two calls further in, `@x4.xcore.xcore:dev_n__model.0`;
  a library-global card through a wrapper and on an `M` line,
  `@dev_p.0[vth0] = -4.00000e-01`. Refused as `no such device or model
  name`: a dot for the colon (`x3.xinner.dev_n__model.1`), a call name
  short (`x3:dev_n__model.1`), no bin suffix (`x3.xinner:dev_n__model`),
  an instance path on a global card (`x1:dev_p.0`), and the call below a
  card's declaring scope (`x5.xcore:dev_n_scoped__model.0`, where
  `x5:dev_n_scoped__model.0` resolves). `showmod` cannot stand in for
  the probe: it cuts a long name to `x3.xinner:dev_n__mode`, and `listing
  e` prints each card's scope without the bin a MOSFET took.
- **Instance names** (`tests/instance_name_oracle.rs`): the spelling
  `ngspice_name` gives. `the_fixture_names_resolve_in_ngspice` resolves
  `dev_n_scoped` of the `series` section, whose MOSFET sits in a
  subcircuit it defines itself, and a wrapper over a top-level one, and
  asks the pinned ngspice-47 for the width by the reader's name.
  Measured on 2026-12-21: `@m.x1.m.xcore.m0[w] = 1.000000e-06`, where
  `m.x1.xcore.m0` is refused, and `@m.x2.xinner.mdev_n[w]` the same
  through `dev_n_wide`. `nested_calls_are_named_as_ngspice_names_them`
  holds the nesting itself to `listing expand` on decks of `level = 1`
  models, on 21 nestings of up to six calls: a chain of local
  subcircuits is `m.x1.m.xb.m.xc.m.xd.m0`; a call into a sibling of the
  local subcircuit `m.x1.m.xb.xc.xd.m0`, the first call alone; two local
  calls and then a sibling call `m.x1.m.xm.m.xc.xb.m0`; a local call, a
  sibling call and a local one `m.x1.m.xb.xc.m.xd.m0`; a global
  subcircuit below a local one `m.x1.xb.xg.m0`, no letter anywhere; a
  local subcircuit of a global one `m.x1.xg.m.xb.m0`; a call two levels
  out `m.x1.m.xm.xc.xb.m0`. `wrapped_names_resolve_in_ngspice` wraps the
  nesting with a call two levels out and the chain of sibling calls in a
  subcircuit of their own, `m.x1.m.xa.m.xm.xc.xb.m0` and
  `m.x1.m.xa.m.xb.xc.xd.m0`, and asks ngspice for the width by those
  names. The rule was fitted on 1,977 decks of up to seven calls, each
  run twice, which gave the same names both times. Eleven of the 21
  nestings were at first kept from the oracle, on a report that the
  listing changed from one run of a deck to the next. The sweep and the
  report are both of 2026-12-21: the report came from the reading of the
  rule that preceded the sweep, and it did not reproduce. Re-measured
  the same day on the same ngspice-47, each of the 21 decks 1,398 times,
  630 as the test runs it and 768 with the deck's path, environment and
  comment line lengthened, with and without `-n` and a `.spiceinit`, and
  again with address-space randomisation off, every run gave the one
  spelling, the reader's. They need the oracle and no PDK; without the
  oracle they print why and pass.
- **Series resistances** (`tests/mini_library.rs`,
  `series_resistances_of_the_wrappers_are_resolved`): the hand-written
  library in the `aF` shape, without the PDKs: a resistor on each
  terminal written after the call it wraps, two resistors in series
  through a nested wrapper, a call whose nodes are not in the order of
  the MOSFET's terminals, the paths that are not one chain of plain
  resistors, and the DSS shape.
  `a_resistor_in_a_called_subcircuit_is_followed` holds the `_dss` shape:
  the resistor in its own subcircuit, its ports named by digits, its
  value at two temperatures, the multiplier that does not reach it, a
  block of no length, the same behind a cell, and the two shapes refused,
  a diode on the MOSFET's side and a call with a multiplier. The fifteen
  sky130 `aF` cells are held to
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
- **Wrappers with more than a MOSFET.** The gf180mcu DSS devices put a
  nested resistor subcircuit on the source and the drain, each followed
  as a series link (`series`, above); sky130's
  20 V devices add a drift resistor, which the reader follows, and diodes.
  The reader resolves the MOSFET and lists the calls and the rest in
  `wrapper`. A port that reaches the MOSFET through none of
  them, as the fifth port `sub` of sky130's isolated 20 V devices reaches
  a diode alone, is wired to nothing.
- **Fixed geometries.** The sky130 MOS capacitors and RF devices take no
  `l` or `w`: they resolve with their own defaults to one bin of their
  family, and `mos_devices` says so by giving a wrapper that declares
  neither.
