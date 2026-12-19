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
below was taken on them, on 2026-12-15.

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
`.option scale` and after any wrapper derived them. `params` holds the
selected card's parameters evaluated, `instance_params` the MOSFET
line's parameters evaluated and scaled, `bin` the card's name, `path`
the subcircuits entered and `calls` their element names, so that
`ngspice_name("x1")` is the device `showmod` reports on.

What the reader accepts is the subset the two PDKs use: `.model`
cards with `name = value` pairs, `.subckt` definitions with defaults on
the header line or in `.param` statements of the body, element lines,
`.param`, `.include`, `.lib`/`.endl`, `.option scale`, `.endl`; other
dot-statements are counted and skipped. Continuation lines, `*`
comments and per-line `$` and `;` comments are handled. Values are
numbers with engineering suffixes or expressions in braces or quotes,
with the arithmetic, relational and logical operators, `?:`, and the
usual functions. Statistical functions take their nominal value and
`ResolvedInstance::statistical` says whether the value depended on the
draw, written where it is evaluated or reached through a parameter of
the subcircuit or of a call on the way: gf180mcu's `fets_mm` draws
`mis_vth` in the body of its wrapper and reads it on the MOSFET line.
Definitions inside a `.subckt` belong to it and are looked up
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
- **Nested multipliers** (`tests/multiplier_oracle.rs`): a deck with no
  PDK in it, `tests/fixtures/stacked.sp`, run as committed under the
  pinned oracle in the default mode and under `hsa`, and once more with
  `m = 7` on its MOSFET line: the reader's `instance_params["m"]` against
  the value `print` reports, at the same tolerance. It needs the oracle
  and no PDK; without the oracle it prints why and passes.

Three things `showmod` reports differently from the card, none a
disagreement: `tnom` is printed in Kelvin where the card has Celsius
(the test converts); `level`, `lintnoi` and `ngcon` are not printed.
`tests/mini_library.rs` covers the reader itself on a hand-written
library in both PDKs' shapes, and runs without the PDKs.

## Time to read a library

Measured on 2026-12-15 with `tests/timing.rs`, by the rules in
[`docs/benchmarks.md`](benchmarks.md):

- **What is read**: the `tt` section of sky130's `sky130.lib.spice`
  (170 files, 3,511 statements, 1,019 `.model` cards, 188 subcircuits)
  and the `typical` section of gf180mcu's `sm141064.spice` after
  `design.spice` (2 files, 1,795 statements, 40 cards, 15 subcircuits),
  at the pins above. A card carries 139 to 356 parameters.
- **Hardware**: one core of an Intel Xeon Platinum 8488C (8 cores, 16
  threads, 61 GB), shared with other work at a load average of 2.3;
  clocks as the host sets them.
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
| sky130 tt | 170 | 3,511 | 1,019 | 147.3 ms (144.8 to 155.2) | 81 µs (81 to 82) |
| gf180mcu typical | 2 | 1,795 | 40 | 16.5 ms (16.5 to 16.7) | 54 µs (54 to 55) |

There is no reference time beside them. ngspice does more than read a
library when it loads one, and a time that covers different work is not
a comparison.

## Notes for what comes next

- **BSIM3v3 cards.** Six of sky130's cards are level 49, the `special_*`
  latch and pass devices. They parse and resolve like the rest; BSIM4 is
  what the epic implements.
- **`m` on a subcircuit call.** When the subcircuit declares `m`, it is
  a parameter and the wrapper passes it on. When it does not, as with
  sky130's `nfet_01v8`, ngspice reads it as the call's multiplier and
  passes it to the elements inside. How that multiplier combines with
  a nested call's or MOSFET's own `m` depends on the mode
  (`tests/multiplier_oracle.rs`, ngspice-47). In the default mode the
  outermost explicit multiplier takes precedence, including `m=1`.
  Under `set ngbehavior=hsa` the factors multiply. For example,
  `xtop ... outer m=3` over `x0 ... leaf m=2` resolves to 3 in default
  mode and 6 under HSPICE compatibility. A nested wrapper that declares
  `m` binds the effective argument as a parameter, so expressions such
  as `w='m*1u'` use that value. `instance_params["m"]` holds the final
  nominal MOSFET multiplier. A draw contributes to `statistical` when
  it changes a resolved value.
- **Wrappers with more than a MOSFET.** The gf180mcu DSS devices add
  source and drain resistors and a nested resistor subcircuit; sky130's
  20 V devices add a drift resistor and diodes. The reader resolves the
  MOSFET and lists the rest in `wrapper`.
- **One MOSFET per resolution.** A wrapper with several paths to a
  MOSFET, as a parallel pair has, resolves the first.
- **Fixed geometries.** The sky130 MOS capacitors and RF devices take no
  `l` or `w`: they resolve with their own defaults to one bin of their
  family, and `mos_devices` says so by giving a wrapper that declares
  neither.
