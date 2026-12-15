# Sources register

One row per external source this project has consulted: what it is, its
licence, when it was read, and what may be opened, the source itself or
only its papers and documentation. The rule behind the **Access** column
is the one hard rule in [`CONTRIBUTING.md`](../CONTRIBUTING.md); this file
is the register and holds no rules.

| Source | What it is | Licence | Date read | Access | Revision read | Spec produced |
|---|---|---|---|---|---|---|
| ngspice | Reference simulator and differential-test oracle | BSD-3-Clause, except for the paths in the ngspice note below | 2026-12-15 | Source may be read for design ideas outside the LGPL, GPL and MPL paths in the note below, which are opened only through the spec route; do not copy or transliterate | `ngspice/ngspice` (GitHub mirror of the SourceForge repository) at `ngspice-47` (`a80f6e3e95d51534905b1f23410a951802666656`), `COPYING` | — |
| EEspice | Circuit simulator, studied as prior art | MIT | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `eelab-dev/EEspice` `main` at `44f485fed1c49b9dec525d3a15b720a1658e23b0`, `LICENSE` | — |
| zams | Rust simulator engine | Apache-2.0, except for the bundled files in the zams note below | 2026-12-15 | Source may be read for design ideas outside the MPL-2.0 test-fixture files in the zams note below, which are opened only through the spec route; do not copy or transliterate | `ds54e/zams` at `v0.4.2` (`e819f20185bee46adfc12fa92e3ee7596c3f8b5b`), `LICENSE` | — |
| electronsim | Rust simulator engine | MIT | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `su3co/electronsim` at `v0.1.2` (`443896fb74414e07d9d4f949b20c1d366a06f98e`), `LICENSE` | — |
| sindr | Rust simulator engine | MIT OR Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `steffendybvik/sindr-rs` at commit `b90cd7fcf4f81af2bcfd95cc81eba8634a53cd33` (tip of the 0.3.2 release PR branch; `v0.3.2` itself is the later squash commit `33ccd4b8d0c2896798a67a95343a4cbce4759558`), `LICENSE-MIT` and `LICENSE-APACHE` | — |
| rgspice | Rust simulator engine | BSD-3-Clause | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `simonbethke/rgspice` `main` at `1e2588c90f1441c0ae928259dda2d060ab076cc2`, `LICENSE` | — |
| faer | Rust linear-algebra library; its sparse LU is the permissive candidate in the solver comparison (#15) | MIT | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | `sarah-quinones/faer-rs` at `faer-v0.24.4` (`0539947ffb757a739d7e703a7d2fa0c792a909c1`), `LICENSE` | — |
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
