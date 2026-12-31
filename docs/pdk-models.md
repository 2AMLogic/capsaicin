# Models the open PDKs need, and how they ship

A fact table for epic #24: every device class in IHP SG13G2 and ASAP7, the
compact model behind it, the form the PDK ships it in, the licence of the
model source, and the Verilog-AMS language features each Verilog-A model
uses. sky130 and gf180mcu appear only for the devices that are not BSIM4
(the BSIM4 cards belong to epic #16). Nothing here is a route decision;
that is issue #27.

Everything was read on 2026-12-15 at the revisions in the table below, from
public repositories only. Each row cites its sources by key. The same
sources are registered in [`sources.md`](sources.md).

## Summary

- **SG13G2 needs compiled Verilog-A for five models, and nothing else.**
  The ngspice deck loads six OpenVAF-compiled OSDI binaries listed in
  `.spiceinit`: PSP 103.8.2 (quasi-static and NQS), R3_CMC 1.1.2, MOSVAR
  1.3.0 and two IHP-authored MoM capacitors. Every other device, including
  the SiGe HBTs, is an ngspice built-in model inside a subcircuit.
- **The SG13G2 HBT does not ship as HICUM.** It is a subcircuit around the
  simulator's built-in VBIC (`npn level = 9` in the ngspice deck; the Xyce
  deck's `level = 12` is identified as VBIC by the PDK changelog). A VBIC
  1.3 Verilog-A source is in the tree, but only the gnucap wrappers use
  it.
- **ASAP7 ships no Verilog-A and no ngspice deck.** Its eight FinFET cards
  are BSIM-CMG 107.0.0 in HSPICE syntax (`level = 72`). ngspice accepts no
  MOS `level` 72 and has no built-in BSIM-CMG, so running ASAP7 in ngspice
  needs model code compiled from the BSIM-CMG Verilog-A.
- **sky130 and gf180mcu need no compiled models at all.** Their non-BSIM4
  devices are built-in `d`, `c`, `r`, `npn` and `pnp` primitives in
  subcircuits. The one exception inside sky130 is a small set of BSIM3v3
  cards (`level = 49`), not Verilog-A.
- **None of the seven Verilog-A models uses analog event or timer
  constructs.** There is no `transition`, `absdelay`, `slew`, `limexp`,
  `@(cross)` or `@(timer)`; the only event blocks are initialisation
  blocks in PSP and VBIC. There is also no `generate`, no `for` loop and
  no array declaration. The models are preprocessor-heavy (up to 167
  `define`s and about 2000 macro calls) and otherwise plain `analog`
  blocks with `ddt`, `idt`, `$temperature` and noise contributions.

## Revisions read

| Key | Source | Revision | Licence | Date read |
|---|---|---|---|---|
| [S1] | `IHP-GmbH/IHP-Open-PDK`, branch `main` (holds the `ihp-sg13g2` and `ihp-sg13cmos5l` PDKs) | `e73adb4045731ddec21634146d536380057f6a26` (2026-11-10) | Apache-2.0 | 2026-12-15 |
| [S2] | `The-OpenROAD-Project/asap7`, branch `main` (ASAP7 PDK and cell-library superproject, version 1.7) | `d24f8b857ff74cf5b21ab18a7e1b11a3954c449b` (2025-03-12) | BSD-3-Clause | 2026-12-15 |
| [S3] | `The-OpenROAD-Project/asap7_pdk_r1p7` (the `asap7_pdk_r1p7` submodule of [S2]) | `58d72c9d291e186a77468586ab0c43d8a21eda6a` (2024-07-18) | BSD-3-Clause | 2026-12-15 |
| [S4] | `google/skywater-pdk`, branch `main` (sky130 superproject) | `7198cf647113f56041e02abf3eb623692820c5e1` (2023-05-29) | Apache-2.0 | 2026-12-15 |
| [S5] | `google/skywater-pdk-libs-sky130_fd_pr` (the `libraries/sky130_fd_pr/latest` submodule of [S4], on `branch-0.20.1`, 44 commits after the `v0.20.1` tag; the commit `corpus/manifest.toml` pins) | `f62031a1be9aefe902d6d54cddd6f59b57627436` (2020-11-10) | Apache-2.0 | 2026-12-15 |
| [S6] | `google/gf180mcu-pdk`, branch `main` (GF180MCU superproject) | `de3240d7529a6970437ac3344820aaae7839f215` (2023-05-31) | Apache-2.0 | 2026-12-15 |
| [S7] | `google/globalfoundries-pdk-libs-gf180mcu_fd_pr` (the `libraries/gf180mcu_fd_pr/latest` submodule of [S6]) | `9f992d5a9186d1f7820c58f039c484ad35b2edea` (2023-05-31) | Apache-2.0 | 2026-12-15 |
| [S8] | BSIM-CMG 107.0.0 source package, BSIM Group, UC Berkeley, file `BSIMCMG107.0.0_20130712.tar.gz` (code, technical manual, benchmark decks) | `sha256:315fa1cf6d52648b95acfdb0d9127605c51c46ebb72e073f470d2164deb7759d` (2013-07-12) | CMC in-code statement (University of California) in every code file, and the CMC standard statement as a separate PDF; manual copyright 2013 The Regents of the University of California | 2026-12-15 |
| [S9] | `ngspice/ngspice`, tag `ngspice-47` (device list, `.model` level dispatch, OSDI example) | `a80f6e3e95d51534905b1f23410a951802666656` (2026-08-11) | BSD-3-Clause | 2026-12-15 |
| [S10] | PSP 103.8.2 and JUNCAP 200.6.2 Verilog-A, vendored in [S1] at `ihp-sg13g2/libs.tech/verilog-a/psp103/` | [S1] `e73adb4045731ddec21634146d536380057f6a26` | CMC in-code statement (NXP Semiconductors, Delft University of Technology, CEA); header version 103.8.2 (PSP) and 200.6.2 (JUNCAP), June 2022 | 2026-12-15 |
| [S11] | MOSVAR 1.3.0 Verilog-A, vendored in [S1] at `ihp-sg13g2/libs.tech/verilog-a/mosvar/` | [S1] `e73adb4045731ddec21634146d536380057f6a26` | CMC in-code statement (Arizona State University, Silicon Integration Initiative); header version 1.3.0, July 2015 | 2026-12-15 |
| [S12] | R3_CMC 1.1.2 Verilog-A, vendored in [S1] at `ihp-sg13g2/libs.tech/verilog-a/r3_cmc/` | [S1] `e73adb4045731ddec21634146d536380057f6a26` | ECL-2.0 for the original R3_CMC (Copyright 2020 Silicon Integration Initiative); Apache-2.0 for the IHP modifications (2025) | 2026-12-15 |
| [S13] | VBIC 1.3 Verilog-A with the Si2 CMC macro files, vendored in [S1] at `ihp-sg13g2/libs.tech/verilog-a/vbic_1p3/` | [S1] `e73adb4045731ddec21634146d536380057f6a26` | ECL-2.0 (the directory's `LICENSE.txt`) | 2026-12-15 |
| [S14] | `cap_cmomi` and `cap_cmomf` Verilog-A, written by IHP, in [S1] at `ihp-sg13g2/libs.tech/verilog-a/` | [S1] `e73adb4045731ddec21634146d536380057f6a26` | Apache-2.0 (Copyright 2026 IHP PDK Authors) | 2026-12-15 |
| [S15] | `discipline.h`, a copy of the Accellera `disciplines.vams` 2.4.0, in [S1] at `ihp-sg13g2/libs.tech/verilog-a/mosvar/` | [S1] `e73adb4045731ddec21634146d536380057f6a26` | Accellera Verilog-AMS: verbatim copies may be used and distributed without restriction; other uses need Accellera IP Committee permission | 2026-12-15 |

Licence names used below: **Apache-2.0**, **BSD-3-Clause** and **ECL-2.0**
(Educational Community License 2.0) are the standard licences. A **CMC
in-code statement** is the Compact Model Coalition's standard notice: a
perpetual, irrevocable, worldwide, non-exclusive, royalty-free right to
modify, copy and redistribute, in exchange for not charging for the code
itself, acknowledging the authors, and keeping the notice. BSIM-CMG
ships two texts: every code file carries the four-condition statement
agreed on 2012-09-11 (no charge, acknowledgement, export restrictions,
reproduce the notice), and the package adds the CMC standard statement as
a PDF, agreed on 2012-01-31, with a fifth condition: the name BSIM-CMG may
only identify implementations that produce the same outputs as the
standard code on the CMC QA tests. **Accellera Verilog-AMS** covers the
language's own discipline and constant files. None of these is a copyleft
licence.

## 1. IHP SG13G2

Device models live in `ihp-sg13g2/libs.tech/` in three forms: Verilog-A
sources under `verilog-a/`, an ngspice deck under `ngspice/models/`, and an
Xyce deck under `xyce/models/`. `versions.txt` records the tool versions
the release names: ngspice 43, Xyce 7.8, OpenVAF 23.5.0.

`verilog-a/openvaf-compile-va.sh` compiles six models with OpenVAF (or
OpenVAF-Reloaded) into `ngspice/osdi/*.osdi`, passing `-D__NGSPICE__`, and
`ngspice/.spiceinit` loads them with six `osdi` lines. No binary is
committed; until the script has run, ngspice fails on the six compiled
model types.
`verilog-a/adms-compile-va.sh` builds Xyce plugins for PSP, R3_CMC and
MOSVAR with `buildxyceplugin`. Compiled models are instantiated with the
`N` element in the ngspice deck (for example an `N` device whose model
card is `.model sg13g2_lv_nmos_psp psp103va`); the model-type names are the
lower-cased Verilog-A module names.

| Device | Cells and model names | Model and version | Ships as | Licence | Source |
|---|---|---|---|---|---|
| Low-voltage MOSFET | `sg13_lv_nmos`, `sg13_lv_pmos`; `rfmode = 1` selects the NQS card | PSP 103.8.2, quasi-static and NQS (`PSPNQS103VA`) | Verilog-A, compiled to OSDI; model types `psp103va` and `pspnqs103va` | CMC in-code statement (NXP, TU Delft, CEA) | [S1], [S10] |
| High-voltage MOSFET (3.3 V) | `sg13_hv_nmos`, `sg13_hv_pmos` | PSP 103.8.2, quasi-static and NQS | Verilog-A, compiled to OSDI; model types `psp103va` and `pspnqs103va` | CMC in-code statement (NXP, TU Delft, CEA) | [S1], [S10] |
| ESD MOS clamp | `nmoscl_2`, `nmoscl_4` | PSP 103.8.2 (`nmoscl_psp`, `nmoscl_psp_rf`) | Verilog-A, compiled to OSDI; model types `psp103va` and `pspnqs103va` | CMC in-code statement (NXP, TU Delft, CEA) | [S1], [S10] |
| MOS capacitor | `sg13_moscap_n`, `sg13_moscap_p` | PSP 103.8.2 used as a capacitor | Verilog-A, compiled to OSDI; model type `psp103va` | CMC in-code statement (NXP, TU Delft, CEA) | [S1], [S10] |
| SiGe HBT | `npn13G2`, `npn13G2l`, `npn13G2v`, each also as a five-terminal `_5t` variant | VBIC; the card header says "VBIC (Rev.1.15)" | subcircuit around a built-in BJT: `.model ... npn level = 9` (ngspice VBIC) in the ngspice deck, `level = 12` in the Xyce deck, which the PDK changelog identifies as Xyce's built-in VBIC | Apache-2.0 (deck, IHP PDK Authors 2023); BSD-3-Clause (ngspice VBIC) | [S1], [S9] |
| Substrate PNP | `pnpMPA` | Gummel-Poon | subcircuit with a built-in `.model ... pnp level = 1` | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S1], [S9] |
| Poly and silicide resistors | `rppd`, `rhigh`, `rsil` | R3_CMC 1.1.2 | Verilog-A, compiled to OSDI; model type `r3_cmc`; in the Xyce deck a `Y` device with an ADMS plugin | ECL-2.0 (original model) and Apache-2.0 (IHP modifications) | [S1], [S12] |
| Well and tap resistors | `ptap1`, `ntap1`, `rparasitic` | none: linear `R` with a `tc1`/`tc2` model | subcircuit of built-in resistors | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S1], [S9] |
| Junction diodes | `dantenna`, `dpantenna`, `ddnwpsub`, `dpwdnw`, `isolbox` | ngspice junction diode, `level = 3` and `level = 1` (`level = 2` in the Xyce deck) | built-in `D` inside subcircuits; `dantenna` and `dpantenna` use area, perimeter and corner cards, the isolation-box diodes use inner, reverse and edge cards | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S1], [S9] |
| ESD diodes | `diodevdd_2kv`, `diodevdd_4kv`, `diodevss_2kv`, `diodevss_4kv` | ngspice junction diode, `level = 1` | built-in `D` inside subcircuits | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S1], [S9] |
| Schottky diode | `schottky_nbl1` | junction diode plus a parasitic PNP | built-in `D`, `pnp`, `R` and `C` inside a subcircuit | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S1], [S9] |
| MIM capacitor | `cap_cmim`, `cap_rfcmim` | none | built-in `C` with a `cj`/`cjsw` model card, plus `R`, `C`, `L` in the RF variant | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S1], [S9] |
| MoM capacitors | `cap_cmomi` (interdigitated), `cap_cmomf` (fringe) | IHP's own RF equivalent-circuit models | Verilog-A, compiled to OSDI; model types `cap_cmomi`, `cap_cmomf` | Apache-2.0 (IHP PDK Authors 2026) | [S1], [S14] |
| MOS varactor | `sg13_hv_svaricap` | MOSVAR 1.3.0 | Verilog-A, compiled to OSDI; model type `mosvar`; a built-in `d` and a voltage-dependent `R` complete the cell | CMC in-code statement (Arizona State University, Si2) | [S1], [S11] |
| Bondpad | `bondpad` | none | empty subcircuit (placeholder) | Apache-2.0 (deck) | [S1] |

`tools/oracle/mom-device --check` generates the blocks of both MoM capacitors
from the pinned sources, outside the repository, and holds them to the oracle
in DC, AC and transient; the measured differences are in
[`verilog-a.md`](verilog-a.md), "The MoM capacitor blocks".

Facts about the deck a reader of it will meet:

- The PSP `.model` cards are in the `*_parm.lib` files; the R3_CMC,
  MOSVAR and MoM cards sit in the `*_mod.lib` and `cap_cmo*.lib` files next
  to their subcircuits. Geometry and mismatch handling is in the
  subcircuits, not in the compiled models.
- The deck uses `.if` / `.else` / `.endif` (177 lines), `.lib` sections
  per corner (`mos_tt`, `mos_ss`, `mos_ff`, `mos_sf`, `mos_fs`, each with a
  `_mismatch` variant, plus `*_stat` sections), `agauss` (188 uses) and
  `gauss` (129 uses). There are no `B` behavioural sources.
- `vbic_1p3/` holds a VBIC 1.3 Verilog-A source [S13] with Si2 CMC macro
  files. Neither build script compiles it. Only the gnucap model wrappers
  in `gnucap/models/` (built with gnucap-modelgen-verilog, which is given
  every `verilog-a/` model directory as an include path) include it, so
  the HBT is VBIC 1.3 Verilog-A on the gnucap route and built-in VBIC on
  the ngspice and Xyce routes. The changelog records the move to the
  simulator's built-in VBIC.
- PSP and R3_CMC `include "discipline.h"`. Two files of that name exist:
  the Accellera copy [S15] in `mosvar/`, and a one-line include of
  `disciplines.vams` meant for gnucap in `gnucap/models/`.
- `qucs-s/` ships example schematics and Qucs-S user libraries, no models
  of its own; its `install.py` builds the same OSDI binaries.

## 2. ASAP7

ASAP7 is a FinFET predictive PDK. Its superproject [S2] holds only the
licence, a README and five submodules; the device models are in the
`asap7_pdk_r1p7` submodule [S3] under `models/hspice/`. The cell-library
submodules hold CDL netlists and parasitic extraction files, no models.
Neither repository has ever contained a Verilog-A file, an OSDI binary or
an ngspice deck (checked against the full history of both, 11 and 3
commits).

| Device | Cells and model names | Model and version | Ships as | Licence | Source |
|---|---|---|---|---|---|
| N-channel FinFET | `nmos_lvt`, `nmos_rvt`, `nmos_slvt`, `nmos_sram` | BSIM-CMG 107.0.0 (`level = 72`, `version = 107`) | HSPICE model cards: `7nm_TT_160803.pm`, `7nm_FF_160803.pm`, `7nm_SS_160803.pm`, each with all eight cards and about 198 parameters per card; no `.lib`, `.param` or `.subckt` | BSD-3-Clause (deck, Arizona State University 2020); CMC in-code statement (University of California) for the reference model code | [S2], [S3], [S8] |
| P-channel FinFET | `pmos_lvt`, `pmos_rvt`, `pmos_slvt`, `pmos_sram` | BSIM-CMG 107.0.0 (`level = 72`, `version = 107`) | the same three `.pm` files, alongside the n-channel cards | BSD-3-Clause (deck, Arizona State University 2020); CMC in-code statement (University of California) for the reference model code | [S2], [S3], [S8] |
| Every other device | none modelled: the technology library holds only the eight FET symbols | none | CDL netlists in `asap7sc7p5t_28/CDL/` and the sibling cell libraries instantiate `nmos_lvt` / `pmos_lvt` and plain `R` and `C` | BSD-3-Clause | [S2] |

Selectors every ASAP7 card sets, which bound what an implementation must
support to run this PDK: `geomod = 1`, `bulkmod = 1`, `igcmod = 1`,
`igbmod = 0`, `gidlmod = 1`, `iimod = 0`, `rdsmod = 0`, `rgatemod = 0`,
`rgeomod = 0`, `shmod = 0`, `nqsmod = 0`, `coremod = 0`, `cgeomod = 0`,
`capmod = 0`, `nseg = 5`. Thermal parameters (`rth0`, `cth0`, `wth0`) are
populated even though `shmod = 0`.

The reference BSIM-CMG 107.0.0 package [S8] is a public download from the
BSIM Group. It contains `code/bsimcmg.va` (a two-line wrapper around
`bsimcmg_main.va`), the NQS-mode-3 variant `bsimcmg_nqsmod3.va`, ten
`.include` files, the technical manual and HSPICE benchmark decks whose
cards read `.model nmos1 bsimcmg`. ngspice [S9] accepts MOS levels 1 to 6,
8 to 10, 14, 49, 54 to 58, 60, 68 and 73, so `level = 72` is not an ngspice
built-in; its `examples/osdi/bsimcmg/` shows the intended route, a
`.model ... BSIMCMG_va` card used through OSDI.

The README of [S2] also points at a user-provided Synopsys enablement
repository (`snishizawa/asap7_snps`); it is not part of the PDK and was
not read.

## 3. sky130: devices outside BSIM4

The primitives are in [S5]. There is no Verilog-A, no OSDI binary and no
compiled model anywhere in the library. The FETs are BSIM4
(`.model ... nmos` / `pmos` with `level = 54`, thousands of binned cards
under `cells/*/`) and belong to epic #16. Everything else:

| Device | Cells and model names | Model and version | Ships as | Licence | Source |
|---|---|---|---|---|---|
| Bipolar transistors | `pnp_05v5` (two sizes), `npn_05v5` (two sizes), `npn_11v0`, and `rf_npn_05v5` as a subcircuit around `npn_05v5` | Gummel-Poon | `.model ... pnp` / `npn` with `level = 1`, one card per size, in `cells/*/*.model.spice` | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S4], [S5], [S9] |
| Switch, flash and SONOS FETs | `special_nfet_latch`, `special_nfet_pass`, `special_nfet_pass_flash`, `special_pfet_pass`, and the SONOS cards `sky130_fd_bs_flash__special_sonosfet_star` and `sky130_fd_bs_flash__special_sonosfet_original` | BSIM3v3 (`level = 49`, `version = 3.2`); `special_nfet_pass_lvt` beside them is BSIM4 4.5 (`level = 54`) | `.model ... nmos` / `pmos` cards in `*.pm3.spice` files | Apache-2.0 (deck); BSD-3-Clause (ngspice BSIM3) | [S4], [S5], [S9] |
| Diodes | `diode_pd2nw_05v5` (`_hvt`, `_lvt`), `diode_pw2nd_05v5` (`_lvt`, `_nvt`), `diode_pd2nw_11v0`, `diode_pw2nd_11v0`, `esd_rf_diode_*`, `nwdiode_top`, the `parasitic__*diode*` set | ngspice junction diode, `level = 3` and `level = 1` | built-in `D` cards and subcircuits in `cells/` and `models/parasitics/` | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S4], [S5], [S9] |
| Resistors | `res_generic_nd`, `res_generic_pd` and siblings, `res_high_po`, `res_xhigh_po`, `res_iso_pw` | none: built-in resistor with sheet-resistance and geometry terms evaluated in the subcircuit | `R` elements with `.model ... r` cards (`rsh`, `tc1r`, `tc2r`, `p2`, `q2`, `p3`, `q3`) inside parameterised subcircuits | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S4], [S5], [S9] |
| Capacitors | `cap_mim_m3`, the `cap_vpp_*` family (48 fixed-size cells), `cap_var_hvt`, `cap_var_lvt` | none: MIM is a built-in `C`; the vertical parallel-plate cells are `C` networks sized by expressions; the varactors are subcircuits around FET cards | built-in `C` (`models/sky130_fd_pr__model__r+c.model.spice` holds 43 `c` cards for parasitics) and subcircuits | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S4], [S5], [S9] |
| Inductors | `ind_03`, `ind_05`, `rf_test_coil1` to `rf_test_coil3` | none: fitted `R`, `L`, `C` network | subcircuits of built-in `R`, `L`, `C` | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S4], [S5], [S9] |
| ESD and RF FET cells | `esd_nfet_*`, `esd_pfet_g5v0d10v5`, `rf_nfet_*`, `rf_pfet_*` | BSIM4 inside a subcircuit with `R` and `C` parasitics | subcircuits (`X`, `M`, `R`, `C`) | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S4], [S5], [S9] |

Across `cells/` and `models/` the element mix is 1072 `X`, 508 `R`,
345 `C`, 112 `M`, 45 `D`, 6 `Q`, one `S` and one `I`: no behavioural
sources. The expressions in the decks use `sqrt`, `abs`, `min`, `pow`,
`pwr`, `exp` and `max`.

## 4. gf180mcu: devices outside BSIM4

The primitives are in [S7] under `models/ngspice/` (`sm141064.ngspice`
for everything except high-voltage devices, `smbb000149.ngspice` for
those, `design.ngspice` for the statistical switches) with an equivalent
`models/xyce/` set. There is no Verilog-A and no compiled model. The
MOSFETs are BSIM4 (`level = 54`, 200 cards) and belong to epic #16.

| Device | Cells and model names | Model and version | Ships as | Licence | Source |
|---|---|---|---|---|---|
| Bipolar transistors | `vnpn_5x5` to `vnpn_0p54x16` (six sizes), `vpnp_5x5`, `vpnp_10x10`, `vpnp_0p42x5`, `vpnp_0p42x10` | Gummel-Poon | `.model ... npn` / `pnp` with `level = 1`, one card per size | Apache-2.0 (deck, GlobalFoundries 2022); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |
| Diodes | `pn_3p3`, `pn_6p0`, `np_3p3`, `np_6p0`, `nwp_3p3`, `nwp_6p0`, `dnwps`, `dnwpw`, `sc_diode`, the `*_junction` set | ngspice junction diode, `level = 3` | built-in `D` cards (29) | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |
| Resistors | `nplus_u`, `nplus_s`, `pplus_u`, `pplus_s`, `nwell`, `npolyf_s`, `npolyf_u`, `ppolyf_s`, `ppolyf_u` (also `_1k`, `_2k`, `_3k`), `rm1` to `rm3`, `tm6k`, `tm9k`, `tm11k`, `tm30k` | none: built-in resistor | subcircuits over `.model ... r` cards (23, named `*_t`) and `d` cards for the body junction | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |
| Capacitors | `mim_1p0ff`, `mim_1p5ff`, `mim_2p0ff` | none: built-in capacitor | subcircuits over `.model ... c` cards | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |
| MOS capacitors | `nmoscap_3p3`, `nmoscap_6p0`, `pmoscap_3p3`, `pmoscap_6p0`, each also `_b` | BSIM4 | subcircuits over `level = 54` cards | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |
| High-voltage MOSFET | `nmos_10p0_asym`, `pmos_10p0_asym` | BSIM4 core (`*_core` cards) with an external drift-region network of `R`, `C` and `D` | subcircuit | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |
| eFuse | `efuse` | none | subcircuit with one `R` whose value depends on a `pblow` parameter | Apache-2.0 (deck); BSD-3-Clause (ngspice) | [S6], [S7], [S9] |

The element mix is 70 `R`, 37 `C`, 30 `X`, 25 `D`, 23 `M` and 10 `Q`; no
behavioural sources. Expressions use `agauss` (137), `abs`, `sqrt`,
`max`, `exp`, `min` and `pow`.

## 5. What ngspice provides without compiled models

Read from the `ngspice-47` source [S9]:

| Device class | How a deck selects it | Note |
|---|---|---|
| Gummel-Poon BJT | `.model ... npn` or `pnp` with no `level`, `level = 1` or `level = 2` | used by SG13G2, sky130 and gf180mcu for their bipolars; ASAP7 has none |
| VBIC | `npn` or `pnp` with `level = 4` or `level = 9` | SG13G2 HBT |
| HICUM level 2 | `npn` or `pnp` with `level = 8` | no PDK here uses it; there is no built-in HICUM level 0 |
| Junction diode, resistor, capacitor, inductor | `D`, `R`, `C`, `L` elements with `.model ... d`, `r`, `c` | the decks use diode `level` 1 and 3 |
| MOSFETs | `.model ... nmos` / `pmos` with `level` in 1 to 6, 8 to 10, 14, 49, 54 to 58, 60, 68, 73 | `level = 54` is the BSIM4 the PDKs use; `level = 49` is BSIM3 |
| BSIM-CMG, PSP, MOSVAR, R3_CMC | not built in | only as compiled code: an OSDI binary (`.spiceinit` line `osdi <file>`, `N` element) or a simulator plugin built from the Verilog-A |
| OSDI loader | `src/osdi/` | the loader itself is part of ngspice; its interface licence is issue #26 |

## 6. Verilog-A feature inventory

Method: `scripts/va-feature-inventory.py` strips `//` and `/* */`
comments and counts regular-expression matches per feature across every
`.va`, `.vams`, `.include` and `.h` file of a model directory. A count is
proof of presence, not a parse: identifiers that contain a keyword as a
whole word are counted, and a feature reached only through a macro is
counted at the macro's definition. Models: the five compiled model
families of SG13G2, plus VBIC 1.3 and the reference BSIM-CMG 107.0.0 that
ASAP7 needs. The last column covers the 61 IHP-authored gnucap wrapper
files in `libs.tech/gnucap/models/`: parameter-set modules around the
same cores and a few simple behavioural devices, not compact models.
Fifty-eight of them carry an Apache-2.0 header; a one-line include and
two small source models have no licence line. Two generated files in that
directory, `capacitor.va` and `resistor.va`, are the only copyleft
files found in any of the four PDKs (AGPL-3.0-or-later, produced from
ngspice's built-in models by a third-party generator); they were not read
and are excluded from the counts. Under `CONTRIBUTING.md` they are opened
only on a `Spec:` issue.

To reproduce, check out [S1] and unpack [S8], then run the script with one
`NAME=path` argument per model, for example:

```
scripts/va-feature-inventory.py \
  "PSP 103.8.2=<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a/psp103" \
  "BSIM-CMG 107.0.0=<BSIMCMG107>/code"
```

| Feature | PSP 103.8.2 | R3_CMC 1.1.2 | MOSVAR 1.3.0 | cap_cmomi | cap_cmomf | VBIC 1.3 | BSIM-CMG 107.0.0 | IHP gnucap wrappers (Apache-2.0 files) |
|---|---|---|---|---|---|---|---|---|
| `` `include `` | 28 | 2 | 3 | 2 | 2 | 3 | 36 | 43 |
| `` `define `` | 167 | 77 | 82 | 0 | 0 | 130 | 33 | 0 |
| `` `undef `` | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 |
| `` `ifdef/`ifndef/`else/`endif `` | 150 | 11 | 57 | 5 | 5 | 97 | 149 | 0 |
| `macro call` | 2048 | 202 | 253 | 1 | 0 | 270 | 210 | 9 |
| `macro line continuation` | 1599 | 376 | 238 | 0 | 0 | 323 | 91 | 324 |
| `module` | 5 | 1 | 1 | 1 | 1 | 6 | 2 | 118 |
| `inout` | 3 | 1 | 1 | 1 | 1 | 3 | 2 | 39 |
| `input` | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 |
| `output` | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| `electrical` | 22 | 4 | 3 | 2 | 1 | 6 | 12 | 51 |
| `discipline decl` | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 |
| `nature decl` | 0 | 0 | 16 | 0 | 0 | 0 | 0 | 0 |
| `branch` | 22 | 8 | 9 | 8 | 1 | 25 | 4 | 0 |
| `port array` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `parameter` | 254 | 37 | 29 | 7 | 6 | 59 | 905 | 655 |
| `localparam` | 0 | 0 | 0 | 4 | 3 | 0 | 0 | 1414 |
| `range from` | 27 | 25 | 18 | 7 | 6 | 42 | 122 | 533 |
| `range inf` | 10 | 6 | 0 | 3 | 3 | 4 | 96 | 155 |
| `attribute (* *)` | 35 | 32 | 25 | 4 | 1 | 27 | 112 | 755 |
| `string type` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `integer type` | 19 | 15 | 12 | 5 | 4 | 27 | 23 | 240 |
| `genvar` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `real type` | 201 | 43 | 52 | 13 | 7 | 69 | 1137 | 1832 |
| `array decl` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `analog block` | 2 | 1 | 1 | 1 | 1 | 2 | 5 | 2 |
| `named block` | 26 | 20 | 14 | 0 | 0 | 20 | 3 | 2 |
| `contribution <+` | 66 | 19 | 26 | 10 | 2 | 46 | 146 | 3 |
| `V()` | 103 | 15 | 27 | 10 | 2 | 40 | 145 | 3 |
| `I()` | 54 | 18 | 23 | 10 | 2 | 43 | 131 | 2 |
| `@(initial_model)` | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| `@(initial_instance)` | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| `@(initial_step)` | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| `@(final_step)` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `@(timer)` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| `@(cross/above/edge)` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `ddt` | 13 | 3 | 3 | 5 | 1 | 11 | 56 | 0 |
| `idt` | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `absdelay` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `transition` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |
| `slew` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `limexp` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `pow` | 72 | 37 | 9 | 0 | 0 | 91 | 37 | 157 |
| `exp` | 67 | 23 | 28 | 0 | 0 | 43 | 13 | 0 |
| `ln/log` | 59 | 10 | 10 | 0 | 0 | 21 | 19 | 3 |
| `sqrt` | 119 | 55 | 36 | 1 | 0 | 29 | 77 | 25 |
| `min/max` | 35 | 0 | 1 | 0 | 0 | 0 | 28 | 0 |
| `abs` | 29 | 10 | 7 | 0 | 0 | 11 | 21 | 34 |
| `floor/ceil` | 1 | 0 | 0 | 2 | 0 | 0 | 0 | 0 |
| `trig` | 0 | 0 | 0 | 0 | 0 | 0 | 31 | 0 |
| `$temperature` | 3 | 3 | 1 | 0 | 0 | 4 | 2 | 6 |
| `$mfactor` | 2 | 1 | 0 | 1 | 1 | 1 | 0 | 2 |
| `$vt` | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 |
| `$limit` | 0 | 0 | 0 | 0 | 0 | 22 | 0 | 0 |
| `$simparam/$param_given/$port_connected` | 2 | 6 | 0 | 0 | 0 | 12 | 5 | 1 |
| `$strobe/$display/$warning/$error/$finish` | 6 | 18 | 10 | 0 | 0 | 2 | 86 | 0 |
| `white_noise` | 9 | 4 | 7 | 0 | 0 | 12 | 11 | 0 |
| `flicker_noise` | 2 | 1 | 0 | 0 | 0 | 3 | 1 | 0 |
| `inf literal` | 159 | 10 | 25 | 3 | 3 | 78 | 96 | 155 |
| `if` | 269 | 107 | 75 | 8 | 0 | 88 | 440 | 2 |
| `else if` | 21 | 7 | 6 | 1 | 0 | 5 | 20 | 1 |
| `case` | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 12 |
| `for` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `while` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `generate` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `?: operator` | 9 | 5 | 6 | 15 | 2 | 21 | 30 | 14 |
| `analog function` | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 |

What the counts say, per model:

- **PSP 103.8.2** (14 files, 7431 lines): five module declarations,
  `PSP103VA` (with an `ifdef`-selected alias `PSP103_VA`),
  `PSPNQS103VA`, the temperature-node variant `PSP103TVA`, and the
  standalone `JUNCAP200`. Heaviest preprocessor use of the set: 167 `define`s, 63
  distinct function-like macros, about 2000 macro calls, 150 conditional
  compilation lines keyed on `SelfHeating`, `NQSmodel`, `OPderiv`,
  `JUNCAP_StandAlone`, `SOAcheck` and the compiler flag `__XYCE__`. One
  `while` loop (finger-number scaling); `idt` with an initial condition;
  `@(initial_model)` and `@(initial_instance)` blocks; `$simparam` and
  `$param_given`.
- **R3_CMC 1.1.2** (2 files, 1647 lines): one four-terminal module with a
  thermal node; `$port_connected`, `$simparam`, `$error` and `$warning`
  for parameter checks; range-constrained parameters throughout.
- **MOSVAR 1.3.0** (4 files, 1668 lines): one three-terminal module; the
  only SG13G2 model that declares `discipline`s and `nature`s itself
  (through the bundled `discipline.h`).
- **cap_cmomi and cap_cmomf** (411 and 167 lines): IHP-written, the only
  two models that use `localparam`; they include the standard
  `disciplines.vams` and `constants.vams` and carry no copies. No
  preprocessor beyond `__XYCE__`. `cap_cmomf` has no `if` and a single
  `ddt`.
- **VBIC 1.3** (3 files, 1957 lines): six modules (three-, four- and
  five-terminal, each with and without a `_va` suffix); the only model
  using `$limit` and `$vt`; selects `__NGSPICE__`, `__OPENVAF__`,
  `__SPECTRE__`, `__XYCE__` and `__VAMS_COMPACT_MODELING__`.
- **BSIM-CMG 107.0.0** (12 files, 6143 lines): two alternative module
  bodies under one name `bsimcmg(d, g, s, e)`, `bsimcmg_main.va` (which
  the two-line `bsimcmg.va` wraps) and `bsimcmg_nqsmod3.va`; the most
  selector macros (`__SHMOD__`, `__NQSMOD1__`, `__NQSMOD2__`,
  `__NQSMOD3__`, `__RGATEMOD__`, `__DEBUG__`, `__OPINFO__`), the most
  `ddt` calls (56),
  the only trigonometric calls, and four `analog function`s of its own
  (bounded exponential and logarithm helpers, which is why `limexp` is
  absent); VBIC has one more (`limRTH`). No event blocks at all.
- **IHP gnucap wrappers** (61 files, 12794 lines): 118 modules that are
  almost entirely `parameter`, `localparam` and `(* attribute *)`
  declarations (1414 `localparam`s, 755 attributes), with two `@(timer)`
  blocks and one `transition`.

Features every one of the seven needs: `` `include `` nesting, the
`` `ifdef `` family, `module` with `inout electrical` ports, `branch`
declarations, `parameter` with `from` ranges including `inf`, `(* ... *)`
attributes, `integer` and `real` types, an `analog` block, `<+`
contributions to `V(...)` and `I(...)`, `ddt`, the `inf` literal and the
`?:` operator.

Features at least one of the seven needs: function-like macros with line
continuation and `undef`, named `begin`/`end` blocks, `if`/`else if`
chains, `case`, one `while` loop, `localparam`, `idt` with an initial
condition, `pow`, `exp`, `ln`, `sqrt`, `min`/`max`, `abs`, `floor`,
trigonometric functions, `analog function`, `discipline` and `nature`
declarations, `$temperature`, `$mfactor`, `$vt`, `$limit`, `$simparam`,
`$param_given`, `$port_connected`, the `$strobe`/`$warning`/`$error`/
`$finish` family, and `white_noise`/`flicker_noise` contributions.

Features none of the seven uses, each backed by a `0` in the table
above: `transition`, `absdelay`, `slew`, `limexp`, `@(timer)`,
`@(cross)`, `@(above)`, `@(final_step)`, `generate`, `for` loops,
arrays, `genvar` and `string` parameters.

Five further features are **not measured**: `$abstime`, `$random`,
`potential()`/`flow()` access, `analysis()` and `bound_step` have no
pattern in `scripts/va-feature-inventory.py`, so this survey makes no
claim about whether any model uses them. Adding a pattern for each and
regenerating the table is the way to turn them into counts.

### R3_CMC and MOSVAR in capsaicin's front end

Read with `capsaicin-verilog-a`'s `resolve` example on 2026-12-29 (#563),
at `IHP-GmbH/IHP-Open-PDK` `e73adb4045731ddec21634146d536380057f6a26`,
with `-I` for `r3_cmc/` and `mosvar/` (R3_CMC includes `discipline.h`,
which sits in `mosvar/`):

```sh
V=<IHP-Open-PDK>/ihp-sg13g2/libs.tech/verilog-a
cargo run -p capsaicin-verilog-a --example resolve -- \
  -I $V/r3_cmc -I $V/mosvar $V/r3_cmc/r3_cmc.va
tools/oracle/sg13-passives
```

| File | Diagnostics | What | Kind |
|---|---|---|---|
| `r3_cmc/r3_cmc.va` | 0 | the module emits; the two branches whose potential a contribution fixes are unknowns of the block, `flow(b_re1)` and `flow(b_re2)` | none |
| `mosvar/mosvar.va` | 0 | the module emits; its flow read at line 860 is an unknown of the block, `flow(s_rgs)` | none |

Before #549 the same command reported 25 diagnostics on R3_CMC and 2 on
MOSVAR; the 19 and the 1 it no longer reports were the simulation control
tasks and `$port_connected`, and no diagnostic took their place. Since #564
`$simparam` in a parameter default lowers too, resolved when the model is
bound, which removed the four `invalid_declaration` diagnostics of R3_CMC
(the `SIMPAR*` macros, `r3_cmc_macros.include:189` to `192`). Since #563 the
two contributions that fix a branch potential in R3_CMC, at lines 753 and
758, lower as potential sources that a parameter switches (`V(b_re1)`,
`V(b_re2)`), and MOSVAR's flow read lowers. With both changes, the `emit`
example reports no diagnostic for either file at the same revision.

Run `tools/oracle/sg13-passives` to reproduce the differential checks on
the original sources. The `rsil`, `rhigh` and `rppd` decks use the
`res_typ` cards. A second `rhigh` selects the alternative contact
equations at the same geometry. The 27 °C self-heated `rhigh` at 0.1 V
with three copies rises 0.232 K. The varactor deck uses the MOSVAR
card from `sg13g2_svaricaphv_mod.lib` with typical process multipliers,
and places a single compact device. The same command checks the complete
`sg13_hv_svaricap` against ngspice with both MOSVARs, the diode and the
surrounding passives. [Wrapper wiring, geometries and measured port response](verilog-a.md#the-complete-sg13g2-varactor).

On an Intel Core Ultra 7 155H, Linux x86-64, one simulation thread,
ngspice 47 and openvaf-r v24.0.2mob, the maximum errors were
4.34e-18 A in resistor current, 7.58e-29 F in varactor capacitance
and 1.64e-10 A in ramp current. The corresponding absolute/relative
allowances were 1e-15 A / 1e-9, 1e-28 F / 1e-9 and 1e-12 A / 5e-4.
The other observables and the rule for combining the allowances are in
[the R3_CMC and MOSVAR comparison](verilog-a.md#r3_cmc-and-mosvar).

## 7. Deck-level features

A netlist reader meets these in the four PDKs' decks:

- SG13G2: `.if`/`.else`/`.endif`, `.lib` sections, `agauss`/`gauss`,
  expressions with `floor`, `max`, ternaries, the `N` element for OSDI
  models, `osdi` lines in `.spiceinit`, one voltage-dependent resistor
  expression in the varactor cell.
- sky130: `.lib`-sectioned corners (`models/sky130.lib.spice`), `.param`
  arithmetic and ternaries inside subcircuits, BSIM3 (`level = 49`) and
  BSIM4 (`level = 54`) cards.
- gf180mcu: `.lib` sections per device family and statistical variant,
  `agauss`, BSIM4 (`level = 54`) cards.
- ASAP7: plain HSPICE cards with no sections or expressions; `level = 72`
  is not an ngspice level.

## 8. What this changes for the route decision

These are the facts issue #27 starts from; none of them picks a route.

- The Verilog-A a compiler must handle for SG13G2 is preprocessor-heavy
  but behaviourally simple: no event-driven constructs, no arrays, no
  loops except one `while`.
- ASAP7 needs exactly one Verilog-A model, BSIM-CMG 107.0.0, with a fixed
  selector set (section 2). The CMC standard statement shipped beside its
  reference code carries a naming condition the code headers do not repeat
  (section "Revisions read").
- SG13G2's HBT is a built-in VBIC in both decks it ships for; supporting
  SG13G2 does not require HICUM.
- The OSDI binaries SG13G2 uses are produced at install time from
  permissively licensed sources; the interface they are loaded through is
  the subject of issue #26.
- sky130 and gf180mcu add nothing to the Verilog-A question: built-in
  primitives and BSIM4 (plus BSIM3 for a few sky130 cells) cover them.

## Not verified

- Whether current OpenVAF, or any other compiler, accepts each of the
  seven sources unmodified; only the IHP pins (OpenVAF 23.5.0, ngspice 43,
  Xyce 7.8) are recorded, and nothing was compiled for the survey. Compiled
  since, on 2026-12-18 (#248): PSP 103.8.2 and BSIM-CMG 107.0.0, by
  OpenVAF-Reloaded `v24.0.2mob` for the oracle ([`tools/oracle/README.md`](../tools/oracle/README.md)),
  the latter after the two edits the pdks bootstrap records; the other
  five sources remain uncompiled here.
- Whether the OSDI-compiled BSIM-CMG route shown in the ngspice example
  reproduces ASAP7's HSPICE results.
- The contents of the Synopsys enablement repository the ASAP7 README
  links to.
- The exact VBIC revision the simulator built-ins implement; only the
  deck's header ("VBIC (Rev.1.15)") was read.
- Versions of the sky130 and gf180mcu libraries newer than the pins in
  [S4] and [S6]; the sky130 primitives pin dates from 2020.
