# Sources register

One row per external source this project has consulted: what it is, its
licence, when it was read, and what may be opened, the source itself or
only its papers and documentation. The rule behind the **Access** column
is the one hard rule in [`CONTRIBUTING.md`](../CONTRIBUTING.md); this file
is the register and holds no rules.

| Source | What it is | Licence | Date read | Access | Revision read | Spec produced |
|---|---|---|---|---|---|---|
| ngspice | Reference simulator and differential-test oracle | BSD-3, MIT or Apache-2.0 | 2026-12-15 | Source may be read for design ideas; do not copy or transliterate | — | — |
| EEspice | Circuit simulator, studied as prior art | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| zams | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| electronsim | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| sindr | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| rgspice | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| faer | Rust linear-algebra library; its sparse LU is the permissive candidate in the solver comparison (#15) | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| sky130 model library | SkyWater `sky130_fd_pr` device models, installed by open_pdks `sky130A`; the oracle harness runs them in the pinned ngspice ([`docs/models.md`](models.md)) | Apache-2.0 | 2026-12-15 | Permissive: model files and source may be read and used as the oracle's input; nothing is vendored into this tree | open_pdks `f6eeac7`, `sky130_fd_pr` `403964dc` | — |
| gf180mcu model library | GlobalFoundries `gf180mcu_fd_pr` device models; the oracle harness runs them in the pinned ngspice ([`docs/models.md`](models.md)) | Apache-2.0 | 2026-12-15 | Permissive: model files and source may be read and used as the oracle's input; nothing is vendored into this tree | `gf180mcu_fd_pr` `b6866b82` | — |
| VACASK | Verilog-A simulator | AGPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF (pascalkuthe) | Verilog-A compiler | GPL-3.0-or-later, by the owner's statement of 2023-09-02 ([`docs/osdi.md`](osdi.md)) | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF-Reloaded | Community fork of OpenVAF that maintains the OSDI 0.5 header; a separate rights holder for its additions ([`docs/osdi.md`](osdi.md)) | GPL-3.0, by its README | 2026-12-15 | Papers, documentation and published benchmarks; source only through the spec route | branch `mob`, tree `74ac5a66` | — |
| OSDI specification | The Open Source Device Interface: the binary interface between a simulator and OpenVAF-compiled models ([`docs/osdi.md`](osdi.md)) | Copyright © 2022 SemiMod GmbH, all rights reserved; no licence granted | 2026-12-15 | Read as documentation; not redistributed, its text not copied | version 0.3, working draft of 2022-07-27 | — |
| Xyce | Parallel circuit simulator | GPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| SuiteSparse KLU | Sparse LU library; the solver literature named in the README | LGPL | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |

- **Date read** is the day a source was read for a specification, or the
  day its licence was last checked.
- **Revision read** and **Spec produced** are filled by a reading session
  under the spec route (step 6 of `CONTRIBUTING.md`). A paper or a model
  manual read there gets its own row.
- The seven permissive projects were recorded as one group in
  `CONTRIBUTING.md` on 2026-12-14. The register does not yet say which of
  the three licences each one carries. Check a project's licence before
  reading its source and write the result in its row; licences change.
