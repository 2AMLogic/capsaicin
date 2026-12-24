# Device models and the single-device oracle

This document defines the reference tables a device model implemented here
must reproduce, how the oracle harness produces them, the rules a table
must satisfy before it can be trusted, and the comparison metric and
tolerances a model implementation must meet. The harness is the crate
[`device-oracle`](../device-oracle), command `capsaicin-device-oracle`.

ngspice is the oracle: a result that disagrees with the reference table is
a bug here until shown otherwise. The reference values are measurements of
the pinned ngspice running the PDK's own model files; nothing in the tables
or in the harness is taken from another simulator's source.

## The reference table

A table is requested for one **PDK device** (a model or subcircuit name as
the PDK spells it), a **geometry** (width and length in micrometres), a
**library corner**, a **temperature** and a **bias grid**. Every point of
the grid is one row with three biases and 36 values.

Terminals are in the order drain, gate, source, bulk (`d g s b`), the order
of a SPICE MOSFET card. The source is at 0 V; `v_gs`, `v_ds` and `v_bs` are
the terminal voltages as applied, so an n-channel device is on at positive
values and a p-channel one at negative values. Currents are positive when
they flow **into** the device.

| Quantity | Columns | Definition | Unit |
|---|---|---|---|
| Terminal currents | `i_d i_g i_s i_b` | `I_i` at the bias | A |
| Conductances | `g_ij`, 16 | `G_ij = ∂I_i / ∂V_j` | S |
| Capacitances | `c_ij`, 16 | `C_ij = ∂Q_i / ∂V_j` | F |

`i` is the terminal whose current or charge is taken, `j` the terminal
whose voltage is perturbed. The familiar small-signal parameters are
entries of these matrices: `g_dg` is `gm`, `g_dd` is `gds`, `g_db` is
`gmb`, `c_gg` is `Cgg`, `c_gd` is `Cgd`, and so on. The full matrix is kept
because it is what a circuit sees at the terminals: everything the PDK
wraps around a device, inside a subcircuit or in the model, is in it.

Rows run in grid order: `v_bs` outermost, then `v_ds`, then `v_gs`.

The default grid for a catalogued device follows its nominal supply `V_DD`
and polarity: `v_gs` in 13 steps from 0 to `V_DD`, `v_ds` in 5 steps, and
`v_bs` in 3 steps from 0 towards the reverse bias (`-V_DD` for an
n-channel device, `+V_DD` for a p-channel one), with the sign of the on
state applied to every axis. Any axis can be given explicitly as
`start:stop:step`.

## How the harness produces a table

The harness writes an ngspice deck, runs the oracle once per 256 grid
points, reads the results back and checks them. The deck is deliberately
plain: no analyses are swept, no control-language loops.

For each grid point the deck has:

- an ideal voltage source on every terminal, setting the bias;
- four copies of the device at that bias, each with a 1 V AC excitation on
  one terminal and none on the others. Each copy's terminals are reached
  through the ideal source and a second, 0 V source that carries the AC
  excitation.

From one deck:

- **Currents** come from an operating-point analysis, read as the currents
  through the 0 V sources of the first copy. Because every terminal is
  driven by an ideal source, the operating point is the model evaluated
  exactly at the stated voltages: there is no Newton tolerance in it, only
  the model's own floating-point roundoff.
- **Conductances and capacitances** come from one small-signal analysis.
  With 1 V on terminal `j` of copy `j`, the AC current at terminal `i` of
  that copy is the admittance `Y_ij = G_ij + jωC_ij`. The harness reads
  `G = Re Y` and `C = Im Y / ω` at a low frequency `f_lo` (1 kHz by
  default), where the model is quasi-static.

The analysis runs at three frequencies: `f_lo`, its midpoint with
`10 f_lo`, and `10 f_lo`. `G` and `C` must be the same at all three (see
the consistency rules), which is what makes the split into a conductance
and a capacitance meaningful. A device that fails this is not quasi-static
at `f_lo`; lower `--freq-lo`.

Values are read with 15 significant digits. On both PDKs the terminal
currents of a point sum to zero to within `3e-11` relative (gf180mcu
`nfet_03v3`: `2e-15`; sky130 `nfet_01v8`: `3e-11` over the default grid)
and the four copies agree to the same level, with ngspice 47 and the PDK
versions below, so the numbers are limited by the oracle's double
precision, not by the harness.

The table's header records everything that produced it: the oracle's
version banner, the PDK name, the root it was found under, a SHA-256
fingerprint of every model file the library can read, the upstream the
files come from, the device, geometry, corner, temperature, the three
axes, the frequency and the consistency residuals. Tables are deterministic:
the same inputs give a byte-identical table.

**Cache.** The table is written to a cache outside the tree, under a key
that hashes the schema, the oracle banner, the PDK fingerprint and the
request. It is reused until `--refresh`; a new ngspice build or PDK
version changes the key and so regenerates, as does a change of the table
schema or of the harness version, both of which are in the key. The key
does not hash the harness's code: a change to how a value is extracted
must bump `SCHEMA_VERSION` in `device-oracle/src/table.rs`, or cached
tables made before it would be served after it. The cache lives in
`$XDG_CACHE_HOME/capsaicin/device-oracle` (or `~/.cache/...`) unless
`CAPSAICIN_ORACLE_CACHE` or `--cache-dir` says otherwise. No table is
cached unless it passes the consistency rules.

## Consistency rules

A table that fails any rule is an extraction error or a misbehaving
oracle, and is refused rather than cached. Residuals are relative to the
largest value they are measured against.

| Rule | Limit | What it catches |
|---|---|---|
| Terminal currents sum to zero at every point | `1e-9` of the larger of the largest terminal current and 1 µA | an operating point that did not converge |
| The four copies of a point carry the same DC currents | `1e-9` of the larger of the current and 1 µA | a mis-wired deck |
| `G` and `C` do not change across the three frequencies, for entries above 1e-11 S and 1e-17 F | `1e-6` relative | a device that is not quasi-static at `f_lo` |
| Every column of `G` and of `C` sums to zero, for columns above 1e-9 S and 1e-15 F | `1e-6` | a violation of KCL or of charge conservation, so a wrong extraction |
| Every row of `G` and `C` sums to zero | reported, not enforced | a device with an internal ground reference |
| Every value finite | | a failed oracle run |

The floors are there because below them the oracle's own roundoff is a
large fraction of the value: a point with picoampere currents cannot sum
to zero to better than `1e-17` A, which is fine.

## The metric and tolerances

A model implementation produces a candidate table in the same format and
`capsaicin-device-oracle compare REFERENCE CANDIDATE` applies this metric.
The comparison is per quantity class, per point, per entry:

1. Points are matched by bias: every terminal voltage must agree to 1 nV.
   A reference point without a candidate, or a candidate point at a bias
   the reference lacks, fails. The header fields `pdk`, `device`,
   `corner`, `temp_c`, `w_um` and `l_um` must match.
2. A reference entry that is not finite is **undefined**: the oracle did
   not produce a value, and nothing is judged.
3. If both the reference and the candidate are at or below the class's
   **floor**, the entry is **below the floor** and passes. Floors keep the
   comparison meaningful where the quantity is zero or at the oracle's
   roundoff level: an nFET with no gate tunnelling has a gate current of
   exactly zero, and the relative error of a candidate's `1e-20` A against
   it is meaningless.
4. Otherwise the entry's error is `|candidate − reference| / max(|candidate|,
   |reference|, floor)` and it passes when the error is at most the
   relative tolerance.

Defaults:

| Class | Relative tolerance | Floor | Why the floor |
|---|---|---|---|
| Terminal currents | `1e-3` | `1e-12` A | the catalogued devices have no gate current at all (exactly zero in the oracle); below the floor an implementation may return zero. The off-state drain current of the sky130 1.8 V nFET at its default geometry is about 2 pA at 27 °C, above the floor and judged |
| Conductances | `1e-3` | `1e-14` S | the gate row of the catalogued devices is the oracle's roundoff (`1e-22` S) |
| Capacitances | `1e-3` | `1e-18` F | one attofarad is below the oracle's roundoff for `Cgd` at the off state |

The report prints, per class, how many entries were checked, failed, were
below the floor and were undefined, the largest error and where it
occurred. The comparison passes when nothing failed. The tolerances are
inputs to the metric, not measured properties of a model: `--rtol` and the
three `--atol-*` flags change them, and a model that meets a tighter set
should say so with the command that shows it.

A first implementation is expected to pass at these defaults over the
default grid for every catalogued device, corner and temperature before it
is relied on in a circuit.

## Running the harness

```sh
capsaicin-device-oracle generate --pdk sky130 --device sky130_fd_pr__nfet_01v8
capsaicin-device-oracle generate --pdk gf180mcu --device pfet_03v3 --corner ss --temp 125 \
    --w 2 --l 0.28 --vgs 0:-3.3:-0.3 --vds 0:-3.3:-0.55 --vbs 0:3.3:1.65
capsaicin-device-oracle generate --pdk gf180mcu --device nfet_03v3 --print-deck > deck.sp
capsaicin-device-oracle list --pdk sky130
capsaicin-device-oracle validate table.csv
capsaicin-device-oracle compare reference.csv candidate.csv --rtol 1e-4
```

`generate` prints the table's path, whether it came from the cache, and
its header. `--out FILE` copies it somewhere specific. `--print-deck`
writes the ngspice deck to stdout without running it, which is how a deck
is kept next to a committed comparison.

The oracle is found from `--ngspice`, then `CAPSAICIN_NGSPICE`, then the
repository's pinned wrapper `tools/oracle/ngspice` in the current
directory, then `ngspice` on `PATH`. Whichever is found is identified as
`capsaicin-bench` and `capsaicin-profile` identify theirs
([`tools/oracle/README.md`](../tools/oracle/README.md)): a path that is the
wrapper is asked for the binary it provides, and that binary is run, because
the wrapper would add `-n` and silence the `.spiceinit` a sky130 run writes
beside its deck. The PDK root is found from
`--pdk-root`, then `CAPSAICIN_PDK_ROOT`, then `PDK_ROOT` (which
`2AMLogic/pdks` exports), then `~/pdks`; it must be an install made by that
repository's `bootstrap.sh`. No PDK file is vendored here.

The catalogue holds 28 devices: the standard, LVT, HVT, native, 5 V, 16 V,
20 V and ESD MOSFETs of sky130 and the 3.3 V, 5 V and 6 V MOSFETs of
gf180mcu that the libraries' `tt` and `typical` sections select, each with
a polarity, a nominal supply and a default geometry inside its model bins
(the discrete sky130 devices are binned at fixed sizes, so their defaults
look like catalogue numbers). Anything else is one command away with
`--kind m` or `--kind x`, `--polarity`, `--w`, `--l` and explicit axes:
the harness only needs to know how to write the instance card. A device
whose model file is not in the corner section, such as the gf180mcu 10 V
asymmetric FETs, is outside the catalogue.

CI runs the harness for two devices per PDK, sky130's `nfet_01v8` and
`pfet_01v8` and gf180mcu's `nfet_03v3` and `pfet_03v3`, validates the
tables and applies the metric to them, in
`.github/workflows/device-oracle.yml`. The same job runs the integration
tests in `device-oracle/tests/oracle.rs`, which are skipped elsewhere
because they need ngspice and an installed PDK root.

## Versions the tables were checked against

| | |
|---|---|
| ngspice | 47, built from the upstream release tarball by the pinned oracle, `tools/oracle/ngspice`, pinned by `tools/oracle/ngspice.lock` |
| sky130 | open_pdks `sky130A`, commit `f6eeac7`, SkyWater `sky130_fd_pr` `403964dc`, Apache-2.0 |
| gf180mcu | `gf180mcu_fd_pr` commit `b6866b82`, Apache-2.0 |

That is the build the device-oracle job generates the tables with. The
same job installs the PDK model files with `2AMLogic/pdks`' `bootstrap.sh`,
which builds an ngspice of its own from the same lock and with the same
configure options; the job does not run that one, so it is not what these
tables were checked against. The PDK pins are `2AMLogic/pdks`'
(`pdks/<pdk>/upstream.lock`, read on 2026-12-15); every table records the
fingerprint of the files it used, so a moved pin is visible in the header.
The corpus pins another `sky130_fd_pr` revision, `f62031a1`, in
[`corpus/manifest.toml`](../corpus/manifest.toml), the single source of
the pin ([`bsim4.md`](bsim4.md#where-the-model-cards-are-pinned)); these
tables are not taken on it, which is why the row above names the
install's revision. The two print the same values on every pinned sky130
deck.

## What a table does not cover

Small-signal quasi-static behaviour at fixed geometry, corner and
temperature. It has nothing on noise, mismatch, transient or
non-quasi-static behaviour, statistics beyond the named corner, or devices
with other than four terminals. Temperature is one value per table; ask
for several. The bias grid is what was asked for: a model that matches
over the default grid has not been checked between its points.
