# Sources register

One row per external source this project has consulted: what it is, its
licence, when it was read, and what may be opened, the source itself or
only its papers and documentation. The rule behind the **Access** column
is the one hard rule in [`CONTRIBUTING.md`](../CONTRIBUTING.md); this file
is the register and holds no rules.

| Source | What it is | Licence | Date read | Access | Revision read | Spec produced |
|---|---|---|---|---|---|---|
| ngspice | Reference simulator and differential-test oracle | BSD-3-Clause, except for the paths in the ngspice note below | 2026-12-15 | Source may be read for design ideas outside the LGPL, GPL and MPL paths in the note below, which are opened only through the spec route; do not copy or transliterate | `ngspice/ngspice` (GitHub mirror of the SourceForge repository) at `ngspice-47` (`a80f6e3e95d51534905b1f23410a951802666656`), `COPYING` | `pdk-models.md` section 5 |
| EEspice | Circuit simulator, studied as prior art | MIT | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `eelab-dev/EEspice` `main` at `44f485fed1c49b9dec525d3a15b720a1658e23b0`, `LICENSE` | — |
| zams | Rust simulator engine | Apache-2.0, except for the bundled files in the zams note below | 2026-12-15 | Source may be read for design ideas outside the MPL-2.0 test-fixture files in the zams note below, which are opened only through the spec route; do not copy or transliterate | `ds54e/zams` at `v0.4.2` (`e819f20185bee46adfc12fa92e3ee7596c3f8b5b`), `LICENSE` | — |
| electronsim | Rust simulator engine | MIT | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `su3co/electronsim` at `v0.1.2` (`443896fb74414e07d9d4f949b20c1d366a06f98e`), `LICENSE` | — |
| sindr | Rust simulator engine | MIT OR Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `steffendybvik/sindr-rs` at commit `b90cd7fcf4f81af2bcfd95cc81eba8634a53cd33` (tip of the 0.3.2 release PR branch; `v0.3.2` itself is the later squash commit `33ccd4b8d0c2896798a67a95343a4cbce4759558`), `LICENSE-MIT` and `LICENSE-APACHE` | — |
| rgspice | Rust simulator engine | BSD-3-Clause | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `simonbethke/rgspice` `main` at `1e2588c90f1441c0ae928259dda2d060ab076cc2`, `LICENSE` | — |
| faer | Rust linear-algebra library; its sparse LU is the permissive candidate in the solver comparison (#15) | MIT | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `sarah-quinones/faer-rs` at `faer-v0.24.4` (`0539947ffb757a739d7e703a7d2fa0c792a909c1`), `LICENSE` | — |
| VACASK | Verilog-A simulator | AGPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF (pascalkuthe) | Verilog-A compiler | GPL-3.0-or-later, by the owner's statement of 2023-09-02 ([`docs/osdi.md`](osdi.md)) | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF-Reloaded | Community fork of OpenVAF that maintains the OSDI 0.5 header; a separate rights holder for its additions ([`docs/osdi.md`](osdi.md)) | GPL-3.0, by its README | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | branch `mob`, tree `74ac5a66` | — |
| OSDI specification | The Open Source Device Interface: the binary interface between a simulator and OpenVAF-compiled models ([`docs/osdi.md`](osdi.md)) | Copyright © 2022 SemiMod GmbH, all rights reserved; no licence granted | 2026-12-15 | Read as documentation; not redistributed, its text not copied | version 0.3, working draft of 2022-07-27 | — |
| Xyce | Parallel circuit simulator | GPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| SuiteSparse KLU | Sparse LU library; the solver literature named in the README | LGPL | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |

- **Date read** is the day a source was read for a specification, or the
  day its licence was last checked.
- **Revision read** is where the row's facts were last read. A licence
  check records the repository, the revision (a release tag, or a branch
  head where the project publishes no release) and the licence file it
  read. A reading session under the spec route (step 6 of
  `CONTRIBUTING.md`) records the revision it read for a specification,
  and **Spec produced** is filled by that session. A paper or a model
  manual read there gets its own row.
- **ngspice's exceptions.** `COPYING` at `ngspice-47` gives the Modified
  BSD licence to all source, test and example files except: `src/tclspice.c`
  and `src/maths/KLU`, LGPLv2; `src/frontend/numparam`, LGPLv2 or newer;
  `src/xspice/icm/table`, GPLv2 or newer; `src/osdi`, MPLv2.0
  ([`docs/osdi.md`](osdi.md)); `src/maths/sparse`, an unnamed MIT licence;
  `m4`, unnamed and DFSG-compatible; `src/spicelib/devices/ndev` and the
  rest of `src/xspice`, public domain. The manual is CC-BY-SA v4.0. The
  `CONTRIBUTING.md` table has no row for MPL-2.0, so the ngspice row above
  applies the copyleft rule to `src/osdi`.
- sindr's licence is a dual licence: `Cargo.toml` at `b90cd7f` says
  `MIT OR Apache-2.0` (as it does at `v0.3.2`, `33ccd4b`), so a reader takes either.
- zams is Apache-2.0 throughout except for bundled files that carry their
  upstream's licence, per its `REUSE.toml` at `v0.4.2`: libm-derived kernels
  (MIT), OSDI headers in its test fixtures (MPL-2.0) and a BSIM4 checksum
  list (ECL-2.0).
  The MPL-2.0 fixture files are treated as ngspice's `src/osdi` is: the
  copyleft rule applies to them.
- rgspice is a port of ngspice and declares BSD-3-Clause for its whole
  tree. Its directory layout shows no port of ngspice's LGPL, GPL or MPL
  paths, but its file contents were not audited for them.

## PDKs and compact models

Read for [`pdk-models.md`](pdk-models.md) (survey of 2026-12-15). Rows use the
columns above; **Spec produced** names the document the reading produced, here
a survey rather than a specification, and "Not used" where the file was
opened only to record its licence.

| Source | What it is | Licence | Date read | Access | Revision read | Spec produced |
|---|---|---|---|---|---|---|
| `IHP-GmbH/IHP-Open-PDK` | SG13G2 and SG13CMOS5L open PDK: decks, Verilog-A sources, install scripts | Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `e73adb4045731ddec21634146d536380057f6a26` (branch `main`, 2026-11-10) | `pdk-models.md` section 1 |
| `The-OpenROAD-Project/asap7` | ASAP7 PDK superproject, version 1.7 | BSD-3-Clause | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `d24f8b857ff74cf5b21ab18a7e1b11a3954c449b` (branch `main`, 2025-03-12) | `pdk-models.md` section 2 |
| `The-OpenROAD-Project/asap7_pdk_r1p7` | ASAP7 device models (`models/hspice/*.pm`) | BSD-3-Clause | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `58d72c9d291e186a77468586ab0c43d8a21eda6a` (submodule pin of the superproject, 2024-07-18) | `pdk-models.md` section 2 |
| `google/skywater-pdk` | sky130 superproject | Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `7198cf647113f56041e02abf3eb623692820c5e1` (branch `main`, 2023-05-29) | `pdk-models.md` section 3 |
| `google/skywater-pdk-libs-sky130_fd_pr` | sky130 primitives: model decks and cells | Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `f62031a1be9aefe902d6d54cddd6f59b57627436` (submodule pin `latest`, also tag `v0.20.1`, 2020-11-10) | `pdk-models.md` section 3 |
| `google/gf180mcu-pdk` | GF180MCU superproject | Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `de3240d7529a6970437ac3344820aaae7839f215` (branch `main`, 2023-05-31) | `pdk-models.md` section 4 |
| `google/globalfoundries-pdk-libs-gf180mcu_fd_pr` | GF180MCU primitives: model decks | Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `9f992d5a9186d1f7820c58f039c484ad35b2edea` (submodule pin `latest`, 2023-05-31) | `pdk-models.md` section 4 |
| BSIM-CMG 107.0.0 package, BSIM Group, UC Berkeley (`BSIMCMG107.0.0_20130712.tar.gz`) | Reference Verilog-A, technical manual and HSPICE benchmark decks for the model ASAP7 declares | Code: CMC in-code statement, University of California, in every code file (agreed 2012-09-11), plus the CMC standard statement as a PDF (agreed 2012-01-31) that also restricts the name BSIM-CMG to implementations matching the standard code. Manual: copyright 2013 The Regents of the University of California. | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate; under the statement's conditions | `sha256:315fa1cf6d52648b95acfdb0d9127605c51c46ebb72e073f470d2164deb7759d` (released 2013-07-12) | `pdk-models.md` sections 2 and 6 |
| PSP 103.8.2 and JUNCAP 200.6.2 Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/psp103/` | NXP, TU Delft and CEA compact model vendored by the PDK | CMC in-code statement (NXP Semiconductors, Delft University of Technology, CEA) | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate; under the statement's conditions | `e73adb4045731ddec21634146d536380057f6a26`; header version 103.8.2 (PSP) and 200.6.2 (JUNCAP), June 2022 | `pdk-models.md` sections 1 and 6 |
| MOSVAR 1.3.0 Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/mosvar/` | Arizona State University and Si2 MOS varactor model vendored by the PDK | CMC in-code statement (Arizona State University, Silicon Integration Initiative) | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate; under the statement's conditions | `e73adb4045731ddec21634146d536380057f6a26`; header version 1.3.0, July 2015 | `pdk-models.md` sections 1 and 6 |
| R3_CMC 1.1.2 Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/r3_cmc/` | Si2 compact resistor model with IHP modifications | ECL-2.0 (original model, Copyright 2020 Silicon Integration Initiative); Apache-2.0 (IHP modifications, 2025) | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `e73adb4045731ddec21634146d536380057f6a26`; CMC release 2023-06-16, public release 2024-12-16 | `pdk-models.md` sections 1 and 6 |
| VBIC 1.3 Verilog-A and Si2 CMC macro files, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/vbic_1p3/` | VBIC 1.3 reference model vendored by the PDK | ECL-2.0 (the directory's `LICENSE.txt`) | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `e73adb4045731ddec21634146d536380057f6a26`; header version 1.3 | `pdk-models.md` sections 1 and 6 |
| `cap_cmomi` and `cap_cmomf` Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/` | IHP-authored metal-oxide-metal capacitor models | Apache-2.0 (Copyright 2026 IHP PDK Authors) | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `e73adb4045731ddec21634146d536380057f6a26` | `pdk-models.md` sections 1 and 6 |
| `discipline.h`, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/mosvar/` | Verbatim copy of the Accellera `disciplines.vams` 2.4.0 | Accellera Verilog-AMS: verbatim copies may be used and distributed without restriction; other uses need Accellera IP Committee permission | 2026-12-15 | Verbatim copies only | `e73adb4045731ddec21634146d536380057f6a26` | `pdk-models.md` section 6 |
| `capacitor.va` and `resistor.va`, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/gnucap/models/` | Verilog-A generated from ngspice's built-in models by the Verilog-A Distiller; header read to record the licence only | AGPL-3.0-or-later (Copyright 2025 Arpad Buermen) | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | `e73adb4045731ddec21634146d536380057f6a26` | Not used; excluded from the feature inventory in `pdk-models.md` section 6 |
