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
| sky130 model library | SkyWater `sky130_fd_pr` device models, installed by open_pdks `sky130A`; the oracle harness runs them in the pinned ngspice ([`docs/models.md`](models.md)) | Apache-2.0 | 2026-12-15 | Permissive: model files and source may be read and used as the oracle's input; nothing is vendored into this tree | open_pdks `f6eeac7`, `sky130_fd_pr` `403964dc` | — |
| gf180mcu model library | GlobalFoundries `gf180mcu_fd_pr` device models; the oracle harness runs them in the pinned ngspice ([`docs/models.md`](models.md)) | Apache-2.0 | 2026-12-15 | Permissive: model files and source may be read and used as the oracle's input; nothing is vendored into this tree | `gf180mcu_fd_pr` `b6866b82` | — |
| SkyWater sky130 primitives (`sky130_fd_pr`) | The sky130 PDK's primitive device models; the corpus's `sky130` decks run on them | Apache-2.0, by the repository and file headers | 2026-12-15 | Read; fetched by reference at a pinned commit and never copied into the repository | `f62031a1be9aefe902d6d54cddd6f59b57627436` | — |
| GlobalFoundries gf180mcu primitives (`gf180mcu_fd_pr`) | The gf180mcu PDK's ngspice model files; the corpus's `gf180mcu` decks run on them | Apache-2.0, by the repository and file headers | 2026-12-15 | Read; fetched by reference at a pinned commit and never copied into the repository | `b6866b82e2bd560a29f3576c19106ff7b8b41b10` | — |
| IHP-Open-PDK (SG13G2) | The SG13G2 PDK's ngspice models; the corpus's `sg13g2` decks run on its HBT, diode and MIM models | Apache-2.0, by the repository's `LICENSE` | 2026-12-15 | Read; fetched by reference at a pinned commit and never copied into the repository | `5cccb161f7492697cfa52eb14dc03beb00bdca9e` | — |
| open_pdks | Installer that builds the `sky130A` tree; read to see how it treats the primitive cells the corpus fetches upstream | Apache-2.0, by the repository | 2026-12-15 | Read; nothing copied | `master`, 2026-12-15 | — |
| 2AMLogic/pdks | Sibling repository that pins ngspice and seven open PDKs; consulted for the upstream revisions and file digests it records, which the corpus re-derived independently | MIT | 2026-12-15 | Read; nothing copied | the commit [`tools/oracle/ngspice.lock`](../tools/oracle/ngspice.lock) names | — |
| VACASK | Verilog-A simulator | AGPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF (pascalkuthe) | Verilog-A compiler | GPL-3.0-or-later, by the owner's statement of 2023-09-02 ([`docs/osdi.md`](osdi.md)) | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF-Reloaded | Community fork of OpenVAF that maintains the OSDI 0.5 header; a separate rights holder for its additions ([`docs/osdi.md`](osdi.md)) | GPL-3.0, by its README | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | branch `mob`, tree `74ac5a66` | — |
| OSDI specification | The Open Source Device Interface: the binary interface between a simulator and OpenVAF-compiled models ([`docs/osdi.md`](osdi.md)) | Copyright © 2022 SemiMod GmbH, all rights reserved; no licence granted | 2026-12-15 | Read as documentation; not redistributed, its text not copied | version 0.3, working draft of 2022-07-27 | — |
| Xyce | Parallel circuit simulator | GPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| SuiteSparse KLU | Sparse LU library; the solver literature named in the README | LGPL | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| Nagel, SPICE2: A Computer Program to Simulate Semiconductor Circuits (UCB/ERL M520, 1975) | Published formulation of modified nodal analysis, cited by [`docs/mna.md`](mna.md) | Copyright held by its authors or publisher; all rights reserved, no licence granted | 2026-12-15 | Cited only; not opened for #14, not copied or redistributed | — | — |
| Vlach and Singhal, Computer Methods for Circuit Analysis and Design (Van Nostrand Reinhold, 1983) | Textbook formulation of modified nodal analysis and its stamps, cited by [`docs/mna.md`](mna.md) | Copyright held by its authors or publisher; all rights reserved, no licence granted | 2026-12-15 | Cited only; not opened for #14, not copied or redistributed | — | — |

- **Date read** is the day a source was read for a specification, or the
  day its licence was last checked. The two MNA references record the day
  their licence position was checked: neither text was opened for the
  assembly work (#14), which follows the textbook formulation, and the
  rows record where a reader finds it.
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

## BSIM4

Phase 1 of epic #16. What the model cards declare, and what that enables,
is in [`bsim4.md`](bsim4.md). The archives are the ones linked from
`bsim.berkeley.edu/models/bsim4/`.

| Source | What it is | Licence | Date read | Access | Revision read | Spec produced |
|---|---|---|---|---|---|---|
| BSIM4.5.0 manual: *BSIM4.5.0 MOSFET Model — User's Manual*, BSIM Group, UC Berkeley | Equations, the complete parameter list (Appendix A) and the extraction method for the version every sky130 and gf180mcu card but seven declares. Released 2005-07-29. | © 2004 The Regents of the University of California. Distributed under the University's BSIM terms (the *Agreement for Use of BSIM* row below). | 2026-12-15 | Yes. Read freely and cite it in the code. | `BSIM450.zip`, SHA-256 `2d0bc2496bf9b9c18dd2f790c679bfa76426fcac4a1691688fcb6a80a590f3e8`: `doc/BSIM450_Manu.tar` (twenty PDFs) and `doc/BSIM450_Enhancement.pdf` | — |
| BSIM4.6.0 manual: *BSIM4.6.0 MOSFET Model — User's Manual* | The manual for the cards that declare `version = 4.6`. Its Appendix A.1 is still headed "BSIM4.5.0 Model Selectors/Controllers" and gives the `version` default as 4.5.0. Released 2006-12-13. | © 2006 The Regents of the University of California, BSIM terms. | 2026-12-15 | Yes. | `BSIM460.zip`, SHA-256 `f7a4f1543ad4b24df0e3292ec06b18a0c68ff0114fc6dd0d42cbddb6a1778147`: `doc/BSIM460_Manual.pdf` | — |
| BSIM4.6.1 manual: *BSIM4.6.1 Manual* | Adds the `mtrlmod` and `cvchargemod` selectors and their parameters. Released 2007-05-18. | © 2007 The Regents of the University of California, BSIM terms. | 2026-12-15 | Yes. | `BSIM461.zip`, SHA-256 `21a0f779e5f999a933131bf115a1fcf51065bbcbc9ace1a1a5d99dc04af33ac4`: `doc/BSIM461_Manual.pdf` | — |
| BSIM4.6.2 manual: *BSIM4.6.2 Manual* | The manual for the one card that declares `version = 4.62` (sky130 `pfet_20v0`). Adds `mobmod = 3`. Released 2008-07-31. | © 2008 The Regents of the University of California, BSIM terms. | 2026-12-15 | Yes. | `BSIM462.zip`, SHA-256 `73e71866d29f1702c72aa2bfae2d6043fd5eb7a178695c5257981ec19e44b6b2`: `doc/BSIM462_Manual.pdf` | — |
| BSIM4.6.4 manual with the BSIM4.6.3 and BSIM4.6.5 release notes | The last manual of the 4.6 line plus the two bug-fix notes after it. ngspice-47 evaluates every `version = 4.6.x` card with the BSIM4.6.5 code, so these describe what the oracle does to the seven cards that declare 4.6 or 4.62. 4.6.3 released 2008-09-19, 4.6.4 2009-04-17, 4.6.5 2009-09-09. | © 2009 The Regents of the University of California, BSIM terms. | 2026-12-15 | Yes. | `BSIM464.zip`, SHA-256 `f2535c72115c9178fac65aa946d7ac1011c80ea84b9463a04ca8162cdfd82654`: `BSIM464_Manual.pdf`. `BSIM463.zip`, SHA-256 `c83682caeb7ca07d2e448e9e6f8ce7cc1281eae8eb60511869beba6cf4a87933`, and `BSIM465.zip`, SHA-256 `2943de55d5482d9ab83e0118ee9024ac1ccbaefb77df73f8363dadfa833af346`: release notes only | — |
| BSIM4 reference implementation: the C sources in the same archives (`src/` of `BSIM450.zip` to `BSIM465.zip`) and their file headers | Berkeley's own code for the model. | University of California BSIM terms: `B4TERMS_OF_USE` in each archive, in substance the text published as the *Agreement for Use of BSIM*. No identifier in the SPDX list matches the text; the nearest listed, `HPND-UC` and `HPND-UC-export-US`, lack its no-charge and acknowledgement conditions. Permissive and not copyleft: modification, copying and redistribution are granted with four conditions (no charge for the University's code itself, acknowledgement of the BSIM Group, United States export rules, copyright notice kept). | 2026-12-15 | No. Not opened. The terms are neither one of the licences the `CONTRIBUTING.md` table lets implementers read for design ideas nor copyleft, so neither the table row nor the spec route covers them today. Documentation only until an operator adds the terms to the table. | — | — |
| ngspice-47 BSIM4 device code: `src/spicelib/devices/bsim4`, `bsim4v5`, `bsim4v6` and `bsim4v7` in `github.com/ngspice/ngspice` | The oracle's implementation, imported from the Berkeley releases: four directories for the four releases the ngspice manual lists. | Each directory ships a `B4TERMS_OF_USE` (University of California BSIM terms). ngspice's `COPYING` lists no exception for them and says Modified BSD applies to every file not listed. The two statements disagree; this register applies the stricter one. | 2026-12-15 | No. Not opened. Same status as the reference implementation, and the same open decision. ngspice is run as the oracle, never read for this model. | Commit `a80f6e3e95d51534905b1f23410a951802666656` (2026-08-11): the four directories' file lists, their `B4TERMS_OF_USE` files and `COPYING`; no code | — |
| ngspice-47 user manual, section 7.6.3.4 "BSIM4 model (levels 14, 54)" and section 12.10.4 | Which Berkeley release each `version` value selects in the oracle, and what an omitted `version` means. | CC-BY-SA-4.0 | 2026-12-15 | Yes. Documentation. | `ngspice-47-manual.pdf` from `ngspice.sourceforge.io/docs.html`, SHA-256 `6be9ad36be99dc3234dc44464cce6a38ba2e98266539dda5bae3212752e036ca` | — |
| *Agreement for Use of BSIM* | The licence under which the BSIM Group publishes every BSIM release, code and documentation. | This is the licence. | 2026-12-15 | Yes. | `bsim.berkeley.edu/agreement-for-bsim-use/` | — |
| sky130 model cards: `github.com/fossi-foundation/skywater-pdk-libs-sky130_fd_pr`, directories `models/` and `cells/` | The BSIM4 cards of every sky130 MOSFET, with the corner, mismatch and binning files. | Apache-2.0 | 2026-12-15 | Yes. PDK data, not simulator code: read it, simulate from it and cite the commit. | Commit `403964dc7f9cca5ec1a8cc7b4f2a6f532b781676` (2026-01-12) | — |
| gf180mcu model cards: `github.com/fossi-foundation/globalfoundries-pdk-libs-gf180mcu_fd_pr`, `models/ngspice/sm141064.spice` and `smbb000149.spice` | The BSIM4 cards of every gf180mcu MOSFET. | Apache-2.0 | 2026-12-15 | Yes. PDK data: read it, simulate from it and cite the commit. | Commit `b6866b82e2bd560a29f3576c19106ff7b8b41b10` (2026-07-02) | — |
| open_pdks: `github.com/RTimothyEdwards/open_pdks` | The PDK installer whose `sky130A` and `gf180mcuC` builds produce the model files the oracle decks load (`libs.tech/ngspice/sky130.lib.spice` and the gf180mcu equivalents); [`bsim4.md`](bsim4.md) compares the `sky130A` build with the pinned model-card commit. | Apache-2.0, by its `LICENSE` at the revision read | 2026-12-15 | Yes. Installer and build scripts used to obtain PDK data; the data is read and simulated from, and the installer's source is not copied. | Tag `1.0.605`, commit `f6eeac7dad085ffcc829ccfd721f7b4ce39edcf7` | — |
