# Sources register

One row per external source consulted: what it is, the revision read, its
licence, the date it was read, and whether its source may be read or only
its papers and manuals. The rule is in `CONTRIBUTING.md`; this file is the
single register. Add a row before opening a source, not after.

Columns: **Source may be read?** says what this project may open. "Yes"
means the source is permissively licensed and may be read for facts and
design ideas, never copied or transliterated. "Manuals and papers only"
means the source is copyleft or unlicensed and only its documentation is in
bounds. **Used for** names the document or spec the reading produced.

## Simulators, solvers and model compilers

Rows for the projects in the `CONTRIBUTING.md` table are added with the
rest of the project foundation.

## PDKs and compact models

Read for [`pdk-models.md`](pdk-models.md) (survey of 2026-12-15).

| Source | What it is | Revision | Licence | Date read | Source may be read? | Used for |
|---|---|---|---|---|---|---|
| `IHP-GmbH/IHP-Open-PDK` | SG13G2 and SG13CMOS5L open PDK: decks, Verilog-A sources, install scripts | `e73adb4045731ddec21634146d536380057f6a26` (branch `main`, 2026-11-10) | Apache-2.0 | 2026-12-15 | Yes | `pdk-models.md` section 1 |
| `The-OpenROAD-Project/asap7` | ASAP7 PDK superproject, version 1.7 | `d24f8b857ff74cf5b21ab18a7e1b11a3954c449b` (branch `main`, 2025-03-12) | BSD-3-Clause | 2026-12-15 | Yes | `pdk-models.md` section 2 |
| `The-OpenROAD-Project/asap7_pdk_r1p7` | ASAP7 device models (`models/hspice/*.pm`) | `58d72c9d291e186a77468586ab0c43d8a21eda6a` (submodule pin of the superproject, 2024-07-18) | BSD-3-Clause | 2026-12-15 | Yes | `pdk-models.md` section 2 |
| `google/skywater-pdk` | sky130 superproject | `7198cf647113f56041e02abf3eb623692820c5e1` (branch `main`, 2023-05-29) | Apache-2.0 | 2026-12-15 | Yes | `pdk-models.md` section 3 |
| `google/skywater-pdk-libs-sky130_fd_pr` | sky130 primitives: model decks and cells | `f62031a1be9aefe902d6d54cddd6f59b57627436` (submodule pin `latest`, also tag `v0.20.1`, 2020-11-10) | Apache-2.0 | 2026-12-15 | Yes | `pdk-models.md` section 3 |
| `google/gf180mcu-pdk` | GF180MCU superproject | `de3240d7529a6970437ac3344820aaae7839f215` (branch `main`, 2023-05-31) | Apache-2.0 | 2026-12-15 | Yes | `pdk-models.md` section 4 |
| `google/globalfoundries-pdk-libs-gf180mcu_fd_pr` | GF180MCU primitives: model decks | `9f992d5a9186d1f7820c58f039c484ad35b2edea` (submodule pin `latest`, 2023-05-31) | Apache-2.0 | 2026-12-15 | Yes | `pdk-models.md` section 4 |
| BSIM-CMG 107.0.0 package, BSIM Group, UC Berkeley (`BSIMCMG107.0.0_20130712.tar.gz`) | Reference Verilog-A, technical manual and HSPICE benchmark decks for the model ASAP7 declares | `sha256:315fa1cf6d52648b95acfdb0d9127605c51c46ebb72e073f470d2164deb7759d` (released 2013-07-12) | Code: CMC in-code statement, University of California, in every code file (agreed 2012-09-11), plus the CMC standard statement as a PDF (agreed 2012-01-31) that also restricts the name BSIM-CMG to implementations matching the standard code. Manual: copyright 2013 The Regents of the University of California. | 2026-12-15 | Yes, under the statement's conditions | `pdk-models.md` sections 2 and 6 |
| PSP 103.8.2 and JUNCAP 200.6.2 Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/psp103/` | NXP, TU Delft and CEA compact model vendored by the PDK | `e73adb4045731ddec21634146d536380057f6a26`; header version 103.8.2 (PSP) and 200.6.2 (JUNCAP), June 2022 | CMC in-code statement (NXP Semiconductors, Delft University of Technology, CEA) | 2026-12-15 | Yes, under the statement's conditions | `pdk-models.md` sections 1 and 6 |
| MOSVAR 1.3.0 Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/mosvar/` | Arizona State University and Si2 MOS varactor model vendored by the PDK | `e73adb4045731ddec21634146d536380057f6a26`; header version 1.3.0, July 2015 | CMC in-code statement (Arizona State University, Silicon Integration Initiative) | 2026-12-15 | Yes, under the statement's conditions | `pdk-models.md` sections 1 and 6 |
| R3_CMC 1.1.2 Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/r3_cmc/` | Si2 compact resistor model with IHP modifications | `e73adb4045731ddec21634146d536380057f6a26`; CMC release 2023-06-16, public release 2024-12-16 | ECL-2.0 (original model, Copyright 2020 Silicon Integration Initiative); Apache-2.0 (IHP modifications, 2025) | 2026-12-15 | Yes | `pdk-models.md` sections 1 and 6 |
| VBIC 1.3 Verilog-A and Si2 CMC macro files, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/vbic_1p3/` | VBIC 1.3 reference model vendored by the PDK | `e73adb4045731ddec21634146d536380057f6a26`; header version 1.3 | ECL-2.0 (the directory's `LICENSE.txt`) | 2026-12-15 | Yes | `pdk-models.md` sections 1 and 6 |
| `cap_cmomi` and `cap_cmomf` Verilog-A, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/` | IHP-authored metal-oxide-metal capacitor models | `e73adb4045731ddec21634146d536380057f6a26` | Apache-2.0 (Copyright 2026 IHP PDK Authors) | 2026-12-15 | Yes | `pdk-models.md` sections 1 and 6 |
| `discipline.h`, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/verilog-a/mosvar/` | Verbatim copy of the Accellera `disciplines.vams` 2.4.0 | `e73adb4045731ddec21634146d536380057f6a26` | Accellera Verilog-AMS: verbatim copies may be used and distributed without restriction; other uses need Accellera IP Committee permission | 2026-12-15 | Verbatim copies only | `pdk-models.md` section 6 |
| `capacitor.va` and `resistor.va`, in `IHP-GmbH/IHP-Open-PDK` at `ihp-sg13g2/libs.tech/gnucap/models/` | Verilog-A generated from ngspice's built-in models by the Verilog-A Distiller; header read to record the licence only | `e73adb4045731ddec21634146d536380057f6a26` | AGPL-3.0-or-later (Copyright 2025 Arpad Buermen) | 2026-12-15 | No: copyleft, opened only on a `Spec:` issue | Not used; excluded from the feature inventory in `pdk-models.md` section 6 |
| `ngspice/ngspice` | Device list, `.model` level dispatch and OSDI examples, read to learn which models are built in | `a80f6e3e95d51534905b1f23410a951802666656` (tag `ngspice-47`, 2026-08-11) | BSD-3-Clause | 2026-12-15 | Yes | `pdk-models.md` section 5 |
