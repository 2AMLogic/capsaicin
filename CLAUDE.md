# Working in capsaicin

A from-scratch MIT Rust circuit simulator. Read [`README.md`](README.md)
for the plan and [`CONTRIBUTING.md`](CONTRIBUTING.md) before writing code.

## Rules for this repo

- **Licence boundary.** Never copy or translate code from another
  simulator. Never open copyleft simulator source (VACASK, OpenVAF, Xyce,
  KLU) while working here; papers and documentation only. The table in
  `CONTRIBUTING.md` is the rule; when a source is not in it, check its
  licence and add the row in the same PR.
- **ngspice is the oracle.** Every device model and analysis is
  differentially tested against it, with the deck and tolerance committed.
  A disagreement is a bug here until shown otherwise.
- **No unmeasured performance claims.** A number in the README or docs
  carries its circuit, hardware, thread count, reference version and
  reproducing command.
- **Measure before optimizing.** SIMD, threading and GPU work follows a
  committed profile that shows where the time is.
- **Public repo.** Nothing from a private 2AM Logic repo (designs, fleet
  figures, unreleased plans) goes into code, docs, issues or commit
  messages here.
- **Siblings first.** Before building shared infrastructure (material and
  structure descriptions, GPU tensor plumbing, PDK setup), check the
  sibling engines and `pdks` for one to take by pinned reference.
