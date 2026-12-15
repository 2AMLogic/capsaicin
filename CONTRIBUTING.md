# Contributing

## The one hard rule: written from scratch, and MIT-clean

`capsaicin` is released under MIT. Everything in it is written here, from
published methods, model documentation and our own measurements. No code,
comments, data tables or test fixtures are copied or translated from
another simulator, whatever its licence.

Learning from other projects is encouraged. What you may have open depends
on the licence:

| Source | Licence | Rule |
|---|---|---|
| Papers, textbooks, model manuals, file-format descriptions | n/a | Read freely; cite in the code that implements them |
| ngspice, EEspice, zams, electronsim, sindr, rgspice, faer | BSD-3, MIT or Apache-2.0 | May be read for design ideas. Do not copy or transliterate |
| VACASK (AGPL-3.0), OpenVAF (GPL-3.0), Xyce (GPL-3.0), SuiteSparse KLU (LGPL) | copyleft | Papers, documentation and published benchmarks only. Do not have the source open while writing code here, and do not transcribe from memory |

Check a project's licence yourself before reading its source; the table
records what was read on 2026-12-14 and licences change.

Running any of these as an external program is fine: ngspice is the
reference oracle, and a model compiler is a tool, not a dependency.

**Open questions, to settle in an issue before the work that needs them:**

- The OSDI interface header ships inside a GPL-3.0 repository with no
  licence text of its own. Decide whether and how this project declares
  that ABI before any code loads `.osdi` models.
- Each reference device-model implementation (BSIM4, BSIM-CMG, PSP, HICUM,
  VBIC) has its own licence. Record it before reading the reference code;
  the model manual is always in bounds.

## Everything else

- Rust stable; `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
  green.
- A new dependency must be permissively licensed (MIT, Apache-2.0, BSD,
  Zlib, Unicode-3.0) and come from crates.io.
- A performance claim in the README or docs names the circuit, the
  hardware, the thread count, the reference version and the command that
  reproduces it.
- A device model or analysis lands with its differential test against the
  reference.
