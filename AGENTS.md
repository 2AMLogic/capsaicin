<!-- BEGIN PROJECT RULES -->
# Working in capsaicin

A from-scratch MIT Rust circuit simulator. Read [`README.md`](README.md)
for the plan and [`CONTRIBUTING.md`](CONTRIBUTING.md) before writing code.

## Rules for this repo

- **Licence boundary.** Never copy or translate code from another
  simulator. Copyleft simulator source (VACASK, OpenVAF, Xyce, KLU, and
  the LGPL, GPL and MPL paths of ngspice and the MPL-2.0 fixture files of
  zams named in `docs/sources.md`) is
  opened only on a `Spec:` issue, by a session that writes a behavioural
  specification under `docs/specs/` and no engine code; every other
  session works from papers, documentation and those specs
  (`CONTRIBUTING.md` §The spec route for copyleft sources). The licence
  table in `CONTRIBUTING.md` is the rule and `docs/sources.md` is the
  register; when a source is not in it, check its licence and add the row
  in the same PR.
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
<!-- END PROJECT RULES -->

## Direction

Where this project is going, and what is next, is in [`ROADMAP.md`](ROADMAP.md).
Read it before proposing or planning work. `WORK_PLAN.md` is a generated
snapshot of the tracker, not direction.

<!-- BEGIN LOOM ORCHESTRATION (AGENTS) -->
This repository uses [Loom](https://github.com/2AMLogic/loom) for AI-powered development orchestration (dual-runtime: Claude Code reads `CLAUDE.md`; OpenAI Codex CLI and other AGENTS.md-aware runtimes read this file). See the Loom repository for the full guide (roles, labels, worktrees, configuration). When installed, Loom also writes a locally-substituted copy of the runtime-neutral guide to `.loom/AGENTS.md`.

Work is coordinated through `loom:` labels on issues and pull requests, and the same roles run either under `loom-daemon` or by hand in an attended session — daemon mode is optional. Create the labels once with `.loom/scripts/sync-labels.sh` (an install ships `.github/labels.yml` but does not create the labels on the forge). A pull request ready for review carries `loom:review-requested`; Judge reviews it and applies `loom:pr` (approved) or `loom:changes-requested`; Doctor fixes a `loom:changes-requested` pull request and returns it to `loom:review-requested`. Only a `loom:pr` pull request gets merged, and always via this repo's merge script (`.loom/scripts/merge-pr.sh`) — never a raw forge merge command such as `gh pr merge`. Full state machine: `.loom/docs/label-state-machine.md`.
<!-- END LOOM ORCHESTRATION (AGENTS) -->

<!-- BEGIN REPO-SKILLS -->
This repository has [Repo Skills](https://github.com/2AMLogic/repo) v0.31.2 installed —
general repository hygiene and environment workflows invoked as `/repo-<command>` in
Antigravity CLI (`agy`) or `$repo-<command>` in Codex CLI. Run `/repo-help` (`$repo-help`
in Codex) for the command list, or see `.agents/skills/repo/SKILL.md` for the full guide.
Hygiene commands apply safe, reversible fixes by default and report each change; run with
`--ask` to review first, and `--prune` to allow irreversible removals. Managed by
`install.sh` — edit outside the markers only.
<!-- END REPO-SKILLS -->
