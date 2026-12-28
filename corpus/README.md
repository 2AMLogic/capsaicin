# Deck corpus

A pinned set of SPICE decks that the oracle (ngspice) runs the same way every
time: for the reference profile, for differential tests of every analysis and
device model capsaicin adds, and for benchmarks. [`manifest.toml`](manifest.toml)
is the single description of what is in it; the tool that reads it is
the [`capsaicin-corpus`](../capsaicin-corpus) crate.

**Nothing under a PDK's licence is committed here.** Every deck in `decks/`
is written in this repository and MIT-licensed. The PDK model libraries the
decks use are fetched at pinned revisions into a directory outside the tree
and never committed (see [Licences](#licences)).

## Quick start

```sh
cargo run -p capsaicin-corpus -- fetch      # materialize the PDK sources (~60 MB)
cargo run -p capsaicin-corpus -- verify     # re-check them against the manifest, offline
cargo run -p capsaicin-corpus -- run --ci   # every CI-gate deck under the oracle
cargo run -p capsaicin-corpus -- list       # what is in the corpus
```

`fetch` needs `git` and `curl`; `run` and `size` need ngspice (see
[The oracle](#the-oracle)). The corpus home defaults to
`$CAPSAICIN_CORPUS_HOME`, else `$XDG_CACHE_HOME/capsaicin/corpus`; `--home
DIR` overrides it. The manifest is found by walking up from the current
directory; `--manifest PATH` or `$CAPSAICIN_CORPUS_MANIFEST` overrides it.

To run a deck by hand, export the PDK directories first and pass `-n`, as
the runner does, so no `.spiceinit` beside the deck or in a home directory
changes the result. No deck needs start-up settings.

```sh
eval "$(cargo run -q -p capsaicin-corpus -- env)"
tools/oracle/ngspice -b corpus/decks/sky130/inverter-vtc-dc.spice
```

## Layout

```
corpus/
  manifest.toml          the corpus: pdks, sources, size classes and decks
  decks/<pdk>/<id>.spice the decks, self-authored, MIT
capsaicin-corpus/        validate, list, fetch, verify, env, run, size, pin
<home>/
  source/<id>/           materialized upstream trees and files (never committed)
  run/<deck id>/         one directory per run: out.raw, ngspice.log, stdout.txt
```

## The manifest

```toml
[[deck]]
id = "sky130-inverter-vtc-dc"        # unique, kebab-case, "<pdk>-<name>"
title = "sky130 inverter VTC"
pdk = "sky130"
path = "decks/sky130/inverter-vtc-dc.spice"
licence = "MIT"
sha256 = "…"                          # content pin of the deck file
analyses = ["dc", "op"]
devices = 2                           # elements in the oracle's expanded listing
nodes = 3                             # distinct non-ground nodes in it
runtime = "medium"                    # short | medium | long
ci = true                             # run in the CI oracle gate
verified = true                       # seen to complete under the pinned oracle
timeout_s = 120
description = "…"
```

`cargo run -p capsaicin-corpus -- validate` enforces every rule below and
the `[policy]` block at the top of the manifest (at least 30 decks, three
PDKs, ten in the CI gate).

### Pins

Every entry records its licence and its pin.

- A **vendored** deck (every deck today) lives under `decks/` and is pinned by
  the SHA-256 of its file: `validate` fails if the file changes without
  `capsaicin-corpus pin` being re-run.
- An **upstream** deck would add `source = "<id>"` and give `path` relative to
  the PDK's `root` inside that source. Its pin is then the source's commit and
  tree digest, plus the file's own SHA-256.

### Size classes

A deck belongs to the first `[[size_class]]` whose `max_devices` and
`max_nodes` both hold. The counts are not hand-written: `capsaicin-corpus size`
asks the oracle for the expanded listing of the deck (`listing e`, which
flattens subcircuits), counts every element card, and collects every distinct
non-ground node those elements name. `size --check` fails when the manifest
disagrees with a recount, and `size --write` rewrites the two fields.

### Runtimes

| class | expected wall time under the oracle | in the CI gate |
|---|---|---|
| `short` | under a second | yes |
| `medium` | seconds to a minute | yes |
| `long` | minutes | never |

The two long decks are the reference's "long transient" end of the profile;
`run` without `--ci` includes them, `--ci` does not.

## Process design kits

| `pdk` | library entry | what runs under the pinned oracle |
|---|---|---|
| `generic` | none: built-in models declared in the deck | everything |
| `sky130` | `$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice`, section `tt` | all primitives: BSIM4 is ngspice-native |
| `gf180mcu` | `$CAPSAICIN_PDK_GF180MCU/sm141064.spice`, sections `typical`, `bjt_typical`, `cap_mim`, `mimcap_typical` | all primitives: BSIM4 is ngspice-native |
| `sg13g2` | `$CAPSAICIN_PDK_SG13G2/cornerHBT.lib`, section `hbt_typ` | HBT (VBIC), diodes, MIM capacitors |

A deck reads its library through the PDK's environment variable; the runner
sets one variable per PDK to the materialized `root` directory, so the same
deck runs unchanged wherever the corpus home is.

What the corpus does **not** cover, and why:

- **ASAP7** ships no ngspice-native compact model: its BSIM-CMG arrives as
  Verilog-A and has to be compiled to OSDI, which the pinned oracle does not
  do. No deck claims the `asap7` PDK until that changes.
- **IHP SG13G2** MOS (`psp103va`) and resistor (`r3_cmc`) models are likewise
  Verilog-A compiled to OSDI. The SG13G2 decks use the HBT, diode and MIM
  models, which ngspice has built in.
- **sky130** at the pinned upstream revision has the `tt`, `ss`, `ff`, `sf`,
  `fs`, `ll`, `hh`, `hl` and `lh` sections only; the `tt_mm` mismatch corners
  of the open_pdks `sky130A` build are not in this tree.

### The sky130 fixup

One upstream file, `cells/nfet_05v0_nvt/sky130_fd_pr__nfet_05v0_nvt.pm3.spice`,
has an `include` line without its leading dot, which ngspice reads as a
current source and aborts the whole `tt` library. The manifest declares that
one-line fix as a `[[source.fixup]]` with the exact text it replaces, how many
times it must occur, and why; the tree digest pins the result. Nothing else
in any source is touched.

## Sources

| `source` | upstream | revision | licence | what is materialized |
|---|---|---|---|---|
| `sky130_fd_pr` | `google/skywater-pdk-libs-sky130_fd_pr` | `f62031a1` | Apache-2.0 | `models/` and `cells/*/*.spice` (sparse git checkout, about 58 MB on disk) |
| `gf180mcu_fd_pr` | `fossi-foundation/globalfoundries-pdk-libs-gf180mcu_fd_pr` | `b6866b82` | Apache-2.0 | four model files plus `LICENSE` and `AUTHORS`, each checked by SHA-256 |
| `ihp_open_pdk` | `IHP-GmbH/IHP-Open-PDK` | `5cccb161` | Apache-2.0 | `LICENSE` and `ihp-sg13g2/libs.tech/ngspice/` (sparse git checkout) |

The table restates the `[[source]]` entries of `manifest.toml`, which is
the single source of the pin; [`docs/bsim4.md`](../docs/bsim4.md#where-the-model-cards-are-pinned)
says which revision a page names when it reads a PDK install instead of
the corpus.

`fetch` materializes each source under `<home>/source/<id>`, then checks it
two ways: a git source must sit at exactly `revision` (git verifies every
object it fetched), and the digest of the materialized tree must equal
`tree_sha256`. That digest is SHA-256 over `path` and content of every entry
outside `.git`, so it also changes when a sparse pattern or a fixup would
change the result. A tree that does not verify is deleted and fetched again;
`--offline` refuses instead. An existing tree that verifies is left alone and
no network is touched.

Each file of a `files` source is one `curl` request, retried by
`capsaicin-corpus` itself rather than by `curl`: a failed attempt is tried
again 5 s later for up to 13 attempts, so a run of HTTP 503s is ridden out
through a minute of summed backoff whatever `Retry-After` says. One attempt
may take 60 s and one file 3 min in all, so a response that stalls mid-body
fails the fetch instead of hanging it, with an error that names the URL.

## The oracle

`run` and `size` find the oracle in this order: `--ngspice PATH`,
`$CAPSAICIN_NGSPICE`, the pinned script
[`tools/oracle/ngspice`](../tools/oracle/README.md) at the workspace root,
then `ngspice` on `PATH`. The report records which one ran and the release it
printed; `pinned` is true only for the workspace script. The oracle is
identified as `capsaicin-bench` and `capsaicin-profile` identify it
(`capsaicin_device_oracle::identify`): a script whose `--version` names a
release and the binary providing it, as the pinned script does, is accepted
only when that binary's banner reports the same release, and that is the
release recorded; any other script is a launcher and is the oracle itself.
The CI workflow passes the pinned script and builds it from the same cache
`oracle.yml` uses.

Each deck runs as `<oracle> -n -b -r out.raw -o ngspice.log <deck>` in its
own run directory under `home/run/<id>`. `-n` skips every `.spiceinit`, so a
result never depends on the directory or the machine. A deck passes when the
oracle exits 0 within `timeout_s`; a hang is killed and reported as a
timeout. `--json FILE` writes the report (deck, status, exit code, wall time,
raw size, oracle).

## Adding a deck

1. Write the deck under `corpus/decks/<pdk>/`: a title line, an
   `SPDX-License-Identifier: MIT` line, a comment saying what it exercises,
   then the netlist. Reference a PDK library through its `$CAPSAICIN_PDK_…`
   variable. Keep it free of `.control` blocks, `.measure` and `.options` so
   that capsaicin can run the same file; long decks add a `.save` line so the
   raw file stays small.
2. Add a `[[deck]]` entry with `sha256 = "pending"`, `devices = 0`,
   `nodes = 0`.
3. `cargo run -p capsaicin-corpus -- fetch`, then `pin`, then
   `size --write --only <id>`.
4. `run --only <id>` under the pinned oracle; once it completes, set
   `verified = true` and `runtime` to what you measured. Set `ci = true` if
   it finished in well under a minute.
5. `cargo test -p capsaicin-corpus` (the manifest tests are part of the
   suite) and `cargo run -p capsaicin-corpus -- validate`.

## Licences

A deck may be committed only when its licence lets this repository
redistribute it under MIT terms. Every committed deck is authored here. PDK
model libraries are fetched by reference and keep their own licences
(Apache-2.0 for all three sources); they are used, not redistributed, and the
materialized trees carry the upstream `LICENSE` files.

## Notes for the profile

The corpus-wide profile of the oracle is in
[`docs/profile.md`](../docs/profile.md#the-corpus-profile), measured with
`capsaicin-profile corpus` over these decks; its raw outputs are committed
under `docs/profile/corpus/`. Every committed file is of the deck the
manifest pins, so a deck that changes leaves the profile until the
campaign is run again: `generic-lc-ladder-ac` has, and the profile holds
55 decks. Three things seen while calibrating the
corpus, before that profile existed:

- On the 1001-stage ring the default SPARSE 1.3 solver needs about 127 ms per
  timepoint and KLU 1.2 ms (ngspice 47, one thread, an 8-vCPU x86-64 worker;
  608 timepoints in 78 s against 0.8 s, measured 2026-12-15 with
  `ngspice -b` on the deck with and without its `.options klu` line); the
  deck selects KLU and says so in its header. The banded 1000-section ladder
  shows no such gap.
- Every sky130 deck spends about 4.7 s before its first timepoint on that
  worker (ngspice 47, one thread): the `tt` library is parsed on each run,
  whatever the analysis. `capsaicin-corpus run --pdk sky130 --only
  sky130-inverter-vtc-dc` shows it, and the profile puts it at 99% of every
  sky130 deck without a long transient.
- An ideal current source in the tail of a self-heating (`selft=1`) SG13G2
  HBT pair fails to find the operating point; a resistor tail does not. The
  deck uses the resistor.
