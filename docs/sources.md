# Sources register

One row per external source this project has consulted: what it is, its
licence, when it was read, and what may be opened, the source itself or
only its papers and documentation. The rule behind the **Access** column
is the one hard rule in [`CONTRIBUTING.md`](../CONTRIBUTING.md); this file
is the register and holds no rules.

| Source | What it is | Licence | Date read | Access | Revision read | Spec produced |
|---|---|---|---|---|---|---|
| ngspice | Reference simulator and differential-test oracle | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| EEspice | Circuit simulator, studied as prior art | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| zams | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| electronsim | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| sindr | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| rgspice | Rust simulator engine | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| faer | Rust linear-algebra library; its sparse LU is the permissive candidate in the solver comparison (#15) | BSD-3, MIT or Apache-2.0 | 2026-12-14 | Source may be read for design ideas; do not copy or transliterate | — | — |
| VACASK | Verilog-A simulator | AGPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
| OpenVAF | Verilog-A compiler | GPL-3.0 | 2026-12-14 | Papers, documentation and published benchmarks; source only through the spec route | — | — |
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
