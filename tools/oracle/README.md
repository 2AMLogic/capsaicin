# The ngspice oracle

`tools/oracle/ngspice` provides the ngspice that everything in this
repository is checked against: one release, built one way, on every machine
and in CI. ngspice is the reference simulator ([README](../../README.md#correctness));
a system `ngspice` of unknown version is not the oracle.

## Use

```sh
tools/oracle/ngspice --version      # build if needed; report what was resolved
tools/oracle/ngspice --path         # path of the verified binary
tools/oracle/ngspice -b deck.sp     # run the verified binary with these arguments
```

`--version` builds the oracle on first use (a few minutes; progress goes to
stderr) and then prints:

```
ngspice <version>
pin https://github.com/2AMLogic/pdks/blob/<commit>/tools/versions.lock
source <url> sha256=<checksum>
configure <configure options>
binary <path>
```

The first line is the version; the rest is where it came from and how it was
built. Any other arguments run the binary. The wrapper adds `-n` unless the
arguments already carry it, so no `.spiceinit` beside a deck or in a home
directory changes a result; a deck that needs start-up settings carries them
itself. `--path` gives tools that need the raw binary the verified one.

`capsaicin-bench` and `capsaicin-profile corpus` take a script for this
wrapper when its `--version` names a release and the binary providing it, and
refuse it when that binary's banner reports another release. Both read the
answer in one place, `capsaicin_profile::oracle::identify`, which builds on
`capsaicin_device_oracle::identify`. The single-deck
form of `capsaicin-profile` probes the path it is given directly and does not
check a wrapper's release.

`capsaicin-device-oracle` recognizes the wrapper in the same place,
`capsaicin_device_oracle::identify::recognize` (the profiler re-exports it),
and runs the binary itself: the
wrapper's `-n` would silence the `.spiceinit` its sky130 runs write beside
the deck. Its tables record the binary's `--version` banner, where the two
tools above read `--version-full`.

## The pin

[`ngspice.lock`](ngspice.lock) selects the ngspice release for every build.
It does not name the release. It names a commit of the
[`2AMLogic/pdks`](https://github.com/2AMLogic/pdks) repository, whose
`tools/versions.lock` at that commit holds `NGSPICE_VERSION`, `NGSPICE_URL`
and `NGSPICE_SHA256`. The pdks bootstrap builds its ngspice from that same
lock, so capsaicin and pdks always share one oracle, and the release number,
URL and checksum are written in one place for both. The configure options
are in `ngspice.lock`: the ones pdks builds with.

CI installs the PDK model files from that commit too (see [CI](#ci)), so the
pin is also the one file a change of the PDKs touches.

`PDKS_REF` must be a full commit SHA; the script refuses a branch or tag
name, which would move. To move to another ngspice, point `PDKS_REF` at a
pdks commit whose lock carries it; to newer PDK model files, at the pdks
commit that pins them. That commit exists once pdks has moved, so capsaicin
follows pdks' release of ngspice.

## What the script enforces

- The source tarball's SHA-256 must equal the pin's, or nothing is installed.
- On every invocation the binary's own `-v` banner must report the pinned
  version, or the script exits non-zero. A replaced binary, a home directory
  that holds another build, or a release whose banner differs from its lock
  entry are all refused.
- The install carries a stamp of version, checksum, configure options and
  the script's recipe number; an install whose stamp differs from the pin is
  rebuilt, and one the script did not build is refused rather than replaced.

## Where it builds

`CAPSAICIN_ORACLE_HOME` (default `~/.cache/capsaicin/oracle`, or under
`$XDG_CACHE_HOME` when that is set):

| Path | Holds |
|---|---|
| `locks/pdks-<commit>.lock` | the pdks lock, cached per commit: after the first build nothing is fetched |
| `distfiles/` | the verified source tarball |
| `ngspice-<version>/` | the install, with its `.oracle-stamp` |
| `tmp/` | the build tree; removed on success, kept with its logs on failure |

`CAPSAICIN_ORACLE_JOBS` sets the parallel make jobs (default: every CPU).
Concurrent callers build once: the first holds `.lock`, the others wait and
then use its install. A lock whose holder is gone is removed.

Building needs a C toolchain with `make`, `bison` and `flex`, `curl`, and
`sha256sum` or `shasum`: on Debian/Ubuntu
`sudo apt-get install build-essential bison flex curl`, on macOS
`xcode-select --install`.

## CI

[`.github/workflows/oracle.yml`](../../.github/workflows/oracle.yml) runs on
pull requests and on `main`, on Linux x86-64 and arm64. It restores
`~/.cache/capsaicin/oracle` with `actions/cache`, keyed on `ngspice.lock`,
the script and `install-lock.sh`, the install lock it shares with
`tools/oracle/osdi`, so a change to any of them builds once; then it runs
`tools/oracle/ngspice --version` and the tests.

The workflow's second job runs the PSP and BSIM-CMG decks
([below](#psp-and-bsim-cmg)). It waits for the first, restores the build the
first has saved, provides the models with `tools/oracle/osdi --version` and
runs `tools/oracle/test-osdi.sh` and `tools/oracle/psp-matrix` on x86-64 only
because the pinned model compiler publishes no Linux arm64 binary. The job
installs the models on every run because they take under a minute to compile.
Then it installs the toolchain and runs `tools/oracle/psp-device --check`
([below](#the-psp-block)), once the oracle has confirmed the expected file
the block is held to. The same job runs the [BSIM-CMG comparison](#the-bsim-cmg-block),
`tools/oracle/mom-device --check`, `tools/oracle/sg13-passives`,
[`tools/oracle/sg13-wrappers`](#sg13g2-passive-wrappers),
[`tools/oracle/sg13-mos`](#sg13g2-mosfet-wrappers) and
[`tools/oracle/sg13-psp`](#sg13g2-psp-library-devices-and-inverter).
`capsaicin/tests/ci_workflow.rs` holds
the job to the order of those steps and to the cache it shares.

[`.github/workflows/netlist.yml`](../../.github/workflows/netlist.yml) and
[`.github/workflows/corpus.yml`](../../.github/workflows/corpus.yml) restore
that same cache and run their simulator through the wrapper, for the netlist
probe values and the deck corpus. No workflow installs ngspice from a package
or hands a job an ngspice that is not the wrapper;
`capsaicin/tests/ci_workflow.rs` holds them to that.

[`.github/workflows/device-oracle.yml`](../../.github/workflows/device-oracle.yml)
installs the PDK model files with the pdks `bootstrap.sh` at the commit
`ngspice.lock` names, read from the lock when the job runs, and runs the
device-oracle harness against the oracle the wrapper provides. The workflow
writes no pdks commit of its own, so a bump of the lock moves its simulator
and its PDKs together. That install builds an ngspice of its own, from the
same lock and with the same configure options; the job runs only the oracle
the wrapper built.

## Tests

```sh
tools/oracle/test.sh
```

The suite checks the wrapper's contract: `--version` reports the version and
checksum written in the pdks lock at the pinned commit (read again by the
test, independently of the script) and the configure options from
`ngspice.lock`; `--path` names an executable that reports the same version;
the pin is enforced (a binary reporting another version, a source with
another checksum, a branch name as `PDKS_REF` and a foreign install
directory are each refused); the install lock serializes its callers,
recovers from a holder that is gone and is released on failure; the oracle
ignores `.spiceinit`; and only the lock file configures the pin.
Configuration reads the release from that pin. Recorded measurements can
include both in their provenance.
`capsaicin/tests/ci_workflow.rs` holds the device-oracle workflow to that
pin: it writes no commit of its own and reads the pdks commit from
`ngspice.lock`. It also checks that the workflow's `device-oracle/**` path
filter covers the shared identification in `device-oracle/src/identify.rs`.

The smoke deck, [`decks/rc-lowpass.sp`](decks/rc-lowpass.sp), is a 1 V step
into an RC low-pass with R = 1 kΩ and C = 1 µF, so τ = 1 ms, plus a resistive
divider that fixes the operating point. The suite runs it through the oracle
and checks ngspice's output against the closed form: V(out) at t = τ against
1 − e⁻¹ and at t = 4.9τ against 1 − e⁻⁴·⁹, each within 0.2 %, and the
divider's 0.75 V and −0.75 mA in the initial-transient solution. ngspice
exits 0 when a `.meas` statement fails, so the test reads the values, not
the exit status.

## PSP and BSIM-CMG

The pinned ngspice has neither PSP nor BSIM-CMG built in, and SG13G2 and
ASAP7 need both. `tools/oracle/osdi` provides them to the oracle: it
compiles the two Verilog-A models into OSDI libraries from sources pinned
the way the simulator is, and a deck loads one by path with `pre_osdi`.

```sh
tools/oracle/osdi --version        # install if needed; report what was resolved
tools/oracle/osdi --path psp103    # path of the verified PSP model
tools/oracle/osdi --path bsimcmg   # path of the verified BSIM-CMG model
tools/oracle/osdi --path cap_cmomi # likewise cap_cmomf, the MoM capacitors
tools/oracle/osdi --source         # the PSP source at its pin, fetched if needed
```

`--version` installs on first use (network, under a minute) and then
prints:

```
openvaf-r <release>
pin https://github.com/<pdks repository>/blob/<commit>/tools/versions.lock
compiler <url> sha256=<checksum>
psp <version>
psp-source <url of psp103.va at its revision>
bsimcmg <version>
bsimcmg-source <url base>
model psp103 <path>
model bsimcmg <path>
```

No release or version is written under `tools/` but the PSP version, which
is the header the source is checked against; the rest are read from the
pins, as the simulator's are. [`docs/sources.md`](../../docs/sources.md)
records the versions the expected files were taken on.

### The pins of the models

[`osdi.lock`](osdi.lock) and the pdks commit [`ngspice.lock`](ngspice.lock)
names hold them, and nothing else does.

- **The compiler and the BSIM-CMG source come from the pdks commit.** Its
  `tools/versions.lock` holds the compiler's release, URL and per-platform
  SHA-256, and the URL base of the BSIM-CMG source. `osdi.lock` names two
  more files of that commit: the per-file SHA-256 of that source, and the
  script that prepares it for the compiler. The oracle therefore compiles
  what the pdks bootstrap compiles, and a bump of `PDKS_REF` moves the
  simulator, the compiler and the BSIM-CMG source together.
- **The PSP source is pinned in `osdi.lock`**, to the revision of
  `IHP-GmbH/IHP-Open-PDK` that [`docs/pdk-models.md`](../../docs/pdk-models.md)
  records. The pdks commit names an older revision of the same PDK, which
  vendors an older PSP. `PSP_VERSION` is what the header of `psp103.va` at
  `PSP_REF` must say, and `PSP_DISCIPLINE` is the one file outside `PSP_DIR`
  that `psp103.va` includes, which the checkout holds too, for
  [`psp-device`](#the-psp-block).

### What the script enforces

- `PSP_REF` and `PDKS_REF` must be full commit SHAs.
- The compiler tarball's SHA-256 must equal the pin's, and every BSIM-CMG
  file must match the digest the pdks commit records.
- The PSP source is a sparse fetch of exactly `PSP_REF`, its `HEAD` is
  checked against it, and the header of `psp103.va` must state
  `PSP_VERSION`; `bsimcmg.va` must state the BSIM-CMG release of the pdks
  lock.
- The install carries a stamp of every input: the compiler's release and
  checksum, the PSP revision and version, the BSIM-CMG URL base and the
  digests of the two pdks files. An install whose stamp differs is rebuilt.
- On every invocation the digests of the two model files are checked
  against the ones written after the build. A model file changed after the
  build is refused, not handed out; remove `osdi/` to rebuild it.

The sources and their checks come before the compiler is downloaded, so a
pin that does not hold is refused first.

### Where it builds

Under the same `CAPSAICIN_ORACLE_HOME` as the simulator:

| Path | Holds |
|---|---|
| `openvaf-r-<release>/` | the compiler, with its `.oracle-stamp` |
| `sources/IHP-Open-PDK-<commit>/` | the PSP source at its revision, which `--source` prints the root of |
| `osdi/` | `psp103.osdi`, `bsimcmg.osdi`, the BSIM-CMG source and its prepared copy, with `.oracle-stamp` and `.oracle-sha256` |
| `psp-device.<suffix>/` | the crate one run of [`psp-device`](#the-psp-block) writes the PSP block into; removed by that run unless `--keep` |

Building needs `curl`, `git`, `tar` and a SHA-256 tool, and on Linux the
LLVM the compiler loads: the release the pin names needs
`libLLVM.so.18.1` (`libllvm18` on Debian/Ubuntu). The compiler publishes
Linux x86-64 and macOS binaries and nothing else, so on Linux arm64 the
script refuses. On macOS it re-signs the release binary ad hoc before
running it, as the pdks bootstrap does for these releases; no CI run of
this repository exercises that path.

### The decks

[`decks/psp103.sp.in`](decks/psp103.sp.in) and
[`decks/bsimcmg.sp.in`](decks/bsimcmg.sp.in) are the transistor oracle decks.
Each is a template with one placeholder, `@PSP103_OSDI@` or
`@BSIMCMG_OSDI@`, for the path `--path` prints: a deck loads a compiled
model by path, and the wrapper's `-n` keeps every `.spiceinit` out of a
run.

Each deck puts two or three n-channel devices on one model card, sweeps
the gate voltage in five points and prints each drain current, and for
BSIM-CMG the gate current, with 15 significant digits. The PSP card sets
no parameter; the BSIM-CMG card sets only the selectors every ASAP7 card
sets ([`docs/pdk-models.md`](../../docs/pdk-models.md), section 2). The
biases are in each deck's header. [`expected/`](expected/) holds what the
oracle printed for each deck: one line per sweep point, the vector, its
index and the current in amperes, with the tolerance and the floor they
are checked within.

```sh
tools/oracle/test-osdi.sh            # the four decks against their expected files
tools/oracle/test-osdi.sh --record   # validate and rewrite the expected files from the oracle
```

Each deck must produce every required vector and sample index exactly once,
with finite values. The recording command validates the sample sets before
building candidate reference files and replaces the previous files only
after the checks pass.

**Tolerance and floor.** A current is checked within `reltol` of the
expected one. A current below `floor` on both sides is not judged: the
floor is the one [`docs/models.md`](../../docs/models.md) sets for terminal
currents, and below it lies the roundoff of the model's own arithmetic,
as the gate current of the FinFET at zero gate bias is.

The tolerance is loose against what one build reproduces of itself and
tight against a change of model or compiler. The models are compiled for a
generic CPU, so every x86-64 host runs the same code; what may differ is
the host's math library. [`docs/verilog-a.md`](../../docs/verilog-a.md)
records what was measured.

The suite checks the rest of the contract as `test.sh` does for the
simulator. `--version` reports the compiler release and checksum written
in the pdks lock at the pinned commit, read again by the test straight
from upstream; the PSP version in the header of the source at `PSP_REF`,
read the same way; and the BSIM-CMG release of the pdks lock. `--path`
names the files `--version` did. The pins are enforced: a branch name as
`PSP_REF`, a PSP source of another version, a compiler of another checksum
and a models directory the script did not build are each refused. A deck
without its `pre_osdi` line has no model and fails, so the models are what
the expected files measure. A current off by ten tolerances fails the
comparison, one off by half a tolerance passes, and no compiled model is
tracked in the repository.

## The PSP block

[`psp-device`](psp-device) is where capsaicin's own compiler meets the
oracle: it generates the block of the quasi-static PSP module from the
pinned source, compiles it outside the repository and holds it to the
oracle's deck and to itself. The generated Rust is derived from the PSP
source, so it is never committed
([`docs/verilog-a.md`](../../docs/verilog-a.md), "The PSP block"); the
crate is written into a new directory of the run's own under
`CAPSAICIN_ORACLE_HOME`, which must lie outside the repository, and removed
after the run.

It also holds the block to the currents, conductances and capacitances of
the [PSP matrix](#the-psp-matrix).

```sh
tools/oracle/psp-device            # generate, compile and compare
tools/oracle/psp-device --check    # and first check the command's own contract
tools/oracle/psp-device --keep     # leave the crate in place, and print where
```

The source is the checkout `osdi --source` provides, fetched at its pin if
it is not there or if the files the compilers read differ from the pinned
Git tree; it needs no model compiler, so it runs on Linux arm64 too. The
command runs the `emit` example of
`capsaicin-verilog-a` from the root of that checkout with every path
relative to it, so the header of the block does not change with the
directory the checkout is in, and hands `rustfmt` a configuration file of
its own, so no `rustfmt.toml` above the working directory applies to the
layout. The header names the source's repository and revision and the
command that writes the file again, and carries the notice block each source
file opens with and the CMC in-code statement of the release notes, which the
code files do not hold.

The crate is built on the dev profile with debug information off,
unoptimized, whatever the environment's `CARGO_PROFILE_*_DEBUG` says: that is
the quickest of its builds and the comparison needs no other. The block also
builds optimized and with debug information, because the emitter writes its
long methods as several
([`docs/profile/psp-compile.md`](../../docs/profile/psp-compile.md) records
what each build costs).
`--check` generates the block a
second time from a copy of the source in another directory and fails on a
difference in the bytes, checks the header, and fails on a generated block
tracked in the repository.

The comparison is `capsaicin-verilog-a-devices/tests/psp_block/compare.rs`,
compiled against the crate: the fifteen currents of
[`decks/psp103.sp.in`](decks/psp103.sp.in) within the tolerance and floor of
[`expected/psp103.txt`](expected/psp103.txt), and the block held to itself,
in its charge conservation, its derivatives against finite differences and
its lanes against single instances. Each check prints the largest difference
it saw; [`docs/verilog-a.md`](../../docs/verilog-a.md) records one run.
`matrix.rs` beside it holds the block to
[`expected/psp103-matrix.txt`](expected/psp103-matrix.txt).
Nothing is timed, so the comparison makes no speed claim.

<a id="the-bsim-cmg-dc-block"></a>

## The BSIM-CMG block

From the repository root, on a platform supported by the pinned OSDI compiler,
run the comparison below. It needs Python 3.9 or newer, Cargo and the oracle
build prerequisites.

```sh
tools/oracle/bsimcmg-device --check --asap7
```

Both the default run and `--check` emit the block, build a fresh crate under
`CAPSAICIN_ORACLE_HOME` outside the checkout, then compare it with live
ngspice. The cache defaults to `~/.cache/capsaicin/oracle` under Linux and
respects `XDG_CACHE_HOME`. With `--check` a generated BSIM-CMG module in the
Git index fails the run, including a renamed copy. Add `--keep` to inspect
the generated Rust, its source notices, the verified OSDI snapshot that all
decks load, the expanded decks and the ngspice result files. An ordinary
run removes its temporary directory on exit. That run is
[`oracle_run.py`](oracle_run.py), which [`sg13-passives`](#sg13g2-resistor-and-varactor-blocks)
goes through too: it refuses a `CAPSAICIN_ORACLE_HOME` inside the
repository, from a linked worktree as well, and removes the directory
unless `--keep` is given.

Both polarities run at 27 °C and 77 °C. Each point checks four DC currents,
the 4 × 4 external admittance at DC and four positive frequencies, and the
6 × 6 charge derivatives at fixed node voltages. A switching deck checks
gate voltage, drain voltage and gate current in time. See the
[DC setup and source pins](../../docs/verilog-a.md#the-bsim-cmg-dc-block)
and [charge, AC and switching measurements](../../docs/verilog-a.md#bsim-cmg-charge-ac-and-switching).

### ASAP7 r1p7 model cards

With `--asap7` the same command verifies the original and adapted TT, FF and
SS files, binds all 24 cards and compares both TT RVT devices with ngspice
at driven and zero drain-source bias, including the all-grounded point.
It then compares all 24 card and corner pairs over 864 declared cases: DC
currents and conductances, admittances and charges, with
[`decks/asap7-ports.sp.in`](decks/asap7-ports.sp.in) and the grid in
[`asap7.py`](asap7.py). It also compares an inverter of the two TT RVT cards,
[`decks/asap7-inverter.sp.in`](decks/asap7-inverter.sp.in), over its DC
transfer curve and a rising and a falling transient edge
([settings, tolerances and limits](../../docs/verilog-a.md#the-complementary-inverter)).
The x86-64 oracle CI job adds `--keep` and passes
the retained directory to `python3 tools/oracle/test_asap7_grid.py` to check
the expanded decks, raw measurements and comparison failure cases.
The model guide records the grid, pins, instance geometry, tolerances and
measured differences. [ASAP7 r1p7 model cards](../../docs/verilog-a.md#asap7-r1p7-model-cards)

## The MoM capacitor blocks

`tools/oracle/osdi` also compiles `cap_cmomi` and `cap_cmomf`, the two SG13G2
MoM capacitors, from the same PDK revision as PSP (`CMOMI_DIR` and
`CMOMF_DIR` of [`osdi.lock`](osdi.lock)); `--path cap_cmomi` and
`--path cap_cmomf` print the models. [`mom-device`](mom-device) generates their
blocks with capsaicin's own compiler and holds them to the oracle, as
`psp-device` does for PSP:

```sh
tools/oracle/mom-device            # generate, compile and compare
tools/oracle/mom-device --check    # and first check the command's own contract
tools/oracle/mom-device --keep     # leave the crate in place, and print where
```

[`decks/cap_cmomi.sp.in`](decks/cap_cmomi.sp.in) and
[`decks/cap_cmomf.sp.in`](decks/cap_cmomf.sp.in) run DC, six AC frequencies
and a transient ramp; `test-osdi.sh` holds the oracle to their expected files
within `reltol` 1e-9 and a floor of 1e-16, with 61 transient samples per
vector. The tolerances the blocks are held within, and what was measured, are in
[`docs/verilog-a.md`](../../docs/verilog-a.md), "The MoM capacitor blocks".
[`include/constants.vams`](include/constants.vams) is this repository's own
stand-in for the standard header the PDK does not ship.

## SG13G2 resistor and varactor blocks

Run `tools/oracle/sg13-passives` from the repository root on a platform
supported by the pinned compiler. It needs Python 3.10 or newer, Git,
Cargo and rustfmt. It fetches the IHP revision from `osdi.lock`, gets
the compiler from `osdi --compiler` and the simulator from
`ngspice --path`. It compares live results with
[the reference table](expected/sg13-passives.tsv). The run is
[`oracle_run.py`](oracle_run.py)'s, as [`bsimcmg-device`'s](#the-bsim-cmg-block);
`sg13-wrappers` and `sg13-hbt` call this command's `run` the same way.

- `--keep` prints the directory under `CAPSAICIN_ORACLE_HOME` containing
  both compiled OSDI models, the generated Rust crate, expanded numeric
  cards and evaluated decks.
- `--pdk PATH` reads an existing IHP checkout. Its HEAD must match the
  pinned commit. Each input file, including the headers and card files,
  must match its Git blob before either compiler runs. Only verified
  files enter the compilation directory.
- `--record` refreshes the reference table after the block comparison
  and the perturbation check pass.

The x86-64 `models` job runs the default command. The resistor decks
check current, differential conductance and temperature rise. The MOSVAR
decks check DC source currents, complex admittance, capacitance and a
Gear-2 voltage ramp in each direction. Both blocks also undergo a bitwise comparison of a
mixed multi-instance evaluation with its singleton evaluations.

The same command resolves the complete `sg13_hv_svaricap` at two geometries
and checks its wiring, effective parameters and well resistance against
ngspice. It compares DC leakage, complex gate admittance, and the loaded
gate voltage and current during a ramp. With `--keep`, each `probe_*`
directory contains both expansions and the measured resistance.
[Wrapper decks, tolerances and omission checks](../../docs/verilog-a.md#the-complete-sg13g2-varactor).

| Measurement on 2026-12-29 | Host | Simulation threads | ngspice | openvaf-r |
|---|---|---:|---:|---|
| `tools/oracle/sg13-passives` | Intel Core Ultra 7 155H, Linux x86-64 | 1 | 47 | v24.0.2mob |

The maximum resistor conductance error was 5.56e-17 S (allowance 1e-14 S
plus 1e-9 relative). The maximum MOSVAR ramp error was 1.64e-10 A
(1e-12 A plus 5e-4 relative). The full results table includes the AC
components and capacitance. [Measured errors and tolerances](../../docs/verilog-a.md#r3_cmc-and-mosvar).

## SG13G2 passive wrappers

Run `tools/oracle/sg13-wrappers` from the repository root, with the same
requirements as `sg13-passives`; `--keep` and `--pdk PATH` are as above.
It resolves the public `rsil`, `rhigh`, `rppd`, `cap_cmomi` and
`cap_cmomf` wrappers from the pinned PDK files with `capsaicin-modelcard`,
and compares the bindings, DC, AC and a loaded ramp with live ngspice
running the same `X` lines. There is no committed table of values.
[Coverage and tolerances](../../docs/verilog-a.md#sg13g2-passive-wrappers).

## SG13G2 MOSFET wrappers

Run `tools/oracle/sg13-mos` from the repository root, with the same
requirements as `sg13-passives`, whose source pinning it reuses. It starts
from the unmodified `mos_tt` sections of `cornerMOSlv.lib` and
`cornerMOShv.lib` at `PSP_REF`, binds `sg13_lv_nmos`, `sg13_lv_pmos`,
`sg13_hv_nmos` and `sg13_hv_pmos` through `capsaicin-modelcard`
(`Library::resolve_psp`) to the PSP block generated from the same revision,
and compares each with live ngspice running the PSP model `osdi` compiles.
`--pdk PATH` is as above.

One geometry and one bias per wrapper, at 27 °C and `rfmode=0` (voltages in
volts, drain, gate, source, bulk):

| Wrapper | Instance | Bias | `mult` |
|---|---|---|---:|
| `sg13_lv_nmos` | `w=1u l=0.13u ng=3 m=3` | 1.2, 0.9, 0.1, -0.2 | 3 |
| `sg13_lv_pmos` | `w=2u l=0.13u ng=2` | 0.1, 0.2, 1.3, 1.5 | 1 |
| `sg13_hv_nmos` | `w=2u l=0.45u` | 3.0, 1.8, 0.2, -0.3 | 1 |
| `sg13_hv_pmos` | `w=2u l=0.4u m=2` | 0.3, 1.0, 3.0, 3.3 | 2 |

The `sg13_lv_nmos` case runs a second time with its `mos_tt` section under
`.option scale=0.5`, which ngspice does not apply to a compiled model's
dimensions. A run without all four wrappers fails.

A wrapper of the script's own, with no formal `m`, checks `$mfactor` and the
currents with a multiplier on the call, on the `N` line, and on both: ngspice
takes only the line's (`m` or `_mfactor`, the one written last). The values
the generated device holds are what is compared with the queries, and the run
withholds one argument, `CFRW` of `sg13_lv_nmos`, to see that fail.

More wrappers of the script's own are held to ngspice: an `.if` on a
`temper` parameter, a W left to the card, and W, L and `type` left to PSP
must give the same dimensions and currents; an `.if` on `temper` without
such a parameter, `type` or `vfbo` on the `N` line, and a second `N` line on
a missing model must be refused by both. capsaicin's list of PSP's instance
parameters is compared with the model's `devhelp`.

Compared, and the tolerances:

- the selected model's expanded name, its type, its `type` (polarity) and
  the nodes of the four terminals, exactly;
- the names of the card's and the `N` line's parameters, exactly (the card's
  also against a reading of the parameter file that does not use
  capsaicin), and each effective value by `print` query, within a relative
  1e-12. `level = 103.6` is an integer parameter of the model, which ngspice
  reports rounded;
- the multiplier: the wrappers declare `m` and pass it on as PSP's `mult`,
  so `$mfactor` is 1 on both sides;
- the four DC currents into the terminals, within 1e-15 A plus a relative
  1e-9.

A card or line parameter the model does not declare, and an instance
parameter the exercised branch does not read, each fail the run. So do a
missing value, a current moved by 100 tolerances passing the comparison, and
a `.lib mos_nope` section or `rfmode=1` that is not refused with its
diagnostic. There is no committed table: each run compares with a live
ngspice. Wider geometry, bias and temperature coverage, and circuits, are
not part of this check ([`sg13-psp`](#sg13g2-psp-library-devices-and-inverter)
covers them). The x86-64 `models` job runs it.

## SG13G2 PSP library devices and inverter

```sh
tools/oracle/sg13-psp            # or --pdk PATH, a checkout at PSP_REF
```

It binds every quasi-static PSP wrapper of SG13G2 from the unmodified PDK
libraries through `capsaicin-modelcard` to the PSP block capsaicin's compiler
generates, and compares it, and an inverter of two of them, with live ngspice.
The requirements are those of `sg13-mos`. The x86-64 `models` job runs it.

**Revisions.** The wrappers, the cards and the PSP 103.8.2 source both
simulators compile are all read at `PSP_REF` of `osdi.lock`
(`e73adb4045731ddec21634146d536380057f6a26`). The corpus manifest pins a
later revision of the PDK, `5cccb161`, which vendors PSP 103.6; this check
reads nothing from it.

**Case table.** It is `WRAPPERS` and `RUNS` in [`sg13-psp`](sg13-psp): each
run of a wrapper is solved at all the wrapper's biases. Lengths and widths
are in µm, temperatures in °C.

| Wrapper | Runs: corner, temperature, inputs (defaults where none) |
|---|---|
| `sg13_lv_nmos`, `sg13_lv_pmos` | tt 27, W/L 1/0.13 (p: 2/0.13); tt 125, 4/0.5 `ng=2 m=3`; ss -40, as the first; ff 85, 4/0.5 `ng=3`; sf 27 and fs 27, as the first |
| `sg13_hv_nmos`, `sg13_hv_pmos` | the same corners and temperatures, W/L 2/0.45 (p: 2/0.4) and 6/1 |
| `nmoscl_2` | tt 27; tt 125 `m=2`; ss -40, `w=84u l=0.5u ng=2` |
| `nmoscl_4` | tt 27; ff 125 `m=3` |
| `sg13_moscap_n`, `sg13_moscap_p` | `moscap_tt` 27; 125, 4/2 `m=3`; -40, 2/0.5 |

| Wrappers | Biases in volts, in the order of the wrapper's ports |
|---|---|
| `sg13_lv_nmos` (d g s b) | (1.2, 0, 0, 0), (0.05, 1.2, 0, 0), (1.2, 1.2, 0, 0), (0.8, 0.7, 0.1, -0.2) |
| `sg13_lv_pmos` | (0, 1.2, 1.2, 1.2), (1.15, 0, 1.2, 1.2), (0, 0, 1.2, 1.2), (0.4, 0.5, 1.1, 1.4) |
| `sg13_hv_nmos` | (3.3, 0, 0, 0), (0.05, 3.3, 0, 0), (3.3, 3.3, 0, 0), (2.0, 1.8, 0.2, -0.3) |
| `sg13_hv_pmos` | (0, 3.3, 3.3, 3.3), (3.25, 0, 3.3, 3.3), (0, 0, 3.3, 3.3), (1.3, 1.5, 3.1, 3.5) |
| clamps (VDD VSS) | (0, 0), (0.6, 0), (1.2, 0), (1.3, 0.1), (-0.3, 0) |
| capacitors (G SUB, G NW) | (-1.2, 0), (-0.5, 0), (0, 0), (0.5, 0), (1.4, 0.2) |

**Port extraction.** Every port of a wrapper has its own voltage source to
ground, in both simulators. The current into a port is minus its source's DC
current. For each port *j* one copy of the wrapper is driven with 1 V AC at
that port and 0 V at the others, at 1 MHz, the internal nodes left free;
with `y` minus the AC current of port *i*'s source, `G_ij = Re y` and
`C_ij = Im y / (2 pi 1 MHz)`. The reference is ngspice's own AC analysis of
the PDK's subcircuit with its OSDI compilation of PSP; nothing of capsaicin
is in it. capsaicin's side takes its capacitances from the generated block's
charge Jacobians. For the clamp and capacitor wrappers the nodes, model name
and arguments of the expanded `N` line are compared with ngspice's too
(arguments to a relative 1e-12); `sg13-mos` does that for the MOSFETs.

**Tolerances**, the metric of [`docs/models.md`](../../docs/models.md): two
values pass when both magnitudes are at or below the floor, or their
difference is at most 1e-3 of the larger. Floors: 1e-12 A, 1e-14 S, 1e-18 F.

**Refusals.** A card parameter the model does not declare
(`PspDevice::complete_arguments`), an instance parameter the wrapper does not
read, and a corner parameter that does not resolve (the capacitor wrappers
without their `moscap_tt` section) each fail with a diagnostic.

**Inverter.** `sg13_lv_nmos` `w=1u l=0.13u` and `sg13_lv_pmos`
`w=2u l=0.13u`, `mos_tt`, 27 °C, 1.2 V. The ngspice deck is
[`decks/sg13-inverter.sp.in`](decks/sg13-inverter.sp.in); capsaicin's
circuit is in
[`compare.rs`](../../capsaicin-verilog-a-devices/tests/sg13_psp/compare.rs).

| Analysis | Stimulus | Compared | Tolerance, absolute + relative |
|---|---|---|---|
| DC transfer | input 0 to 1.2 V in 25 mV steps, no load | output voltage | 1e-6 V + 1e-6 |
| | | supply current | 1e-12 A + 1e-5 |
| Transient | 5 fF load; input rises over 50–100 ps, falls over 300–350 ps, ends at 550 ps; Gear-2, 0.25 ps ceiling | output voltage | 1e-4 V + 1e-4 |
| | | input current | 1e-8 A + 1e-3 |
| | | supply current | 1e-7 A + 1e-3 |

Both simulators run the transient at `reltol` 1e-5, `vntol` 1e-8 V and
`abstol` 1e-12 A, and each waveform is interpolated linearly at 110 common
times, 5 ps apart from 2.5 ps, which miss the current steps at the input's
corners.

**The reference must solve directly.** The run fails if ngspice reports gmin
or source stepping, or a transient operating point. With `abstol=1e-16` A,
`sg13_lv_pmos` off at 27 °C falls back to a transient operating point whose
terminal currents do not sum to zero: the gate reads 2.97e-12 A against
1.77e-12 A, a difference of `gmin` times 1.2 V. The decks use 1e-15 A, at
which it solves directly and agrees with capsaicin.

**The comparison fails on perturbed values.** For each wrapper the run moves
its largest current, conductance and capacitance by ten tolerances and
requires a failure, and does the same to each compared waveform of the
inverter.

**What the cases can and cannot detect.**

- A charge derivative that is wrong by more than 1e-3 of an entry above the
  floor, at one of the biases of the table, shows as a capacitance.
- A constant offset in a terminal charge is not seen anywhere: AC reads
  `dQ/dV` and a transient reads differences of charge.
- A derivative that is wrong only between the listed biases is not seen by
  the port cases. The inverter integrates charge differences along its own
  trajectory only, for one geometry of each LV MOSFET, at 27 °C.
- Entries at or below a floor on both sides are not discriminated. They
  include many small gate and off-state currents (the counts are printed).
- A charge or derivative that acts only away from 1 MHz, such as an error in
  an internal node's time constant, is below what 1 MHz resolves.
- Errors common to both compilers, or in PSP itself, are not seen.

**Not covered.** `rfmode=1` (non-quasi-static:
[its own section](#sg13g2-non-quasi-static-psp-wrappers)); the mismatch and
statistical sections; `ss`, `ff`, `sf` and `fs` for a clamp beyond the runs
above; `pre_layout=0`; `trise` other than 0; `as`, `ad`, `ps` and `pd` given
by the instance; `.option scale` (checked for one MOSFET by `sg13-mos`);
junction breakdown and biases outside the tables; noise; circuits other than
the inverter, and the clamps, capacitors and HV MOSFETs in a transient.

**One record, 2026-12-31.** Intel Xeon Platinum 8488C, x86-64 Linux, one
thread per solve, the ngspice of `ngspice.lock` (47), PSP 103.8.2 by
OpenVAF-r v24.0.2mob; command `tools/oracle/sg13-psp`. The worst share of a
tolerance (1 is the limit):

| Family | Current | Conductance | Capacitance | Entries at or below the floor, I / G / C |
|---|---:|---:|---:|---|
| LV MOSFET | 0.094 | 0.085 | 3.8e-10 | 22 of 192 / 40 of 768 / 20 of 768 |
| HV MOSFET | 0.0035 | 0.17 | 5.6e-10 | 67 of 192 / 48 of 768 / 23 of 768 |
| clamp | 0.00025 | 0.0018 | 3.4e-12 | 10 of 50 / 0 of 100 / 0 of 100 |
| capacitor | 0.22 | 0.060 | 4.3e-12 | 20 of 60 / 0 of 120 / 0 of 120 |

| Inverter | Worst share of the tolerance | Largest difference |
|---|---|---|
| DC | output 3.6e-4, supply current 2.8e-5 | not recorded |
| Transient | output 0.088, input current 0.13, supply current 0.069 | 1.9e-5 V, 1.7e-8 A, 8.1e-9 A |

## SG13G2 non-quasi-static PSP wrappers

```bash
tools/oracle/sg13-nqs
```

`rfmode=1` makes SG13G2's MOSFET and ESD clamp wrappers select a
`pspnqs103va` card. [`sg13-nqs`](sg13-nqs) binds the unmodified `mos_tt`
wrapper through `capsaicin-modelcard` to the block capsaicin's compiler
generates from `psp103_nqs.va`, and compares it with ngspice running the
pinned OpenVAF's build of the same file. Both read `PSP_REF` of `osdi.lock`;
the sources, generated code and binaries stay in a temporary directory.
`--pdk CHECKOUT` takes a local checkout at that revision.

**Verified selectors** (all `rfmode=1`, `mos_tt`, `pre_layout=1`). Lengths and
widths are in µm, temperatures in °C.

| Wrapper | Card | Runs |
|---|---|---|
| `sg13_lv_nmos`, `sg13_lv_pmos` | `sg13g2_lv_nmos_psp_rf`, `sg13g2_lv_pmos_psp_rf` | 27, W/L 5/0.13, `ng=1`; 125, 10/0.5, `ng=4 m=2` |
| `sg13_hv_nmos`, `sg13_hv_pmos` | `sg13g2_hv_nmos_psp_rf`, `sg13g2_hv_pmos_psp_rf` | 27, 5/0.45 (p: 5/0.4); 125, 10/1, `ng=4 m=2` |
| `nmoscl_2`, `nmoscl_4` | `nmoscl_psp_rf` | 27, default geometry; 125, `m=2` and `m=3` |

Each run is solved at four biases, those of the command's `WRAPPERS` table.

**What is compared.**

- *Selection:* the card's name and type, the D/G/S/B mapping, and every card
  and `N` line argument against ngspice's expansion and parameter queries and
  against the values the generated device holds. `swnqs` is 5. The model's
  instance parameters are compared with its `devhelp`.
- *DC:* the current into each port, from that port's voltage source.
- *AC:* every entry `Y[row, column]` of the port admittance matrix, the
  current into port `row` for a 1 V phasor on port `column` with the other
  ports at AC ground, at 1 MHz, 100 MHz, 1 GHz, 5 GHz, 20 GHz and 100 GHz.
  The real and imaginary parts are compared separately. ngspice's side is its
  own analysis of the PDK's wrapper, one copy for each driven port.

**Tolerances.** Two values pass when
`|got - want| <= absolute + 1e-3 max(|got|, |want|)`, with an absolute
allowance of 1e-15 A for a current and 1e-15 S for each part of an admittance.
ngspice runs with `reltol=1e-9 abstol=1e-14 vntol=1e-12`, capsaicin with
`reltol=1e-12 abstol=1e-14 vntol=1e-12`.

**What shows that the check discriminates.** For every run, ngspice's
`rfmode=0` response of the same wrapper and conditions is compared with its
`rfmode=1` response, and the command prints the entry furthest apart. For
example, `sg13_lv_nmos` at 125 °C: `Re Y[d,s]` at 100 GHz, bias 3, is
-1.83e-3 S quasi-static and 1.94e-3 S non-quasi-static. A generated device
with `SWNQS` forced to 0 fails each wrapper's first run (for the clamps by
little, 1.09 and 1.38 tolerances; for the MOSFETs by more than 700). Both
wrong-model controls require finite samples. A value perturbed by ten
relative tolerances fails.

**Refused.** The non-quasi-static binding refuses `rfmode=0` (a `psp103va`
card) and a corner section that does not exist; the quasi-static harnesses of
`sg13-mos` and `sg13-psp` refuse a `pspnqs103va` card, naming it.

**Refinement of the AC solve.** The harness asks for one step of iterative
refinement (`AcAnalysis::refined`, in
[`capsaicin::ac`](../../capsaicin/src/ac/mod.rs)), which is off by default.
Without it small real parts are wrong on this model: `Re Y[g,g]` of `sg13_hv_nmos` (W/L 10/1, `ng=4 m=2`, 125 °C,
d at 3.3 V) at 1 MHz was 2.581e-11 S against ngspice's 2.566e-11 S, beside an
imaginary part of 2.6e-7 S, and did not follow the square of the frequency as
ngspice's did. A caller that needs such parts of this model has to ask for
the refinement too. It is not the default because it moves results within the
roundoff floor of other circuits: with it, one `Im Y` of
`tools/oracle/sg13-passives` went from within its 1e-8 tolerance to 1.33
times it.

**Not covered.** The other corners, mismatch and statistical sections;
`pre_layout=0`; `trise` other than 0; `as`, `ad`, `ps` and `pd` given by the
instance; transient and noise; circuits of more than one device; biases,
geometries, temperatures and frequencies outside those above. The clamps and
MOSFETs share the compiled block; the MOS capacitor wrappers have no
`rfmode`.

**One record, 2026-12-31.** x86-64 Linux, one thread per solve, the ngspice
of `ngspice.lock` (47), PSP 103.8.2 by OpenVAF-r v24.0.2mob; command
`tools/oracle/sg13-nqs`. The largest share of a tolerance (1 is the limit):

| Wrapper | Current | Re Y | Im Y |
|---|---:|---:|---:|
| `sg13_lv_nmos` | 3.7e-4 | 3.9e-4 | 3.1e-8 |
| `sg13_lv_pmos` | 2.9e-3 | 3.1e-4 | 1.1e-8 |
| `sg13_hv_nmos` | 2.8e-2 | 3.7e-3 | 8.4e-8 |
| `sg13_hv_pmos` | 6.9e-3 | 2.9e-3 | 1.4e-7 |
| `nmoscl_2` | 6.9e-9 | 1.9e-7 | 4.1e-12 |
| `nmoscl_4` | 1.7e-8 | 9.7e-8 | 4.4e-12 |

## SG13G2 HBT block

Run `tools/oracle/sg13-hbt` from the repository root with the same
requirements as `sg13-passives`. It builds the four- and five-terminal
VBIC 1.3 models with openvaf-r and capsaicin using the same macros,
`gmin=1e-12`, and the model's analysis-start fallbacks for `scale`,
`shrink` and `pnjmaxi`.

The four-terminal synthetic NPN/PNP check compares 280 DC currents at
27 °C. The SG13G2 check binds all six PDK wrappers and compares 792 DC
observables per reference at 27 and 75 °C. It reports agreement with
ngspice running OpenVAF and, separately, with ngspice running the shipped
level-9 wrappers. A corner-override check also measures ngspice's scalar
`.param` substitution at both temperatures and verifies that the binder
accepts the literal override and diagnoses a definition reading `temper`.
The x86-64 `models` job runs these checks.
[Binding, grid, tolerances and measured differences](../../docs/verilog-a.md#sg13g2-hbt-wrappers-in-dc).

The same command checks the nominal four-port HBT at 27 and 75 °C for
intrinsic charges, their derivatives and bias-dependent forward transit
time. It compares complex base and collector currents, a bracketed fT and
a loaded switching waveform directly with each ngspice model. The default
collector load is 100 Ω. Use `--switch-load 300` to reproduce the 75 °C
native saturation case that exceeds the switching tolerance.
[Dynamic cases and measured limits](../../docs/verilog-a.md#sg13g2-hbt-forward-storage-and-dynamics).

- `--pdk PATH` reuses a checkout at the Verilog-A revision in `osdi.lock`.
- `--corpus-home PATH` verifies and reuses a corpus installed with
  `capsaicin-corpus fetch --source ihp_open_pdk`. By default the check
  fetches the cards at the corpus pin in its own work directory.
- `--keep` prints the external directory containing the compiled devices,
  decks, expanded native cards and measurements for each reference.

## Licence

ngspice is fetched from its upstream release and built locally; nothing of
it is committed or redistributed here, and its licence is recorded in the
pdks repository. The deck and scripts in this directory are written in this
repository ([`CONTRIBUTING.md`](../../CONTRIBUTING.md)).

The compiler `tools/oracle/osdi` runs is copyleft, and
[`CONTRIBUTING.md`](../../CONTRIBUTING.md) allows running such a program:
"a model compiler is a tool, not a dependency". It is fetched at its pinned
release, run to produce the models on the host that runs the oracle,
and never committed. No build of `capsaicin` links it or loads an `.osdi`
file, and the simulator loads none at run time. The models are compiled
from their authors' sources, under the statements in their headers, and the
compiled libraries are test-only tooling under the same statements. The
sources, their licences and what may be opened of each are registered in
[`docs/sources.md`](../../docs/sources.md).

The block [`psp-device`](psp-device) writes is derived from the PSP source
in the same way, as compiled code is derived from its source: it is written
outside the repository, carries the source's notices in its header and is
never committed. `--check` fails on a tracked copy.

## The PSP matrix

[`psp-matrix`](psp-matrix) records what the oracle gives for PSP over two
polarities, two cards, five geometries, three temperatures and eight biases:
the DC current of each port, and the port conductances and capacitances from
AC analysis. It writes [`decks/psp103-matrix.sp.in`](decks/psp103-matrix.sp.in)
and [`expected/psp103-matrix.txt`](expected/psp103-matrix.txt), whose header
records the oracle, compiler and PSP versions. The matrix reader uses the
Python 3 standard library. It requires one finite reading for every requested
DC source and one finite complex reading for every requested AC source at
each bias and temperature. Recording replaces the fixture after those checks
and the comparison tests pass.

```sh
tools/oracle/psp-matrix            # the committed deck, run and checked
tools/oracle/psp-matrix --record   # rewrite the deck and the expected file
```

The observables, the ranges and the tolerances are described in
[`docs/verilog-a.md`](../../docs/verilog-a.md), "The PSP block".
