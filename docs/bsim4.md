# BSIM4: sources, versions and what the two PDKs enable

Phase 1 of epic #16. This is the record of which BSIM4 the sky130 and
gf180mcu model libraries declare, which manuals implementers write from, and
which selectors the cards actually set. Everything below was read or run on
2026-12-15. The oracle is ngspice-47. Licences are in the
[sources register](sources.md#bsim4); this page states the verdict, the
versions and the selectors.

## What implementers may open

**Open:**

- The BSIM4 manuals: 4.5.0, for the 4.6 line 4.6.0, 4.6.1, 4.6.2 and 4.6.4,
  with the release notes of every release from 4.5.0 to 4.6.5, and the two
  later manuals, 4.7.0 and 4.8.0, which define `tempmod` 2 and 3 (the two
  enhancement documents of those releases quote the reference code and are
  not opened). They ship inside the archives linked from
  `bsim.berkeley.edu/models/bsim4/`.
- The ngspice-47 user manual, for what the oracle does with each `version`.
- The model cards of both PDKs, at the commits in the next section.

**Do not open:**

- The Berkeley reference implementation: the C sources in any BSIM4 archive.
- The BSIM4 code in ngspice's own source tree,
  `src/spicelib/devices/bsim4`, `bsim4v5`, `bsim4v6` and `bsim4v7`.

Both carry the University of California's BSIM terms, which are permissive
but are not one of the licences the `CONTRIBUTING.md` table lets an
implementer read for design ideas, and are not copyleft, so the spec route
does not cover them either. Until an operator adds the terms to that table
they are documentation-only. Write the model from the manuals and check it
against the running oracle.

Neither code base was opened to write this record. The licences were read
from the `B4TERMS_OF_USE` files, the *Agreement for Use of BSIM* page and
ngspice's `COPYING`; the manuals' dates from their title pages.

## Where the model cards are pinned

[`corpus/manifest.toml`](../corpus/manifest.toml) is the single source of
the pin. The corpus materializes both libraries at the revisions it
records, the committed oracle references are generated from and compared
against those trees, and the tables and counts of this page are read from
them. A page that reads a PDK install instead of the corpus names the
revision of that install and says so.

| PDK | Upstream | Commit | Directories read |
|---|---|---|---|
| sky130 | `github.com/google/skywater-pdk-libs-sky130_fd_pr` (Apache-2.0), the manifest's `sky130_fd_pr` source | `f62031a1be9aefe902d6d54cddd6f59b57627436`, 2020-11-10 | `models/` and `cells/`, without `cells/**/tests/` |
| gf180mcu | `github.com/fossi-foundation/globalfoundries-pdk-libs-gf180mcu_fd_pr` (Apache-2.0) | `b6866b82e2bd560a29f3576c19106ff7b8b41b10`, 2026-07-02 | `models/ngspice/` |

The gf180mcu commit is checked by the SHA-256 of its four files:
`sm141064.spice` `f6f4a96e18fc5ad11270ad3451aaecc7ac37fc81eb61e15b0d7d94c7bc594a24`,
`sm141064_mim.spice` `9b85cd009968d9aeb6b61046b24a63f39d6a463c4e4aee3949c8fd183c06666f`,
`smbb000149.spice` `8a8d44d5f13d4a097e86fab598e97e82bb726af1cc01eb6d500739766dfd9363`
and `design.spice` `7e222f050318388f37543a64fbd0be55cc15e4b93f57501a09f7c159c4c9e561`.
The BSIM4 cards are in the first and third of these. The `gf180mcuC` build
ships each file twice, as `.spice` and `.ngspice`, with identical content.

The gf180mcu pin was first taken from the public sibling `2AMLogic/pdks`
and re-verified against upstream for this record.

### The revision of the PDK install

Not every number in these pages is taken on the corpus's tree. The
`sky130A` build of open_pdks `f6eeac7`, which `2AMLogic/pdks` installs and
the device-oracle job reads at the commit `tools/oracle/ngspice.lock`
names, carries a later revision of the same library:
`403964dc7f9cca5ec1a8cc7b4f2a6f532b781676` (2026-01-12) of
`github.com/fossi-foundation/skywater-pdk-libs-sky130_fd_pr`, 64 commits
after the pin. It is the revision of the install, not a second pin:
[`modelcard.md`](modelcard.md), [`models.md`](models.md) and
[`monte-carlo.md`](monte-carlo.md) read the installed library, so they
name that revision for that reason. Of the 675 `.spice` files the build
places under `libs.ref/sky130_fd_pr/spice`, 658 are byte-identical to it
and the other 17 differ only in rewritten `.include` paths. The unbinned
alternative library, `combined_models/`, which the corpus does not fetch,
declares four of the five selector groups below there (373 cards;
`version` 4.5 except one `pfet_20v0` card at 4.62; no RF group) and is not
tabulated here.

### What the two revisions change (ngspice-47, 2026-12-18)

Over `models/` and `cells/*/*.spice`, as the corpus materializes them, the
install's revision differs from the pin in 216 of the 913 files both
carry, lacks 5 that the pin has and adds 44 (a 45th added path, the
`models/spinit` symlink, is not a file and is not counted). In the twelve
devices the pinned decks held before the native and ESD FETs were added,
the difference is comments, the mismatch term of each
card (`<parameter>_slope_spectre*(...)` becomes
`MC_MM_SWITCH*AGAUSS(0,1.0,1)*(...)`) and the parameter lists of the
wrappers; the cards are otherwise line for line the same. The pinned
oracle prints the same values at both: `update_expected.sh` regenerates
the 85 `pinned_sky130_*.expected` files byte for byte, 18,027 values,
from either tree. The decks of the native and ESD FETs ("Other pinned
sky130 devices" below) were compared at the pin only. The pin lacks
`special_nfet_01v8` and
`special_pfet_01v8_hvt`, which the install's revision adds, and two bins
of `nfet_01v8` that come with them; no pinned instance falls in them, and
the five selector groups are the same. The manifest's
[one-line fixup](../corpus/README.md#the-sky130-fixup) has no target at
the install's revision, where the line it corrects is gone, so that
revision would not replace the pin without a change to the manifest. To
compare the two:

```sh
git clone https://github.com/fossi-foundation/skywater-pdk-libs-sky130_fd_pr
# the install's revision against the pin
git -C skywater-pdk-libs-sky130_fd_pr diff --stat \
  f62031a1be9aefe902d6d54cddd6f59b57627436 403964dc7f9cca5ec1a8cc7b4f2a6f532b781676 -- models ':(glob)cells/*/*.spice'
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
(cd capsaicin/tests/bsim4_decks && ./update_expected.sh)
git status --short capsaicin/tests/bsim4_decks
```

The last command lists no modified `pinned_sky130_*.expected` file: each
reproduces from the manifest's tree. To do the same at the install's
revision, check it out with the same two directories and set
`CAPSAICIN_PDK_SKY130` to that checkout instead; the sky130 references
reproduce there too.

## Which BSIM4 version each PDK declares

| PDK | Model cards | `version` | Cards | Manual | What ngspice-47 runs |
|---|---|---|---|---|---|
| sky130 | every MOSFET card but one | 4.5 | 6084 | BSIM4.5.0 manual | the BSIM4.5.0 code |
| sky130 | `pfet_20v0`, one card in `sky130_fd_pr__pfet_20v0__subcircuit.pm3.spice` | 4.62 | 1 | BSIM4.6.2 manual | the BSIM4.6.5 code |
| gf180mcu | `nfet_03v3`, `pfet_03v3`, `nfet_06v0` | 4.5 | 194 | BSIM4.5.0 manual | the BSIM4.5.0 code |
| gf180mcu | `nfet_06v0_nvt`, `pfet_06v0`, `nfet_10v0_asym_core`, `pfet_10v0_asym_core` | 4.6 | 6 | BSIM4.6.0 manual, then the BSIM4.6.4 manual with the BSIM4.6.5 release note for what the oracle does | the BSIM4.6.5 code |

Every card of both libraries writes `level = 54` and a `version`. The BSIM
Group's release list gives 4.5.0 as released on 2005-07-29, 4.6.0 on
2006-12-13 and 4.6.2 on 2008-07-31. `4.62` matches no release: the nearest is
4.6.2, and the oracle treats the card as a 4.6.x file.

### What the oracle does with `version`

Section 7.6.3.4 of the ngspice-47 manual lists four BSIM4 releases and the
`version` value that selects each.

| `version` | Berkeley release | Released |
|---|---|---|
| 4.5.0 | BSIM4.5.0 | 2005-07-29 |
| 4.6.5 | BSIM4.6.5 | 2009-09-09 |
| 4.7 | BSIM4.7.0 | 2011-04-08 |
| 4.8 | BSIM4.8.3 | 2025-05-19 |

Three consequences for these PDKs:

- **A card without `version` gets 4.8.3.** The manual: "If no version number
  is given in the .model card, this (newest) version is selected as the
  default." No card of either library omits it, but a user's own card can.
  An oracle run on such a card exercises a model this epic does not build.
- **`version = 4.6` and `version = 4.62` both run the 4.6.5 code.** Section
  12.10.4: "Older parameter files of version 4.6.x (x any number up to 5) are
  accepted, you have to check for compatibility." The manual a card names by
  its `version` is not always the manual that describes the oracle's result.
- **The declared `version` changes the parameter set.** `showmod` on a bare
  card lists 161 parameters at `version = 4.5`, 182 at 4.6, 4.62 and 4.6.5
  (the same 182 names in all three), and 188 at 4.7, 4.8.3 and with no
  `version` given. The 21 names present at 4.6.x and absent at 4.5 are
  `ados`, `bdos`, `bg0sub`, `cvchargemod`, `easub`, `eot`, `epsrgate`,
  `epsrsub`, `leffeot`, `minvcv`, `mtrlmod`, `ni0sub`, `phig`, `tbgasub`,
  `tbgbsub`, `tempeot`, `ucs`, `ucste`, `vddeot`, `voffcvl` and `weffeot`.

## Selector values in the cards

The tables in this section are generated from the pinned model cards by
`scripts/bsim4_selectors.py`, which joins continuation lines, keeps every
`.model` at `level` 14 or 54 and groups cards by the selectors they write. A
selector a card does not write is shown as `–`; the value it takes is the
manual's default, which is what the oracle prints for an omitted selector
(see the oracle notes below). The columns follow Appendix A of the manuals.
`Files` counts the files a group appears in; a binned device writes one card
per bin.

To reproduce the tables from the trees the manifest pins:

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
python3 scripts/bsim4_selectors.py \
  --pdk "sky130=$CAPSAICIN_PDK_SKY130/models,$CAPSAICIN_PDK_SKY130/cells" \
  --pdk "gf180mcu=$CAPSAICIN_PDK_GF180MCU"
```

With `--check docs/bsim4.md` the script compares its output with the tables
below instead of printing them. `cargo test` does the same when
`CAPSAICIN_BSIM4_SKY130_ROOT` and `CAPSAICIN_BSIM4_GF180MCU_ROOT` name
the same directories, or, unset, when `CAPSAICIN_PDK_SKY130` and
`CAPSAICIN_PDK_GF180MCU` are the exports above.

<!-- bsim4-selectors:start -->
### Declared `version` values and selector values

#### sky130

| PDK | `version` | Cards | Devices |
|---|---|---|---|
| sky130 | 4.5 | 6084 | 29 |
| sky130 | 4.62 | 1 | 1 |

| Id | PDK | `version` | `binunit` | `paramchk` | `mobmod` | `mtrlmod` | `rdsmod` | `igcmod` | `igbmod` | `cvchargemod` | `capmod` | `rgatemod` | `rbodymod` | `trnqsmod` | `acnqsmod` | `fnoimod` | `tnoimod` | `diomod` | `tempmod` | `permod` | `geomod` | `rgeomod` | `wpemod` | Cards | Devices | Files |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| sky130-1 | sky130 | 4.5 | 2 | – | 0 | – | 0 | 0 | 0 | – | 2 | 0 | 1 | 0 | 0 | 1 | 1 | 1 | 0 | 1 | 0 | – | – | 6015 | 18 | 71 |
| sky130-2 | sky130 | 4.5 | 2 | – | 0 | – | 1 | 0 | 0 | – | 2 | 3 | 1 | 0 | 0 | 1 | 1 | 1 | 0 | 1 | 0 | – | – | 62 | 9 | 4 |
| sky130-3 | sky130 | 4.5 | 2 | – | 0 | – | 1 | 0 | 0 | – | 2 | 0 | 1 | 0 | 0 | 1 | 1 | 1 | 0 | 1 | 0 | – | – | 5 | 1 | 1 |
| sky130-4 | sky130 | 4.5 | 2 | – | 0 | – | 1 | 0 | 0 | – | 2 | 0 | 1 | 0 | 0 | 1 | 1 | 1 | – | 1 | 0 | – | – | 2 | 1 | 1 |
| sky130-5 | sky130 | 4.62 | 2 | – | 0 | – | 0 | 0 | 0 | – | 2 | 0 | 1 | 0 | 0 | 1 | 1 | 1 | 0 | 1 | 0 | – | – | 1 | 1 | 1 |

| PDK | Device | Type | Selectors | Cards | Files |
|---|---|---|---|---|---|
| sky130 | sky130_fd_pr__cap_vpp_11p3x11p8_l1m1m2m3m4_shieldm5_nhv__base__model | nmos | sky130-1 | 1 | 1 |
| sky130 | sky130_fd_pr__esd_nfet_01v8__model | nmos | sky130-1 | 3 | 1 |
| sky130 | sky130_fd_pr__esd_nfet_05v0_nvt__model | nmos | sky130-1 | 3 | 1 |
| sky130 | sky130_fd_pr__esd_nfet_g5v0d10v5__model | nmos | sky130-1 | 11 | 1 |
| sky130 | sky130_fd_pr__nfet_01v8__model | nmos | sky130-1 | 1323 | 8 |
| sky130 | sky130_fd_pr__nfet_01v8_lvt__model | nmos | sky130-1 | 655 | 8 |
| sky130 | sky130_fd_pr__nfet_03v3_nvt__model | nmos | sky130-1 | 9 | 1 |
| sky130 | sky130_fd_pr__nfet_05v0_nvt__model | nmos | sky130-1 | 11 | 1 |
| sky130 | sky130_fd_pr__nfet_20v0__base | nmos | sky130-1 | 5 | 5 |
| sky130 | sky130_fd_pr__nfet_20v0_zvt__base | nmos | sky130-1 | 1 | 1 |
| sky130 | sky130_fd_pr__nfet_g5v0d10v5__model | nmos | sky130-1 | 665 | 8 |
| sky130 | sky130_fd_pr__nfet_g5v0d16v0__model_base | nmos | sky130-3 | 5 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_01v8_bM02__model | nmos | sky130-2 | 9 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_01v8_bM04__model | nmos | sky130-2 | 9 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_01v8_lvt_bM02__model | nmos | sky130-2 | 9 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_01v8_lvt_bM04__model | nmos | sky130-2 | 9 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_g5v0d10v5_bM02__model | nmos | sky130-2 | 2 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_g5v0d10v5_bM04__model | nmos | sky130-2 | 3 | 1 |
| sky130 | sky130_fd_pr__rf_nfet_g5v0d10v5_bM10__model | nmos | sky130-2 | 3 | 1 |
| sky130 | sky130_fd_pr__special_nfet_pass_lvt__model | nmos | sky130-1 | 1 | 1 |
| sky130 | sky130_fd_pr__esd_pfet_g5v0d10v5__model | pmos | sky130-1 | 8 | 1 |
| sky130 | sky130_fd_pr__pfet_01v8__model | pmos | sky130-1 | 822 | 8 |
| sky130 | sky130_fd_pr__pfet_01v8_hvt__model | pmos | sky130-1 | 1454 | 8 |
| sky130 | sky130_fd_pr__pfet_01v8_lvt__model | pmos | sky130-1 | 376 | 8 |
| sky130 | sky130_fd_pr__pfet_01v8_mvt__model | pmos | sky130-1 | 2 | 1 |
| sky130 | sky130_fd_pr__pfet_20v0__base | pmos | sky130-5 | 1 | 1 |
| sky130 | sky130_fd_pr__pfet_g5v0d10v5__model | pmos | sky130-1 | 665 | 8 |
| sky130 | sky130_fd_pr__pfet_g5v0d16v0__model_base | pmos | sky130-4 | 2 | 1 |
| sky130 | sky130_fd_pr__rf_pfet_01v8_bM02__model | pmos | sky130-2 | 9 | 1 |
| sky130 | sky130_fd_pr__rf_pfet_01v8_bM04__model | pmos | sky130-2 | 9 | 1 |

Unlisted `*mod` parameters on these cards: none.

#### gf180mcu

| PDK | `version` | Cards | Devices |
|---|---|---|---|
| gf180mcu | 4.5 | 194 | 3 |
| gf180mcu | 4.6 | 6 | 4 |

| Id | PDK | `version` | `binunit` | `paramchk` | `mobmod` | `mtrlmod` | `rdsmod` | `igcmod` | `igbmod` | `cvchargemod` | `capmod` | `rgatemod` | `rbodymod` | `trnqsmod` | `acnqsmod` | `fnoimod` | `tnoimod` | `diomod` | `tempmod` | `permod` | `geomod` | `rgeomod` | `wpemod` | Cards | Devices | Files |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gf180mcu-1 | gf180mcu | 4.5 | 2 | 1 | 0 | – | 0 | 0 | 0 | – | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | – | 1 | 0 | – | – | 192 | 2 | 1 |
| gf180mcu-2 | gf180mcu | 4.5 | 1 | 1 | 0 | – | 0 | 0 | 0 | – | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 2 | 1 | 1 |
| gf180mcu-3 | gf180mcu | 4.6 | 1 | 1 | 0 | – | 0 | 0 | 0 | – | 2 | – | 0 | 0 | 0 | 1 | 0 | 1 | 0 | 1 | 1 | – | – | 2 | 1 | 1 |
| gf180mcu-4 | gf180mcu | 4.6 | 1 | 1 | 0 | – | 0 | 0 | 0 | – | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 2 | 1 | 1 |
| gf180mcu-5 | gf180mcu | 4.6 | 1 | 1 | 0 | – | 0 | 0 | 0 | – | 2 | – | 0 | 0 | 0 | 1 | 0 | 2 | 0 | 1 | 0 | – | – | 1 | 1 | 1 |
| gf180mcu-6 | gf180mcu | 4.6 | 2 | 1 | 0 | – | 0 | 0 | 0 | – | 2 | – | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | – | – | 1 | 1 | 1 |

| PDK | Device | Type | Selectors | Cards | Files |
|---|---|---|---|---|---|
| gf180mcu | nfet_03v3 | nmos | gf180mcu-1 | 96 | 1 |
| gf180mcu | nfet_06v0 | nmos | gf180mcu-2 | 2 | 1 |
| gf180mcu | nfet_06v0_nvt | nmos | gf180mcu-4 | 2 | 1 |
| gf180mcu | nfet_10v0_asym_core | nmos | gf180mcu-5 | 1 | 1 |
| gf180mcu | pfet_03v3 | pmos | gf180mcu-1 | 96 | 1 |
| gf180mcu | pfet_06v0 | pmos | gf180mcu-3 | 2 | 1 |
| gf180mcu | pfet_10v0_asym_core | pmos | gf180mcu-6 | 1 | 1 |

Unlisted `*mod` parameters on these cards: none.
<!-- bsim4-selectors:end -->

## What the selector values enable

The meanings are from the manuals (Appendix A for the one-line definitions,
the chapter named for each option). The "needed" column is what the cards
above bound the implementation to.

| Selector | In the cards | Meaning | Needed |
|---|---|---|---|
| `mobmod` | 0 everywhere | 0 and 1 are the BSIM3v3.2.2 mobility models; 2 is the universal mobility model added in 4.5.0; 3 (added in 4.6.2) models Coulombic scattering in high-k/metal-gate devices. Chapter 5. | 0 only; the DC core also holds 1 and 2 and, on the 4.6 line, 3 as the oracle computes them (below) |
| `capmod` | 2 everywhere | 0 is a simple piecewise capacitance model, 1 a single-equation model, 2 (the default) a single-equation, charge-thickness model. Chapter 7. | 2 only |
| `igcmod`, `igbmod` | 0 everywhere | Gate-to-channel and gate-to-substrate tunneling currents; 0 turns them off. Chapter 4. | No gate current |
| `rdsmod` | 0, except 1 for the sky130 RF FETs and the sky130 16 V pair (`sky130-2`, `sky130-3`, `sky130-4`) | 0 puts the bias-dependent source/drain resistance inside the drain-current equation; 1 makes Rs(V) and Rd(V) external. Chapter 5. | 0 and 1 |
| `rgatemod` | 0 where written, unwritten on three gf180mcu groups; 3 for the sky130 RF FETs (`sky130-2`) | 0 generates no gate resistance; 1 a constant electrode resistance with an internal gate node; 2 and 3 intrinsic-input-resistance models, 3 with two nodes. Chapter 8. | 0 and 3 |
| `rbodymod` | 1 on every sky130 card, 0 on every gf180mcu card | 0 generates no substrate resistance network; 1 the five-resistor network; 2 (added in 4.5.0) a scalable one. Chapter 8. | 0 and 1 |
| `diomod` | 1, except 2 on gf180mcu `nfet_10v0_asym_core` (`gf180mcu-5`) and 0 on `pfet_10v0_asym_core` (`gf180mcu-6`) | 0: no series resistance. 1: no breakdown, and the forward characteristic linearised at a limiting current. 2: series resistance and breakdown. Chapter 10. | 0, 1 and 2 |
| `geomod` | 0, except 1 on gf180mcu `pfet_06v0` (`gf180mcu-3`) | How the end source and drain diffusions connect: 0 isolated, 1 to 3 shared in different combinations. Chapter 11. | 0 and 1 |
| `permod` | 1 everywhere | A given `ps` or `pd` includes the gate-edge perimeter. Chapter 11. | 1 only |
| `trnqsmod`, `acnqsmod` | 0 everywhere | Transient and AC charge-deficit non-quasi-static models; 0 turns them off. Chapters 8 and 9. | No NQS |
| `fnoimod` | 1 everywhere | 1 (the default) is the unified flicker-noise model, 0 a simpler one. Chapter 9. | 1 only |
| `tnoimod` | 1 on every sky130 card, 0 on every gf180mcu card | 0 is the charge-based thermal-noise model, 1 the holistic one. Chapter 9. | 0 and 1 |
| `tempmod` | 0 where written; unwritten on the sky130 `pfet_g5v0d16v0` cards (`sky130-4`) and the gf180mcu 3.3 V FETs (`gf180mcu-1`) | 0 (the default) is the original temperature model; 1, 2 and 3 change parts of it. Chapter 12; 2 and 3 the 4.7.0 and 4.8.0 manuals. | 0 only; the DC core also holds 1, 2 and, on the 4.6 line, 3 (below) |
| `paramchk` | unwritten on every sky130 card, 1 on every gf180mcu card | 1 (the default) checks parameter values. | See the oracle notes; only the `a2` limits (0.01 to 1) are applied |
| `binunit` | 2 on every sky130 card; 1 or 2 on gf180mcu | Binning unit selector, default 1. The geometry coefficients use micrometres at 1 and metres otherwise. | See the oracle notes |
| `mtrlmod`, `cvchargemod` | unwritten everywhere | Added in 4.6.1: a new-material model and an alternative threshold definition for C-V; 0 keeps the earlier model. Both are listed by the oracle only at `version` 4.6.x. | Off (0) |
| `rgeomod` | unwritten everywhere | An instance parameter: the source/drain diffusion resistance and contact type; 0 generates none from the geometry, and the `rsh` times the squares of a terminal still applies. Chapter 11. | Off (0) |
| `wpemod` | unwritten everywhere | "Flag for WPE model (WPEMOD=1 to activate this model)", default 0. Chapter 14. | Off (0); see the oracle notes |

So the implementation needs mobMod 0, capMod 2, rdsMod 0 and 1, rgateMod 0
and 3, rbodyMod 0 and 1, dioMod 0, 1 and 2, geomod 0 and 1, permod 1,
fnoiMod 1, tnoiMod 0 and 1, tempmod 0 and binning as the oracle does it. It
does not need gate tunneling, NQS, any other mobility, capacitance,
gate-resistance or temperature option, rbodyMod 2, the 4.6.1 new-material
and C-V options, or the well-proximity effect.

### Features switched on by ordinary parameters

A selector is not the only switch. The table lists the models that a
nonzero coefficient or an instance parameter brings in, as far as the cards
and two oracle probes show. "Cards" marks a count taken from the model cards
alone; the two probes are in the oracle notes.

| Feature | Chapter | sky130 | gf180mcu |
|---|---|---|---|
| Stress effect from the shallow-trench isolation | 13 | On. At least one of `ku0`, `kvsat`, `kvth0`, `saref` and `sbref` is nonzero on 6001 of 6085 cards, and the instance distances `sa` and `sb` change the drain current (probe). | Off. `ku0`, `kvth0` and `kvsat` are written as 0 on the four devices that write them, and `sa` and `sb` leave the drain current unchanged (probe). |
| Well-proximity effect | 14 | Off. No card writes `wpemod` or any of `kvth0we`, `k2we`, `ku0we`, and the oracle applies the effect only at `wpemod = 1` (probe). | Off, the same. |
| Gate-induced drain leakage | 6 | `agidl` is nonzero on 3674 cards (cards). | `agidl` is nonzero on 197 of 200 cards (cards). |
| Trap-assisted tunnelling in the source and drain diodes | 10 | `jtssws` is nonzero on the 2 `pfet_g5v0d16v0` cards (cards). | `jtss` and `jtssws` are nonzero on the 96 `pfet_03v3` cards (cards). |
| Pocket (halo) implant | 2 | `lpe0` is nonzero on 2718 cards (cards). | `lpe0` is nonzero on all 200 cards (cards). |

The three sky130 counts are over the 6085 cards the pin carries at `level`
14 or 54: a card counts for the stress row when any of the five is a
nonzero number, and for `agidl` and `lpe0` when its value is written as
other than `0.0`, a corner expression included.

Which instance parameters the two libraries' subcircuits pass through (`nf`,
`ad`, `as`, `pd`, `ps`, `nrd`, `nrs`, `sa`, `sb`, `sd`, `delvto`, `dtemp`
and others), and which further parameter-activated features the cards
exercise, is for the model-card reader and the single-device oracle harness
to inventory.

## The DC core: feature set and status

**Status (2026-12-29, #120).** The drain current and conductances of the DC
core are compared with ngspice-47 on the model cards of both PDKs across
bias, geometry, bin, corner and temperature, on the decks, tolerances and
exceptions this page records. Reproduce the comparison, with no deck
skipped, from the corpus trees:

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test --release -p capsaicin --test bsim4_oracle
```

What the comparison does not cover:

- Pinned sky130 cells whose MOSFETs sit between internal nodes, which need
  a circuit solve around the device: `aM02W5p00L0p25` of
  `rf_nfet_01v8_lvt`, `mcM04W5p00L0p15` of `rf_pfet_01v8` and the
  extracted 20 V cells without a subcircuit. The network of a grid wrapper
  where its own diodes conduct is left out for the same reason. #607 tracks
  these cases.
- The `special_*` FETs that are BSIM3 cards (`level = 49`).
- The points the core refuses by name, in the "deferred" and "degenerate"
  rows of the table and in "The source and drain junction diodes", and a
  body-dependent external contact at a body lifted more than a volt forward
  of the source ("The substrate-resistance network").

The first increment of phase 2 (#120) is `capsaicin::bsim4`
(`capsaicin/src/bsim4/`), written from the BSIM4.5.0 manual. It records
here, before the code, which features the cards enable and which of them
the increment implements; each line is held to the oracle by
`capsaicin/tests/bsim4_oracle.rs` on the decks of
`capsaicin/tests/bsim4_decks/`, or is marked as not yet verified.

| Feature | Manual | In the increment | Held to the oracle |
|---|---|---|---|
| Geometry: `Leff`, `Weff'` with `lint`, `wint` and the `ll`, `lw`, `lwl`, `wl`, `ww`, `wwl` terms and their exponents `lln`, `lwn`, `wln`, `wwn` (1.3.5, 1.3.7) | 1.3 | yes (`dlc` and `dwc` belong to the charge model) | `lint` (`m15`); every length and width term, at default exponents (`m17`) and at non-default ones (`m18`), in `threshold_terms.sp`; `dlc` is checked to leave the threshold unchanged (`m14`) |
| Surface potential and built-in voltage, both at `tnom` | 2.2.7, 2.4.2 | yes, at `tempmod` 0 and 1 | `threshold_potentials.sp` isolates the surface potential at two nominal temperatures and checks the built-in voltage through the short-channel term |
| Threshold voltage (2.5.5) for an n- or p-channel card with `k1` and `k2` given, with one of them omitted, or with both omitted and the pair (2.2.8) to (2.2.12) derived, and with `vth0` written or taken from the flat-band voltage (below): body effect with `toxm` and the `Vbc` limiter, pocket (`lpe0`, `lpeb`), narrow width (`k3`, `k3b`, `w0`), short-channel effect (`dvt0`, `dvt1`, `dvt2`), narrow-width short channel (`dvt0w`, `dvt1w`, `dvt2w`), DIBL (`eta0`, `etab`, `dsub`), reverse `Vds`, temperature (`kt1`, `kt1l`, `kt2`) | 2.3 to 2.5, 12.1 | yes | `2e-4` relative on the committed decks. `threshold_terms.sp` covers individual terms, `threshold_temperature.sp` covers operation at 127 °C, `threshold_limits.sp` covers omitted `dsub` and the lower body-bias limit, and `threshold_potentials.sp` covers oxide scaling, both body-bias limits, and DIBL with zero and negative effective coefficients. `pinned_sky130_nfet_01v8.sp` holds a negative `dvt0w`, which raises the threshold as (2.4.7) has it, at eighteen geometries. `threshold_omitted.sp` and its 125 °C and −40 °C copies hold a card that omits `k1`, `k2` or `vth0`, every card beside the control that writes what the oracle gives it: 470 instances each, 3,646 values, the largest relative error `1.5e-5`, a `gmbs` of `9.5e-11 S` at 125 °C (below) |
| The drain-induced threshold shift of a pocket implant (2.3.3): `dvtp0` and `dvtp1`, with their geometry terms, as the oracle forms the term | 2.3 | yes, as the oracle forms it (below) | `2e-4` relative. `threshold_pocket_dits.sp` and its 125 °C and −40 °C copies hold 110 instances each, 861 observables above the floors each (largest error `7e-7`, a `gds`): the shift at five lengths and at three sizes of `dvtp0`; its drain dependence at three `dvtp1` and five drain biases from zero, at reverse and forward body bias and from off to strong inversion; the geometry terms of both coefficients at three sizes, at `binunit` 1 and 2 and with `lint`; a negative `dvtp0` and a binned `dvtp0` at or below zero, which leave the term off; the swing factor raised by `nfactor` and `cit`, its drain and body coupling and its limit below 0.5; and with DIBL, the pocket terms of (2.5.5), the short-channel effect, a checked card, the source-end velocity limit (which takes the drain slope of the shift), impact ionisation, the series resistance, the 4.6 line, fingers, `m = 3`, reverse operation and p-channel cards at mirrored biases |
| The instance parameters `delvto`, `mulu0` and `dtemp`, as the oracle applies them | 1.2, 2.5, 5.2 | yes. Add `delvto` to the signed `vth0` and to a given NMOS `vfb`. Subtract it from a given PMOS `vfb`. An omitted `vfb` follows from the shifted threshold before stress. Poly-gate depletion uses the shifted `vfb`, and the shifts cancel in the difference used by charge thickness. `mulu0` multiplies the card's `u0` after geometry scaling. The core refuses a multiplier that leaves the mobility at or below zero, which is fatal in the oracle. `dtemp` moves no operating-point quantity | `2e-4` relative. `instance_parameters.sp` and its 125 °C and −40 °C copies hold 60 instances each on 483 observables (largest error `2.5e-5`, a `gds` in subthreshold at a reverse body bias): `delvto` on the base card in the linear region, in saturation and in subthreshold, with `vfb` given and omitted, on a card with a thinner physical oxide, with the poly-gate depletion, with the stress effect on one and two fingers, on the 4.6 line, on p-channel cards, with the internal and the external resistances, in reverse operation, through the substrate-resistance network, with the pocket-implant shift, on a short channel, with two fingers and `m = 3` and on a checked card; `mulu0` in saturation, in the linear region and in subthreshold, after the geometry terms of `u0`, with the stress effect, at `mobmod = 1`, with the pocket-implant factor, with the internal and the external resistances, on the 4.6 line, on p-channel cards, on fingers, in reverse operation and through the substrate-resistance network; `dtemp` from −100 °C to 300 °C on cards of both lines and polarities. `aborted/mobility_multiplier_zero.sp` and `aborted/mobility_multiplier_negative.sp` record the oracle's fatal check |
| A negative short-channel coefficient `dvt0`, and `dvt1` or `dvt1w` at exactly zero with `dvt0` or `dvt0w` active: the short-channel effect raises the threshold, and the length factor of (2.4.5) takes its exponential floor, as the oracle prints both (below) | 2.4 | yes; the oracle's parameter check only warns on a checked card | `2e-4` relative. `threshold_negative_dvt0.sp` and its 125 °C and −40 °C copies hold 15 instances each on 36 observables (largest error `1.1e-7`, a `gmbs`): `dvt0` of −2.2, −0.5 and −0.1 at three lengths, at a reverse body bias with `dvt2` omitted and given, with `dvt1` given, with the narrow-width term, at another junction depth and oxide thickness, on a p-channel card, on an unchecked card, with the pocket implant, and a length term that crosses zero at 0.2 µm. `threshold_length_floor.sp` and its 125 °C and −40 °C copies hold 11 instances each (largest error `3.2e-10`) |
| The body-bias limit with `vbm` away from its default of `-3 V` (2.5.8, 2.5.9): the limit `Vbc` stays where the default puts it, `-30 V` for a non-negative `k2` and `0.9 (Φs − (k1 / 2k2)²)` limited to `-3 … -30 V` for a negative one, the card's own or shifted by stress, and a `vbm` below it takes its place; a `vbm` above it changes nothing. The `l`, `w` and `p` terms of `vbm` scale it like every parameter | 2.5 | yes, as the oracle forms it (below) | `2e-4` relative. `body_limit_vbm.sp` and its 125 °C and −40 °C copies hold 35 instances each on 280 observables, 272 above the floors per deck (largest error `1.3e-5`, a `gmbs` below `1e-9 S`): `k2` of 0, −0.01, −0.05, −0.1 and 0.3 with the body bias around, at and beyond the limit; `vbm` of −40, −30.5, −10, −2 and +2 V, which moves the limit only below the default one; the three geometry terms; a short-channel card whose body effect reaches the threshold through `lt`; and p-channel cards at the mirrored biases. `stress_k2_vbm.sp` and its 125 °C and −40 °C copies hold the stress shift of `k2` and of `eta0` across the sign of `k2` at `vbm = -40 V`, beside the controls at `-3 V`: 6 instances each on 48 observables, 40, 47 and 29 above the floors (largest error `1.6e-7`) |
| Oxide thicknesses when the card omits `toxe`, `toxp` or `toxm` | 1.1, 2.5.6, 3.1.5 | Yes. The extraction thickness defaults to the initial electrical thickness. The difference `dtox` applies when exactly one of the electrical and physical thicknesses is given. | `threshold_oxide.sp` and its −40 °C and 125 °C copies compare 14 pairs of devices each, 672 values within `1.04e-7` at `2e-4`. The oracle aborts on a nonpositive derived `toxe` or explicit `toxm` (`aborted/toxe_dtox.sp`, `aborted/toxm_0.sp`). |
| DIBL with zero or small positive `dsub`, given, inherited from `drout` or obtained by geometry scaling | 2.4.10, 2.4.11 | The intrinsic threshold is finite. The current and any threshold requiring an internal bias solve are refused when DIBL shifts the threshold by a thermal voltage or more over 10 nV. | `threshold_dibl_floor.sp` and its −40 °C and 125 °C copies hold 66 thresholds within `3.17e-10` at `2e-4`. `refused/threshold_degenerate.sp` checks current refusals and supported controls on either side of zero bias; `refused/threshold_degenerate_slope.sp` holds the oracle's own current about zero bias there, which shows that the `gds` the oracle prints at zero bias on the degenerate cards is not the secant of that current at 0.1 µV or 1 µV (below) |
| Poly-gate depletion (1.2.4 to 1.2.6): `ngate` above `1e18 cm⁻³` | 1.2 | yes, with the measured 1.12 V bandgap limit (below) | `poly_gate_depletion.sp` checks drain conductance through saturation, gate bias up to 12 V at `ngate = 5e18`, the doping threshold and units, a separate physical oxide thickness, a given `vfb`, `k1 = 0.6` and mirrored p-channel biases |
| Gate overdrive (3.1.6a) with the swing factor `n` (3.2.3): `nfactor`, `minv`, `cit`, `cdsc`, `cdscd`, `cdscb`, `voff`, `voffl`, and the temperature coefficient of the offset `tvoff` as the oracle scales it (12.1.3); the swing factor below 0.5 as the oracle limits it | 3.1, 3.2, 12.1.3 | yes, as the oracle forms it (below) | `2e-4` relative: `gate_overdrive.sp` from 0.4 V below threshold to strong inversion; `current_terms.sp` (`m2`: `nfactor`, `minv`, `cit`), and `dc_edge_cases.sp` (zero `dvt1` with and without coupling, and body-dependent length). `offset_scaling.sp` holds `tvoff` at the nominal temperature, where it changes nothing, and `offset_scaling_temperature.sp` and `offset_scaling_cold.sp` hold it at 125 °C and −40 °C. `swing_factor_limit.sp` and its 125 °C and −40 °C copies hold the limit on 71, 35 and 35 instances (largest relative error below `1.5e-7`) |
| Channel charge with the charge thickness (3.1.3 to 3.1.5), `toxp`, `toxm`, and `vfb` given with `vth0` | 1.1, 3.1 | yes, as the oracle forms it | `dc_edge_cases.sp` checks omitted `toxp` with zero and nonzero `dtox`; `p_channel_terms.sp` (`m30` to `m32`) checks `vfb` at the active offset and at its clamp, with the same digits on a card of either polarity |
| Bulk charge factor (5.1.1, 5.1.2): `a0`, `ags`, `keta`, `b0`, `b1`, `lpeb`, `k2`, `k3b`, `xj` | 5.1 | yes, as the oracle forms it | `current_terms.sp` (`m3`: every term at once, at `Vbs = 0` and `-1.5 V`); the threshold decks for the terms it shares |
| Width at bias (1.3.2a): `wint`, `dwg`, `dwb` | 1.3 | yes | `current_terms.sp` (`m4`) |
| Mobility (5.2.4, 5.2.6, 5.2.7): `ua`, `ub`, `uc`, `ud`, `up`, `lp`, `u0`, `eu`, `ucs`, `ucste`; `mobmod` 0, `mobmod` 1 and `mobmod` 2 and, on the 4.6 line, `mobmod` 3, the high-k model, as the oracle computes them (below); on the 4.5 line `mobmod` 3, as for every value that is not one of 0 to 3, is reset by the oracle's parameter check to 0 with a warning, an omitted `ua`, `uc` and `uc1` taking the defaults of `mobmod` 0, which are its defaults on the 4.6 line too; a selector written as a fraction is the nearest integer, a half taken upward, as the oracle reads it | 5.2 | yes | `mobility_terms.sp`: one card per coefficient and all together, at two lengths and two body biases. `mobility_body_factor.sp` and its 125 °C and −40 °C copies hold `mobmod = 1` on 29 and 16 instances at `2e-4` (largest error `4.1e-6`): the body factor at reverse, zero and forward body bias, with `ub`, with `ud`, at the denominator limit, in saturation, in reverse operation, on a short channel, on fingers, with `m = 3`, on `pmos` cards at mirrored biases, on the 4.6 line, on a checked card, with the internal and the external resistance, and with the temperature coefficients `ua1`, `ub1` and `uc1`. `mobility_universal.sp` and its 125 °C and −40 °C copies hold `mobmod = 2` on 46 and 55 instances at `2e-4` (largest error `1.4e-6`, a `gds` of `5.3e-8 S`): the omitted coefficients and the given exponent, the body factor at a reverse body bias and at the denominator limit, the flat-band term given, following `vth0` and floored, the threshold the stress shifts, `delvto`, the pocket factor on a short channel, the 4.6 line, a checked card and the geometry terms of `ua`, the internal and the external resistance, the bulk charge factor, four fingers, `m = 3`, reverse operation and subthreshold, a negative `ua` below the denominator limit, the temperature coefficients and `tempmod = 1` away from `tnom`, and p-channel cards at mirrored biases. `mobility_exponent_geometry.sp` checks `leu`, `weu` and `peu` against a written `eu` on both release lines. `selector_reset.sp` and its `_temperature` and `_cold` copies hold the reset at 27, 125 and −40 °C: 41 instances each on 328 values, within `1.1e-7` at `2e-4`, every reset card beside the control the oracle prints alike (below). `selector_fraction.sp` and its `_temperature` and `_cold` copies hold `mobmod`, `rdsmod` and `paramchk` written as fractions at 27, 125 and −40 °C: 91 instances each on 728 values, within `1.1e-6` at `2e-4`, every fraction beside the control that writes the integer the oracle reads it as (below). `mobility_high_k.sp` and its 125 °C and −40 °C copies hold `mobmod = 3` on 109 and 137 instances at `2e-4` (largest error `1.44e-6`, a `gds` of `5.27e-9 S` in saturation): 872, 1096 and 1096 values, all above the floors, every `hk_` card beside the `mobmod = 2` card the oracle prints alike, with the omitted coefficients and the given exponent, at reverse body bias to −2.5 V, in saturation, in subthreshold, in reverse operation, on four fingers and with `m = 3`, with `vfb` written below, inside and above its floor, under `delvto` on cards of both polarities, on a checked card, with the internal and the external resistance, with the geometry terms of `ua` and the length term of `eu`, on a thinner oxide, below the denominator limit, with `ub` and `ub1` written, and at 125 °C and −40 °C with the default and the written temperature coefficients at `tempmod` 0 and at `tempmod` 1 (below). The `mobility_high_k_ud` decks hold the high-k `ud` term at three nominal temperatures. The `mobility_ud_46` decks hold it away from `tnom` and on short channels, including the power law `ucs(T) = ucs (T/Tnom)^ucste`. They also cover the reset of negative `eu` and `ucs` after geometry scaling. The `mobility_high_k_ud_extreme` pair checks `id` down to `4.70e-18 A` and `gmbs` down to `1.46e-18 S` (below) |
| The non-saturation coefficient (5.6.2) for either sign of `a1`, and an `a2` outside the limits of the parameter check: on a checked card the oracle sets zero and a negative value alike to 0.01, at the geometry it checks; on an unchecked card a negative `a2`, and one above 1, is the card's own, and the Early voltage takes either sign | 5.6 | yes, as the oracle forms it (below); a scaled `a2` outside 0.01 to 1 on a checked card is clamped at the geometry the oracle checks, the one its model sets up last, and as written at every other size of the model (below); on an unchecked card the core refuses the point where the oracle prints `nan`: a zero `a2` at a non-positive `a1` by name, an operand of the channel-length modulation that is not positive and an infinite Early voltage, at a confirmed geometry as at any other | `nonsaturation_effect.sp`: `a2` of `0.5`, `0.96`, `0.99` and `1.1` without the resistance, and `0.5`, `0.96` and `1.1` with it at `vsat = 8e4 m/s`, in the linear and the saturated region, on cards of both polarity; `a2_clm_limits.sp`: active channel-length modulation and the `paramchk` limits on `a2`. The two `nonsaturation_gate` decks hold both limits of the gate-dependent coefficient, including its size dependence at 125 °C. `refused/a2_gate_setup.sp` and `refused/a2_gate_prefix.sp` hold the parameter check to one geometry of a model: the size set up last of a shared card, and a skipped prefix name. `nonsaturation_zero.sp` and its `_temperature` and `_cold` copies hold the clamp of `a2` at 0, −0.005, −0.5 and −2 to the control at 0.01 at 27, 125 and −40 °C: 34 instances each on 272 values, within `2.7e-7` at `2e-4`, with `a1` of 0.1 and −0.1, on p-channel cards, on the 4.6 line and with the internal resistance; `aborted/a2_zero.sp` and `aborted/a2_negative.sp` record the operating points the oracle fails at zero and at −0.005 on an unchecked card, `aborted/a2_zero_paramchk_2.sp` and `aborted/a2_zero_paramchk_fraction.sp` the ones it fails at zero with `paramchk` of 2 and of 1.5, which it reads as 2 and not as the checked card of 1, `aborted/a2_negative_operand.sp` and `aborted/a2_gate_crossing.sp` the band each negative value has near its own zero, without the resistance and across the overdrive that zeros a gate-dependent coefficient, and `aborted/a2_two.sp` the infinite Early voltage at 2 exactly without a resistance. `nonsaturation_negative.sp` and its 125 °C and −40 °C copies hold the negative values and those above one as written, 114 instances each on 915 values within `5.43e-6` at `2e-4` ("A negative `a2` and an `a2` above 2 on an unchecked card", below). The seven `pinned_sky130_pfet_01v8_hvt_bins_fingers_a2` decks hold the clamp on the pinned sky130 card: the three bins whose scaled `a2` is not positive on two fingers, at the 13 corners and temperatures the oracle solves, 117 values within `9.5e-10` at `1e-3` ("Two fingers", below). |
| `Vdsat` (5.6.1), `Vdseff` (5.6.3), the current (5.4.4), reverse `Vds`, on a card of either polarity | 5.4, 5.6 | yes | `current_terms.sp`: two lengths, two body biases, a reversed device, and `m8`, the control of the degenerate cards (below) with `xj = 1e-9` and `pclm = 0.5`; `vth`, `vgsteff`, `vdsat`, `vdseff`, `id`, `gm`, `gds`, `gmbs`. `dc_edge_cases.sp` checks zero drain bias and parallel multiplicity. `p_channel_terms.sp` repeats the coverage of the `current_*`, `mobility_terms`, `resistance_terms`, `output_conductance`, `impact_ionisation` and `dc_edge_cases` decks on `pmos` cards at the mirrored biases (below), and `p_channel_temperature.sp` repeats `operating_temperature_high.sp` |
| Source/drain resistance, `rdsmod` 0 (5.3.1, 5.3.2, 5.4.5, 5.6.2): `rdsw`, `prwg`, `prwb`, `rdswmin`, `wr`, the diffusion width (1.3.9) | 5.3, 5.4, 5.6 | yes, as the oracle forms it (below); a negative scaled `prwg` is set to zero at the geometry the oracle checks, the one its model sets up last, and kept at every other size of the model (below) | `resistance_terms.sp` at `Vds = 0.5 V` and `dc_edge_cases.sp` at 0 and 0.5 V on a 0.15 µm device with `vsat = 8e4 m/s`; `resistance_body.sp` holds `prwb` at `2e-4` with and without `prwg`, at reverse and forward body bias, in the linear and the saturated region, with `wr`, on two fingers and on a `pmos` card, on `vdsat`, `id`, `gm`, `gds` and `gmbs`; `resistance_body_temperature.sp` repeats it at 125 °C; `resistance_minimum.sp` holds `rdswmin` at `2e-4` with and without `rdsw`, with `prwg`, with `prwb`, with `wr`, at three widths, on fingers, on a checked card and on `pmos` cards, on `vdsat`, `vdseff`, `id`, `gm`, `gds` and `gmbs`, and `resistance_minimum_temperature.sp` and `resistance_minimum_cold.sp` repeat it at 125 °C and −40 °C. `resistance_gate_check.sp` holds a negative `prwg` at `2e-4` on 31 instances: zero at a confirmed checked geometry, on the internal and the external resistance, at two geometries, on fingers, in reverse operation and on a p-channel card, and kept on an unchecked one. `resistance_negative.sp` and its 125 °C and −40 °C copies hold a negative minimum at `rdsw = 0` on an unchecked card and the clamp on a checked one at `2e-4` (below). The three `resistance_negative_gated` decks hold unchecked cards with a nonzero gated term at the same tolerance |
| The external source/drain resistance, `rdsmod = 1`, with fixed contacts, `rsw`, `rdw`, `rswmin`, `rdwmin`, `prwg`, `prwb` and `wr` | 5.3 | yes, as the oracle forms it (below) | Three `external_resistance` decks hold 15 instances each at 27, 125 and −40 °C. They cover default, unequal and minimum resistances, two body biases, width scaling, negative `prwg`, low drain bias, four fingers, `m = 3` and both directions for both polarities. `external_resistance_limits.sp` covers the gate–drain smoothing at 3 and 3.5 V, the fixed contacts on a wide device and the gate flat-band offset. Each device has eight observables at `2e-4` relative. Impact ionisation on these cards is held by `m24` to `m30` of `diffusion_resistance.sp`, with the substrate current crossing the drain-side resistance. With the substrate-resistance network, the body term of each external resistance sees the intrinsic body node, lifted by the network; `m41` to `m43` of `body_resistance.sp` hold it. `external_resistance_46.sp` and its `_temperature` and `_cold` copies hold the instances of the first deck on cards of the 4.6 line at 27, 125 and −40 °C, each with what the external resistance meets: diffusion squares in series, impact ionisation across the drain-side resistance, the substrate-resistance network on cards of either polarity, a checked card with a negative gate factor, `prt` at `tempmod` 0 and 1, the instance parameters `delvto` and `mulu0`, `ud = 0` written and releases 4.62 and 4.65. 35 instances each on 287 values, within `5.1e-7` at `2e-4` (below). An external resistance the card writes negative is set to zero, on a checked and an unchecked card alike, after the `prt` shift: `external_resistance_negative.sp` and its `_temperature` and `_cold` copies hold 39 instances each on 312 values at 27, 125 and −40 °C, within `5.5e-8` at `2e-4` (below) |
| The diffusion source/drain resistance: `rsh` with the squares `nrs` and `nrd`, with `rdsmod` 0 or 1 | 5.3, 11 | yes, as the oracle forms it (below) | `diffusion_resistance.sp` and its 125 °C and −40 °C copies hold 30 instances each at `2e-4` (largest error `2.5e-6`): the source and the drain resistance alone and together, unequal and fractional squares, four fingers, `m = 3`, a short and narrow device, reverse operation, a body bias, a low drain bias, impact ionisation forward, in reverse, with the drain resistance alone and on a `pmos` card, the external resistances of `rdsmod = 1` in series, the internal `rdsw` resistance, a 4.6 card, a negative sheet resistance and unwritten squares. `m24` to `m30` hold impact ionisation on the `rdsmod = 1` cards: at the fixed contacts alone, at the default and at a gate- and body-dependent external resistance, with the diffusion resistances in series, in reverse and on the 10 µm by 1 µm device. Each device has eight observables, and `isub` where it is active. `pinned_gf180mcu_nfet_03v3_squares.sp` and `pinned_sky130_nfet_01v8_tt_squares.sp` repeat the instances of the `nfet_03v3` and `nfet_01v8` decks with squares on the wrapper at `1e-3`, with the `docs/models.md` floors: the resistances move `id` by up to 11.5 % and 3.2 %, and the eight and nine quantities agree within `7.7e-6` and `2.6e-5`, the errors of the decks without squares. They need `CAPSAICIN_PDK_GF180MCU` and `CAPSAICIN_PDK_SKY130` and are skipped without them. The junction current through each terminal resistance is part of the solve |
| Channel-length modulation (5.7.5) with the pocket-implant factor (5.7.6), the DIBL output conductance (5.7.9) and SCBE (5.7.7): `pclm`, `fprout`, `pdiblc1`, `pdiblc2`, `pdiblcb`, `pvag`, `pscbe1`, `pscbe2` | 5.7 | yes, as the oracle forms it | `output_conductance.sp` checks CLM with and without series resistance, including four fingers, lengths from 0.15 to 10 µm and both signs of `pvag`. It also checks `id` and `gds` at `epsrox = 2.5` and `5.2` at 3 V and 5 V. At `pclm = 1e-6` the oracle gives `gds = 6.98233e-8 S` at 3 V and `8.97293e-9 S` at 5 V. Both pass at `2e-4`. The 3 V probes in `synthetic_cards.sp` give the same channel slope with impact ionisation enabled or disabled. `dc_edge_cases.sp` checks all three conductances on 0.15 µm DIBL devices at two body biases. `pocket_output_resistance.sp` holds `fprout` on 16 instances at `2e-4` (below), and `pocket_output_resistance_temperature.sp` and `pocket_output_resistance_cold.sp` repeat them at 125 °C and −40 °C. `output_conductance_scbe.sp` holds an active SCBE term from `1e-5` to `1e-2` on 27 instances at `2e-4`, and `output_conductance_scbe_temperature.sp` repeats them at 125 °C. A non-positive `pclm` and a negative `fprout` are fatal in the oracle's parameter check on a checked and an unchecked card alike (`aborted/pclm_zero.sp`, `aborted/pclm_negative.sp`, `aborted/fprout_negative.sp`) |
| Drain-induced threshold shift by pocket implant (5.7.4, 5.7.15): `pdits`, `pditsd`, `pditsl`, with the pocket factor of (5.7.6) | 5.7.4, 5.7.15, 5.8.1 | yes, as the oracle forms it (below) | `dits_output_conductance.sp` holds the term at `2e-4` on 49 instances: `pdits` alone (`Vadits = 2 V`), a positive, a negative and a fast `pditsd` (the output conductance turns negative), `pditsl` at three lengths, `fprout`, the gate-dependent series resistance, `pvag`, DIBL, impact ionisation, SCBE, the geometry terms of `pdits` and `pditsd`, a checked card, the source-end velocity limit, reverse body bias, reverse operation, four fingers, a narrow width, parallel multiplicity and p-channel cards at mirrored biases; `dits_output_conductance_temperature.sp` and `dits_output_conductance_cold.sp` repeat them at 125 °C and −40 °C. The two fatal negative values are `aborted/pdits_negative.sp` and `aborted/pditsl_negative.sp` |
| Impact ionisation (6.1.1): `alpha0`, `alpha1`, `beta0` | 6.1 | yes | `impact_ionisation.sp`: `isub` and the channel `id` at `Vds = 3 V` and `5 V`, two lengths. `dc_edge_cases.sp` checks both currents at −3 V and `m = 1, 2` |
| Temperature mapping of the current (12.1.3, 12.2, 12.3, 12.4): `ute`, `ua1`, `ub1`, `uc1`, `at`; `tempmod` 0 and `tempmod` 1, whose laws are factors on the card's values with the difference from `tnom` in kelvin (below); `tempmod` 2 and 3, which the 4.7.0 and 4.8.0 manuals define: at 2 the laws of 1 with the pocket-implant shift of the threshold at the thermal voltage of `tnom`, on either line; at 3, on the 4.6 line alone, the same with the mobility coefficients under a power law; at 3 the 4.5 line is the reset to 0 (below) | 12; (2.21) and 13.2 of the 4.8.0 manual | yes | `operating_temperature.sp` and `operating_temperature_high.sp`: `-40 °C` and `125 °C`, with and without `rdsw`; `temperature_model.sp` and its `_temperature` and `_cold` copies hold `tempmod = 1` at 27, 125 and −40 °C on 70 instances each, every card beside the `tempmod = 0` card the laws predict, within `3.7e-7` at `2e-4`. `temperature_model_later.sp` and its `_temperature` and `_cold` copies hold `tempmod = 2` on either line, `tempmod = 3` on the 4.6 line and the reset of 3 on the 4.5 line and of 4 on both, at 27, 125 and −40 °C on 229 instances each: every card at 2 beside the card at 1, every card at 3 beside the card at 2 whose mobility coefficients carry the power law, and the pocket-implant shift at 2 and 3 against its value at 1, 1832 values each within `2.8e-7` at `2e-4` |
| Limits and card units of the current: `keta`, `ua`-`uc` mobility denominator, `prwg` and the width at bias (`dwg`) below their floors; `u0` above 1 in cm²/(V s), `ndep` above `1e20` and `nsd` above `1e23` in m⁻³; `dwc`, `dwj` defaulting from `wint`; `beta0` omitted or non-positive with `alpha0` set | 1.3, 3.2, 5.1, 5.2, 5.3, 6.1 | yes, as the oracle forms it | `synthetic_cards.sp`: each row of the review of #177 as one change to the `base` card, `2e-4` relative |
| The 4.6 line of the model (`version = 4.6` to `4.65`; the oracle runs its 4.6.5 code): the defaults of an omitted `ud` and `vfb`, the two that differ from 4.5.0, and the CLM and SCBE length with the card's `epsrox`, the fix of 4.6.3, on a card of either polarity | — | yes, including stress and a nonzero temperature-adjusted `ud`, with internal or external resistances. At any `epsrox`, `litl = sqrt(3 (3.9 / epsrox) TOXE XJ)` on the line, where the 4.5 line keeps `sqrt(3 TOXE XJ)` (below) | `version_defaults.sp` holds ten cards of both lines, at `ud` omitted, `1e14` and `0`, at `2e-4` on `id`, `vdsat`, `gm` and `gmbs` (largest error `4.1e-6`); `pinned_gf180mcu_pfet_06v0*.sp` hold the pinned 4.6 card (below); `external_resistance_46*.sp` hold the external resistances on the line, where the 4.6.5 code prints the 4.5.0 operating point (largest error `5.1e-7`); `clm_length_46.sp` and its `_temperature` and `_cold` copies hold the length at another `epsrox` at 27, 125 and −40 °C (384 values each within `1.1e-7` at `2e-4`). `mobility_ud_46.sp` and its `_temperature` and `_cold` copies hold the `ud` term at `mobmod` 0 to 3 and the stress effect (688 values each within `1.26e-6` at `2e-4`) |
| The temperature coefficient of the series resistance `prt` (12.4.1 to 12.4.6) at `tempmod` 0: `rdsw` and `rdswmin` of an `rdsmod = 0` card and `rsw`, `rdw`, `rswmin` and `rdwmin` of an `rdsmod = 1` card each gain `prt (T/Tnom - 1)` in its own unit; inert at `tnom`. At `tempmod` 1 (12.4.7 to 12.4.12) each is multiplied by `1 + prt (T - Tnom)` instead | 12.4 | yes, as the oracle applies it: an external resistance the shift makes negative is set to zero; an internal one is set to zero on a checked card at the geometry its model sets up last and kept, as shifted, at every other size of the model and on an unchecked card (below) | `resistance_prt.sp` and its `_temperature` and `_cold` copies hold 36 instances each at `2e-4` (largest error `1.5e-7`): the internal resistance at two drain biases, in moderate inversion, near threshold, at a reverse and a forward body bias, with the gate and the body dependence, with two width exponents, at three widths, on four fingers, with `m = 3`, at three lengths, in reverse operation, with a negative coefficient, on cards whose `tnom` is −40 °C and 125 °C, with a dominant minimum, on an unchecked card, on p-channel cards, with impact ionisation and on the 4.6 line; the external resistances by default, on a short and narrow device, gate and body dependent, in reverse, with `m = 3`, on a p-channel card, on fingers and at a low drain bias, and a card whose four resistances turn negative at −40 °C. `resistance_prt_clamp.sp` and its `_temperature` and `_cold` copies hold the clamp of an internal resistance at the checked geometry on 16 instances each at `2e-4` (largest error `5.7e-8`): the minimum alone, the minimum and `rdsw` together, with a negative `prwg`, on a p-channel card, on a 1 µm by 0.15 µm device and on four fingers with `m = 3`. `pinned_gf180mcu_pfet_06v0_cold.sp` and `pinned_gf180mcu_pfet_06v0_hot.sp` hold the pinned card, which writes `prt = 454`, at −40 °C and 125 °C (below) |
| Deferred current features: an ill-conditioned saturation voltage with internal resistance (`refused/resistance_cancellation.sp`, where the oracle's printed conductance is not the slope of its own current: `refused/resistance_cancellation_slope.sp`, below) and a negative internal resistance of half the channel resistance or more, where the oracle prints `nan` ("A negative internal source/drain resistance", below). A negative internal resistance on a checked card is held at both sizes of a model the deck sets up at two (`resistance_negative_check.sp`, below). Held since the earlier increments of this row, as the oracle has them: a negative `a2` on an unchecked card, and one above 1, with the saturation Early voltage of either sign, refused where the operand of the channel-length modulation is not positive (`nonsaturation_negative.sp`); a negative internal resistance on an unchecked card (`resistance_negative.sp`, `resistance_negative_gated.sp`) and the clamp at a confirmed geometry on a checked card; `rdsmod` other than 0 or 1 and `mobmod` beyond its models, reset to 0 (`selector_reset.sp`), and either selector, or `paramchk`, written as a fraction, read as the nearest integer (`selector_fraction.sp`); an external resistance written negative, set to zero (`external_resistance_negative.sp`); an `a2` below 0.01 on a checked card, set to 0.01 (`nonsaturation_zero.sp`); a non-positive `pclm` and a negative `fprout`, fatal in the oracle (`aborted/`); `mobmod` 3 on the 4.6 line, including short channels and temperature scaling (`mobility_high_k.sp`, `mobility_high_k_ud.sp`, `mobility_ud_46.sp`) | 5.2, 5.3, 5.6, 5.7, 13 | `Dc::evaluate` and `Dc::drain_current` return a feature-specific `Unsupported` | Unit tests exercise the relevant entry points. `dc_edge_cases.sp` checks `Dc::vth` with `mobmod = 1`. |
| Degenerate card values of `xj`, `toxp`, `toxe`, `epsrox`, `vsat`, `u0`, `drout`, `dsub`, `ndep` and `nsd` in the probes below | 1.1, 2.2, 2.4, 3.1, 5.2, 5.6, 5.7, 12.2, 12.3 | On each aborted deck, `Dc::evaluate` and `Dc::drain_current` return an `Unsupported` naming the parameter. `toxe`, `epsrox`, `ndep`, `nsd` and `dsub` also enter the threshold | The `aborted/` decks record ngspice-47's operating-point diagnostics. Devices `m8` and `m9` in `current_terms.sp` check the solved junction-depth and pocket-mobility controls |
| Source-end velocity limit and its small-signal response (`vtl`, `xn`, `lc`) | 5.9.2 | yes | `source_velocity.sp` covers the velocity and backscattering terms, width at bias, fingers, both polarities, reverse operation, and impact ionisation. |
| Velocity overshoot (5.9.1 to 5.9.3): `lambda` with its length, width and product terms | 5.9.1 | yes, as the oracle forms it and not as (5.9.2) has it (below): `Vdsat` and `Vdseff` are those of the plain `Esat`, and the factor of (5.9.3) then scales `Esat Leff` in the channel conductance, the `pvag` factor and `VAsat`, and in the CLM length on the 4.6 line; the card's own `lambda` switches the term and the geometry-scaled value acts with either sign. A bias at which a negative scaled coefficient takes the factor to zero or below is refused | `velocity_overshoot.sp` and its `_temperature` and `_cold` copies hold 194 instances (1555 values) each at `2e-4` against ngspice-47 at 27, 125 and −40 °C: the coefficient from `1e-11` to `1e-7`, the drain bias from 0.01 V to 5 V, the gate and the body bias, lengths from 0.05 µm to 10 µm and widths from 0.5 µm to 100 µm, `xj`, `toxe`, `u0`, `vsat` and the pocket factor, the default mobility and `mobmod` 1 and 2, `pclm`, `pvag`, `fprout`, DITS, DIBL, SCBE and impact ionisation, the internal and the external resistance, the source-end velocity limit, the diffusion resistance and the substrate network, fingers, `m`, `delvto`, `mulu0` and the stress effect, a checked and an unchecked card, the geometry terms at `binunit` 1 and 2 with the sign cases, cards of the 4.6 line, p-channel cards at mirrored biases and reverse operation. The largest relative error is `9.3e-6`, a `gmbs` of `1.7e-4 S`; every other value is within `2.4e-6`. `refused/velocity_overshoot_reversed_field.sp` and `aborted/velocity_overshoot_reversed_field.sp` record the oracle below a zero factor. Reproduce: `CAPSAICIN_BSIM4_DECK=velocity_overshoot cargo test -p capsaicin --test bsim4_oracle` |
| The width exponent `wr` of the source/drain resistance away from 1 (5.3.1, 5.6.2), with `Vdsat` held at `vsat = 8e4 m/s` | 5.3, 5.6 | yes, as the oracle forms it: `Rds = rdsw / (1e6 Weffcj)^wr` at `wr` of 0.5, 0.8, 1.2, 2 and 3 with `prwg`, beside `rdswmin` at 1.5, on a p-channel card and a checked card, at 0.5 µm to 50 µm, on four fingers and with multiplicity, in saturation, in the linear region, near threshold with a reverse body bias and in reverse operation | `width_exponent.sp` holds `vdsat`, `vdseff`, `id`, `gm`, `gds` and `gmbs` on 120 instances (720 values) at `2e-4` against ngspice-47; the largest relative error is `2.9e-7` (`gds`). Reproduce: `CAPSAICIN_BSIM4_DECK=width_exponent cargo test -p capsaicin --test bsim4_oracle` |
| The geometry scaling the oracle applies to a card: the `l<p>`, `w<p>` and `p<p>` terms of the threshold, charge, mobility, resistance, saturation, output-conductance, impact-ionisation and process parameters (below), `ud`, `ud1`, `prt`, `dvt0w`, `dvt1w`, `dvt2w`, `nsub`, `xt` and `vbm` included | — | yes, as the oracle applies it | `2e-4` relative. `geometry_scaling.sp`: 51 parameters with their length, width and product terms, separately and together, at four geometries and three biases; `geometry_scaling_temperature.sp`: the temperature coefficients at 125 °C; `geometry_scaling_residual.sp` and its `_temperature` and `_cold` copies: 63 instances each at 27, 125 and −40 °C, 504 observables each within `5.1e-7`, every card with a term next to the control that writes the sum |
| The pinned gf180mcu `nfet_06v0` card | — | yes: the five corners meet the current and conductance tolerances of `docs/models.md`, and the typical corner meets them at −40 °C and 125 °C | `pinned_gf180mcu_nfet_06v0.sp` and its `_ss`, `_ff`, `_sf` and `_fs` copies hold the internal quantities at `1e-4`; `pinned_gf180mcu_nfet_06v0_current.sp` and its `_ss`, `_ff`, `_sf` and `_fs` copies hold the current and conductances at `1e-3`, including the wrapper defaults at the typical corner; `pinned_gf180mcu_nfet_06v0_current_cold.sp` and `pinned_gf180mcu_nfet_06v0_current_hot.sp` hold them at −40 °C and 125 °C; `pinned_gf180mcu_nfet_06v0_forward_body.sp` and its `_<corner>`, `_cold` and `_hot` copies hold 22 of the instances at a forward body bias of 0.5 V, the junction quantities beside the nine (below). They need `CAPSAICIN_PDK_GF180MCU` and are skipped without it; the Corpus workflow compares them in CI (below) |
| The pinned gf180mcu `pfet_06v0` card | — | yes at the five corners and at −40, 25 and 125 °C, as a 4.6 card with the DITS output conductance and `prt` | `pinned_gf180mcu_pfet_06v0.sp` holds `vth`, `vgsteff`, `vdsat`, `vdseff`, `isub`, `id`, `gm`, `gds` and `gmbs` of 25 instances at `1e-3`, with the `docs/models.md` floors; its `_ss`, `_ff`, `_sf` and `_fs` copies hold the same instances at the other corners, and its `_cold` and `_hot` copies at −40 °C and 125 °C (below); `pinned_gf180mcu_pfet_06v0_forward_body.sp` and its copies hold 22 of the instances at a forward body bias of −0.5 V, the junction quantities beside the nine (below). They need `CAPSAICIN_PDK_GF180MCU` and are skipped without it |
| The pinned gf180mcu `nfet_03v3` and `pfet_03v3` cards | — | yes at the five corners and at −40, 27 and 125 °C, with `tvoff` and an active SCBE term | `pinned_gf180mcu_nfet_03v3.sp` and `pinned_gf180mcu_pfet_03v3.sp` hold `vth`, `vgsteff`, `vdsat`, `vdseff`, `id`, `gm`, `gds` and `gmbs` of 29 instances in eight bins at `1e-3`, with the `docs/models.md` floors, at the `typical` corner and 27 °C; their `_ss`, `_ff`, `_sf` and `_fs` copies hold the same instances at the other corners, and their `_cold` and `_hot` copies at −40 °C and 125 °C; `pinned_gf180mcu_<device>_forward_body.sp` and its copies hold 25 of each card's instances at a forward body bias of 0.5 V, the junction quantities beside the nine (below). They need `CAPSAICIN_PDK_GF180MCU` and are skipped without it |
| The pinned gf180mcu `nfet_06v0_nvt` card | — | yes at the `typical` corner, at its `tnom` of 25 °C and at −40 °C and 125 °C: a 4.6 card with the pocket-implant shift of the threshold. The default grid (below) holds its other four corners | `pinned_gf180mcu_nfet_06v0_nvt.sp` holds the nine quantities of 25 instances at `1e-3`, with the `docs/models.md` floors (below); its `_cold` and `_hot` copies repeat them at −40 °C and 125 °C, and `pinned_gf180mcu_nfet_06v0_nvt_forward_body.sp` and its `_cold` and `_hot` copies hold 22 of the instances at a forward body bias of 0.5 V (below). They need `CAPSAICIN_PDK_GF180MCU` and are skipped without it |
| The pinned gf180mcu 5 V wrappers `nfet_05v0` and `pfet_05v0`, and the `_dss` FETs `nfet_03v3_dss`, `pfet_03v3_dss`, `nfet_06v0_dss` and `pfet_06v0_dss`, the 3.3 V and the 6 V cards behind a salicide-blocked diffusion on the drain and on the source | — | yes at the five corners and at −40, 27 and 125 °C, with no change to the DC core: each block is a call to a resistor subcircuit of the library, whose one resistor reads the circuit temperature, the width and block length the call passes and the corner's sheet resistance, with the voltage across itself at zero coefficients, and whose junction diode sits on the port. The model-card reader follows the call as one resistor on the way (`Walk::through_link`), and the comparison solves the biases of the MOSFET behind the two blocks | `pinned_gf180mcu_nfet_05v0.sp` (26 instances) and `pinned_gf180mcu_pfet_05v0.sp` (27) hold the nine quantities of the 6 V decks' instances and the wrapper's default size at `1e-3`, with the `docs/models.md` floors; `pinned_gf180mcu_nfet_03v3_dss.sp` and `pinned_gf180mcu_pfet_03v3_dss.sp` (44 each) and `pinned_gf180mcu_nfet_06v0_dss.sp` and `pinned_gf180mcu_pfet_06v0_dss.sp` (40 each) hold the instances of the card's deck and what the blocks add. Their `_<corner>`, `_cold` and `_hot` copies repeat them: 42 decks, 13,923 values, 12,834 above the floors within `9.14e-5` at `1e-3`, a `gmbs` at the forward body bias. They need `CAPSAICIN_PDK_GF180MCU` and are skipped without it (below) |
| The default grid of `docs/models.md` at the default geometry of the `device-oracle` catalogue: the 17 sky130 and the 11 gf180mcu devices, the 16 V pair through its wrappers | — | yes at every corner the library gives the device and at −40, 27 and 125 °C, with no change to the DC core. The nine devices whose drain reaches the MOSFET through a resistance of the wrapper leave out the drain's step of 0 V, where the oracle's drain is a node its own solve converges; the native 20 V device takes the full body bias without its instance at the drain and body biases of the supply with the gate at ground, and the p-channel 20 V device stops the body at half the supply, since there the internal drain diode of the wrapper conducts past its breakdown and lowers the drain of the MOSFET. The solve behind the resistors of a wrapper stops when its seed is the root, as at a drain port at the source potential | `pinned_<pdk>_<device>_grid.sp` holds the nine quantities at `1e-3`, with the `docs/models.md` floors: 195 instances on the 19 devices with a driven drain, 156 behind a drain resistance, 155 on `nfet_20v0_nvt` and 104 on `pfet_20v0`; 28 decks, 45,504 values, 37,233 above the floors within `1.04e-4`, the 16 V pair through its wrappers within `9.5e-8` and `nfet_20v0_nvt` within `3.0e-6`. `pinned_sky130_pfet_20v0_grid_body.sp` holds the third step of the body of the p-channel 20 V device, 52 instances, 393 observables above the floors within `6.6e-7`, the 18 where the wrapper's drain diode conducts at the oracle's own drain node (below) `a_drain_port_at_the_source_potential_is_its_own_solution` holds the solve on the `impact_ionisation.sp` card. The `_ss`, `_ff`, `_sf` and `_fs` copies of each grid deck, the `_leak` and `_wafer` copies of the 20 V devices that have those corner files, and the `_tt_cold` and `_tt_hot` copies (`_cold` and `_hot` on gf180mcu) repeat every instance at the other corners and at −40 °C and 125 °C: 165 decks, 29,922 instances, 269,298 values, 219,903 above the floors within `2.35e-4`, the 99 sky130 decks within `1.40e-4`. The `_fs`, `_sf`, `_leak`, `_tt_cold` and `_tt_hot` copies of the body-step deck of `pfet_20v0` hold its 52 instances again, each at the drain nodes the oracle solved at that corner or temperature: 2,340 values, 1,975 above the floors within `1.08e-6`. `the_default_grid_is_held_at_every_corner_and_temperature` holds each of the 170 copies to its deck with the corner or the temperature changed alone ("The corners and temperatures of the grid" below). They need their PDK variable and are skipped without it (below) |
| The pinned gf180mcu 10 V asymmetric pair, `nfet_10v0_asym` and `pfet_10v0_asym` | — | yes at the five corners and at −40, 27 and 125 °C, with no change to the DC core: each wrapper puts a drift resistor with temperature coefficients and the fingers as its multiplier, and a resistor that reads the voltage between the drain and the source port, `temper` and the instance's `dtemp`, on the drain of its core; the model-card reader follows both and the comparison solves the biases of the core behind them | `pinned_gf180mcu_nfet_10v0_asym.sp` and `pinned_gf180mcu_pfet_10v0_asym.sp` hold the nine quantities of 35 instances each at `1e-3`, with the `docs/models.md` floors: the drain to the 10 V of the device and the gate from off to 10 V, a reverse and a forward body bias, reverse operation at −0.1 V and −0.5 V (the `_reverse` decks take it from −0.7 V to −10 V), the extreme sizes, fingers and `m`. Their `_bias` decks hold a grid of 40 biases at the default size, and their `_<corner>`, `_cold` and `_hot` copies repeat both at the other corners and at −40 °C and 125 °C: 28 decks, 8,599 observables above the floors within `5.42e-5` (below). The 14 `_reverse` decks add 3,696 within `1.8e-4`, junction currents and conductances included. They need `CAPSAICIN_PDK_GF180MCU` and are skipped without it |
| The stress effect (chapter 13): the threshold shift (13.1.6) and the saturation-velocity factor (13.1.5), the finger average (13.1.8) and the stress factors (13.1.3, 13.1.5) with the width of one finger, on a card of either polarity; the oracle leaves the mobility (13.1.4) unchanged; the temperature coefficient `tku0` divides `ku0` by `1 + tku0 (T/Tnom − 1)`, temperatures in kelvin; the shifts of `k2` (`stk2`) and `eta0` (`steta0`), over the root of `Kstress_vth0² + 1e-9` raised to `lodk2` and to `lodeta0`, a root every shift of the threshold divides by | 13 | yes, as the oracle applies it | `2e-4` relative. `stress_effect.sp`: distances from 0.5 µm to 10 µm about references of 3 µm and 1.04 µm, two and four fingers with and without `sd`, a 1 µm width, reverse body bias, reverse operation, a `pmos` card, near threshold, `kvsat` of 0, 0.2, 1 and 2 and the pair −2 and −1 that the lower limit makes equal, a width exponent of 0.5 at both 10 µm and 1 µm and an exponent of 1.1 at 10 µm, and the length, product and `u0` width terms of the stress factors. `stress_effect_temperature.sp` repeats selected biases at 127 °C with `at` of 0, `3.3e4` and `1e5`. `stress_effect_tku0.sp`, `stress_effect_tku0_temperature.sp` and `stress_effect_tku0_cold.sp` hold `tku0` at 27, 127 and −40 °C on 72, 82 and 72 instances (576, 656 and 576 observables, largest error `3.4e-8`): each card that writes `tku0` next to the control the law predicts, which the oracle prints alike to within `6e-12`, at saturation, in the linear region, at a reverse body bias, on two fingers, in reverse operation, with the effect off, with length and width terms in the stress factor of `ku0`, on a card whose `tnom` is 25 °C and on a p-channel card. `stress_effect_k2_eta0.sp`, `stress_effect_k2_eta0_temperature.sp` and `stress_effect_k2_eta0_cold.sp` hold the shifts of `k2` and `eta0` and that base at 27, 125 and −40 °C on 126 instances each (1008 observables each, largest error `1.7e-7`, a `gmbs` of −2.4 µS): each card next to the control with its `vth0`, `k2` and `eta0` moved by the law, which the oracle prints alike to within `3e-15`, with `lodk2` at −1, 0, 0.5, 2 and 10 and `lodeta0` at −2, 0 and 2, a negative coefficient, `etab`, the smooth floor of the DIBL coefficient, another `toxm`, a `k2` the shift makes negative at its body limit, the length and the product term of the stress factor, `xw`, `wlod` and `wlodvth = 0.5`, stress factors of 1e-4, 0, −1, 1 and −0.1, fingers, reverse operation, `delvto`, `m = 3`, a p-channel card and a card whose `tnom` is 25 °C. `stress_effect_references.sp` and its `_temperature` and `_cold` copies hold the length and product references of both stress factors (`llodvth`, `wlodvth`, `llodku0`, `wlodku0`) away from 1 at 27, 125 and −40 °C on 187 instances each, every card next to the control with its coefficients folded into exponent 1, which the oracle prints alike to `4.3e-15` (below): 8,922 observables above the floors within `8.7e-7` at `2e-4` |
| The pinned sky130 `nfet_01v8` card | — | yes at the five corners and at −40, 27 and 125 °C, stress effect included | `pinned_sky130_nfet_01v8.sp` holds `vth`, `vgsteff`, `vdsat`, `vdseff`, `isub`, `id`, `gm`, `gds` and `gmbs` of 24 instances at the `tt` corner and 27 °C at `1e-3`, with the `docs/models.md` floors; its `_ss`, `_ff`, `_sf` and `_fs` copies hold the same instances at the other corners, and its `_tt_cold` and `_tt_hot` copies at −40 °C and 125 °C. They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The pinned sky130 `pfet_01v8` card | — | yes at the five corners and at −40, 27 and 125 °C, the body-dependent resistance included | `pinned_sky130_pfet_01v8.sp` holds the nine quantities of 23 instances at the `tt` corner and 27 °C at `1e-3`, with the `docs/models.md` floors; its `_ss`, `_ff`, `_sf` and `_fs` copies hold the same instances at the other corners, and its `_tt_cold` and `_tt_hot` copies at −40 °C and 125 °C. They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The pinned sky130 `nfet_g5v0d10v5` card | — | yes at the five corners and at −40, 27 and 125 °C, the pocket-implant factor included | `pinned_sky130_nfet_g5v0d10v5.sp` holds the nine quantities of 22 instances at `1e-3`, with the lengths and biases scaled to the device (below); its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them, the cold deck with `x7` at a forward body bias of 0.35 V (below). It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 `pfet_g5v0d10v5` card | — | yes at the five corners and at −40, 27 and 125 °C, at geometries chosen bin by bin, the substrate-resistance network included | `pinned_sky130_pfet_g5v0d10v5.sp` holds the nine quantities of 22 instances at `1e-3`, with the `docs/models.md` floors (below); its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them. It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 `pfet_01v8_lvt` card | — | yes at the five corners and at −40, 27 and 125 °C, a numeric `tvoff` included | `pinned_sky130_pfet_01v8_lvt.sp` holds the nine quantities of 23 instances at `1e-3`, with the two shortest lengths moved to 0.35 µm (below); its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them. It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 `nfet_01v8_lvt` card | — | yes at the five corners and at −40, 27 and 125 °C, at geometries chosen bin by bin | `pinned_sky130_nfet_01v8_lvt.sp` holds the nine quantities of the 24 instances of the `nfet_01v8` deck at `1e-3`, with the two-finger instances at 3 µm and the four-finger one at 2 µm (below); its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them. It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 `pfet_01v8_hvt` card | — | yes at the five corners and at −40, 27 and 125 °C, at geometries chosen bin by bin | `pinned_sky130_pfet_01v8_hvt.sp` holds the nine quantities of the 23 instances of the `pfet_01v8` deck at `1e-3`, with the four-finger stress instance at 4 µm (below); its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them. It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 16 V pair, `nfet_g5v0d16v0` and `pfet_g5v0d16v0` | — | yes at the five corners and at −40, 27 and 125 °C,: the first pinned `rdsmod = 1` cards, with the external source and drain resistances, diffusion squares in series, and the stress effect | `pinned_sky130_nfet_g5v0d16v0.sp` and `pinned_sky130_pfet_g5v0d16v0.sp` hold the nine quantities of 27 and 23 instances at `1e-3`, with the `docs/models.md` floors; every instance gives its size, because the wrapper defaults lie in no bin. The n-channel drain bias goes to 16 V at all five corners and at −40, 27 and 125 °C; at `tt`, 27 °C, the substrate current there is 41 mA and lifts the intrinsic body by 1.03 V (below), and the `ff`, `sf` and −40 °C decks, where the lift is larger, run under `reltol=1e-8`. Their `_<corner>` copies and their `_tt_cold` and `_tt_hot` copies repeat the instances (below), and `pinned_sky130_<device>_grid.sp` holds each device through its wrapper, behind the drift resistor of the wrapper and with its own stress distances ("The default grid at the catalogue's geometry"). They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The pinned sky130 RF n-channel FETs, `rf_nfet_01v8` | — | yes at the five corners and at −40, 27 and 125 °C,: `rdsmod = 1` with `rsw = rdw`, `rgatemod = 3`, the cells' multipliers, diffusion squares and junction areas and perimeters, as the cells write them | `pinned_sky130_rf_nfet_01v8.sp` holds the nine quantities of 28 instances at `1e-3`: the calls of the 18 cells and the first cell at seven biases, without squares and at `m = 1`; its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them, the hot deck with the three instances at the forward body bias at 0.35 V. With the cells' junctions the seven decks agree within `9.4e-7` at the corners, `3.5e-8` at −40 °C and `1.2e-5` at 125 °C, where the omitted geometry left `1.2e-4` (below). It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 RF p-channel FETs, `rf_pfet_01v8` | — | yes at the five corners and at −40, 27 and 125 °C: `rdsmod = 1` with `rsw = rdw`, a gate and body dependence of the external resistance (`prwg = 0.1376`, `prwb = -0.3235`), `rgatemod = 3`, the cells' multipliers, diffusion squares and junction areas and perimeters | `pinned_sky130_rf_pfet_01v8.sp` holds the nine quantities of 28 instances at `1e-3`, on the cores and bins of the n-channel deck at the negated biases, and its `_<corner>` and `_tt_cold`/`_tt_hot` copies repeat them (below), the hot deck with the three instances at the forward body bias at −0.35 V: within `9.0e-7` at the corners, `1.5e-7` at −40 °C and `1.2e-5` at 125 °C. They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The pinned sky130 5 V RF n-channel FETs, `rf_nfet_g5v0d10v5` | — | yes at the five corners and at −40, 27 and 125 °C: `rdsmod = 1` with `rsw = rdw` and both a gate and a body dependence of the external resistance, `rgatemod = 3`, the cells' multipliers, `2` to `10`, diffusion squares and junction areas and perimeters | `pinned_sky130_rf_nfet_g5v0d10v5.sp` holds the nine quantities of 18 instances at `1e-3`: the calls of the eight cells and the first cell at seven biases, without squares and at `m = 1`, and its `_<corner>` and `_tt_cold`/`_tt_hot` copies repeat them: within `3.9e-8` at the corners, `3.6e-8` at −40 °C and `5.9e-5` at 125 °C, where the cell's junction carries 1.2 µA on the forward body bias. The drain bias goes to 4.5 V where the substrate current of the card peaks (below). It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 native and ESD FETs: `nfet_03v3_nvt`, `nfet_05v0_nvt`, `esd_nfet_05v0_nvt`, `esd_nfet_01v8`, `esd_nfet_g5v0d10v5` and `esd_pfet_g5v0d10v5` | — | yes at the five corners and at −40, 27 and 125 °C, at the centre of every bin of the card, with no engine change; the stress effect on the two nvt FETs and the ESD native 5 V FET | Each `pinned_sky130_<device>.sp` holds the nine quantities of 15 to 23 instances at `1e-3`, with the `docs/models.md` floors: nine biases on the first bin, every other bin in saturation, fingers, the stress distances and diffusion squares; its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them, the cold deck of the ESD 5 V n-channel FET with `x7` at a forward body bias of 0.35 V (below). They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The pinned sky130 standard wrappers `pfet_01v8_mvt`, the core of the `rf_pfet_01v8_mvt` cells, and `special_nfet_pass_lvt` | — | yes at the five corners and at −40, 27 and 125 °C, at the centre of every bin of the card, with no engine change; the stress effect on `pfet_01v8_mvt`, and a pass-gate wrapper that keeps its stress distances from the MOSFET | `pinned_sky130_pfet_01v8_mvt.sp` holds the nine quantities of 16 instances at `1e-3` and `pinned_sky130_special_nfet_pass_lvt.sp` those of 12 instances, with the `docs/models.md` floors: nine biases on the first bin, every other bin in saturation, fingers, the stress distances and diffusion squares; their `_<corner>` copies and their `_tt_cold` and `_tt_hot` copies repeat them, the cold deck of the pass gate with `x7` at a forward body bias of 0.35 V, and their `_bias` decks repeat a grid of 40 biases on the first bin, between the linear and the saturated point, at the same corners and temperatures, within `1.0e-7` (below). They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The centre of every bin of the seven binned standard sky130 devices, `nfet_01v8`, `pfet_01v8`, `nfet_01v8_lvt`, `pfet_01v8_lvt`, `pfet_01v8_hvt`, `nfet_g5v0d10v5` and `pfet_g5v0d10v5`, and of the two gf180mcu 3.3 V cards | — | yes at the five corners and at −40, 27 and 125 °C, one instance per bin at saturation bias, at a low drain bias, at a low gate bias, at a forward body bias, in reverse operation, at mid overdrive, in the off state, in subthreshold and in the linear region, and, on six of them, at saturation bias on two fingers, with no engine change | `pinned_sky130_<device>_bins.sp` holds the nine quantities of 48 to 198 instances at `1e-3`, with the `docs/models.md` floors, and its `_<corner>`, `_tt_cold` and `_tt_hot` copies repeat them; `pinned_gf180mcu_<device>_bins.sp` holds the sixteen bins of each 3.3 V card the same way, with its `_<corner>`, `_cold` and `_hot` copies (below). Their `_bins_low_drain` and `_bins_low_gate` decks repeat every instance at two other biases of the default grid of `docs/models.md`, each with a reverse body bias: 90,103 observables above the floors within `3.4e-6`. Their `_bins_forward_body`, `_bins_reverse_operation` and `_bins_moderate` decks repeat every instance at three other biases of the family: 147,009 observables above the floors within `2.1e-5`, and the sky130 forward body decks hold the junction currents and conductances too, 22,344 values within `7.0e-11`. Their `_bins_off`, `_bins_subthreshold` and `_bins_linear` decks repeat every instance at three more biases of the family, with the body at the source: 123,408 observables above the floors within `1.2e-6`; and the `_bins_fingers` decks of six of the devices hold, at saturation bias on two fingers, the bins the oracle solves: 22,886 observables above the floors within `2.1e-5` (below). They need their PDK variable and are skipped without it |
| The pinned sky130 RF n-channel FETs `rf_nfet_01v8_lvt`, their `b` cores | — | yes at the five corners and at −40, 27 and 125 °C: `rdsmod = 1` with `rsw = rdw`, `rgatemod = 3` and the cells' multipliers, at the fixed contacts, since the library writes no fixed-size cell of this device with diffusion squares or a junction area; the cold deck takes its forward body bias at 0.35 V | `pinned_sky130_rf_nfet_01v8_lvt.sp` holds the nine quantities of 26 instances at `1e-3`, with the `docs/models.md` floors: the ten cores the entry point carries at their eighteen sizes with the biases cycling over them, then the first core at all seven biases and at `m = 1`. Its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them (below). It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The resistors a wrapper puts in series with a MOSFET's terminals: the fifteen `aF` cells of `rf_nfet_01v8_lvt`, `rf_pfet_01v8` and `rf_pfet_01v8_mvt`, each a gate, a drain and a source resistor and three capacitors around a standard wrapper | — | yes, with no engine change: the model-card reader reports the resistors from each port of the cell to the MOSFET, and the comparison solves the MOSFET's biases behind them, in forward and in reverse operation | `pinned_sky130_rf_nfet_01v8_lvt_af.sp` (14 instances), `pinned_sky130_rf_pfet_01v8_af.sp` (12) and `pinned_sky130_rf_pfet_01v8_mvt.sp` (10) hold the nine quantities at `1e-3`, with the `docs/models.md` floors, and their `_<corner>`, `_tt_cold` and `_tt_hot` copies repeat them: 2,161 observables above the floors within `3.2e-4`, none above `1.5e-6` below 125 °C (below). Their `_bias` decks, `pinned_sky130_rf_nfet_01v8_lvt_af_bias.sp`, `pinned_sky130_rf_pfet_01v8_af_bias.sp` and `pinned_sky130_rf_pfet_01v8_mvt_bias.sp`, take every cell at the seven biases and the first cell in reverse operation, at the same corners and temperatures: 6,480 observables above the floors, none above `1.5e-6` below 125 °C, and at 125 °C within `3.3e-4` at the forward body bias. The cells bin on the width per finger, so the decks carry `* ngbehavior: hsa`. They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| A call that holds more than one MOSFET: the per-cell files of the `aF`, `aM` and `hcM04` cells of `rf_nfet_01v8_lvt` and `rf_pfet_01v8` that the entry point does not load, each two to eight calls of a standard wrapper back to back, one in each direction, with no resistor | — | yes at the five corners and at −40, 27 and 125 °C, with no change to the DC core: the model-card reader resolves every MOSFET of a call (`Library::resolve_each`) with each terminal followed to the port of the cell, and the comparison evaluates each at the biases of its own ports; the cold decks take their forward body bias at 0.35 V | `pinned_sky130_rf_nfet_01v8_lvt_back_to_back.sp` (26 cells, 118 MOSFETs) and `pinned_sky130_rf_pfet_01v8_back_to_back.sp` (31 cells, 136 MOSFETs) hold the nine quantities at `1e-3`, with the `docs/models.md` floors, and their `_<corner>`, `_tt_cold` and `_tt_hot` copies repeat them (below). Their `_bias` decks, `pinned_sky130_rf_nfet_01v8_lvt_back_to_back_bias.sp` (the 26 cells at the seven biases and the first in reverse operation: 183 instances, 716 MOSFETs) and `pinned_sky130_rf_pfet_01v8_back_to_back_bias.sp` (31 cells, 218 instances, 842 MOSFETs), take every cell at every bias, at the same corners and temperatures: 92,260 observables above the floors within `2.6e-6` (below). They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The `cM` cores of `rf_nfet_01v8_lvt`, the eighteen per-cell files of four or six calls of the standard wrapper, and the `mcM04W3p00L0p15` cell of `rf_pfet_01v8`: pairs back to back, with every terminal at a port, and, on the `cM` cores, two dummies with their gate at the substrate port, one from the source port to the substrate port and one the other way round | — | yes at the five corners and at −40, 27 and 125 °C, with no change to the DC core or the reader: a `cM02` cell is a pair and the two dummies, a `cM04` cell two pairs and the two dummies, and the `mcM04` cell two pairs; each dummy is the off state at the voltage between the source port and the substrate port, with a forward body bias where the substrate port is the higher; the cold decks take their forward body bias at 0.35 V | `pinned_sky130_rf_nfet_01v8_lvt_cm.sp` (18 cells and the first at all seven biases and in reverse operation: 26 instances, 122 MOSFETs) and `pinned_sky130_rf_pfet_01v8_mcm04.sp` (the cell at the seven biases and in reverse operation: 8 instances, 32 MOSFETs) hold the nine quantities at `1e-3`, with the `docs/models.md` floors, and their `_<corner>`, `_tt_cold` and `_tt_hot` copies repeat them (below). `pinned_sky130_rf_nfet_01v8_lvt_cm_bias.sp` and its copies take every core at the seven biases and the first in reverse operation, at the same corners and temperatures: 31,824 observables above the floors within `7.9e-5`, none above `1e-5` but a `gds` of the off state (below). They need `CAPSAICIN_PDK_SKY130` and are skipped without it |
| The pinned sky130 RF p-channel device `rf_pfet_01v8_lvt`, whose per-cell files the entry point of the library does not load: the eight `aM02` and `aM04` cells, each two or four calls of the standard wrapper `pfet_01v8_lvt` back to back, one in each direction, with every terminal at a port | — | yes at the five corners and at −40, 27 and 125 °C, with no change to the DC equations; the guard of the body junctions had taken the manual's default of `njd` for the drain junction where the oracle takes the card's `njs`, and refused the reverse call of a pair at the forward body bias (below) | `pinned_sky130_rf_pfet_01v8_lvt.sp` holds the nine quantities of 57 instances, 170 MOSFETs, at `1e-3`, with the `docs/models.md` floors: every cell at the seven biases and the first in reverse operation; its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies repeat them, 9,772 observables above the floors with a maximum relative error of `1.415e-5` at `fs` (below). It needs `CAPSAICIN_PDK_SKY130` and is skipped without it |
| The pinned sky130 20 V n-channel devices `nfet_20v0`, `nfet_20v0_nvt` and `nfet_20v0_zvt` | — | yes at the corners each device has and at −40, 27 and 125 °C, with no change to the DC core: each wrapper puts a behavioural drift resistor on the drain of its MOSFET, whose expression reads the ports, the circuit temperature through its parameters and the voltage at its own node next to the MOSFET. The model-card reader follows it, keeps the temperature of its parameters and names the node `SeriesResistance::TERMINAL`; the comparison solves the biases behind it by the secant method on the drain it reads. Only the wrapper's internal drain diode is neglected (exempted by name in the decks); the other parasitic diodes are not exempted, and some are forward biased at committed biases, where the nine MOSFET observables still agree | `pinned_sky130_nfet_20v0.sp`, `pinned_sky130_nfet_20v0_nvt.sp` and `pinned_sky130_nfet_20v0_zvt.sp` hold the nine quantities of 23 instances each at `1e-3`, with the `docs/models.md` floors, and their `_<corner>`, `_tt_cold` and `_tt_hot` copies repeat them: 18 decks, 3,726 values, 3,352 above the floors within `2.2e-5`. They need `CAPSAICIN_PDK_SKY130` and are skipped without it (below) |
| The pinned sky130 20 V p-channel device `pfet_20v0` | — | yes at the `tt`, `fs`, `sf` and `leak` corners and at −40, 27 and 125 °C, with no change to the DC equations: the wrapper puts a plain drift resistor, a constant at a temperature, on the drain of its MOSFET, and the MOSFET has the source area and perimeter of the card beside two squares of diffusion resistance. That junction current crosses the source resistance; its estimated drop is below a nanovolt at every bias of the decks. The card is on the 4.62 line, where the oracle reads the source-leakage coefficients and inherits omitted ones from their drain counterparts, and their leakage is part of the solve | `pinned_sky130_pfet_20v0.sp` holds the nine quantities of 23 instances at `1e-3`, with the `docs/models.md` floors, at the mirrored biases of the n-channel deck; its `_fs`, `_sf` and `_leak` copies hold them at the other corners, and its `_tt_cold` and `_tt_hot` copies at −40 °C and 125 °C: 1,242 values, 1,109 above the floors within `1.7e-6`. It needs `CAPSAICIN_PDK_SKY130` and is skipped without it (below) |
| The pinned sky130 isolated 20 V n-channel devices, `nfet_20v0_iso` and `nfet_20v0_nvt_iso` | — | yes: `nfet_20v0_iso` at the five corners of the base device and at −40, 27 and 125 °C, and `nfet_20v0_nvt_iso` at the three corners of the native device and at the three temperatures, with no change to the DC core or the reader: the wrapper has a fifth port, `sub`, that reaches a substrate diode alone, and a call names its nodes up to its model | `pinned_sky130_nfet_20v0_iso.sp` and `pinned_sky130_nfet_20v0_nvt_iso.sp` hold the nine quantities of 23 instances each at `1e-3`, with the `docs/models.md` floors, and their `_<corner>`, `_tt_cold` and `_tt_hot` copies repeat them: 12 decks, 2,484 values, 2,213 above the floors within `9e-6`, each family at its largest on a `gmbs` at 125 °C. They need `CAPSAICIN_PDK_SKY130` and are skipped without it (below) |
| The pinned sky130 cell `rf_nfet_20v0_nvt_withptap` | — | yes at the three corners of the native device and at −40, 27 and 125 °C, with no change to the DC core or the reader: two calls of `nfet_20v0_nvt`, `x0` and `x1`, with every terminal at a port of the cell, each behind its own drift resistor | `pinned_sky130_rf_nfet_20v0_nvt_withptap.sp` holds the nine quantities of both MOSFETs of 23 instances at `1e-3`, with the `docs/models.md` floors, and its `_fs`, `_sf`, `_tt_cold` and `_tt_hot` copies repeat them: 5 decks, 2,070 values, 1,860 above the floors within `1.5e-5`, at 125 °C on a `gmbs` in reverse operation. It needs `CAPSAICIN_PDK_SKY130` and is skipped without it (below) |
| The pinned sky130 reverse-isolated 20 V n-channel device `nfet_20v0_reverse_iso` | — | yes at the `tt`, `fs`, `sf`, `leak` and `wafer` corners and at −40, 27 and 125 °C: the isolated wrapper with the card of an earlier device, whose negative `prwg` the check sets to zero at the geometry of every call, whose `rdswmin` the temperature takes below zero away from its `tnom`, and whose impact ionisation lifts the intrinsic body by volts; the comparison confirms the parameter check for a library deck, the core clamps the resistance where the check is confirmed, brackets the root of the body equation and steps back from the trial biases its guards refuse | `pinned_sky130_nfet_20v0_reverse_iso.sp` holds the nine quantities of the 23 instances of the isolated device at `1e-3`, with the `docs/models.md` floors; its `_fs`, `_sf`, `_leak` and `_wafer` copies hold them at the other corners and its `_tt_cold` and `_tt_hot` copies at −40 °C and 125 °C: 1,449 values, 1,308 above the floors within `2.0e-5`, at 125 °C in reverse operation, where the wrapper's diodes conduct. They need `CAPSAICIN_PDK_SKY130` and are skipped without it (below) |
| The other pinned sky130 devices | — | not held: `aM02W5p00L0p25` of `rf_nfet_01v8_lvt`, which declares no port but the gate and connects its pair between two internal nodes; `mcM04W5p00L0p15` of `rf_pfet_01v8`, which connects the bulk of its wrappers to a node of its own; and the extracted 20 V cells without a subcircuit, whose MOSFETs sit between internal nodes ("The pinned sky130 20 V devices"). The four other special devices the entry point loads (`special_nfet_pass`, `special_nfet_latch`, `special_pfet_pass` and `special_nfet_pass_flash`) are BSIM3 cards, `level = 49` and `version = 3.2`, outside this model | — |
| Gate-induced drain and source leakage (GIDL/GISL): `agidl` to `egidl` and `agisl` to `egisl` with their `l`, `w` and `p` terms, on both releases and polarities, with terminal resistances and the substrate networks | 6 | yes, as the oracle forms it ("Gate-induced drain and source leakage" below) | `gate_leakage.sp` and its −40 °C and 125 °C copies (180 instances each) at `2e-4`; `leakage/gate_induced_leakage.sp` (40 instances) at `2e-4`; `pinned_leakage_sky130.sp` and `pinned_leakage_gf180mcu.sp` and their 125 °C copies at `1e-3` |
| Source and drain junction currents and conductances: `diomod` 0, 1 and 2, the bottom, isolation-sidewall and gate-edge diodes, `permod` 0 and 1, breakdown, current limiting and trap-assisted tunnelling, solved with the terminal resistances and the substrate network | 10.1, 11, 12.5 | yes, as the oracle forms them (below, "The source and drain junction diodes") | `junction_diodes`, `junction_geometry`, `junction_tunneling` and `junction_resistances`, each on the 4.5 and `_46` lines at 27, 125 (`_temperature`) and −40 °C (`_cold`), at `2e-4`; the `junction_probes/` decks at `2e-4`; the `pinned_*_junctions` decks at `1e-3`. Floors `1e-13 A` and `1e-13 S`. Reproduce: `CAPSAICIN_BSIM4_DECK=junction cargo test -p capsaicin --test bsim4_oracle` |
| Gate resistance of `rgatemod = 3` | 8.1 | yes, small signal only (`Dc::gate_network`); it carries no direct current, so the DC evaluation leaves the intrinsic gate at the terminal. The circuit block of #122 has to stamp it | "The RF wrappers at their ports" |
| The other gate-resistance models, well proximity, NQS, noise, gate tunnelling | 8, 14, 4 | off on every card; not needed | — |
| The substrate-resistance network (8.3.2), `rbodymod = 1`: `rbpb`, `rbps`, `rbpd`, `rbsb`, `rbdb` and `gbmin`, on a card of either polarity, with and without terminal resistances | 8.3 | yes, as the oracle forms it (below): the substrate current of one device lifts the intrinsic body across three parallel paths, and every observable is that of the card without the network at the lifted body bias; the body bias is the root of its equation, bracketed from the unloaded bias where the substrate current rises and then falls as the body rises | `body_resistance.sp` and its 125 °C and −40 °C copies hold 46 instances each at `2e-4` (largest error `3.1e-8`), with the body junctions conducting at a forward body bias of 0.5 V and in reverse operation at −0.5 V: one resistance lowered at a time, the floor at 1 mΩ with a zero and a negative value, the open side paths, `gbmin` shunting each resistance, a reverse and a forward body bias, a low drain bias, the gate off, a short and narrow device, fingers, `m = 3`, reverse operation, a stronger impact ionisation with a lift of 0.1 V, no impact ionisation, p-channel cards, the external, the diffusion and the internal resistances in series, a 4.6 card and the drain bias at 5 V. Each junction sits at its node of the network, where the oracle puts it, with the emission coefficient the oracle gives it; the junction current of each side node is part of the solve (`junction_probes/junction_drain_area.sp`, `body_resistance_junction.sp`). `body_resistance_peak.sp` and its 125 °C and −40 °C copies hold the root of the body equation beyond the stationary point of its residual on 19 instances each at `2e-4` (largest error `1.5e-5`): lifts of volts under a strong impact ionisation, a body lifted to forward of the source, a p-channel card, four fingers with `m = 3`, a wider network, fixed external contacts, the diffusion resistance, a 4.6 card and reverse operation (below) |
| The scalable substrate-resistance network (8.3.2), `rbodymod = 2`: the prefactors `rbps0`, `rbpd0`, `rbpbx0`, `rbpby0`, `rbsbx0`, `rbsby0`, `rbdbx0` and `rbdby0` with the exponents `l`, `w` and `nf` of `Leff`, of the width of one finger and of the number of fingers, on a card of either polarity | 8.3 | yes, as the oracle forms it (below): each resistance scales with the effective dimensions of the instance, `rbpb`, `rbsb` and `rbdb` as two paths in parallel, and the card keeps one, three or five resistances by the prefactors it writes (the five need one prefactor of each contact); the network is solved like the one of `rbodymod = 1` | `2e-4` relative. `body_resistance_scalable.sp` and its 125 °C and −40 °C copies hold 174 instances each (largest error `3.1e-8` at `2e-4`), with the body junctions conducting at 0.5 V as on those decks: the one-, the three- and the five-resistance network, a contact written by one prefactor alone, by one of each pair and by the drain's alone, each resistance pair and each exponent moved at a time at a narrow, a long and a two-finger device, the effective dimensions with `lint`, `wint`, `xl` and `xw`, `gbmin` shunting and carrying a path, the classic resistances left out, a 4.6 card, a lift of a few hundredths of a volt with the external, the diffusion and the internal resistances in series, fingers, `m = 3`, reverse operation and p-channel cards. A negative prefactor and both paths of `rbpb` at zero leave the oracle without an operating point: `aborted/body_resistance_negative.sp` records it, and the core refuses the card (below) |
| The substrate-resistance network on the pinned sky130 cards: every binned card sets `rbodymod = 1`, with 50 Ω resistances on the standard devices, 0.001 Ω to 1800 Ω on the 1.8 V RF FETs and `rbpb` of 140 Ω to 1000 Ω with 1e5 Ω contacts on the 5 V RF FETs | — | yes: the pinned decks take the substrate currents the network used to deny them | The pinned decks below, at drain biases to 16 V on the 16 V n-channel device and to 4.5 V where the 5 V RF card's substrate current peaks. The junction current of a forward body bias is part of the solve |

`Dc::evaluate` exposes the threshold, gate overdrive, `Vdsat`, `Vdseff`,
channel current `id`, substrate current `isub`, the gate-induced leakage
`igidl` and `igisl` with their derivatives (`gidl`, `gisl`), and `gm`,
`gds` and `gmb`, for a card of either polarity. The core differentiates the
current equations in the operating drain voltage at fixed gate and body
bias. It applies the small-signal conventions for `ud` and `vtl` below
and converts the resulting slope to the external terminals in reverse
operation. The gate and body conductances use central differences in
the applied voltages with a 10 µV step. Where this disagrees with a
10 nV step beyond the roundoff of the current, as near the pole of
`1 + prwg Vgsteff` in `derivative_branches.sp`, the core takes the
10 nV step. Near a stationary point the test halves the wider step. A
stable centred slope and a one-sided slope difference that halves with
the step identify smooth curvature. A stencil that still straddles a
jump returns `Unsupported`.
For a body conductance of a few
pS or less on a drain current of several mA, the 10 µV step can lose
digits to subtraction. When the estimated roundoff exceeds one part in
ten thousand of the slope, the body derivative applies the chain rule to
the current equations at the operating point. The four 1.58 V gate probes
in `nonsaturation_gate.sp` check this case, including a body conductance
of −7.679741863e-14 S on the `at_one` card. The other end of the
scale is a device off by the body effect, where the current answers
the body bias by a part in 1e12: on `nfet_20v0_nvt` at `(5, 0, -20) V`
the oracle prints `id = 4.85e-14 A`, `gm = 1.2203e-12 S` and
`gmbs = -4.0e-19 S`. There the 10 nV step sits at its roundoff, its
one-sided slopes a percent apart, while the 10 µV step is uniform and
gives the oracle's digits. Where the 10 nV step disagrees with itself
beyond its roundoff and the 10 µV step is uniform across its own step,
its one-sided slopes agreeing to a part in a thousand, the 10 µV step
stands: a branch inside it would leave those slopes apart by the jump
in the conductance. Before this rule the detector refused the point,
and the `(5, 0, -10) V` instance of the grid deck of the device passed
on the roundoff of its own bias alone.
`a_body_response_at_the_roundoff_of_the_narrow_stencil_is_evaluated`
holds the point at `(5, 0, -12) V` and at `(5, 0, -20) V`.
Both of those steps can also disagree on a smooth curve: an off device at
125 °C and a −20 V body carries a current whose roundoff is larger than
the estimate the detector allows. On `nfet_20v0_nvt` at `fs`, (Vd, Vg,
Vb) = (5, 0, −20) V at the ports, the one-sided slopes of one intrinsic
conductance differ by a factor of three at 10 nV and by 1.1 parts in a
thousand at 10 µV. The core then takes the derivative of its equations at
the bias, and accepts it only where the 10 µV slope agrees with it to a
part in a thousand, beyond the roundoff of that step. A wider difference
step is no substitute. In `derivative_branches.sp`, the `pole` model with
`rdsw=1e-13 rdswmin=200 prwg=-1.00000004813684984` has its pole 2 nV from
the operating overdrive: the 10 µV and 100 µV slopes step over it and
agree on about +2.1 mS, where ngspice-47 prints a `gm` of −2.462514 mS.
The derivative gives the latter, the slopes do not confirm it, and the
core refuses (`the_conductances_stay_on_the_branch_of_the_gate_resistance_pole`).
The four port tuples of "The 20 V wrappers at their ports" that the core
refused before this rule are held by `catalogue_charges_and_capacitances`.
The core also refuses ill-conditioned internal resistances and the
degenerate card values measured below.
With `rbodymod = 1` or `2` the three entry points solve the intrinsic body
node: the substrate current of one device crosses the network, three
parallel paths between the intrinsic body and the external bulk node, and
the observables are those of the intrinsic device at the lifted body bias.
The lift is solved for together with the terminal resistances, and the body
term of an external resistance sees the lifted node. On `rbodymod = 2` the
five resistances come from the scalable network of the card and the
effective dimensions of the instance (below). A negative or non-finite
`gbmin`, a non-finite resistance and, on the scalable network, a negative
or non-finite one are refused. The source and drain junction currents are
solved with the voltages ("The source and drain junction diodes" below).
Each junction takes the emission coefficient the oracle gives it: a card
that leaves `njd` unwritten gives its drain junction `njs`
("Other pinned sky130 devices").
The stress effect of chapter 13 is on when the instance gives `sa` and
`sb` (and `sd` with several fingers); it moves `vth0` by (13.1.6) with the
sign of the card's own `vth0` and scales the saturation velocity by
(13.1.5), and leaves the mobility unchanged, as the oracle does.

**Sign convention.** `id` is the channel current into the external drain
terminal: positive in the forward operation of an n-channel card, with
the drain above the source, negative in that of a p-channel card, with
the drain below the source, and the reverse of each when the device
conducts in reverse, which makes the external drain the operating
source. `gm`, `gds` and `gmb` are the small-signal responses to the
applied `vgs`, `vds` and `vbs`; in forward operation they are those of
the equivalent n-channel device for either polarity. A p-channel card is
evaluated as the n-channel device with `vds`, `vgs`, `vbs` and `vth0`
negated; every other card value is used as given, `vfb` included. The
oracle reports `@m[vth]` as a magnitude, `@m[id]` as positive in both
directions and for either polarity, and the derivatives relative to the
operating source. With `t = +1` for an n-channel card and `−1` for a
p-channel card, the oracle test passes the applied voltages to the
public API and converts the results for comparison:

| Operation | `@m[id]` | `@m[gm]` | `@m[gds]` | `@m[gmbs]` |
|---|---|---|---|---|
| forward, `t · vds ≥ 0` | `t · id` | `gm` | `gds` | `gmb` |
| reverse, `t · vds < 0` | `−t · id` | `−gm` | `gds + gm + gmb` | `−gmb` |

Impact ionisation gives a positive `isub` in both directions and for
either polarity: hole current out of the bulk of an n-channel card and
electron current into the bulk of a p-channel card. The carriers of the
channel type reach the operating drain, so the current into the external
drain is `id + isub` for an n-channel card and `id − isub` for a
p-channel card in forward operation, and `id` in reverse operation.
The gate-induced leakage adds to these: `igidl` enters an n-channel card
at its drain and `igisl` at its source, whichever way the channel
conducts, and both leave through the body (the signs reverse on a
p-channel card).
Parallel multiplicity `m` scales both currents and the conductances.
Current conservation in the full terminal stamp is tracked in #123.

### The source and drain junction diodes (ngspice-47, 2026-12-29)

`OperatingPoint::ibs` and `ibd` are the oracle's `@m[ibs]` and `@m[ibd]`:
the current from the body into each physical terminal, positive in forward
bias on either polarity, with trap-assisted tunnelling and the shunt of the
default `gmin = 1e-12 S`, multiplied by `m`. `gbs` and `gbd` are their
derivatives in the junction voltage. `id` remains the channel current.

What the manuals leave open, as measured on self-authored decks:

- A drain parameter the card omits takes the source's: the densities
  (`jsd`, `jswd`, `jswgd`), `njd`, `xtid`, `bvd`, `xjbvd`, `ijthdfwd`,
  `ijthdrev`, `jtsd`, `jtsswd`, `jtsswgd`, `vtsd`, `vtsswd`, `vtsswgd` and
  `xtsd`, `xtsswd`, `xtsswgd`. `dmci` takes `dmcg`.
- With `permod = 1` the gate-edge width is taken from a written perimeter.
  The 4.5.0 path keeps a negative remainder, which lowers the saturation
  current; the 4.6 path floors it at zero. A perimeter derived from the
  layout is used as it is.
- A junction with no area and no perimeter carries `1e-14 A` of saturation
  current on the 4.5.0 path, whatever the densities, and none on 4.6.
- The constant breakdown term `XJBV · exp(−BV / (NJ Vt))` is floored at
  `exp(−34)`, so on a large `BV` it does not cancel at zero bias.
- `diomod = 1` continues the forward characteristic by its tangent beyond
  the voltage at which it carries `ijth*fwd`; `diomod = 2` limits the
  reverse side too, and a reverse limit below the saturation current takes
  ten times that current. The 4.5.0 path resets a non-positive limit to
  `0.1 A`, a non-positive `bv*` to 10 V and an unusable `xjbv*` to 1; the
  4.6 path keeps them.
- Tunnelling: `VTSS − V` is floored at 1 mV and the exponential is
  continued by its tangent above 34 and held below −34. The 4.5.0 path
  reads no drain emission coefficient (`njtsd`, ...) and no `jtweff`. On the
  4.6 line a positive `jtweff` multiplies the gate-edge component by
  `1 + sqrt(jtweff / Weffcj)`; a negative one does nothing.
- `tnj`, `tnjsw` and `tnjswg` move no current on either line.

With a resistance at a terminal the junction current is solved with the two
internal nodes. With `rbodymod = 1` or `2` each junction has its own node
between the bulk node and the intrinsic body (between `rbsb` and `rbps`,
and between `rbdb` and `rbpd`); its voltage is the root of the balance of
that node, and the current it draws moves the intrinsic body with `isub`.

At zero external drain bias, unequal junction currents across resistances
leave a small intrinsic `Vds`, and the oracle then reports `id` and the
conductances in the frame of whichever intrinsic node is lower. The
comparison reads that frame from the larger of `ibs` and `ibd`.

The decks:

- `junction_diodes*.sp`: each `diomod` on both polarities, at zero bias, in
  reverse leakage, forward below and above `ijth*fwd`, and past `bvs`/`bvd`,
  with every density and limit different between source and drain.
- `junction_geometry*.sp`: the three densities one at a time with `permod`
  0 and 1, derived, written and zero geometry, fingers and `m`.
- `junction_tunneling*.sp`: each tunnelling component, its emission,
  temperature, voltage and width parameters, and the drain's own.
- `junction_resistances*.sp`: `rbodymod` 1 and 2, `rsh`, `rdsmod = 1` and
  both together, under forward body bias.
- `junction_probes/`: the points the core refused while it did not model the
  current, with the drain area, drain perimeter, breakdown, reverse leakage
  and omitted-area cases.
- `pinned_*_junctions*.sp`: `pfet_03v3` (tunnelling), `nfet_10v0_asym`
  (`diomod = 2`), `pfet_10v0_asym` (`diomod = 0`), sky130 `nfet_01v8` and
  `pfet_g5v0d16v0`, at reverse and forward body bias. The largest relative
  error of `id`, `ibs`, `ibd`, `gbs` and `gbd` was `1.1e-6`.

What is still refused:

- A junction area or perimeter that the instance omits and that only a
  layout the core does not derive decides: `geomod` other than 0, or a
  fractional finger count (`junction_coupled_terminals.sp`, `m4` and `m5`).
- A negative `ijth*` on the 4.6 line, a reverse limiting current equal to
  the saturation current, non-finite breakdown parameters, and a
  tunnelling component whose emission coefficient or voltage gives no
  current.

Records further down this page that say a junction current is not modelled,
or that a guard refuses a forward body bias, describe the core before this
change. Their decks keep the biases they were written at.

### The source and drain junction capacitances (ngspice-47, 2026-12-29)

`Dc::junction_charges` gives the depletion charge and capacitance of each
junction (10.2, with the temperature laws of 12.6) at the voltage the
resistances and the substrate network leave it, multiplied by `m`. The
capacitance is the oracle's `@m[capbs]` and `@m[capbd]`. The oracle prints no
junction charge, so the charge is held to the capacitance instead: it is
zero at zero bias and its derivative is the capacitance.

What the manual leaves open or prints differently, as measured on
self-authored cards:

- A drain parameter the card omits takes the source's of the same component.
  An omitted `cjswgs`, `mjswgs` or `pbswgs` takes `cjsws`, `mjsws` or
  `pbsws`, and the drain's gate edge takes the source's gate edge, not the
  drain's isolation sidewall.
- Forward of zero bias every component is linear, the gate edge too, where
  (10.2.7) repeats the power law of (10.2.6).
- `tcj`, `tcjsw` and `tcjswg` each multiply their component by
  `1 + tc (T - Tnom)`, where (12.6.2) and (12.6.8) add the sidewall term.
  The factor is floored at zero.
- A grading coefficient above 0.99 is 0.99.
- A built-in potential written below 0.1 V is 0.1 V, before the temperature
  law; the law's result is floored at 0.01 V.
- In reverse bias a component without a positive zero-bias capacitance
  contributes nothing. At zero bias and forward the components are summed as
  they stand, so a negative card value, or the negative sidewall that
  `permod = 1` leaves when the written perimeter is shorter than the gate
  edge, lowers the total there. The 4.6 path drops a negative isolation
  sidewall at every bias; it keeps a negative bottom or gate edge.

The last rule makes the capacitance jump at zero bias. A sky130 wrapper call
that writes no `pd` or `ps` has such a negative sidewall: `nfet_01v8` at
`w = 1, l = 0.15` prints `2.015e-16 F` from zero bias forward and
`2.382e-16 F` in reverse. At a nominal zero bias the oracle's junction voltage
is what round-off leaves of its solve (`-1.6e-41 V` on that card with every
source at 0 V), and its sign picks the side. This code takes the forward side
at exactly 0 V. The pinned decks hold each side 1 mV from the jump.

The decks, each observable within `1.6e-8` of the oracle:

- `junction_capacitance*.sp` (tolerance `2e-4`): both polarities on both
  release lines at 27, 125 and -40 C, each component alone and together, the
  omissions, clamps and temperature coefficients, `permod` and the layout
  distances. The `_geometry` decks add derived, written, zero and short
  geometry, fingers and `m`; the `_resistances` decks `rsh` and both
  substrate networks.
- `pinned_*_capacitance*.sp` (tolerance `1e-3`): the sky130 `nfet_01v8`,
  `pfet_01v8`, `nfet_g5v0d10v5` and `pfet_g5v0d16v0` and the gf180mcu 3.3 V,
  6 V, native and 10 V asymmetric devices, at the five corners and at -40,
  27 and 125 C (the native device's corner copies are those of its grid
  libraries), with three geometries and four biases each. The other pinned
  devices have no capacitance deck.

Refused: an area or perimeter that only an underived layout decides, where a
capacitance uses it, and a non-finite capacitance parameter.

### The intrinsic charges and capacitances (ngspice-47, 2026-12-29)

`Dc::terminal_charges` gives the gate and channel charges of `capmod = 2`
(chapter 7, the equations of 7.4.3) and their derivatives, and
`Dc::overlap_charges` those of the gate overlap and outer fringing (7.5).
Neither includes the junction charge of `Dc::junction_charges`. NQS is not
modelled, and there is no gate tunneling current: the oracle prints zero for
`igs`, `igd`, `igb`, `igcs` and `igcd` on the pinned cards
(`pinned_*_gate_current.sp`).

**Order, signs and reference.** Both results are in the terminal order
drain, gate, source, body of an instance line. `charge[i]` is the charge on
terminal `i` in coulombs at the applied voltages, the physical terminal
whatever the sign of `vds`; a p-channel card carries the sign opposite to
its n-channel equivalent. The four intrinsic charges sum to zero, and they
carry their own reference: they are not zero at zero bias (the flat-band
voltage is not). `capacitance[i][j]` is `d charge[i] / d v[j]`, so the
diagonal is positive, and rows and columns sum to zero. Both are the
intrinsic device's behind its terminal resistances and substrate network,
times `nf` and `m`.

The oracle's `@m[qg]`, `@m[qd]`, `@m[qs]`, `@m[qb]` and `@m[c??]` are those
of the equivalent n-channel device in the operating frame: a p-channel
card prints the charges of the n-channel one, and below zero drain bias `d`
and `s` are exchanged, in the charges and in both indices of a capacitance.
The capacitances need no sign change. An AC analysis at the terminals
reports the physical matrix.

What the manual leaves open or prints differently, as measured on
self-authored cards:

- The smoothed flat-band voltage of 7.4.3 takes `Vgse`, the gate voltage
  less poly-gate depletion, in `V0`, where the page prints `Vgs`.
- The charge thickness of accumulation and depletion (7.3.2) takes its
  field from `Vgse - Vbseff - Vfbzb`, the bias-independent flat-band
  voltage; with `VFBeff` there the field would vanish in accumulation.
- Its Debye length is at the nominal temperature.
- `Vfbzb` smooths with `0.08 |Vfbzb|` under the root.
- Where (7.2.14) subtracts `K1 sqrt(Phis)` from the zero-bias threshold,
  the oracle subtracts `((K1ox - K1) sqrt(1 + LPEB/Leff) + K1) sqrt(Phis)`,
  and leaves out the `dvtp0` pocket-implant shift.
- The `delta_x` of (7.3.3) is `1e-3 Toxp`, not `1e-3 Toxe`.
- `Qsub0` is linear, `-Cox (Vgse - VFBeff - Vbseff - Vgsteff)`, where that
  voltage is negative.
- `Abulk` of the charge model (7.2.10) has no `ags` term. The oracle
  checks the geometry-scaled `clc` even with `cle = 2` and `paramchk = 0`.
  A single device with negative `clc` aborts setup
  (`aborted/clc_{negative,scaled}.sp`). Zero and positive scaled values
  pass (`charge_clc.sp`).
- On 4.5 the check reaches the last geometry of a shared model. In
  `charge_clc_shared.sp`, `clc = 1e-7` and `lclc = -2e-7` give a negative
  coefficient at L = 1 µm and a positive one at L = 3 µm. With the shorter
  device first, the oracle uses its negative coefficient and gives
  9.90564 fC of gate charge and 16.2586 µA of drain current. Reversing
  the order aborts setup. On 4.6 both orders abort
  (`aborted/clc_shared_*.sp`). Supply the last geometry with
  `Dc::with_checked_geometry` or `Dc::with_checked_size` for the 4.5 case.
  Without it, the core refuses a negative scaled `clc`.
- `voffcvl` has no effect, and chapter 7 has no such parameter.
- `ckappas` and `ckappad` are floored at 0.02 V. On the 4.5 line the
  oracle does not apply one floor throughout (below).
- An omitted `cgbo` is `2 dwc Cox` (Appendix A, note 6), though the table
  of A.8 gives 0.
- Omitted overlap and fringing parameters are resolved before the length,
  width and area terms. A computed `cgso` or `cgdo` takes the base `cgsl`,
  `cgdl` and `xj`; an omitted `cf` or `ckappad` takes its base value (for
  `ckappad` the base `ckappas`) and then its own geometry terms.
- A negative `cf`, `cgsl` or `cgdl` is kept as it is.
- `overlap_charges` refuses a negative `cgso`, `cgdo` or `cgbo`, written
  or computed. On 4.5 it also refuses `ckappas` or `ckappad` below 0.02 V
  when the corresponding `cgsl` or `cgdl` is nonzero. The oracle's answer
  depends on the deck. It uses the given value for the first size it sets
  up. Every later size takes the checked value, as do later analyses on
  some cards. At W = L = 1 um and
  `(vds, vgs, vbs) = (0.05, -2, -0.2)` V, `cgso=-5e-10` gives a
  gate-source entry of `+0.391 fF` in a fresh AC run, and `-0.109 fF` when
  `op` runs first or a second width shares the card. The paired AC decks
  `charge_ac/single.sp` and `shared.sp` measure the same 1 um device with
  and without a 2 um instance on its model. On both release lines, sharing
  the model changes its gate-body entry from −8.27715 to −8.77715 fF for
  `cgbo=-5e-10` and from −8.78292 to −9.12823 fF for omitted `cgbo` with
  `dwc=-2e-8`. Running `op` before `ac` on the single-width deck gives
  −8.77715 fF for the written coefficient and −8.78292 fF for the omitted one.
- Where the threshold's temperature shift sits at `tnom` (`tempmod = 2`,
  and 3 on the 4.6 line), `Vfbzb` moves by `-kt1 (T/Tnom - 1)` and takes
  no `kt1l` term.
- A negative `xpart` disables intrinsic charges and capacitances. Overlap
  and fringing remain. Setup still requires positive effective C-V length
  and width, a finite `nf` of at least one and a positive finite `m`.
  The `aborted/charge_*.sp` decks check these limits on both release lines.
  `charge_instance.sp` checks the disabled partition on valid geometry and
  the fractional controls `nf = 1.5` and `m = 0.5`.

**The body column in saturation.** Once `vds` passes `Vdsat,CV - 0.02 V`,
the capacitances the oracle prints in the body voltage are not the
derivatives of the charges it prints on the 4.5 line: at `vds = 0.3 V`,
`vgs = 0.8 V` on a synthetic card at `version = 4.5`, `@m[cgb]` is
`-7.63e-17 F`, and the central difference of its own `@m[qg]` over `vbs` is
`-8.48e-17 F`, which is what it prints at `version = 4.6`. The difference is in how the
slope of `Abulk` in `vbs` reaches `Vcveff`, and it vanishes where `Abulk`
does not depend on `vbs`. The gate and drain columns agree everywhere. The
source column, formed from the other three, carries the same difference,
and so does the oracle's AC response. This code keeps the derivative of the
charge, which a Newton iteration needs; an AC comparison of the body or
source column in saturation will see the difference.

The decks:

- `charge_{partition,terms,geometry,p,46,temperature,cold,tempmod}.sp` (tolerance
  `2e-5`, floors `1e-19 C` and `1e-18 F`): the four charges over
  accumulation to saturation, forward and reverse, at the three partitions,
  both polarities, both release lines, -40, 27 and 125 C, poly depletion,
  the bulk charge factor, the C-V parameters and their geometry terms, the
  C-V length and width, fingers and `m`. Below saturation all twelve
  capacitances of the gate, drain and body rows are compared, and at the
  other biases those of the gate and drain columns.
- `charge_poly.sp` checks signed `@m[cgs]` on both release lines at
  `2e-5` relative tolerance and a floor of `1e-18 F`. With `ngate = 2e18`,
  W = 100 µm, L = 1 µm and `(vds, vgs, vbs) = (0, 0.896, -0.5)` V at
  27 °C, the oracle gives −401.925 aF.
- `charge_body.sp` (tolerance `1e-5`): the body column against the central
  difference of the oracle's charges.
- `charge_ac/` (tolerance `1e-3`, floor `1e-18 F`): the whole matrix with
  overlap, fringing and junction depletion by AC analysis at 1 MHz. On the
  synthetic 4.5 cards the body and operating-source columns are left out
  where `|vds|` is 1 V or more. The synthetic 4.6 card compares all sixteen
  entries at every bias. The pinned wrappers (sky130 `nfet_01v8`,
  `pfet_01v8`, `nfet_g5v0d10v5` and four fingers; gf180mcu 3.3 V and 6 V, both
  polarities; `tt`/`typical` at 27 C) are compared over all sixteen entries
  at `vds = 0` and in the off state. `charge_ac/update_ac.py` writes the
  decks and references.
- `charge_ac/conducting_*` (tolerance `1e-3`, floor `1e-18 F`): the eight
  pinned wrappers above conducting at `vds != 0` (below).
- `charge_ac/geometry_*` (same tolerances): intrinsic and port matrices at
  other widths, lengths and finger counts, forward and reverse (below).
- `charge_ac/resistive_gf180mcu*` (same tolerances): the four `_dss` FETs,
  conducting behind the resistors on their drain and source
  ("Conducting wrappers with terminal resistance" below).
- `pinned_*_charge.sp` (tolerance `1e-3`): charges and the gate and drain
  columns on the pinned cards. Each takes a stride of the instances of a DC
  deck of the same name: every default grid, at its corners and
  temperatures, and the finger, reverse-operation and bin decks. It is a
  sample of those points, not all of them.
- The unit tests of `bsim4/charge.rs` hold conservation, and each
  capacitance to the central difference of the charges (relative `1e-5`,
  floor `1e-19 F`).

The catalogue tables below give the intrinsic and port inventories. Not
covered:

- The port matrices of the sky130 RF cells with a node inside, which need a
  circuit solve ([#607](https://github.com/2AMLogic/capsaicin/issues/607)),
  and the three of those cells the oracle refuses.
  [RF coverage inventory](#the-rf-wrappers-at-their-ports)
- `capmod` 0 and 1 are refused. Values outside 0 to 2 reset to 2 on both
  release lines, through either `Params::set` or the public field.
  `Params::set` reports `cvchargemod` as unknown. No pinned card writes it.

#### Intrinsic charge on the catalogue grid

[`charge_grid/catalogue.txt`](../capsaicin/tests/bsim4_decks/charge_grid/catalogue.txt)
lists each wrapper's requested width, length in µm, signed supply in volts
and corners. The test checks these against the `device-oracle` catalogue
and `GRID_DEVICES`. At every corner it takes −40, 27 and 125 °C. At each
temperature it takes all 195 points of the [default grid](models.md), with
13 gate and five drain voltages from zero to the signed supply, and three
body voltages from zero to its negative, all relative to the source port.
Body is the outer loop, drain the next and gate the inner loop. This
inventory applies to both intrinsic and wrapper-port measurements.

| PDK | Devices | Device/corner pairs | Requested tuples | Intrinsic tuples compared |
|---|---:|---:|---:|---:|
| sky130 | 17 | 82 | 47,970 | 47,970 |
| gf180mcu | 11 | 55 | 32,175 | 32,175 |
| Total | 28 | 137 | 80,145 | 80,145 |

Each row of the reference tables identifies the temperature and the D, G
and B port voltages in volts. Its central `vds`, `vgs` and `vbs` are the
voltages ngspice-47 reports at the MOSFET, in its equivalent n-channel
frame, relative to the internal physical source. The reference includes
the four intrinsic charges in coulombs and the printed D, G and B columns
in farads. These observations use the operating D/G/S/B frame. To obtain
physical charges, multiply by +1 for an nFET or −1 for a pFET, then
exchange D and S when the reported `vds` is negative. The same exchange
acts on both axes of the capacitance matrix. The polarity factors of the
charge and the voltage cancel for a capacitance.

The deck places three copies of the wrapper at each bias. It steps the
body port by ±max(1 µV, 10⁻⁵ |Vb|) around the requested value, in the
equivalent n-channel direction. The smaller step resolves the C-V
transition near zero. The larger step at reverse body bias resolves
attofarad slopes of picocoulomb charges. The `delta_` columns are high
minus low readings. For each copy, the internal voltages in the operating
frame are `d = |vds|`, `g = vgs − min(vds, 0)` and
`b = vbs − min(vds, 0)`. Using those differences keeps voltage drops
across wrapper and model resistances in the measurement. For each charge
row `i`, the reference holds the other two independent internal voltages
fixed to first order.

```text
CiB = (ΔQi − CiD Δd − CiG Δg) / Δb
CiS = −(CiD + CiG + CiB)
```

`CiD` and `CiG` come from ngspice at the central point. The second
identity follows from invariance to a common change in terminal voltage.
For example, at the `tt` corner and 27 °C on the sky130 native 20 V
nFET, with (Vd, Vg, Vb) = (5, 6.666666667, −10) V, the body step moves
the intrinsic drain by 8.38 µV. The gate-charge difference divided by
the body step alone gives −2.47 fF. Accounting for the drain and gate
movement gives −0.01069 fF. The printed body column is retained beside
the charge-difference reference, including on the 4.5 line where the
two can differ.
`Dc::charges_at_intrinsic_bias` takes the central internal voltages in
physical polarity, so the series and substrate drops enter once. All
four charges and all 16 intrinsic entries are judged separately by the
metric of [`models.md`](models.md), with relative tolerance `1e-3` and
floors `1e-19 C` and `1e-18 F`. Over 320,580 charge and 1,282,320
capacitance comparisons, the largest observed errors were `1.17e-10`
for charge and `1.43e-5` for capacitance. The latter was the
gate-body entry on gf180mcu `nfet_05v0`, `typical`, −40 °C, at
(Vd, Vg, Vb) = (5, 4.166666667, 0) V.

All requested intrinsic tuples were compared, including every bias of
the fixed-geometry sky130 20 V wrappers. Their MOSFETs
take the dimensions set inside the wrappers, including the 4.62
`pfet_20v0`. It includes the `nfet_20v0_nvt` at drain 20 V, gate 0 V,
body −20 V, and the `pfet_20v0` points whose internal drain diode conducts.
A circuit solve from the ports alone for these wrappers is tracked in
[#607](https://github.com/2AMLogic/capsaicin/issues/607); the 16 V and 20 V
port comparisons below start from the oracle's voltages instead. The intrinsic
results use the internal biases ngspice obtained at those same points.
The following section counts the catalogue port comparisons separately.
The conducting, geometry and resistive suites also exercise selected
points outside that grid.

To regenerate the tables or print the exact deck containing a given point, run from
the repository root with the pinned corpus libraries.

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
python3 -I capsaicin/tests/bsim4_decks/charge_grid/record.py --jobs 4
python3 -I capsaicin/tests/bsim4_decks/charge_grid/record.py --deck sky130_pfet_20v0 tt 125 195
CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test --release -p capsaicin --test bsim4_oracle
```

The generator reads the library directives and internal MOSFET path of
the matching pinned DC deck. For the 16 V sky130 pair the oracle uses
its default gmin stepping at `reltol=1e-8`, in finer steps for the port
decks. The other devices use
`reltol=1e-9` with source stepping, with a finer ramp for the two sky130
20 V nFETs. The generator requires a converged operating point, one
finite reading per requested observable, and measured port voltages
within 1 nV of each requested bias, including both perturbations, before
replacing a reference.
The test checks the exact column inventory, every tuple in order and the
set of reference files even when the PDKs are absent. The PDK-required run
also resolves and evaluates each device.

#### Four-port capacitance on the catalogue grid

The port tables cover all 11 gf180mcu and 17 sky130 catalogue devices at
the same geometry, 195 biases and three temperatures as the intrinsic
tables. Each reported tuple contains all 16 signed entries in physical
D/G/S/B order, including points where the intrinsic operating drain and
source exchange places.

| PDK | Device/corner pairs compared | Port tuples compared | Raw AC entries matched | Adjusted BSIM4.5 entries |
|---|---:|---:|---:|---:|
| gf180mcu | 55 | 32,175 | 511,800 | 3,000 |
| sky130 | 82 | 47,970 | 754,697 | 12,823 |
| Total | 137 | 80,145 | 1,266,497 | 15,823 |

Every requested tuple has a comparison. None is an oracle refusal, and none
takes the #607 deferral: the 16 V and 20 V wrappers are solved from the
oracle's voltages, as their sections below describe. The sky130 RF FETs are
not catalogue devices; "The RF wrappers at their ports", below, covers their
cores, with the `rgatemod = 3` gate network, and the cells built of them.

The AC deck uses four copies of each wrapper at the requested DC bias.
It drives one physical port of each copy with a 1 V signal at 1 MHz and
grounds the other three for AC. For response port `i` and driven port
`j`, the recorded capacitance is `−Im(I_source_i) / (2π × 10⁶ Hz)`,
since the positive SPICE source current flows out of the wrapper. The
test independently solves the biased circuit and checks its MOSFET
terminal voltages against the oracle. It includes gate overlap and
fringing, depletion at each junction node, the sky130 substrate
resistances and the resistors and block diodes of the gf180mcu
`_dss` wrappers. The small-signal network uses the channel and leakage
conductances and `Dc::substrate_conductances`, the local derivatives
of signed impact-ionisation current with respect to intrinsic drain,
gate and body voltage.

At D = S = B = 0 the AC response can depend on the sign of roundoff
in the DC solution. The `_dss` deck starts the internal resistor nodes
at zero with `.nodeset`. The sky130 AC deck uses source stepping from
zero. The generator checks the resulting equilibrium voltages exactly.
For example, on `esd_nfet_01v8` at `tt`, −40 °C and all ports at 0 V,
an intrinsic body bias of −5.06e−51 V gives a source junction
capacitance of 1.28646 fF. At zero the oracle gives 1.08822 fF.

Each port entry uses the capacitance metric above, including the
`1e-18 F` floor. The test first compares with raw ngspice AC. For a
4.5-line miss it reads the oracle's printed intrinsic terms and the
derivatives of its own charges from the matching intrinsic table.
The four `half_c*b` columns repeat the body derivative measurement in
the operating D/G/S/B frame at half the voltage step. A printed body term must differ from the charge
derivative by more than eight times its change on refinement, allowing
for roundoff. Substituting the refined derivatives through the same
network must reproduce the propagated change at that port to within 10 %.
The printed response must explain the raw AC value, and the candidate
must match raw AC plus the propagated change, both at `1e-3`.
Raising every candidate intrinsic capacitance by 5 % must leave the
printed and adjusted references identical.

For example, point 61 of gf180mcu `nfet_06v0_dss` at `ss` and
125 °C has (Vd, Vg, Vb) = (6, 4, 0) V. The oracle prints an intrinsic
`Cgb` of −8.43232 aF. Its gate charge gives −8.58448 aF at both body
steps. At the wrapper ports the raw `Cgb` is +3.06954 aF. The printed
intrinsic matrix reproduces it within 4.88e−28 F. Substituting the
charge derivatives changes the port response by −0.152066 aF, giving
+2.91748 aF. The candidate gives +2.91748 aF.

The per-entry record gives the device/corner table, temperature and
one-based bias index, followed by the port entry, raw AC, response from
printed terms, its signed residual against raw AC, propagated change,
adjusted reference and candidate, all in farads. The same key retrieves
the printed and charge-derived intrinsic entries in the two measurement
tables. The test checks the exact list of entries requiring adjustment.
Of these entries, 11,081 are in the body column, 4,517 in the source
column, 223 in the drain column and 2 in the gate column; a difference in
an intrinsic body or source term reaches other port columns through the
internal nodes of a wrapper. The largest relative
error for the printed response against raw AC is 2.89e−7. For the
candidate against the adjusted reference it is 1.38e−5.
[Port tables](../capsaicin/tests/bsim4_decks/charge_grid/ports) and
[per-entry record](../capsaicin/tests/bsim4_decks/charge_grid/ports/adjustments.txt).

With both pinned corpus libraries set as above, these commands regenerate
the tables, show the two measurement decks for a point, or print the
per-entry evidence during the comparison.

```sh
grid=capsaicin/tests/bsim4_decks/charge_grid/record.py
python3 -I "$grid" --ports --jobs 4
python3 -I "$grid" --ports --deck gf180mcu_nfet_06v0_dss ss 125 61
python3 -I "$grid" --ports --half-step --deck gf180mcu_nfet_06v0_dss ss 125 61
CAPSAICIN_BSIM4_REQUIRE_PDK=1 CAPSAICIN_BSIM4_PORT_REPORT=1 \
  cargo test --release -p capsaicin --test bsim4_oracle catalogue_charges_and_capacitances -- --nocapture
```

#### The 16 V wrappers at their ports

`nfet_g5v0d16v0` and `pfet_g5v0d16v0` put a drift resistor between the
drain port and a node `d1`, and behind `d1` a `rdsmod = 1` MOSFET with its
substrate network. The wrapper's two diodes take `area = ad/2` and
`pj = pd/2`, which are zero at these calls, so the network carries none.
The external source and drain resistances are stamped as their own
branches. `Dc::series_resistances` gives them at the node voltages and
`Dc::with_resistances_outside` evaluates the MOSFET at the nodes behind
them. The small-signal stamp carries the resistances' dependence on the
gate and the body, by central differences: the p-channel card has
`prwb = -4e-4`. The DC solve is the one of the 20 V wrappers below, started
at the oracle's intrinsic voltages.

The AC decks of this pair add `itl1=1000 gminfactor=2` to the solver
options. At zero drain and body bias the default gmin steps leave the
oracle's bulk a residue of either sign, far below any physical voltage
(−3.6e−300 V at one −40 °C point), and the junction capacitance jumps at
zero: on that point the port `Cdd` moves by 46 aF. The finer steps bring
the bulk to exactly zero, which `record.py` requires. The intrinsic tables
of the pair keep their earlier solver options.

#### The 20 V wrappers at their ports

`nfet_20v0`, `nfet_20v0_nvt` and `pfet_20v0` put a drift resistor between
the drain port and a node `d1`, a parasitic diode from each of those two
nodes to the body port, and, on the n-channel devices, one from the source
port to the body port. The MOSFET behind `d1` has two squares of diffusion
resistance on each side and the substrate network. The test
(`capsaicin/tests/bsim4_port/drift.rs`) stamps each of these as its own
branch:

- **Drift resistor.** The model-card reader gives the resistance as a
  function of the ports and of `d1`. The current `(Vd - Vd1) / R` is
  linearized by central differences in all of them, so the dependence of
  the n-channel resistor on gate, source, body and `d1` reaches the port
  matrix. The `pfet_20v0` resistor is a constant at a temperature.
- **Diodes.** `capsaicin::diode` evaluates the library's cards, including
  breakdown and series resistance, with the area and perimeter the oracle
  reports for the wrapper (`print @d.x1.<name>[area]`, `[pj]`). The card
  constants, with the corner's multipliers, are written in `drift.rs`.
- **DC solve.** Newton's method on the current leaving each internal node,
  diodes included, started at the oracle's intrinsic voltages. The test
  requires the root to agree with those voltages to `1e-8` of the largest
  of their value, 1 V and the drain port voltage: the intrinsic drain is
  what the drift resistor leaves of the port voltage. The start is the
  oracle's, so this is a check of the candidate's equations at that root,
  not a search for it from the ports alone.

The port decks of these devices take one body level (65 biases) at a time.

**Zero bias at `leak` and `wafer`.** With every port at zero and −40 °C, the
drain junction capacitance of the `nfet_20v0` MOSFET jumps with the sign of
the roundoff on its drain and bulk. The source-stepped solve of the other
port decks leaves them a rounding error above the source at these two
corners:

| Corner | `vds` | `vbs` | Port `Cdd` there | Port `Cdd` at exact zero |
|---|---:|---:|---:|---:|
| `leak` | 5.71e−25 V | 4.86e−27 V | 85.618 fF | 84.424 fF |
| `wafer` | 4.62e−33 V | 2.08e−35 V | 42.087 fF | 39.579 fF |

The candidate solves the wrapper to exactly zero on every node. So each of
these two tuples has a port deck of its own with `srcsteps=0`, which leaves
the oracle at exactly zero too; `record.py` requires the deck to read `vds`
and `vbs` as zero. All 32 entries match raw AC, with no adjusted reference.
The intrinsic tables are unaffected.

The port table of `nfet_20v0` at `wafer`, 125 °C takes points 170 to 182
one at a time: the deck of that gate sweep among the others of its body
level does not reach an operating point.

#### The RF wrappers at their ports

The sky130 RF FETs combine `rgatemod = 3`, `rdsmod = 1` and `rbodymod = 1`.
`charge_ac/rf_sky130.sp` takes 31 calls at the seven biases of the next
section, `tt` and 27 °C: 217 points, 62 of them in reverse.

| Points | Core | `W` (µm) | `L` (µm) | `nf` | `m` |
|---|---|---|---|---|---|
| `x1` to `x7` | `rf_nfet_01v8_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x8` to `x14` | `rf_pfet_01v8_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x15` to `x21` | `rf_nfet_g5v0d10v5_bM04` | 3.01 | 0.50 | 1 | 4 |
| `x22` to `x28` | `rf_nfet_01v8_lvt_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x29` to `x35` | `rf_nfet_01v8_bM02` | 1.65 | 0.18 | 2 | 1 |
| `x36` to `x42` | `rf_nfet_01v8_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x43` to `x49` | `rf_pfet_01v8_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x50` to `x56` | `rf_nfet_g5v0d10v5_bM02` | 3.01 | 0.50 | 1 | 2 |
| `x57` to `x63` | `rf_nfet_g5v0d10v5_bM10` | 3.01 | 0.50 | 1 | 10 |
| `x64` to `x70` | `rf_nfet_01v8_lvt_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x71` to `x77` | `rf_nfet_01v8_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x78` to `x84` | `rf_nfet_01v8_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x85` to `x91` | `rf_nfet_01v8_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x92` to `x98` | `rf_nfet_01v8_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |
| `x99` to `x105` | `rf_nfet_01v8_lvt_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x106` to `x112` | `rf_nfet_01v8_lvt_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x113` to `x119` | `rf_nfet_01v8_lvt_bM02W5p00L0p18` | 5.00 | 0.18 | 1 | 2 |
| `x120` to `x126` | `rf_nfet_01v8_lvt_bM02W5p00L0p25` | 5.00 | 0.25 | 1 | 2 |
| `x127` to `x133` | `rf_nfet_01v8_lvt_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x134` to `x140` | `rf_nfet_01v8_lvt_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |
| `x141` to `x147` | `rf_nfet_01v8_lvt_bM04W5p00L0p18` | 5.00 | 0.18 | 1 | 4 |
| `x148` to `x154` | `rf_nfet_01v8_lvt_bM04W5p00L0p25` | 5.00 | 0.25 | 1 | 4 |
| `x155` to `x161` | `rf_nfet_g5v0d10v5_bM02W5p00` | 5.00 | 0.50 | 1 | 2 |
| `x162` to `x168` | `rf_nfet_g5v0d10v5_bM04W5p00` | 5.00 | 0.50 | 1 | 4 |
| `x169` to `x175` | `rf_nfet_g5v0d10v5_bM04W7p00` | 7.00 | 0.50 | 1 | 4 |
| `x176` to `x182` | `rf_nfet_g5v0d10v5_bM10W5p00` | 5.00 | 0.50 | 1 | 10 |
| `x183` to `x189` | `rf_nfet_g5v0d10v5_bM10W7p00` | 7.00 | 0.50 | 1 | 10 |
| `x190` to `x196` | `rf_pfet_01v8_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x197` to `x203` | `rf_pfet_01v8_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x204` to `x210` | `rf_pfet_01v8_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x211` to `x217` | `rf_pfet_01v8_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |

The four pinned `*_b.pm3.spice` files define 30 single-MOSFET subcircuits.
The calls above take all of them, with a second finger configuration for
`rf_nfet_01v8_bM02`. The counts below are distinct subcircuit names in the
DC and AC decks.

| RF device | DC core subcircuits | AC core subcircuits |
|---|---:|---:|
| `rf_nfet_01v8` | 6 | 6 |
| `rf_pfet_01v8` | 6 | 6 |
| `rf_nfet_g5v0d10v5` | 8 | 8 |
| `rf_nfet_01v8_lvt` | 10 | 10 |

Other corners and temperatures of these cores have DC comparisons only.

**The gate network** (`Dc::gate_network`). The gate port reaches a middle
node through the electrode resistance, and the middle node reaches the
intrinsic gate through the channel-reflected conductance (8.1):

```text
Rgeltd = rshg (xgw + Weffcj / (3 ngcon)) / (ngcon (L + xl - xgl) nf m)
gcrg   = m xrcrg1 (Ids / Vdseff + xrcrg2 nf W ueff Coxeff kT / (q Leff))
```

ngspice-47 gives the two on a synthetic card to better than `1e-8`
(`bsim4/dc.rs`, `the_gate_network_of_rgatemod_3_is_the_oracles`, which
records the deck): the electrode length takes `xl`, and `Ids` is the current
*before* the source-end velocity limit `vtl`, which the sky130 RF cards set.
`W ueff Coxeff` is taken at the bias. At zero drain bias `Ids / Vdseff` is
its limit, the conductance of the channel, not the derivative of `Ids` with
respect to the drain voltage, which the slope of `Vdseff` makes smaller. An
omitted `rshg` is 0.1. An electrode with no positive resistance (`rshg = 0`,
a negative value) takes a conductance of 1000 S in each of the `m` devices,
as the oracle resets it. `ngcon` below one aborts the oracle's setup at every
`rgatemod` and `paramchk`, and is refused; other counts, 1.5 included, enter
the formula as written although the oracle warns that it resets them.
The overlap and fringing capacitances
sit at the middle node; the intrinsic capacitances, the channel and leakage
conductances' gate control and the gate dependence of the external resistance
sit at the intrinsic gate. No direct current crosses the network. Other
values of `rgatemod` are not evaluated; no pinned card writes one.

**Network and observations.** The four wrapper ports are driven one at a time
as in the other AC decks. The reference records `C = Im(Y) / (2 pi f)` at
1 MHz and both `C` and `G = Re(Y)` at 1 GHz, where the gate resistances show
in the conductance: 48 entries per point, 10,416 in all. The DC solve finds
the internal source, drain, body and junction nodes together, with no oracle
voltage as an input. Each of the `m` devices has its own substrate network.

**Intrinsic matrix.** `rf_sky130_charge.sp` solves each point at five body
biases. The resistances move the intrinsic drain and gate with the body port,
so the body column is `(ΔQi − CiD Δd − CiG Δg) / Δb`, as on the catalogue
grid, taken at a step of `1e-4 V` and at half of it. Charges and all 16
derivatives agree to `3.9e-7`; the intrinsic bias agrees to `1e-6`.

**Result.** Each entry uses `1e-3` relative, with floors `1e-18 F` and
`1e-14 S`. 10,416 entries are compared and 10,395 match the raw AC response.
Without the gate network 5,353 of them miss, and without the substrate
network 5,407 do. The other 21 pass the three checks of "The reference of an
excepted entry": the printed intrinsic terms reproduce the raw entry, and
this code meets the adjusted reference. Twelve are `Cdb`, at 1 MHz and at
1 GHz, and nine are conductances of the gate row at 1 GHz, four orders of
magnitude or more below the channel conductances. The disagreement of the
printed body column is small, so it is confirmed as on the catalogue grid: it
exceeds eight times what halving the step moves, and the half step reproduces
the propagated change to 10 %.

| Point | Entry | Raw AC | Adjusted reference | Raw residual, relative |
|---|---|---|---|---|
| `x4` | `ggb` | −1.366685e-8 | −1.364892e-8 | 1.3e-3 |
| `x11` | `ggd` | 8.872257e-10 | 8.885350e-10 | 1.5e-3 |
| `x18` | `ggb` | −2.108076e-9 | −2.117651e-9 | 4.5e-3 |
| `x30` | `ggd` | 1.019787e-10 | 1.001391e-10 | 1.8e-2 |
| `x32` | `ggd` | 1.503065e-10 | 1.459117e-10 | 2.9e-2 |
| `x44` | `ggd` | 2.518778e-9 | 2.521825e-9 | 1.2e-3 |
| `x59` | `ggd` | -4.070273e-9 | -4.065841e-9 | 1.1e-3 |
| `x74` | `ggb_hf` | −3.139476e−8 S | −3.136308e−8 S | 1.0e-3 |
| `x102` | `cdb` | −5.757645e−16 F | −5.763731e−16 F | 1.1e-3 |
| `x102` | `cdb_hf` | −5.757907e−16 F | −5.763992e−16 F | 1.1e-3 |
| `x109` | `cdb` | −3.407580e−16 F | −3.420005e−16 F | 3.6e-3 |
| `x109` | `cdb_hf` | −3.410678e−16 F | −3.423102e−16 F | 3.6e-3 |
| `x130` | `cdb` | −1.081023e−15 F | −1.082144e−15 F | 1.0e-3 |
| `x130` | `cdb_hf` | −1.081082e−15 F | −1.082202e−15 F | 1.0e-3 |
| `x137` | `cdb` | −6.371881e−16 F | −6.395982e−16 F | 3.8e-3 |
| `x137` | `cdb_hf` | −6.379338e−16 F | −6.403435e−16 F | 3.8e-3 |
| `x144` | `cdb` | −1.650694e−15 F | −1.653133e−15 F | 1.5e-3 |
| `x144` | `cdb_hf` | −1.651419e−15 F | −1.653858e−15 F | 1.5e-3 |
| `x151` | `cdb` | −2.799602e−15 F | −2.802599e−15 F | 1.1e-3 |
| `x151` | `cdb_hf` | −2.800358e−15 F | −2.803354e−15 F | 1.1e-3 |
| `x158` | `ggb_hf` | −7.315262e−9 S | −7.326768e−9 S | 1.6e-3 |

The body column of those points, in fF, printed / derivative of the charges,
in the oracle's operating frame:

| Point | `cdb` | `cgb` | `csb` | `cbb` |
|---|---|---|---|---|
| `x4` | -0.064458 / -0.064583 | -0.337159 / -0.337032 | -0.096582 / -0.096614 | 0.498199 / 0.498229 |
| `x11` | -0.026120 / -0.026081 | -0.979115 / -0.979159 | -0.039070 / -0.039060 | 1.044304 / 1.044300 |
| `x18` | -0.455431 / -0.455362 | -1.930551 / -1.930637 | -0.681913 / -0.681895 | 3.067895 / 3.067894 |
| `x30` | -0.059844 / -0.059871 | -0.197711 / -0.197683 | -0.089522 / -0.089529 | 0.347077 / 0.347083 |
| `x32` | -0.053150 / -0.053224 | -0.211922 / -0.211847 | -0.079647 / -0.079666 | 0.344719 / 0.344737 |
| `x44` | -0.133358 / -0.133303 | -1.693679 / -1.693742 | -0.199318 / -0.199304 | 2.026355 / 2.026348 |
| `x59` | -1.704154 / -1.704068 | -6.296720 / -6.296825 | -2.554773 / -2.554751 | 10.555650 / 10.555640 |
| `x74` | -0.115687 / -0.115936 | -0.624455 / -0.624204 | -0.173310 / -0.173375 | 0.913452 / 0.913514 |
| `x102` | -0.085260 / -0.085700 | -0.847649 / -0.847187 | -0.127581 / -0.127695 | 1.060490 / 1.060583 |
| `x109` | -0.126691 / -0.127354 | -1.297238 / -1.296545 | -0.189578 / -0.189751 | 1.613507 / 1.613650 |
| `x130` | -0.144699 / -0.145444 | -1.460502 / -1.459723 | -0.216545 / -0.216739 | 1.821746 / 1.821906 |
| `x137` | -0.230919 / -0.232150 | -2.408785 / -2.407500 | -0.345546 / -0.345867 | 2.985250 / 2.985517 |
| `x144` | -0.419736 / -0.421147 | -2.823304 / -2.821845 | -0.628300 / -0.628667 | 3.871340 / 3.871659 |
| `x151` | -0.810780 / -0.812769 | -3.871027 / -3.868999 | -1.213759 / -1.214276 | 5.895566 / 5.896044 |
| `x158` | -0.506540 / -0.506463 | -2.165941 / -2.166037 | -0.758429 / -0.758409 | 3.430910 / 3.430909 |

Regenerate with `python3 -I capsaicin/tests/bsim4_decks/charge_ac/update_rf.py`
with `CAPSAICIN_PDK_SKY130` set. `CAPSAICIN_BSIM4_REPORT=1` on
`a_pinned_sky130_rf_wrapper` with `--nocapture` prints each excepted entry
and its body column.

**RF cells of directly connected wrappers.** 171 subcircuits wire several
FET calls to their own four ports, with no element or node between. A call
may be an RF core or a catalogue FET, and may tie terminals together, as the
dummy devices of the `bM` and `cM` cells do.

| Cells | Definition the oracle runs | Count |
|---|---|---:|
| the per-size `bM02`, `bM04` and `bM10` cells of `rf_nfet_01v8`, `rf_pfet_01v8` and `rf_nfet_g5v0d10v5`: an RF core beside dummies | the `*.pm3.spice` file the library loads, which wins over the per-size file of the same name | 44 |
| the other `aF`, `aM`, `bM`, `cM`, `hcM` and `mcM` cells of the four devices, and `rf_nfet_20v0_nvt_withptap` | the cell's own file | 127 |

`charge_ac/rf_sky130_cells.sp` takes each cell at two of the seven biases,
forward `(0.6, 0.9, −0.5)` and reverse `(−0.6, 1.2, −1.0)` V in the
n-channel frame, `tt` and 27 °C, with `C` at 1 MHz and `C` and `G` at 1 GHz:
342 points and 16,416 entries (`tests/bsim4_port/cells.rs`). A cell's matrix
is the sum of its wrappers' matrices: the current rows and the driven-voltage
columns of each are mapped to the cell ports its terminals are wired to.
`rf_sky130_cells_charge.sp` solves each of the 358 distinct wrapper calls and
biases at five body voltages, and each wrapper's intrinsic bias, charges and
16 derivatives are held as above; they agree to `3.4e-6`. With the PDK present the test also holds
the three inventories (cores, these cells and those with internal nodes) to
every subcircuit of the `cells/rf_*` directories. The cell
`rf_nfet_20v0_nvt_withptap` shows in its 1 GHz conductances the series
resistance of its wrappers' diodes, whose admittance the test network takes
exactly.

15,283 entries match raw AC at `1e-3`. The other 1,133, at 81 of the points,
pass the checks of the rule on the summed matrices: the printed terms of all
wrappers reproduce the raw entry, the change to the charge derivatives agrees
with the half step to 10 %, at least one wrapper's body column stands clear
of its step error, and this code meets the adjusted reference, which a 5 %
change of its capacitances leaves. 762 are capacitances and 371 are
conductances; the largest raw residual is 3.2%. Both references of each
are committed in `rf_sky130_cells.adjusted`, which the test reproduces.
Regenerate the decks with
`python3 -I capsaicin/tests/bsim4_decks/charge_ac/update_rf_cells.py`, with
`CAPSAICIN_PDK_SKY130` set, and the list with `CAPSAICIN_BSIM4_RECORD=1` on
the test `a_pinned_sky130_rf_cell`.

**RF cells with internal nodes.** 22 subcircuits have a node inside. The
oracle refuses three of them, so they have no comparison of any kind. The
other nineteen have their intrinsic charges and capacitances compared, and
their port comparison is deferred to
[#607](https://github.com/2AMLogic/capsaicin/issues/607)
([handoff](https://github.com/2AMLogic/capsaicin/issues/607#issuecomment-8236014065)):
it needs the cell's internal circuit solved.

| Refused by ngspice-47 | Message | Why |
|---|---|---|
| `rf_aura_blocking`, `rf_aura_drc_flag_check`, `rf_aura_lvs_drc` | `Too many parameters for subcircuit type` | the layout check cells wire five nodes to `rf_pfet_01v8_aF` cells, which have four ports |

`update_rf_cells.py` instantiates each alone, requires the message and writes
[`rf_sky130_inner.refused`](../capsaicin/tests/bsim4_decks/charge_ac/rf_sky130_inner.refused).

| Compared intrinsically, port comparison deferred (#607) | Cells | Node inside | Deck pair |
|---|---:|---|---|
| the `aF` cells the library loads: 7 of `rf_nfet_01v8_lvt`, 5 of `rf_pfet_01v8`, 3 of `rf_pfet_01v8_mvt` | 15 | resistors and capacitors around one wrapper | `rf_sky130_inner_af*` |
| `rf_nfet_01v8_lvt_aM02W5p00L0p25` | 1 | only the gate is a port | `rf_sky130_inner*` |
| `rf_pfet_01v8_mcM04W5p00L0p15` | 1 | the four wrappers share a bulk node; the bulk port is disconnected | `rf_sky130_inner*` |
| `rf_nfet_20v0_nvt_aup`, `rf_nfet_20v0_zvt_withptap` | 2 | two gates share a node no port reaches | `rf_sky130_inner*` |

The oracle supplies the bias, so no circuit is solved here. A DC deck drives
each cell at the forward and reverse port voltages above, `tt` and 27 °C, and
reads at each of the 50 wrapper instances the voltages of its four terminals
and the intrinsic `vds`, `vgs` and `vbs` of its MOSFET. A node no port reaches
sits where ngspice's DC solve leaves it, so a floating gate, bulk or drain is
not at the port's voltage. The `_charge` deck calls each distinct wrapper call
and bias on its own at those terminal voltages (41 in all), at five body
voltages. The test (`tests/bsim4_port/inner.rs`) requires the wrapper alone to
report the intrinsic bias it has in the cell to `1 µV`, then holds the four
charges and 16 derivatives as above (`1e-3`, floors `1e-19 C` and `1e-18 F`);
they agree to `1.8e-8`. The body derivative is the one of the oracle's
charges, so no entry needs adjusting. The `pfet_01v8_mvt` wrapper's charges
are compared here alone.

The `aF` cells bin on the width per finger, so their decks carry
`* ngbehavior: hsa` and the generator runs ngspice under HSPICE
compatibility. Without it, ngspice refuses four of them. The
extracted cells' decks do not: under that option the 20 V devices find no
model.

#### The RF wrappers at their ports

The sky130 RF FETs combine `rgatemod = 3`, `rdsmod = 1` and `rbodymod = 1`.
`charge_ac/rf_sky130.sp` takes 31 calls at the seven biases of the next
section, `tt` and 27 °C: 217 points, 62 of them in reverse.

| Points | Core | `W` (µm) | `L` (µm) | `nf` | `m` |
|---|---|---|---|---|---|
| `x1` to `x7` | `rf_nfet_01v8_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x8` to `x14` | `rf_pfet_01v8_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x15` to `x21` | `rf_nfet_g5v0d10v5_bM04` | 3.01 | 0.50 | 1 | 4 |
| `x22` to `x28` | `rf_nfet_01v8_lvt_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x29` to `x35` | `rf_nfet_01v8_bM02` | 1.65 | 0.18 | 2 | 1 |
| `x36` to `x42` | `rf_nfet_01v8_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x43` to `x49` | `rf_pfet_01v8_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x50` to `x56` | `rf_nfet_g5v0d10v5_bM02` | 3.01 | 0.50 | 1 | 2 |
| `x57` to `x63` | `rf_nfet_g5v0d10v5_bM10` | 3.01 | 0.50 | 1 | 10 |
| `x64` to `x70` | `rf_nfet_01v8_lvt_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x71` to `x77` | `rf_nfet_01v8_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x78` to `x84` | `rf_nfet_01v8_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x85` to `x91` | `rf_nfet_01v8_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x92` to `x98` | `rf_nfet_01v8_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |
| `x99` to `x105` | `rf_nfet_01v8_lvt_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x106` to `x112` | `rf_nfet_01v8_lvt_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x113` to `x119` | `rf_nfet_01v8_lvt_bM02W5p00L0p18` | 5.00 | 0.18 | 1 | 2 |
| `x120` to `x126` | `rf_nfet_01v8_lvt_bM02W5p00L0p25` | 5.00 | 0.25 | 1 | 2 |
| `x127` to `x133` | `rf_nfet_01v8_lvt_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x134` to `x140` | `rf_nfet_01v8_lvt_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |
| `x141` to `x147` | `rf_nfet_01v8_lvt_bM04W5p00L0p18` | 5.00 | 0.18 | 1 | 4 |
| `x148` to `x154` | `rf_nfet_01v8_lvt_bM04W5p00L0p25` | 5.00 | 0.25 | 1 | 4 |
| `x155` to `x161` | `rf_nfet_g5v0d10v5_bM02W5p00` | 5.00 | 0.50 | 1 | 2 |
| `x162` to `x168` | `rf_nfet_g5v0d10v5_bM04W5p00` | 5.00 | 0.50 | 1 | 4 |
| `x169` to `x175` | `rf_nfet_g5v0d10v5_bM04W7p00` | 7.00 | 0.50 | 1 | 4 |
| `x176` to `x182` | `rf_nfet_g5v0d10v5_bM10W5p00` | 5.00 | 0.50 | 1 | 10 |
| `x183` to `x189` | `rf_nfet_g5v0d10v5_bM10W7p00` | 7.00 | 0.50 | 1 | 10 |
| `x190` to `x196` | `rf_pfet_01v8_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x197` to `x203` | `rf_pfet_01v8_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x204` to `x210` | `rf_pfet_01v8_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x211` to `x217` | `rf_pfet_01v8_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |

The four pinned `*_b.pm3.spice` files define 30 single-MOSFET subcircuits.
The calls above take all of them, with a second finger configuration for
`rf_nfet_01v8_bM02`. The counts below are distinct subcircuit names in the
DC and AC decks.

| RF device | DC core subcircuits | AC core subcircuits |
|---|---:|---:|
| `rf_nfet_01v8` | 6 | 6 |
| `rf_pfet_01v8` | 6 | 6 |
| `rf_nfet_g5v0d10v5` | 8 | 8 |
| `rf_nfet_01v8_lvt` | 10 | 10 |

Other corners and temperatures of these cores have DC comparisons only.

**The gate network** (`Dc::gate_network`). The gate port reaches a middle
node through the electrode resistance, and the middle node reaches the
intrinsic gate through the channel-reflected conductance (8.1):

```text
Rgeltd = rshg (xgw + Weffcj / (3 ngcon)) / (ngcon (L + xl - xgl) nf m)
gcrg   = m xrcrg1 (Ids / Vdseff + xrcrg2 nf W ueff Coxeff kT / (q Leff))
```

ngspice-47 gives the two on a synthetic card to better than `1e-8`
(`bsim4/dc.rs`, `the_gate_network_of_rgatemod_3_is_the_oracles`, which
records the deck): the electrode length takes `xl`, and `Ids` is the current
*before* the source-end velocity limit `vtl`, which the sky130 RF cards set.
`W ueff Coxeff` is taken at the bias. At zero drain bias `Ids / Vdseff` is
its limit, the conductance of the channel, not the derivative of `Ids` with
respect to the drain voltage, which the slope of `Vdseff` makes smaller. An
omitted `rshg` is 0.1. An electrode with no positive resistance (`rshg = 0`,
a negative value) takes a conductance of 1000 S in each of the `m` devices,
as the oracle resets it. `ngcon` below one aborts the oracle's setup at every
`rgatemod` and `paramchk`, and is refused; other counts, 1.5 included, enter
the formula as written although the oracle warns that it resets them.
The overlap and fringing capacitances
sit at the middle node; the intrinsic capacitances, the channel and leakage
conductances' gate control and the gate dependence of the external resistance
sit at the intrinsic gate. No direct current crosses the network. Other
values of `rgatemod` are not evaluated; no pinned card writes one.

**Network and observations.** The four wrapper ports are driven one at a time
as in the other AC decks. The reference records `C = Im(Y) / (2 pi f)` at
1 MHz and both `C` and `G = Re(Y)` at 1 GHz, where the gate resistances show
in the conductance: 48 entries per point, 10,416 in all. The DC solve finds
the internal source, drain, body and junction nodes together, with no oracle
voltage as an input. Each of the `m` devices has its own substrate network.

**Intrinsic matrix.** `rf_sky130_charge.sp` solves each point at five body
biases. The resistances move the intrinsic drain and gate with the body port,
so the body column is `(ΔQi − CiD Δd − CiG Δg) / Δb`, as on the catalogue
grid, taken at a step of `1e-4 V` and at half of it. Charges and all 16
derivatives agree to `3.9e-7`; the intrinsic bias agrees to `1e-6`.

**Result.** Each entry uses `1e-3` relative, with floors `1e-18 F` and
`1e-14 S`. 10,416 entries are compared and 10,395 match the raw AC response.
Without the gate network 5,353 of them miss, and without the substrate
network 5,407 do. The other 21 pass the three checks of "The reference of an
excepted entry": the printed intrinsic terms reproduce the raw entry, and
this code meets the adjusted reference. Twelve are `Cdb`, at 1 MHz and at
1 GHz, and nine are conductances of the gate row at 1 GHz, four orders of
magnitude or more below the channel conductances. The disagreement of the
printed body column is small, so it is confirmed as on the catalogue grid: it
exceeds eight times what halving the step moves, and the half step reproduces
the propagated change to 10 %.

| Point | Entry | Raw AC | Adjusted reference | Raw residual, relative |
|---|---|---|---|---|
| `x4` | `ggb` | −1.366685e-8 | −1.364892e-8 | 1.3e-3 |
| `x11` | `ggd` | 8.872257e-10 | 8.885350e-10 | 1.5e-3 |
| `x18` | `ggb` | −2.108076e-9 | −2.117651e-9 | 4.5e-3 |
| `x30` | `ggd` | 1.019787e-10 | 1.001391e-10 | 1.8e-2 |
| `x32` | `ggd` | 1.503065e-10 | 1.459117e-10 | 2.9e-2 |
| `x44` | `ggd` | 2.518778e-9 | 2.521825e-9 | 1.2e-3 |
| `x59` | `ggd` | -4.070273e-9 | -4.065841e-9 | 1.1e-3 |
| `x74` | `ggb_hf` | −3.139476e−8 S | −3.136308e−8 S | 1.0e-3 |
| `x102` | `cdb` | −5.757645e−16 F | −5.763731e−16 F | 1.1e-3 |
| `x102` | `cdb_hf` | −5.757907e−16 F | −5.763992e−16 F | 1.1e-3 |
| `x109` | `cdb` | −3.407580e−16 F | −3.420005e−16 F | 3.6e-3 |
| `x109` | `cdb_hf` | −3.410678e−16 F | −3.423102e−16 F | 3.6e-3 |
| `x130` | `cdb` | −1.081023e−15 F | −1.082144e−15 F | 1.0e-3 |
| `x130` | `cdb_hf` | −1.081082e−15 F | −1.082202e−15 F | 1.0e-3 |
| `x137` | `cdb` | −6.371881e−16 F | −6.395982e−16 F | 3.8e-3 |
| `x137` | `cdb_hf` | −6.379338e−16 F | −6.403435e−16 F | 3.8e-3 |
| `x144` | `cdb` | −1.650694e−15 F | −1.653133e−15 F | 1.5e-3 |
| `x144` | `cdb_hf` | −1.651419e−15 F | −1.653858e−15 F | 1.5e-3 |
| `x151` | `cdb` | −2.799602e−15 F | −2.802599e−15 F | 1.1e-3 |
| `x151` | `cdb_hf` | −2.800358e−15 F | −2.803354e−15 F | 1.1e-3 |
| `x158` | `ggb_hf` | −7.315262e−9 S | −7.326768e−9 S | 1.6e-3 |

The body column of those points, in fF, printed / derivative of the charges,
in the oracle's operating frame:

| Point | `cdb` | `cgb` | `csb` | `cbb` |
|---|---|---|---|---|
| `x4` | -0.064458 / -0.064583 | -0.337159 / -0.337032 | -0.096582 / -0.096614 | 0.498199 / 0.498229 |
| `x11` | -0.026120 / -0.026081 | -0.979115 / -0.979159 | -0.039070 / -0.039060 | 1.044304 / 1.044300 |
| `x18` | -0.455431 / -0.455362 | -1.930551 / -1.930637 | -0.681913 / -0.681895 | 3.067895 / 3.067894 |
| `x30` | -0.059844 / -0.059871 | -0.197711 / -0.197683 | -0.089522 / -0.089529 | 0.347077 / 0.347083 |
| `x32` | -0.053150 / -0.053224 | -0.211922 / -0.211847 | -0.079647 / -0.079666 | 0.344719 / 0.344737 |
| `x44` | -0.133358 / -0.133303 | -1.693679 / -1.693742 | -0.199318 / -0.199304 | 2.026355 / 2.026348 |
| `x59` | -1.704154 / -1.704068 | -6.296720 / -6.296825 | -2.554773 / -2.554751 | 10.555650 / 10.555640 |
| `x74` | -0.115687 / -0.115936 | -0.624455 / -0.624204 | -0.173310 / -0.173375 | 0.913452 / 0.913514 |
| `x102` | -0.085260 / -0.085700 | -0.847649 / -0.847187 | -0.127581 / -0.127695 | 1.060490 / 1.060583 |
| `x109` | -0.126691 / -0.127354 | -1.297238 / -1.296545 | -0.189578 / -0.189751 | 1.613507 / 1.613650 |
| `x130` | -0.144699 / -0.145444 | -1.460502 / -1.459723 | -0.216545 / -0.216739 | 1.821746 / 1.821906 |
| `x137` | -0.230919 / -0.232150 | -2.408785 / -2.407500 | -0.345546 / -0.345867 | 2.985250 / 2.985517 |
| `x144` | -0.419736 / -0.421147 | -2.823304 / -2.821845 | -0.628300 / -0.628667 | 3.871340 / 3.871659 |
| `x151` | -0.810780 / -0.812769 | -3.871027 / -3.868999 | -1.213759 / -1.214276 | 5.895566 / 5.896044 |
| `x158` | -0.506540 / -0.506463 | -2.165941 / -2.166037 | -0.758429 / -0.758409 | 3.430910 / 3.430909 |

Regenerate with `python3 -I capsaicin/tests/bsim4_decks/charge_ac/update_rf.py`
with `CAPSAICIN_PDK_SKY130` set. `CAPSAICIN_BSIM4_REPORT=1` on
`a_pinned_sky130_rf_wrapper` with `--nocapture` prints each excepted entry
and its body column.

**RF cells of directly connected wrappers.** 171 subcircuits wire several
FET calls to their own four ports, with no element or node between. A call
may be an RF core or a catalogue FET, and may tie terminals together, as the
dummy devices of the `bM` and `cM` cells do.

| Cells | Definition the oracle runs | Count |
|---|---|---:|
| the per-size `bM02`, `bM04` and `bM10` cells of `rf_nfet_01v8`, `rf_pfet_01v8` and `rf_nfet_g5v0d10v5`: an RF core beside dummies | the `*.pm3.spice` file the library loads, which wins over the per-size file of the same name | 44 |
| the other `aF`, `aM`, `bM`, `cM`, `hcM` and `mcM` cells of the four devices, and `rf_nfet_20v0_nvt_withptap` | the cell's own file | 127 |

`charge_ac/rf_sky130_cells.sp` takes each cell at two of the seven biases,
forward `(0.6, 0.9, −0.5)` and reverse `(−0.6, 1.2, −1.0)` V in the
n-channel frame, `tt` and 27 °C, with `C` at 1 MHz and `C` and `G` at 1 GHz:
342 points and 16,416 entries (`tests/bsim4_port/cells.rs`). A cell's matrix
is the sum of its wrappers' matrices: the current rows and the driven-voltage
columns of each are mapped to the cell ports its terminals are wired to.
`rf_sky130_cells_charge.sp` solves each of the 358 distinct wrapper calls and
biases at five body voltages, and each wrapper's intrinsic bias, charges and
16 derivatives are held as above; they agree to `3.4e-6`. With the PDK present the test also holds
the three inventories (cores, these cells and those with internal nodes) to
every subcircuit of the `cells/rf_*` directories. The cell
`rf_nfet_20v0_nvt_withptap` shows in its 1 GHz conductances the series
resistance of its wrappers' diodes, whose admittance the test network takes
exactly.

15,283 entries match raw AC at `1e-3`. The other 1,133, at 81 of the points,
pass the checks of the rule on the summed matrices: the printed terms of all
wrappers reproduce the raw entry, the change to the charge derivatives agrees
with the half step to 10 %, at least one wrapper's body column stands clear
of its step error, and this code meets the adjusted reference, which a 5 %
change of its capacitances leaves. 762 are capacitances and 371 are
conductances; the largest raw residual is 3.2%. Both references of each
are committed in `rf_sky130_cells.adjusted`, which the test reproduces.
Regenerate the decks with
`python3 -I capsaicin/tests/bsim4_decks/charge_ac/update_rf_cells.py`, with
`CAPSAICIN_PDK_SKY130` set, and the list with `CAPSAICIN_BSIM4_RECORD=1` on
the test `a_pinned_sky130_rf_cell`.

**RF cells with internal nodes.** 22 subcircuits have a node inside. The
oracle refuses seven of them, so they have no comparison of any kind. The
other fifteen have their intrinsic charges and capacitances compared, and
their port comparison is deferred to
[#607](https://github.com/2AMLogic/capsaicin/issues/607)
([handoff](https://github.com/2AMLogic/capsaicin/issues/607#issuecomment-8236014065)):
it needs the cell's internal circuit solved.

| Refused by ngspice-47 | Message | Why |
|---|---|---|
| `rf_aura_blocking`, `rf_aura_drc_flag_check`, `rf_aura_lvs_drc` | `Too many parameters for subcircuit type` | the layout check cells wire five nodes to `aF` cells that have four ports |
| `rf_pfet_01v8_mvt_aF02W1p68L0p15`, `rf_pfet_01v8_mvt_aF04W1p68L0p15` | `could not find a valid modelname` | no `pfet_01v8_mvt` bin holds their wrapper's size |
| `rf_nfet_01v8_lvt_aF02W0p42L0p15` | `Fatal: Drout = -4.71346 is negative.` | the parameter check stops on the bin |
| `rf_nfet_01v8_lvt_aF04W0p84L0p15` | `Fatal: Pclm = -0.519787 is not positive.` | the parameter check stops on the bin, also on `u0` |

`update_rf_cells.py` instantiates each alone, requires the message and writes
[`rf_sky130_inner.refused`](../capsaicin/tests/bsim4_decks/charge_ac/rf_sky130_inner.refused).

| Compared intrinsically, port comparison deferred (#607) | Cells | Node inside |
|---|---:|---|
| `aF` cells the library loads: `rf_nfet_01v8_lvt` (5), `rf_pfet_01v8` (5), `rf_pfet_01v8_mvt_aF02W0p84L0p15` | 11 | resistors and capacitors around one wrapper |
| `rf_nfet_01v8_lvt_aM02W5p00L0p25` | 1 | only the gate is a port |
| `rf_pfet_01v8_mcM04W5p00L0p15` | 1 | the four wrappers share a bulk node; the bulk port is disconnected |
| `rf_nfet_20v0_nvt_aup`, `rf_nfet_20v0_zvt_withptap` | 2 | two gates share a node no port reaches |

The oracle supplies the bias, so no circuit is solved here.
`charge_ac/rf_sky130_inner.sp` drives each of the fifteen cells at the forward
and reverse port voltages above, `tt` and 27 °C, and reads at each of the 42
wrapper instances the voltages of its four terminals and the intrinsic `vds`,
`vgs` and `vbs` of its MOSFET. A node no port reaches sits where ngspice's DC
solve leaves it, so a floating gate, bulk or drain is not at the port's
voltage. `rf_sky130_inner_charge.sp` calls each of the 34 distinct wrapper
calls and biases on its own at those terminal voltages, at five body voltages.
The test (`tests/bsim4_port/inner.rs`) requires the wrapper alone to report
the intrinsic bias it has in the cell to `1 µV`, then holds the four charges
and 16 derivatives as above (`1e-3`, floors `1e-19 C` and `1e-18 F`); they
agree to `3.3e-8`. The body derivative is the one of the oracle's charges, so
no entry needs adjusting. This is the only comparison of the charges of the
`pfet_01v8_mvt` wrapper.

#### The RF wrappers at their ports

The sky130 RF FETs combine `rgatemod = 3`, `rdsmod = 1` and `rbodymod = 1`.
`charge_ac/rf_sky130.sp` takes 31 calls at the seven biases of the next
section, `tt` and 27 °C: 217 points, 62 of them in reverse.

| Points | Core | `W` (µm) | `L` (µm) | `nf` | `m` |
|---|---|---|---|---|---|
| `x1` to `x7` | `rf_nfet_01v8_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x8` to `x14` | `rf_pfet_01v8_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x15` to `x21` | `rf_nfet_g5v0d10v5_bM04` | 3.01 | 0.50 | 1 | 4 |
| `x22` to `x28` | `rf_nfet_01v8_lvt_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x29` to `x35` | `rf_nfet_01v8_bM02` | 1.65 | 0.18 | 2 | 1 |
| `x36` to `x42` | `rf_nfet_01v8_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x43` to `x49` | `rf_pfet_01v8_bM04` | 1.65 | 0.15 | 1 | 4 |
| `x50` to `x56` | `rf_nfet_g5v0d10v5_bM02` | 3.01 | 0.50 | 1 | 2 |
| `x57` to `x63` | `rf_nfet_g5v0d10v5_bM10` | 3.01 | 0.50 | 1 | 10 |
| `x64` to `x70` | `rf_nfet_01v8_lvt_bM02` | 1.65 | 0.15 | 1 | 2 |
| `x71` to `x77` | `rf_nfet_01v8_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x78` to `x84` | `rf_nfet_01v8_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x85` to `x91` | `rf_nfet_01v8_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x92` to `x98` | `rf_nfet_01v8_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |
| `x99` to `x105` | `rf_nfet_01v8_lvt_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x106` to `x112` | `rf_nfet_01v8_lvt_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x113` to `x119` | `rf_nfet_01v8_lvt_bM02W5p00L0p18` | 5.00 | 0.18 | 1 | 2 |
| `x120` to `x126` | `rf_nfet_01v8_lvt_bM02W5p00L0p25` | 5.00 | 0.25 | 1 | 2 |
| `x127` to `x133` | `rf_nfet_01v8_lvt_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x134` to `x140` | `rf_nfet_01v8_lvt_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |
| `x141` to `x147` | `rf_nfet_01v8_lvt_bM04W5p00L0p18` | 5.00 | 0.18 | 1 | 4 |
| `x148` to `x154` | `rf_nfet_01v8_lvt_bM04W5p00L0p25` | 5.00 | 0.25 | 1 | 4 |
| `x155` to `x161` | `rf_nfet_g5v0d10v5_bM02W5p00` | 5.00 | 0.50 | 1 | 2 |
| `x162` to `x168` | `rf_nfet_g5v0d10v5_bM04W5p00` | 5.00 | 0.50 | 1 | 4 |
| `x169` to `x175` | `rf_nfet_g5v0d10v5_bM04W7p00` | 7.00 | 0.50 | 1 | 4 |
| `x176` to `x182` | `rf_nfet_g5v0d10v5_bM10W5p00` | 5.00 | 0.50 | 1 | 10 |
| `x183` to `x189` | `rf_nfet_g5v0d10v5_bM10W7p00` | 7.00 | 0.50 | 1 | 10 |
| `x190` to `x196` | `rf_pfet_01v8_bM02W3p00` | 3.00 | 0.15 | 1 | 2 |
| `x197` to `x203` | `rf_pfet_01v8_bM02W5p00` | 5.00 | 0.15 | 1 | 2 |
| `x204` to `x210` | `rf_pfet_01v8_bM04W3p00` | 3.00 | 0.15 | 1 | 4 |
| `x211` to `x217` | `rf_pfet_01v8_bM04W5p00` | 5.00 | 0.15 | 1 | 4 |

The four pinned `*_b.pm3.spice` files define 30 single-MOSFET subcircuits.
The calls above take all of them, with a second finger configuration for
`rf_nfet_01v8_bM02`. The counts below are distinct subcircuit names in the
DC and AC decks.

| RF device | DC core subcircuits | AC core subcircuits |
|---|---:|---:|
| `rf_nfet_01v8` | 6 | 6 |
| `rf_pfet_01v8` | 6 | 6 |
| `rf_nfet_g5v0d10v5` | 8 | 8 |
| `rf_nfet_01v8_lvt` | 10 | 10 |

Other corners and temperatures of these cores have DC comparisons only.

**The gate network** (`Dc::gate_network`). The gate port reaches a middle
node through the electrode resistance, and the middle node reaches the
intrinsic gate through the channel-reflected conductance (8.1):

```text
Rgeltd = rshg (xgw + Weffcj / (3 ngcon)) / (ngcon (L + xl - xgl) nf m)
gcrg   = m xrcrg1 (Ids / Vdseff + xrcrg2 nf W ueff Coxeff kT / (q Leff))
```

ngspice-47 gives the two on a synthetic card to better than `1e-8`
(`bsim4/dc.rs`, `the_gate_network_of_rgatemod_3_is_the_oracles`, which
records the deck): the electrode length takes `xl`, and `Ids` is the current
*before* the source-end velocity limit `vtl`, which the sky130 RF cards set.
`W ueff Coxeff` is taken at the bias. At zero drain bias `Ids / Vdseff` is
its limit, the conductance of the channel, not the derivative of `Ids` with
respect to the drain voltage, which the slope of `Vdseff` makes smaller. An
omitted `rshg` is 0.1. An electrode with no positive resistance (`rshg = 0`,
a negative value) takes a conductance of 1000 S in each of the `m` devices,
as the oracle resets it. `ngcon` below one aborts the oracle's setup at every
`rgatemod` and `paramchk`, and is refused; other counts, 1.5 included, enter
the formula as written although the oracle warns that it resets them.
The overlap and fringing capacitances
sit at the middle node; the intrinsic capacitances, the channel and leakage
conductances' gate control and the gate dependence of the external resistance
sit at the intrinsic gate. No direct current crosses the network. Other
values of `rgatemod` are not evaluated; no pinned card writes one.

**Network and observations.** The four wrapper ports are driven one at a time
as in the other AC decks. The reference records `C = Im(Y) / (2 pi f)` at
1 MHz and both `C` and `G = Re(Y)` at 1 GHz, where the gate resistances show
in the conductance: 48 entries per point, 10,416 in all. The DC solve finds
the internal source, drain, body and junction nodes together, with no oracle
voltage as an input. Each of the `m` devices has its own substrate network.

**Intrinsic matrix.** `rf_sky130_charge.sp` solves each point at five body
biases. The resistances move the intrinsic drain and gate with the body port,
so the body column is `(ΔQi − CiD Δd − CiG Δg) / Δb`, as on the catalogue
grid, taken at a step of `1e-4 V` and at half of it. Charges and all 16
derivatives agree to `3.9e-7`; the intrinsic bias agrees to `1e-6`.

**Result.** Each entry uses `1e-3` relative, with floors `1e-18 F` and
`1e-14 S`. 10,416 entries are compared and 10,395 match the raw AC response.
Without the gate network 5,353 of them miss, and without the substrate
network 5,407 do. The other 21 pass the three checks of "The reference of an
excepted entry": the printed intrinsic terms reproduce the raw entry, and
this code meets the adjusted reference. Twelve are `Cdb`, at 1 MHz and at
1 GHz, and nine are conductances of the gate row at 1 GHz, four orders of
magnitude or more below the channel conductances. The disagreement of the
printed body column is small, so it is confirmed as on the catalogue grid: it
exceeds eight times what halving the step moves, and the half step reproduces
the propagated change to 10 %.

| Point | Entry | Raw AC | Adjusted reference | Raw residual, relative |
|---|---|---|---|---|
| `x4` | `ggb` | −1.366685e-8 | −1.364892e-8 | 1.3e-3 |
| `x11` | `ggd` | 8.872257e-10 | 8.885350e-10 | 1.5e-3 |
| `x18` | `ggb` | −2.108076e-9 | −2.117651e-9 | 4.5e-3 |
| `x30` | `ggd` | 1.019787e-10 | 1.001391e-10 | 1.8e-2 |
| `x32` | `ggd` | 1.503065e-10 | 1.459117e-10 | 2.9e-2 |
| `x44` | `ggd` | 2.518778e-9 | 2.521825e-9 | 1.2e-3 |
| `x59` | `ggd` | -4.070273e-9 | -4.065841e-9 | 1.1e-3 |
| `x74` | `ggb_hf` | −3.139476e−8 S | −3.136308e−8 S | 1.0e-3 |
| `x102` | `cdb` | −5.757645e−16 F | −5.763731e−16 F | 1.1e-3 |
| `x102` | `cdb_hf` | −5.757907e−16 F | −5.763992e−16 F | 1.1e-3 |
| `x109` | `cdb` | −3.407580e−16 F | −3.420005e−16 F | 3.6e-3 |
| `x109` | `cdb_hf` | −3.410678e−16 F | −3.423102e−16 F | 3.6e-3 |
| `x130` | `cdb` | −1.081023e−15 F | −1.082144e−15 F | 1.0e-3 |
| `x130` | `cdb_hf` | −1.081082e−15 F | −1.082202e−15 F | 1.0e-3 |
| `x137` | `cdb` | −6.371881e−16 F | −6.395982e−16 F | 3.8e-3 |
| `x137` | `cdb_hf` | −6.379338e−16 F | −6.403435e−16 F | 3.8e-3 |
| `x144` | `cdb` | −1.650694e−15 F | −1.653133e−15 F | 1.5e-3 |
| `x144` | `cdb_hf` | −1.651419e−15 F | −1.653858e−15 F | 1.5e-3 |
| `x151` | `cdb` | −2.799602e−15 F | −2.802599e−15 F | 1.1e-3 |
| `x151` | `cdb_hf` | −2.800358e−15 F | −2.803354e−15 F | 1.1e-3 |
| `x158` | `ggb_hf` | −7.315262e−9 S | −7.326768e−9 S | 1.6e-3 |

The body column of those points, in fF, printed / derivative of the charges,
in the oracle's operating frame:

| Point | `cdb` | `cgb` | `csb` | `cbb` |
|---|---|---|---|---|
| `x4` | -0.064458 / -0.064583 | -0.337159 / -0.337032 | -0.096582 / -0.096614 | 0.498199 / 0.498229 |
| `x11` | -0.026120 / -0.026081 | -0.979115 / -0.979159 | -0.039070 / -0.039060 | 1.044304 / 1.044300 |
| `x18` | -0.455431 / -0.455362 | -1.930551 / -1.930637 | -0.681913 / -0.681895 | 3.067895 / 3.067894 |
| `x30` | -0.059844 / -0.059871 | -0.197711 / -0.197683 | -0.089522 / -0.089529 | 0.347077 / 0.347083 |
| `x32` | -0.053150 / -0.053224 | -0.211922 / -0.211847 | -0.079647 / -0.079666 | 0.344719 / 0.344737 |
| `x44` | -0.133358 / -0.133303 | -1.693679 / -1.693742 | -0.199318 / -0.199304 | 2.026355 / 2.026348 |
| `x59` | -1.704154 / -1.704068 | -6.296720 / -6.296825 | -2.554773 / -2.554751 | 10.555650 / 10.555640 |
| `x74` | -0.115687 / -0.115936 | -0.624455 / -0.624204 | -0.173310 / -0.173375 | 0.913452 / 0.913514 |
| `x102` | -0.085260 / -0.085700 | -0.847649 / -0.847187 | -0.127581 / -0.127695 | 1.060490 / 1.060583 |
| `x109` | -0.126691 / -0.127354 | -1.297238 / -1.296545 | -0.189578 / -0.189751 | 1.613507 / 1.613650 |
| `x130` | -0.144699 / -0.145444 | -1.460502 / -1.459723 | -0.216545 / -0.216739 | 1.821746 / 1.821906 |
| `x137` | -0.230919 / -0.232150 | -2.408785 / -2.407500 | -0.345546 / -0.345867 | 2.985250 / 2.985517 |
| `x144` | -0.419736 / -0.421147 | -2.823304 / -2.821845 | -0.628300 / -0.628667 | 3.871340 / 3.871659 |
| `x151` | -0.810780 / -0.812769 | -3.871027 / -3.868999 | -1.213759 / -1.214276 | 5.895566 / 5.896044 |
| `x158` | -0.506540 / -0.506463 | -2.165941 / -2.166037 | -0.758429 / -0.758409 | 3.430910 / 3.430909 |

Regenerate with `python3 -I capsaicin/tests/bsim4_decks/charge_ac/update_rf.py`
with `CAPSAICIN_PDK_SKY130` set. `CAPSAICIN_BSIM4_REPORT=1` on
`a_pinned_sky130_rf_wrapper` with `--nocapture` prints each excepted entry
and its body column.

**RF cells of directly connected wrappers.** 171 subcircuits wire several
FET calls to their own four ports, with no element or node between. A call
may be an RF core or a catalogue FET, and may tie terminals together, as the
dummy devices of the `bM` and `cM` cells do.

| Cells | Definition the oracle runs | Count |
|---|---|---:|
| the per-size `bM02`, `bM04` and `bM10` cells of `rf_nfet_01v8`, `rf_pfet_01v8` and `rf_nfet_g5v0d10v5`: an RF core beside dummies | the `*.pm3.spice` file the library loads, which wins over the per-size file of the same name | 44 |
| the other `aF`, `aM`, `bM`, `cM`, `hcM` and `mcM` cells of the four devices, and `rf_nfet_20v0_nvt_withptap` | the cell's own file | 127 |

`charge_ac/rf_sky130_cells.sp` takes each cell at two of the seven biases,
forward `(0.6, 0.9, −0.5)` and reverse `(−0.6, 1.2, −1.0)` V in the
n-channel frame, `tt` and 27 °C, with `C` at 1 MHz and `C` and `G` at 1 GHz:
342 points and 16,416 entries (`tests/bsim4_port/cells.rs`). A cell's matrix
is the sum of its wrappers' matrices: the current rows and the driven-voltage
columns of each are mapped to the cell ports its terminals are wired to.
`rf_sky130_cells_charge.sp` solves each of the 358 distinct wrapper calls and
biases at five body voltages, and each wrapper's intrinsic bias, charges and
16 derivatives are held as above; they agree to `3.4e-6`. With the PDK present the test also holds
the three inventories (cores, these cells and those with internal nodes) to
every subcircuit of the `cells/rf_*` directories. The cell
`rf_nfet_20v0_nvt_withptap` shows in its 1 GHz conductances the series
resistance of its wrappers' diodes, whose admittance the test network takes
exactly.

15,283 entries match raw AC at `1e-3`. The other 1,133, at 81 of the points,
pass the checks of the rule on the summed matrices: the printed terms of all
wrappers reproduce the raw entry, the change to the charge derivatives agrees
with the half step to 10 %, at least one wrapper's body column stands clear
of its step error, and this code meets the adjusted reference, which a 5 %
change of its capacitances leaves. 762 are capacitances and 371 are
conductances; the largest raw residual is 3.2%. Both references of each
are committed in `rf_sky130_cells.adjusted`, which the test reproduces.
Regenerate the decks with
`python3 -I capsaicin/tests/bsim4_decks/charge_ac/update_rf_cells.py`, with
`CAPSAICIN_PDK_SKY130` set, and the list with `CAPSAICIN_BSIM4_RECORD=1` on
the test `a_pinned_sky130_rf_cell`.

**RF cells with internal nodes.** In `rf_nfet_01v8_lvt_aM02W5p00L0p25`
only the gate is a port. In `rf_pfet_01v8_mcM04W5p00L0p15` the four
wrappers share an internal bulk node and the bulk port is disconnected.
Both cells need that internal circuit solved, as do `rf_nfet_20v0_nvt_aup`
and `rf_nfet_20v0_zvt_withptap`, whose two drains are port `D` and whose two
gates share a node inside that no port reaches, and the
layout check cells `rf_aura_blocking`, `rf_aura_drc_flag_check` and
`rf_aura_lvs_drc`, built of `aF` cells.
Their port comparison is deferred to
[#607](https://github.com/2AMLogic/capsaicin/issues/607).

The intrinsic comparison of these 22 subcircuits is not deferred and is not
done: no deck takes the four charges and 16 derivatives of their wrappers at
the internal biases ngspice solves. It needs no circuit solve here wherever
ngspice supplies the bias, and stays open under
[#121](https://github.com/2AMLogic/capsaicin/issues/121). This includes the
wrapper `pfet_01v8_mvt`, whose charges no RF deck holds.

The fifteen `aF` cells loaded by the library entry point put resistors and
capacitors around a wrapper. Their port comparison needs those elements
and their internal nodes in the AC network. Seven wrap `nfet_01v8_lvt`,
five wrap `pfet_01v8` and the three `rf_pfet_01v8_mvt` cells wrap
`pfet_01v8_mvt`. That last wrapper has DC coverage only. Both the port
catalogue and the RF AC decks omit it. Where a per-size file repeats one
of these fifteen names, ngspice keeps the entry-point definition with the
resistors. [AC handoff to #607](https://github.com/2AMLogic/capsaicin/issues/607#issuecomment-8236014065)

#### Conducting wrappers at their ports

`charge_ac/conducting_sky130.sp` and `conducting_gf180mcu.sp` take the eight
pinned wrappers of the off-state decks at seven biases each, `tt`/`typical`
and 27 °C: triode, saturation and reverse operation, with neither junction
at 0 V or forward biased. `conducting_*_charge.sp` solves each of those 56
points at three body biases, `1e-4 V` apart, and prints the charges and
capacitances of the MOSFET. `update_ac.py` writes all four decks and their
references.

**Intrinsic matrix.** The four charges, at `1e-3` with a floor of
`1e-19 C`, and the sixteen derivatives, at `1e-3` with a floor of
`1e-18 F`. The gate and drain columns are the printed ones, the body column
is the central difference of the oracle's charges, and the source column
closes each row on the other three. The difference is divided by the step of
the intrinsic body as the oracle solved it, the two readings of `@m[vbs]`,
not by the step at the port: the substrate network lies between them.

**Metric.** Every comparison here, intrinsic, raw, adjusted and the control
without the network, is that of `docs/models.md`: an entry passes when both
values are at or below the floor, and otherwise its error is the difference
over the largest of the two magnitudes and the floor.

**Port matrix.** The reference is `Im(I_i) / (2 pi f)` into port `i` with
port `j` excited by 1 V at `f = 1 MHz` and the other three at AC ground;
the deck prints `-imag(i(v...))`, the source's current, which has the
opposite sign. The observation nodes are the four ports of the wrapper:
drain, gate, source, body. The test
(`capsaicin/tests/bsim4_port/mod.rs`) stamps the intrinsic and overlap
capacitances between drain, gate, source and the intrinsic body, the
conductances of the channel, substrate current and leakage there, and each
junction between its terminal and its body-side node. On `rbodymod = 1`
those nodes are joined to the body port by `rbpb`, `rbsb`, `rbps`, `rbdb`
and `rbpd` (8.3.2); their DC voltages are solved first. Without the network
the three are the body port. The reduction to the ports is exact in the
complex system. No wrapper here has a terminal resistance. This assembly is
test code, not the circuit block of #122.

The network matters at the tolerance: 63 of the 448 sky130 entries miss
with the three internal nodes tied to the body port and match with it.

**Exceptions.** The cards are 4.5, apart from gf180mcu `pfet_06v0` (`x22` to
`x28`), which is 4.6; its 112 port entries match the raw AC response. Of the
896 entries, 869 match it. The other 27, listed below, are body and operating-source
columns (`d` is the operating source in reverse). Each
is held by the three checks of "The reference of an excepted entry" below.
The test pins these point and entry keys: it requires raw agreement
everywhere else, and a raw miss at each listed entry.

| Point | `vd`, `vg`, `vb` at the ports (V) | Entry | Raw AC (fF) | Adjusted reference (fF) | Raw residual, relative |
|---|---|---|---|---|---|
| sky130 `x6` `nfet_01v8` 1/0.15 | (-0.6, 1.2, -1.0) | `cdb` | -0.236438 | -0.236143 | 1.2e-03 |
| sky130 `x6` `nfet_01v8` 1/0.15 | (-0.6, 1.2, -1.0) | `cgb` | -0.172275 | -0.172913 | 3.7e-03 |
| sky130 `x6` `nfet_01v8` 1/0.15 | (-0.6, 1.2, -1.0) | `csd` | 0.282420 | 0.281447 | 3.4e-03 |
| sky130 `x6` `nfet_01v8` 1/0.15 | (-0.6, 1.2, -1.0) | `csb` | -0.176202 | -0.175229 | 5.5e-03 |
| sky130 `x6` `nfet_01v8` 1/0.15 | (-0.6, 1.2, -1.0) | `cbd` | -0.260298 | -0.259668 | 2.4e-03 |
| sky130 `x6` `nfet_01v8` 1/0.15 | (-0.6, 1.2, -1.0) | `cbb` | 0.584915 | 0.584285 | 1.1e-03 |
| sky130 `x7` `nfet_01v8` 1/0.15 | (-1.2, 1.8, -1.5) | `cdb` | -0.250667 | -0.250250 | 1.7e-03 |
| sky130 `x7` `nfet_01v8` 1/0.15 | (-1.2, 1.8, -1.5) | `cgb` | -0.159287 | -0.160212 | 5.8e-03 |
| sky130 `x7` `nfet_01v8` 1/0.15 | (-1.2, 1.8, -1.5) | `csd` | 0.289233 | 0.287797 | 5.0e-03 |
| sky130 `x7` `nfet_01v8` 1/0.15 | (-1.2, 1.8, -1.5) | `csb` | -0.153789 | -0.152353 | 9.3e-03 |
| sky130 `x7` `nfet_01v8` 1/0.15 | (-1.2, 1.8, -1.5) | `cbd` | -0.258331 | -0.257403 | 3.6e-03 |
| sky130 `x7` `nfet_01v8` 1/0.15 | (-1.2, 1.8, -1.5) | `cbb` | 0.563743 | 0.562816 | 1.6e-03 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `cdb` | -0.274004 | -0.273267 | 2.7e-03 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `cgd` | -0.805154 | -0.803555 | 2.0e-03 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `cgb` | -0.312203 | -0.313802 | 5.1e-03 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `csd` | 0.378545 | 0.376194 | 6.2e-03 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `csb` | -0.209026 | -0.206675 | 1.1e-02 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `cbd` | -0.452444 | -0.450955 | 3.3e-03 |
| sky130 `x13` `pfet_01v8` 1/0.15 | (0.6, -1.2, 1.0) | `cbb` | 0.795233 | 0.793744 | 1.9e-03 |
| sky130 `x23` `nfet_01v8` 4/0.5 nf=4 | (0.6, 0.9, -0.5) | `cdb` | -1.313266 | -1.311282 | 1.5e-03 |
| sky130 `x25` `nfet_01v8` 4/0.5 nf=4 | (1.8, 1.8, -0.9) | `cdb` | -1.001126 | -0.999981 | 1.1e-03 |
| gf180mcu `x20` `nfet_06v0` 10/0.7 | (-0.6, 1.2, -1.0) | `cdb` | -4.857489 | -4.850227 | 1.5e-03 |
| gf180mcu `x20` `nfet_06v0` 10/0.7 | (-0.6, 1.2, -1.0) | `cgd` | -11.184153 | -11.163039 | 1.9e-03 |
| gf180mcu `x20` `nfet_06v0` 10/0.7 | (-0.6, 1.2, -1.0) | `cgb` | -0.987105 | -1.008219 | 2.1e-02 |
| gf180mcu `x20` `nfet_06v0` 10/0.7 | (-0.6, 1.2, -1.0) | `csd` | 4.273214 | 4.250499 | 5.3e-03 |
| gf180mcu `x20` `nfet_06v0` 10/0.7 | (-0.6, 1.2, -1.0) | `csb` | -4.010714 | -3.987999 | 5.7e-03 |
| gf180mcu `x20` `nfet_06v0` 10/0.7 | (-0.6, 1.2, -1.0) | `cbd` | -5.898965 | -5.890102 | 1.5e-03 |

#### The reference of an excepted entry

The rule covers the excepted entries of `conducting_*`, and of `geometry_*`
and `resistive_*` (below). Each is one entry of one point, on a 4.5 card, in the body or
operating-source column, and passes three checks:

1. **The oracle disagrees with itself.** At the same card, size, corner,
   temperature and intrinsic bias, its printed body column is not the
   derivative of its own charges (the table below). Its source column closes
   each row on the other three, so it carries the same difference with the
   opposite sign.
2. **The printed terms explain the raw response.** The intrinsic matrix made
   of the printed gate, drain and body columns, carried through the network,
   reproduces the raw AC entry at `1e-3`. The same matrix with the
   derivatives in the body column gives a second response. The adjusted
   reference is the raw entry plus the second response less the first.
3. **This code meets the adjusted reference** at `1e-3`.

Both intrinsic matrices are made of `conducting_*_charge.expected` or
`geometry_*_charge.expected` alone. The network they are carried through
(its conductances, the DC voltages of its internal nodes, and the overlap
and junction capacitances) is this code's and is held fixed; the raw
agreement of the other entries and check 2 are what test it. The test
repeats each point with the candidate's intrinsic capacitances 5 % high:
the reference stays the same to the bit, and every excepted entry misses it.
The raw and adjusted values are in the tables of the three sections; this
code is within `4e-9` of each adjusted one of `conducting_*` and
`geometry_*`, and within `1.1e-4` of those of `resistive_*`.

The body column of each excepted point, in fF, as printed / derivative, in
the oracle's operating frame (in reverse, `x6`, `x7`, `x13`, `x20`, `x27` and
`x28` here, `d` is the physical source):

| Point | `cdb` | `cgb` | `csb` | `cbb` |
|---|---|---|---|---|
| conducting sky130 `x6` | -0.041203 / -0.040231 | -0.172262 / -0.172900 | -0.056979 / -0.056683 | 0.270444 / 0.269814 |
| conducting sky130 `x7` | -0.041109 / -0.039674 | -0.159274 / -0.160199 | -0.059874 / -0.059455 | 0.260257 / 0.259329 |
| conducting sky130 `x13` | -0.062279 / -0.059929 | -0.312203 / -0.313802 | -0.083983 / -0.083245 | 0.458465 / 0.456976 |
| conducting sky130 `x23` | -0.791560 / -0.789577 | -2.678228 / -2.679795 | -1.179817 / -1.179282 | 4.649606 / 4.648654 |
| conducting sky130 `x25` | -0.663697 / -0.662553 | -1.978718 / -1.979696 | -0.993825 / -0.993529 | 3.636240 / 3.635778 |
| conducting gf180mcu `x20` | -1.385845 / -1.363130 | -0.987046 / -1.008160 | -1.785653 / -1.778390 | 4.158544 / 4.149681 |
| geometry sky130 `x6` | -0.200086 / -0.201141 | -0.605024 / -0.604333 | -0.262139 / -0.262467 | 1.067249 / 1.067941 |
| geometry sky130 `x13` | -1.430112 / -1.407346 | -0.380707 / -0.399998 | -1.978086 / -1.971194 | 3.788905 / 3.778537 |
| geometry sky130 `x27` | -0.767456 / -0.761188 | -0.176089 / -0.181425 | -1.105895 / -1.104083 | 2.049440 / 2.046696 |
| geometry sky130 `x28` | -0.858394 / -0.824801 | 0.282664 / 0.254152 | -1.203861 / -1.193706 | 1.779591 / 1.764354 |
| geometry gf180mcu `x13` | -4.092273 / -4.005054 | -2.487248 / -2.558194 | -5.417480 / -5.390028 | 11.997001 / 11.953276 |
| resistive gf180mcu `x20` | -1.063492 / -1.044556 | -0.982642 / -1.000056 | -1.356081 / -1.349968 | 3.402215 / 3.394580 |

`CAPSAICIN_BSIM4_REPORT=1` with the test's name and `--nocapture` prints
these and each excepted entry.

#### Other widths, lengths and finger counts

`charge_ac/geometry_sky130.sp` and `geometry_gf180mcu.sp` take eight wrapper
calls at a width, length and finger count that no other deck calls their cell
with, `tt`/`typical` and 27 °C. `geometry_*_charge.sp` solves the same points
for the charges and capacitances of the MOSFET. `update_ac.py` writes all
four decks and their references, and the test of the section above holds
them by the same intrinsic, port and exception rules.

The coverage inventory. `W` is the whole width of the wrapper call, in µm,
split over `nf` fingers. Every row takes each of the seven biases, given here
for an n-channel device as (`vd`, `vg`, `vb`) at the ports against the source;
a p-channel device takes the negated values. In order: (0.05, 1.2, -0.001),
(0.6, 0.9, -0.5), (1.8, 1.2, -0.001), (1.8, 1.8, -0.9), (1.2, 0.5, -0.001),
and in reverse (-0.6, 1.2, -1.0) and (-1.2, 1.8, -1.5). So the last two
points of each row, `x6` and `x7` of the first, are the reverse ones.

| Cell | W | L | nf | Release | Points |
|---|---|---|---|---|---|
| sky130 `nfet_01v8` | 3 | 0.18 | 2 | 4.5 | `x1` to `x7` |
| sky130 `pfet_01v8` | 6 | 0.5 | 3 | 4.5 | `x8` to `x14` |
| sky130 `nfet_g5v0d10v5` | 6 | 1 | 2 | 4.5 | `x15` to `x21` |
| sky130 `pfet_g5v0d10v5` | 5 | 0.8 | 1 | 4.5 | `x22` to `x28` |
| gf180mcu `nfet_03v3` | 6 | 0.5 | 3 | 4.5 | `x1` to `x7` |
| gf180mcu `pfet_03v3` | 8 | 1 | 4 | 4.5 | `x8` to `x14` |
| gf180mcu `nfet_06v0` | 12 | 1.5 | 2 | 4.5 | `x15` to `x21` |
| gf180mcu `pfet_06v0` | 15 | 1 | 5 | 4.6 | `x22` to `x28` |

That is 56 points, 16 of them in reverse. Each has its four intrinsic charges
and sixteen derivatives, and its sixteen port entries: 896 in all. Without the
substrate network 71 sky130 entries that otherwise match the raw response
miss it.

**Exceptions.** Of the 896 port entries, 865 match the raw AC response. The
other 31, on 4.5 cards, are body and operating-source columns that pass the
three checks of "The reference of an excepted entry" below. The 4.6 card,
gf180mcu `pfet_06v0`, has none.

| Point | `vd`, `vg`, `vb` at the ports (V) | Entry | Raw AC (fF) | Adjusted reference (fF) | Raw residual, relative |
|---|---|---|---|---|---|
| sky130 `x6` `nfet_01v8` 3/0.18 nf=2 | (-0.6, 1.2, -1) | `cgb` | -0.605056 | -0.604365 | 1.1e-3 |
| sky130 `x6` `nfet_01v8` 3/0.18 nf=2 | (-0.6, 1.2, -1) | `csd` | 1.040344 | 1.041404 | 1.0e-3 |
| sky130 `x6` `nfet_01v8` 3/0.18 nf=2 | (-0.6, 1.2, -1) | `csb` | -0.613200 | -0.614260 | 1.7e-3 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `cdb` | -3.110387 | -3.103516 | 2.2e-3 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `cgd` | -17.805123 | -17.785832 | 1.1e-3 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `cgb` | -0.380707 | -0.399998 | 4.8e-2 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `csd` | 7.238960 | 7.216172 | 3.1e-3 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `csb` | -2.318419 | -2.295631 | 9.8e-3 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `cbd` | -2.102873 | -2.092505 | 4.9e-3 |
| sky130 `x13` `pfet_01v8` 6/0.5 nf=3 | (0.6, -1.2, 1) | `cbb` | 5.809513 | 5.799145 | 1.8e-3 |
| sky130 `x27` `pfet_g5v0d10v5` 5/0.8 | (0.6, -1.2, 1) | `cdb` | -1.769250 | -1.767440 | 1.0e-3 |
| sky130 `x27` `pfet_g5v0d10v5` 5/0.8 | (0.6, -1.2, 1) | `cgb` | -0.176089 | -0.181425 | 2.9e-2 |
| sky130 `x27` `pfet_g5v0d10v5` 5/0.8 | (0.6, -1.2, 1) | `csd` | 3.284189 | 3.277919 | 1.9e-3 |
| sky130 `x27` `pfet_g5v0d10v5` 5/0.8 | (0.6, -1.2, 1) | `csb` | -1.353120 | -1.346850 | 4.6e-3 |
| sky130 `x27` `pfet_g5v0d10v5` 5/0.8 | (0.6, -1.2, 1) | `cbd` | -1.575011 | -1.572267 | 1.7e-3 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `cdd` | 6.892412 | 6.882281 | 1.5e-3 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `cdb` | -1.881928 | -1.871797 | 5.4e-3 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `cgd` | -8.983376 | -8.954864 | 3.2e-3 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `cgb` | 0.282664 | 0.254152 | 1.0e-1 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `csd` | 3.258298 | 3.224681 | 1.0e-2 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `csb` | -1.392544 | -1.358926 | 2.4e-2 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `cbd` | -1.167334 | -1.152097 | 1.3e-2 |
| sky130 `x28` `pfet_g5v0d10v5` 5/0.8 | (1.2, -1.8, 1.5) | `cbb` | 2.991808 | 2.976571 | 5.1e-3 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `cdd` | 22.930436 | 22.902984 | 1.2e-3 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `cdb` | -8.875024 | -8.847572 | 3.1e-3 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `cgd` | -23.957386 | -23.886441 | 3.0e-3 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `cgb` | -2.487655 | -2.558600 | 2.8e-2 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `csd` | 11.726728 | 11.639510 | 7.4e-3 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `csb` | -7.222705 | -7.135487 | 1.2e-2 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `cbd` | -10.699778 | -10.656053 | 4.1e-3 |
| gf180mcu `x13` `pfet_03v3` 8/1 nf=4 | (0.6, -1.2, 1) | `cbb` | 18.585384 | 18.541659 | 2.4e-3 |

### What the oracle settled for the drain current (ngspice-47, 2026-12-16)

Each statement comes from running the oracle on a deck written for the
purpose; the committed decks re-check the consequence. The cards are the
intrinsic card of `current_terms.sp` (`vth0 = 0.3`, `toxe = toxm = toxp =
4e-9`, `u0 = 0.04`, `k1 = 0.275`, `k2 = 0`, every coefficient of the
mobility, the resistance, the output conductance and impact ionisation
zero, `vsat = 2e7`, `W = 10 µm`, `L = 1 µm`) unless named.

- **Thermal voltage.** `8.617087e-5 V/K` at every temperature: with the SI
  constants the subthreshold swing and `Vdsat` differ by `6e-4`.
- **The swing factor (3.2.3).** `n = 1 + nfactor·Cdep/Coxe +
  cdsc-term/Coxe + cit/Coxe` with `Cdep = sqrt(eps_si q ndep / (2 (phis
  - vbseff)))` and `cdsc-term = (cdsc + cdscd Vds + cdscb Vbseff) /
  (2 (cosh(x) - 1))` for ordinary arguments, where `x = dvt1 Leff / lt`
  includes the body dependence from `dvt2`. The oracle has a finite
  exponential floor near `x = 0`. With `dvt1 = 0`, zero coupling gives
  a zero contribution and nonzero coupling uses the limiting factor.
  The two cases are probed in `dc_edge_cases.sp`. Below 0.5 the oracle
  limits the sum with the function that limits the body factor of `lt`
  below `T = −0.5`: `n` becomes `(3n − 2) / (8n − 5)`, which joins `n`
  with its slope at 0.5 and approaches 3/8 as `n` decreases; `nfactor`,
  `cdsc` and `cit` enter the sum before the limit.
  The nominal and biased depletion capacitances both use `eps_si / Xdep`.
  To isolate the constants on the `vel` card, set `Vds = Vbs = 0`,
  `Vgs = vth0 = 0.3 V`, `voff = −10 V` and `nfactor = cdsc = 0`.
  Equation (3.1.6a) then gives `Vgsteff = 2 ln(2) n vt`. Adding
  `cit = 0.001 F/m²` raises `n` by `cit / Coxe`, giving
  `eps0 = 8.85418e-12 F/m`. Setting `nfactor = 1` in place of `cit`
  raises `n` by `Cdep0 / Coxe`, giving `Cdep0 = 0.00131088134 F/m²`.
  Raising `Vds` to 1 V shifts the threshold by −75.305845 µV, giving
  `lt0 = 30.7947321 nm` from the DIBL length factor (2.4.10).
  With `eps_si = lt0 sqrt(Coxe Cdep0)` and `q = 2 Φs Cdep0² / (eps_si Ndep)`,
  the 4.5 and 4.6 cards both give `eps_si = 1.03594e-10 F/m` and
  `q = 1.60219e-19 C` at the measured `Φs = 0.820995508 V`.

  `swing_factor_limit.sp` holds the limit on six depths of `nfactor` at
  four gate biases, by way of `cit` and of `cdsc` on a short channel,
  entered and left through the drain bias (`cdscd`) and the body bias
  (`Cdep`, `cdscb`), under the source-end velocity limit, on a `pmos`
  card, with the series resistance and the output conductances, with
  impact ionisation, `minv`, `voffl`, the geometry terms of `nfactor`, on
  the 4.6 line, on a checked card (whose parameter check warns
  `Nfactor = -4 is negative` and continues), with multiplicity, fingers
  and in reverse operation; its 125 °C and −40 °C copies repeat selected
  instances. At `Vds = 1 V` and zero body bias, `m70` and `m71` bracket
  the drain-conductance zero on the `vel` card. Ngspice-47 gives
  `−1.05035452e-11 S` at `Vgs = 0.2993 V` and `1.44930481e-10 S` at
  `0.2995 V`. The deck holds both at `2e-4` relative.
  The deep subthreshold swing is the limited `n` times `vt`.
  The current ratio between `Vgs = −0.1 V` and `−0.15 V` gives
  `0.4156646 vt` at `nfactor = −5` (`n = 0.2408`) and `0.376055 vt` at
  `nfactor = −100` (`n = −14.18`), where the form gives `0.4156644` and
  `0.376055`.
- **The gate overdrive (3.1.6a).** `m* = 0.5 + atan(minv)/pi`, not
  `5.0 + ...`: fitted to `7e-11` on `vgsteff` from 0.5 V below threshold
  to strong inversion, for `minv` of `-0.5`, `0`, `0.5`, `1` and `2`.
  The denominator uses `exp(-((1 - m*) x - voff') / (n vt))` with
  `x = Vgs - Vth`. In the cold offset probes the exponential saturates
  at `exp(34)`. The numerator floors its exponential at `exp(-34)`
  and rounds the sum with 1 before taking the logarithm.
  `offset_scaling_temperature.sp` checks the transition at 125 °C
  with `voff = -0.2`, `tvoff = 0.1` and `Vds = 0.05 V`.
  At gate biases of −2.4, −2.5 and −3.3 V, ngspice-47 gives
  `Vgsteff` of `1.754982393e-16`, `1.403985871e-16` and
  `1.402492062e-16 V`, respectively. The denominator still varies
  with bias after the numerator reaches its floor. Small-signal
  differences hold the numerator's rounding error at the operating point.
- **The offset at another temperature (12.1.3), `tvoff` (ngspice-47,
  2026-12-17).** The manual adds `tvoff (T/Tnom - 1)` to `voff`; the
  oracle scales the offset instead, `voff (1 + tvoff (T - Tnom))`, with
  the difference from the card's `tnom` in kelvin. Measured as the `voff`
  whose card without `tvoff` prints the same `vgsteff`: on the intrinsic
  card of `gate_overdrive.sp` (`W = 10 µm`, `L = 1 µm`, `Vds = 50 mV`,
  `tnom = 27 °C`, `voff = -0.08`), `tvoff = 0.01` is `voff = -0.1584` at
  125 °C and `-0.0264` at −40 °C, at `Vgs` of `0.05 V`, `0.1 V` and
  `0.2 V` alike. The shift is linear in `tvoff`, `5.36` per unit at
  −40 °C and `-7.84` at 125 °C for `tvoff` from `0.005` to `0.1`; it
  vanishes at `tnom` and is `tvoff · voff` per kelvin away from it: at
  `tvoff = 0.1`, `voff = 0.1` gives `1.08` at 125 °C and `-0.57` at
  −40 °C, and a card with `tnom = 30 °C` shows no shift at `30 °C` and
  `voff = -0.156` at `125 °C`. The same shift holds on a `pmos` card with
  mirrored biases, with `voffl`, with `nfactor = 0.5` and `minv = 0.3`,
  and through the length term: `tvoff = 0.01` with `ltvoff = 0.01` at
  `L = 1 µm` is `tvoff = 0.02`. The threshold does not move.
  `offset_scaling.sp` holds the coefficient at `2e-4` on 20 instances at
  `27 °C`, where nothing changes; the largest relative error is `1.2e-5`
  (`vgsteff` deep in subthreshold). `offset_scaling_temperature.sp` and
  `offset_scaling_cold.sp` repeat them at `125 °C` and `-40 °C`.
- **`tempmod = 1` (ngspice-47, 2026-12-21).** The manual's (12.2.6) to
  (12.2.10), (12.3.2) and (12.4.7) to (12.4.12) hold as written: `ua`,
  `ub`, `uc`, `ud` and each series resistance the card gives are
  multiplied by `1 + x1 (T - Tnom)`, the velocity by `1 - at (T - Tnom)`,
  with the difference from the card's `tnom` in kelvin, where `tempmod = 0`
  adds the coefficient times `T/Tnom - 1`. Measured as the `tempmod = 0`
  card that prints the same operating point, each value carrying its
  factor and each coefficient zero: on the synthetic card of the
  `temperature_model` decks (`vsat = 8e4 m/s`, `at = 1e-3`, `ua = 1e-10`,
  `ua1 = 1e-12`, `ub = 5e-19`, `ub1 = 1e-20`, `uc = -2e-11`, `uc1 = 1e-12`,
  `ud = 2e-15`, `ud1 = 3e-16`, `rdsw = 200`, `rdswmin = 100`, `prt = 2e-3`,
  `tnom = 27 °C`), the two agree to `6e-15` on `vth`, `vgsteff`, `vdsat`,
  `vdseff`, `id`, `gm`, `gds` and `gmbs` at 27, 60, 125, 200 and −40 °C on
  the internal and the external resistances, at `mobmod = 1`, on the 4.6
  line and under the stress effect, and at 27, 125 and −40 °C on a `pmos`
  card at the mirrored biases, on a card whose `tnom` is 25 °C, with
  negative coefficients, with each coefficient alone, and on `isub` where
  impact ionisation is active. Nothing else moves: with
  every coefficient at zero the card prints the same digits at
  `tempmod = 1` as at `tempmod = 0` with the threshold coefficients, the
  pocket-implant shift, the swing factor, `voff`, poly-gate depletion,
  impact ionisation, DITS and SCBE active, `tvoff` keeps (12.1.3), and the
  stress laws of `ku0`, `tku0` and `kvsat` are the same at both settings.
  On the 4.6 line the multiplicative `ub` holds too, where the 4.6.4
  manual prints an additive law, its (13.12), at `tempmod` 1. A card that
  omits `at` keeps the manual's default of `3.3e4 m/s`, a gradient for the
  additive law: under the factor it turns the velocity negative above
  `tnom`, and the oracle's parameter check is fatal there
  (`Fatal: Vsat at current temperature = -2.5872e+11 is not positive` for
  `vsat = 8e4 m/s` at 125 °C; `aborted/vsat_at_tempmod.sp`); the core
  refuses the card at both current entry points. `tempmod = 2` and `3`
  are the models the 4.7.0 and 4.8.0 manuals define ("The temperature
  models of the later manuals" below): the probe card prints the
  `tempmod = 1` current at `tempmod = 2` because its pocket implant is off,
  and at `tempmod = 3` to `3e-12` because its `ua1` is `1e-12`. A card that
  writes the 2 as `1.5` is read as that model and evaluated alike
  (`junction_probes/selector_fraction_junction.sp`).
- **The charge thickness (3.1.5).** `XDC = 1.9e-9 / (1 + T^0.7)` metres
  in series with `eps_si`, where `T` is the field of the manual in
  MV/cm, `(vgsteff + 4 max(0, vth0 - vfb - phis)) / (2 toxp)` with the
  flat-band voltage derived from `vth0` when the card omits it: the
  manual's `9.1e-9` and exponent `7.0` give no effect. `Cox` of the
  current is `eps_ox / toxp`, not `toxe`. Isolated from the linear
  current with every mobility coefficient zero (`ueff = u0` exactly):
  the current is `0.9332` of `W/L u0 Cox(toxe) Vgsteff Vds` at `Vgs -
  Vth = 0.5 V` and `0.9644` at `3.7 V`, and scales as `1 / toxp`.
  With `toxe` given, an omitted `toxp` resolves to `toxe - dtox`.
- **`Vdsat` (5.6.1) carries `2 vt` in the numerator.**
  `Vdsat = Esat Leff (Vgsteff + 2 vt) / (Abulk Esat Leff + Vgsteff +
  2 vt)`; the thermal term without the factor 2 misses by `1.5e-6`.
- **The linear current (5.4.4).** `Ids0 = W/L ueff Coxeff Vgsteff Vdseff
  (1 - Vdseff / (2 Vb)) / (1 + Vdseff / (Esat Leff))` with `Vb =
  (Vgsteff + 2 vt) / Abulk`: the fit meets the oracle to `5e-8` over
  `Vds` from 0.02 V to 1 V.
- **The bulk charge factor (5.1.1).** `Abulk = (1 + F_doping (A0 r (1 -
  AGS Vgsteff r²) + B0 / (W'eff + B1))) / (1 + keta Vbseff)` with `r =
  Leff / (Leff + 2 sqrt(xj Xdep))` and `F_doping = sqrt(1 + LPEB/Leff)
  K1ox / (2 sqrt(phis - vbseff)) + K2ox - K3B phis TOXE / (W'eff + w0)`.
  The oracle scales the length term by `A0` and adds the width term
  outside it; `K3` itself does not enter. Each term isolated from
  `Vdsat` at four lengths agrees to `1e-5`.
  The smooth floor below `0.1` acts on the numerator, before the division
  by `1 + keta Vbseff`, so the product can sit below `0.1`. On the
  `abulk_keta` card of `dc_edge_cases.sp` (`ags = 5`, `keta = 0.3`, `Vbs =
  -0.3 V`) the floored factor is 0.0892 and the `keta` multiplier 1.0988:
  their product, 0.0980, is the factor recovered from the oracle's
  `Vdsat`. Flooring after the multiplier misses `Vdsat` by 2.8 % and `gmbs`
  by 13 %.
- **The mobility (5.2.4).** On the 4.5 line `ud` enters as `ud (Vth TOXE / (Vgsteff +
  2 Vth))²`, the same `Vgsteff + 2 Vth` as `ua`, `ub` and `uc`. At
  `Vgs = 0.15 V`, `Vds = 0.05 V` the oracle's `ud = 1e14` against `ud = 0`
  gives `3.995e-4`, which this form meets to `4.6e-5`; `Vgsteff + Vth`
  would give `1.6e-3`.
  With `ud = 1.2e14` on `m1` in `current_terms.sp`, the oracle reports
  `gmbs = 2.14773e-4 S` at zero body bias. Its drain currents at
  `Vbs = ±1 mV` give a central difference of `2.14854e-4 S`. In the small-signal calculation the numerator's `Vth`
  stays at its operating-point value while the denominator follows bias.
  On the `mob` card of `source_velocity.sp`, changing body bias tests this
  partial derivative separately from the DC value. On the pinned 10 µm ×
  1 µm device at (0.1, 3.3, 0) V, the slope of the oracle's current at
  ±10 µV exceeds its reported `gmbs` by 0.314%. For the 4.6 line see
  “Mobility and stress on the 4.6 line” below.
- **Width at bias (1.3.2a).** In `synthetic_cards.sp` the 10 µm
  control `m1` and the 0.1 µm device `m7` differ in width and `dwg`.
  Their other current factors are width-independent, so the oracle's
  `10 µm × Id(m7) / Id(m1)` measures the limited width directly.
  Rerunning `m7` at `dwg = 2e-8, 4e-8, 6e-8, 3e-7` gives 52.000,
  13.846, 11.351 and 10.154 nm for raw widths of 52, 4, −44 and
  −620 nm. Below 20 nm these values follow `20 (40 − W) / (60 − 2W)`
  with all widths in nm.
- **Body-bias limit of the bulk charge factor (5.1.1).** At the
  `m5` bias in `synthetic_cards.sp`, recover `Abulk` from the oracle's
  `(Vgsteff + 2 vt) (1/Vdsat − 1/(Esat Leff))`. Divide by the
  result at `keta = 0` to isolate the multiplier. The ordinary
  reciprocal at `keta = 0.1` gives `Vbseff = −1.49929 V`. With
  `t = keta Vbseff`, sweeping `keta = 0.5, 0.8, 2, 5` gives
  3.99432, 17.49644, 19.54516 and 19.85067. The reciprocal
  `1/(1 + t)` joins `(17 + 20t)/(0.8 + t)` at `t = −0.9`.
- **Mobility denominator (5.2.4).** At the `m6` bias in
  `synthetic_cards.sp`, changing only `ua` leaves the bulk charge
  factor unchanged. Subtract the reciprocal saturation voltages at
  `ua` and at zero. Multiplication by `2 vsat Leff` gives
  `ueff − u0`. The measured denominator `u0/ueff` is 0.55, 0.15,
  0.115385 and 0.102632 at `ua = −1e-9, −2e-9, −3e-9, −1e-8`.
  Here `T = ua (Vgsteff + 2 Vth)/toxe` is −0.45, −0.9, −1.35
  and −4.5. The denominator follows `1 + T` down to −0.8 and
  `(0.6 + T)/(7 + 10T)` below it.
- **`mobmod = 1` (ngspice-47, 2026-12-17).** The manual's (5.2.5) divides
  `UA + UC Vbseff` by `1 + UB Eeff`; the oracle does not compute it.
  Measured as the degradation `u0/ueff − 1` of the linear current on the
  intrinsic card at `Vds = 0.05 V`, `Vgs = 0.8 V`, `Vbs = −1.5 V`, with
  `Eeff = (Vgsteff + 2 Vth)/toxe = 3.1727e8 V/m`:
  - `ua = 1e-10` gives `0.0317252`, the `ua Eeff` of `mobmod = 0`.
    With `uc = −0.05` it gives `0.0341035`, the product with
    `1 + uc Vbs = 1.075`, where (5.2.5) with `uc` in 1/V gives `0.075`.
  - With `ub = 1e-18` the two terms, `0.1323804` together, scale as one
    to `0.1423042`.
  - `ud = 1e15` adds its `0.0021918` outside the factor:
    `0.0341035 + 0.0021918 = 0.0362952`.
  - `ua = −3e-9` with `uc = −0.05` takes the limit above at the scaled
    `T = −1.023`: the current is `0.9373` of its value at `uc = 0`, the
    limit of the scaled sum, where limiting first and scaling after gives
    `0.9302`.
  So at `mobmod = 1` the oracle scales `ua Eeff + ub Eeff²` by
  `1 + uc Vbseff`, `uc` in 1/V and the `Vbseff` of the threshold at every
  body bias, adds the `ud` term unchanged, and limits the sum as above.
  An omitted `uc` takes `−0.0465` and an omitted `uc1` `−0.056`: at
  `125 °C` the omitted pair scales by `1 − 0.0647 Vbs`. A written `uc` of
  the `mobmod = 0` size, `−4.65e-11`, changes nothing beyond `1e-10`.
  The 4.6 line, a checked card and a `pmos` card at mirrored biases print
  the same digits. The body conductance carries the slope of the factor: at
  `Vbs = 0`, where the factor is one, `gmbs` is `2.39703e-5 S` against
  `2.38721e-5 S` at `uc = 0`.
  `mobility_body_factor.sp` and its 125 °C and −40 °C copies hold all of
  it at `2e-4`. No pinned card selects `mobmod = 1`.
- **`mobmod = 2` (ngspice-47, 2026-12-22).** The universal mobility
  model, (5.2.6). Measured on the intrinsic card of `mobility_body_factor.sp`
  at `Vds = 0.05 V`, `Vgs = 1.5 V` (`Vgsteff = 1.2 V`), `vth0 = 0.3 V`,
  `k1 = 0.275`, with `Φs = 0.821 V`:
  - The degradation is `(UA + UC Vbseff) Eeff^EU` with
    `Eeff = (Vgsteff + C0 (VTH0 − VFB − Φs))/TOXE` in V/m and `C0 = 2`.
    Neither release uses `UB` here. On BSIM4.5, writing `ub = 1e-18` and
    `ud = 1e14` leaves the drain current unchanged. On BSIM4.6, `ud`
    contributes the same term as at `mobmod` 0 and 1. `f(Leff)` of (5.2.7) scales `U0`,
    which the manual's (5.2.6) leaves out: at `L = 0.15 µm`, `up = 0.5` and
    `lp = 0.1 µm` give the current of `u0 = 0.0355374`, on the 4.5 line and
    on the 4.6 line alike.
  - A `mobmod = 0` card whose `ua` is `UA Eeff^EU TOXE/(Vgsteff + 2 Vth)`
    prints the current of the `mobmod = 2` card at that bias and its `id` at
    `3 V` to `1e-13`, and not its `gm`, `6 %` apart, which carries the slope
    of the exponent.
  - `VFB` is the card's, or follows `VTH0` by Note 4 of Appendix A when the
    card omits it; `VTH0` is the threshold after the stress shift (a
    stressed card and its control with the shifted `vth0` written print
    alike, at `ua = 0` and at `ua = 1e-15`), and `delvto` moves both. The
    flat-band term is floored at zero, as in (3.1.5): with `vth0 = 0.3 V`,
    `vfb = 0` and `vfb = −0.3 V` print the same digits and the field is
    `Vgsteff/TOXE`, where the manual's expression would be negative below
    `Vgsteff = 1.04 V`.
  - On a p-channel card `C0 = 2.5` and the default `EU` is `1.0`. At mirrored
    biases a `pmos` card with `vfb = −1.2 V` and `ua = 1e-9` prints the
    n-channel card of `eu = 1` and `ua = 1.132721287716015e-9` to `1.3e-7`,
    and one with `vfb` omitted differs from the n-channel card of `eu = 1`
    by `3.1e-8`, the share of the larger `C0`.
  - The defaults of a `mobmod = 2` card are `ua = 1e-15` (a written `ua` is
    kept, whichever of it and `mobmod` the card writes first), `uc =
    −4.65e-11` and `uc1 = −5.6e-11`, those of `mobmod = 0`, and `eu = 1.67`
    on an n-channel card and `1.0` on a p-channel one. Away from `tnom` the
    default `ua1 = 1e-9` buries the degradation, as `at` does at
    `tempmod = 1`: at `125 °C` the card prints `1.49e-9 A`, so a card at
    `mobmod = 2` has to write `ua1`, and `uc1` with a written `uc`.
    `tempmod = 1` applies (12.2.6) to (12.2.10) as at `mobmod = 0`: the
    card with `ua1 = 1e-3` prints the `tempmod = 0` card
    with `ua` multiplied by `1 + ua1 (T − Tnom)`, exactly.
  - `mobility_exponent_geometry.sp` compares the length, width and product
    terms of `eu` on both release lines. At `Leff = 2 µm` and `Weff = 10 µm`
    with `binunit = 1`, each of `leu = 0.2`, `weu = 1` and `peu = 2` adds
    0.1 to the default 1.67. All three give the drain current of the written
    `eu = 1.77` control, `3.32310654e-5 A`.
  - A negative `ua` follows the denominator limit of `mobmod = 0`:
    `ua = −3e-15` to `−3e-14` match `mobmod = 0` controls of the same
    degradation to `1e-13`. `eu = 0` is held, the degradation `UA + UC
    Vbseff`. The oracle and the core reset a negative geometry-scaled
    `eu` to zero (`mobility_ud_46.sp`).
  - `mobmod = 3`, the high-k model of 4.6.2 ((5.13) of the 4.6.4 manual),
    evaluates differently on the 4.6 line; on the 4.5 line, and `4` and
    `−1` on both lines, the oracle prints `Warning: mobMod has been set to
    its default value: 0.` and evaluates `mobmod = 0`. The 4.6
    equation is in “The high-k mobility model” below.
  `mobility_universal.sp` and its 125 °C and −40 °C copies hold the
  bias and temperature comparisons at `2e-4`: 46 and 55 instances, 368 and 440 values each, all above the
  floors, within `1.4e-6`, `9.3e-7` and `7.6e-7`, each on a `gds` of the
  saturation region below `1e-7 S`. No pinned card selects `mobmod = 2`.
- **Velocity overshoot, `lambda` (ngspice-47, 2026-12-22).** Section
  5.9.1. Measured on the `ctl` card of `velocity_overshoot.sp` (`vth0 =
  0.3 V`, `k1 = 0.275`, `toxe = 4 nm`, `u0 = 0.04`, no mobility
  degradation, `rdsw = 0`, `pscbe2 = 0`) on a 10 µm by 0.1 µm device at
  `Vds = 1.5 V`, `Vgs = 1.2 V`, where it prints `7.654807e-3 A`:
  - `lambda = 1e-9` prints the `vth`, `vgsteff`, `vdsat` and `vdseff` of
    the control to the last digit, and `8.128705e-3 A` (+6.2 %) on the 4.5
    line and `8.261577e-3 A` (+7.9 %) on the 4.6 line. The manual's
    (5.9.2), the multiplier `(1 + Vdseff/(Esat Leff))/(1 + Vdseff/(Esat^OV
    Leff))` on the current, gives `8.317242e-3 A` from the printed values,
    2.3 % and 0.67 % above them.
  - The form that reproduces both lines: after `Vdsat` (5.6.2) and `Vdseff`
    (5.6.3) are formed with the plain `Esat`, the product `Esat Leff` is
    scaled by `F = 1 + LAMBDA/(Leff μeff) (T² − 1)/(T² + 1)` with
    `T = (Vds − Vdseff)/(Esat litl) + 1`, the bracket of (5.9.3); `F` is
    1.2427 at this point. The channel conductance `1/(1 + Vdseff/(Esat
    Leff))` of (5.4.4), the factor `1 + pvag Vgsteff/(Esat Leff)` and
    `VAsat` (5.8.4) take the scaled product. On the 4.6 line the CLM length
    `Leff + Vdsat/Esat` of (5.7.5) takes the scaled field too, which is
    where the release notes place a fix to `esat` with velocity overshoot
    (4.6.4, below); on the 4.5 line it keeps the plain field.
  - On the 4.5 line the conductances the oracle prints carry the slopes of
    that CLM length at the scaled field. The core, which the deck holds to
    the oracle's current within `1e-10` from `Vds = 0.01 V` to `5 V`, has a
    current whose slope is 0.31 % below the printed `gds` at `lambda =
    1e-9` and 1.9 % below at `1e-8`, and 0.006 % and 0.03 % above the
    printed `gm`. `Dc::evaluate` forms its stencil the way the oracle
    prints. On the 4.6 line, and without the coefficient, the printed
    conductance is the slope.
  - The card's own `lambda` switches the term. Omitted, zero or negative,
    the card prints the control to the last digit, whatever the geometry
    terms make of it: `llambda = 1e-10` alone, with `lambda = 0`, and
    `lambda = -1e-9` with `llambda = 4e-10` (scaled to `+3e-9`). Above
    zero, the scaled value acts with either sign: `lambda = 1e-9` with
    `llambda = -2e-10` (scaled to `-1e-9`) prints `6.951154e-3 A`
    (−9.2 %), as does `wlambda = -2e-8`, and at `L = 0.2 µm`, where the
    same card scales to zero, it prints the control. `llambda`, `wlambda`
    and `plambda` scale like every other term, at `binunit` 1 and 2.
  - The term has no temperature law of its own: at 125 °C and −40 °C the
    same form holds through `μeff` and `vsat`.
  - The parameter check does not limit it. A scaled coefficient above
    `1e-9` (seen from `1.35e-9`) prints `Warning: Lambda = 3e-09 may be too
    large.` and is kept, on a checked card and an unchecked one alike.
  - Where a negative scaled coefficient takes `F` to zero or below, the
    oracle does not print a device. On the 4.5 line it solves the point and
    prints a negative drain current: scaled to `-5e-9` (`F = −0.21`) and
    `-6e-9` (`F = −0.46`) it prints `-7.150015e-3 A` and `-3.470303e-2 A`
    (`refused/velocity_overshoot_reversed_field.sp`). `F` falls with the
    mobility: scaled to `-3e-9`, the card prints `4.023905e-3 A` at 27 °C
    and `-4.064917e-3 A` at 125 °C. On the 4.6 line the operating point
    does not solve (`aborted/velocity_overshoot_reversed_field.sp`). The
    core refuses such a bias at `Dc::evaluate` and `Dc::drain_current`;
    the same card at `Vds = 0.05 V`, where `F` is above zero, is held.
    The field limit applies at the intrinsic terminals. With a 1 kΩ drain
    resistance and a 1.5 V supply, both release lines give an intrinsic
    `Vds` of 0.060329 V and `Id` of 1.43967 mA. The DC core also takes
    small-signal differences on the positive-field side of the limit.
    `velocity_overshoot_boundary.sp` holds the resistive cases and the
    directly biased devices at 0.6091675 V and 0.60917249 V on both lines.
  `velocity_overshoot.sp` and its 125 °C and −40 °C copies hold it at
  `2e-4`: 194 instances and 1555 values each, within `8.3e-6`, `7.2e-6`
  and `9.3e-6`, each the `gmbs` (`1.5e-4 S` to `1.7e-4 S`) of the card with
  `pdiblcb = -0.3`; every other value is within `2.4e-6`. The pinned
  libraries write `lambda` 6077 times (sky130) and 6 times (gf180mcu),
  always as zero and with no geometry term (cards), so the term is off on
  every pinned card.
- **Channel-length modulation (5.7.4–5.7.7, 5.8.1–5.8.4).** The
  multiplier on the channel current is
  `1 + ln(1 + Cclm (Vds − Vdseff)/VAsat)/Cclm`. The manual's
  saturation Early voltage (5.8.4) reduces to `Esat Leff + Vdsat`
  at zero resistance. For finite resistance use the same equation with
  the resistance and bias-dependent width of one finger. In (5.7.5),
  `Cclm = P (1 + Rds G) (Leff + Vdsat/Esat)/(pclm litl)`, where
  `G` is the per-finger conductance including series resistance.
  Using the intrinsic conductance here misses the oracle's `gds`
  by 0.12% on `mpvag` in `output_conductance.sp`.
  For `x = pvag Vgsteff/(Esat Leff)`, the gate factor `P` is
  `1 + x` down to −0.9 and `(0.8 + x)/(17 + 20x)` below it.
  The `mpvagn` probe exercises this continuation with DIBL enabled.
  The same deck gives `gds = 3.31556e-7 S` at `rdsw = 200`,
  `pclm = 1e-3` and 3 V, and four times that for four equal fingers.
  The oracle uses the Si/SiO₂ permittivity ratio of 3 in
  `litl = sqrt(3 TOXE XJ)` for both CLM and SCBE on the 4.5 line; on the
  4.6 line the fix of 4.6.3 carries the card's `epsrox` in it ("The CLM
  and SCBE length on the 4.6 line", below). The gate capacitance
  still depends on the card’s `epsrox`. In `output_conductance.sp`,
  setting `a0 = b0 = 0` isolates `XJ` in this length. At 3 V the oracle
  gives `gds = 1.54021e-6 S` for `epsrox = 2.5` and `3.09522e-6 S`
  for `epsrox = 5.2`.
  The oracle rejects `pclm = 0` even with `paramchk = 0`.
- **The pocket-implant factor of the CLM coefficient (5.7.6), `fprout`
  (ngspice-47, 2026-12-17).** `Cclm` carries
  `F = 1 / (1 + fprout sqrt(Leff) / (Vgsteff + 2 Vt))`, with `Leff` in
  metres and `Vt` the thermal voltage at the temperature of evaluation.
  The manual prints the radical over `Leff`, which a text extraction of
  the page flattens into a fraction `Leff / (Vgsteff + 2 Vt)`: the oracle
  has the square root, and `vt` there is the thermal voltage, not `vth`.
  Measured as the `pclm` whose card reproduces the current: on the `clm`
  card of `output_conductance.sp` (`W = 10 µm`, `L = 1 µm`, `pclm = 0.5`)
  at `Vds = 3 V`, `fprout = 1e5` acts as `pclm = 143.3` at `Vgs = 0.6 V`,
  `67.0` at `1.0 V`, `40.44` at `1.5 V` and `22.70` at `2.5 V`, so
  `1/F − 1` is `285.6`, `133.0`, `79.89` and `44.41`: `1e5 · sqrt(1 µm)`
  over `Vgsteff + 2 Vt`, which gives `285.6`, `133.0`, `79.89` and
  `44.41`. The form meets the measurement to `5e-6` or better at
  `L = 0.15`, `1` and `10 µm` (the square root of the length, not the
  length), at `fprout = 1e4` and `1e5`, at `Vds = 0.1 V` and `3 V`, at
  −40, 27 and 125 °C (the thermal voltage of the evaluation), on a `pmos`
  card with mirrored biases, and with `lint = 20 nm` (`Leff = 0.96 µm`,
  not the drawn length). The width from `1 µm` to `100 µm`, `nf` and `m`
  leave the factor alone. `Vdsat` and `Vdseff` do not move. With
  `pclm = 1e-6`, where the modulation is weak, `fprout = 1e5` still
  moves `id` by `2.1e-5` relative and `gds` by `5.6e-3`, and `fprout = 1e8`
  moves them by `1.5e-3` and a factor of 21. The geometry terms scale
  `fprout` as the other parameters, in micrometres
  at `binunit = 1`: `fprout = 1e5` with `lfprout = 2e5`, `wfprout = 1e6`
  and `pfprout = 1e6` at `L = 1 µm`, `W = 10 µm` gives the current of
  `fprout = 5e5` (`2.193098871880646e-3 A` at 3 V and 1.5 V). The
  `10.125` that 704 bins write moves `id` by `6.0e-7` relative and `gds`
  by `6.4e-4` on that card at 3 V and 1.5 V. A negative value stops the
  oracle on a checked and an unchecked card alike (`Fatal: fprout =
  -100000 is negative.`); the DC core refuses it.
  `pocket_output_resistance.sp` holds the factor at `2e-4` on 16
  instances; the largest relative error is `3.4e-6` (`vgsteff` near
  threshold), and the two temperature copies repeat them.
- **Drain-induced threshold shift by pocket implant (5.7.4, 5.7.15),
  `pdits`, `pditsd`, `pditsl` (ngspice-47, 2026-12-17).** The oracle
  forms the Early voltage as the page prints it:
  `Vadits = Frout / pdits * (1 + (1 + pditsl Leff) exp(pditsd Vds))`, with
  the pocket factor `F` of (5.7.6) multiplying, `Leff` in metres and the
  forward drain bias in volts relative to the operating source. The
  current (5.8.1) takes the factor `1 + (Vds - Vdseff) / Vadits` beside
  the DIBL one and before impact ionisation. Measured as
  `(Vds - Vdseff) / (id / idref - 1)` against the same card without
  `pdits`: `2 V` at `pdits = 1` with the other coefficients at 0, at
  every bias, length, body bias and temperature; `3 V` with
  `pditsl = 1e6` at `L = 1 um` (`2.1 V` at `0.1 um` and `12 V` at
  `10 um`: `1 + (1 + pditsl Leff)`); `1 + exp(Vds)` with `pditsd = 1`
  (`21.0855 V` at 3 V and `3.71828 V` at 1 V) and `1 + 2 exp(3 V)` with
  both (`41.1711 V`). The reference card has to carry the same `fprout`:
  without it the CLM term differs and the inference is off by `1e-3`.
  With `fprout` of `1e4` and `1e5`, at `L` of `0.1`, `1` and `10 um`,
  `Vds` of `0.6`, `1.2` and `3 V` and at −40, 27 and 125 °C the
  measured voltage is twice (5.7.6) to machine precision
  (`2.47250766e-2 V` at 27 °C, 3 V, 1.5 V and `L = 1 um`). `Vdsat`,
  `Vdseff`, `Vgsteff` and `Vth` do not move. In reverse operation
  (`Vds = -3 V`, `Vgs = 1.5 V`) the exponential takes the forward bias of
  the operating source (`21.0855 V` with `pditsd = 1`), and a `pmos`
  card at mirrored biases gives the same voltages. The substrate current
  carries the factor: with `alpha0 = 1e7` and `beta0 = 0.1` on a 0.1 um
  card, `isub` and `id` both rise by `1.912909239` at 3 V and by
  `2.911219705` at 5 V. The width, `nf` and `m` do not enter; the
  geometry terms scale `pdits` and `pditsd` as the other parameters, and
  `pditsl` has none (Appendix A). `pdits = 0` switches the term off
  whatever the other two are. A negative `pditsd` is accepted. A negative
  `pdits` or `pditsl` stops the oracle on a checked and an unchecked
  card alike (`Fatal: pdits = -1 is negative.`,
  `Fatal: pditsl = -1e+06 is negative.`); the DC core refuses both, and
  `aborted/pdits_negative.sp` and `aborted/pditsl_negative.sp` record the
  diagnostics. The drain dependence can turn the output conductance
  negative: `pditsd = 1` at 3 V and `Vgs = 1.5 V` gives
  `gds = -8.17011e-5 S`. Above an argument of 34 the oracle holds the
  exponential at `exp(34)` and drops its slope from `gds`; the deck holds
  arguments of 33.9, 34.02 and 36 on two cards of small output
  conductance, and of 600 and 720, past the overflow of the exponential.
  `dits_output_conductance.sp` holds the term on 49 instances; the largest
  relative error is `2.0e-5` (a `gds` of `2.9e-13 S`). The two temperature
  copies hold all but the overflow pair. The first 39 instances on the
  oracle as `version = 4.6` cards print the same 351 values.
- **DIBL output conductance (5.7.9).** The length factor in
  `theta_rout` is `1 / (2 (cosh(drout Leff / lt0) - 1))` with the
  exponential floor. The characteristic length `lt0` uses the
  depletion width at zero body bias. The explicit body dependence in
  `VADIBL` comes through `pdiblcb`. The 0.15 µm probes in
  `dc_edge_cases.sp` distinguish these terms through `gds` and `gmbs`.
  The body factor `x = 1 + pdiblcb Vbseff` is not the length helper's:
  with `pdiblc2 = 0.01` at (3, 1.5, −1.5) V, the oracle's factor, from
  the ratio of the DIBL increment to its value at `pdiblcb = 0`, is
  0.70014, 0.25036, 0.10043 at `x = 0.7, 0.25, 0.1`, then 0.06253,
  0.05715, 0.05385 and 0.05116 at `x = −0.05, −0.2, −0.5, −2`. That
  matches `x` above 0.1 and `(0.2 − x) / (3 − 20 x)` below it. The
  `dibl_b*` models in `dc_edge_cases.sp` hold `pdiblcb = 0.2` to `1.5`.
- **Small bulk charge factor (5.1.1).** With `ags = 5` at
  (0.5, 3.3, 0) V the factor falls below zero and the unlimited
  saturation voltage diverges; the oracle gives `Vdsat = 49.38 V`. The
  factor `A` is used above 0.1 and `(0.2 − A) / (3 − 20 A)` below. The
  `abulk_*` models in `dc_edge_cases.sp` reach it through `ags`, `a0`
  and `b0`, and at `vsat = 8e4`.
- **SCBE (5.7.7 to 5.7.14).** The current carries
  `(Vds - Vdseff) Pscbe2 exp(-Pscbe1 litl / (Vds - Vdseff)) / Leff` as a
  factor on the channel current, where `litl` keeps the Si/SiO₂
  permittivity ratio and the exponential is flushed where its argument
  passes −34. `output_conductance_scbe.sp` holds the term from `1e-5` to
  its full strength at `pscbe2 = 1e-2` at `2e-4` on the current and all
  three conductances: at `pscbe1 = 6.6469e8` and `pscbe2 = 1.638e-5`, the
  values of the pinned gf180mcu 3.3 V card, at 3.3 V in strong inversion
  and in subthreshold; at `pscbe2` of `1e-4`, `1e-3` and `1e-2` from 1.5 V
  to 6 V; at `L` of 0.15, 1 and 10 µm; near threshold; at reverse body
  bias; on four fingers; beside DIBL output conductance; beside the
  gate-dependent series resistance; and on a `pmos` card with mirrored
  biases. `output_conductance_scbe_temperature.sp` repeats them at 125 °C.
  Before this the core refused a term above `1e-6`; the pinned sky130
  card has `pscbe2 = 1e-12` with `pscbe1 = 7.5e8`, where the term is
  `2e-15` at `Vds = 1.8 V`. The other current probes set `pscbe2 = 0` to
  disable it explicitly.
- **Impact ionisation.** The oracle reports the channel `@m[id]` and the
  substrate `@m[isub]` separately. The substrate current uses the channel
  current before the SCBE factor. At 27 °C, `impact_ionisation_scbe.sp`
  raises `pscbe2` from 0 to 0.01 and the oracle's `id` rises from
  2.19682 mA to 63.0550 mA while `isub` stays at 0.661073 mA. The deck
  holds both currents at `2e-4`. In forward operation their sum is
  the external drain current. In reverse operation the substrate
  current still leaves the bulk and its electrons reach the external
  source.
- **The series resistance (5.3.1), (5.3.2).** With `rdswmin = prt = 0` and
  `prwb = 0`, `Rds = rdsw / ((1e6 Weffcj)^wr (1 + prwg
  vgsteff))` is floored smoothly at zero: with `t = 1 / (1 + prwg
  vgsteff)`, `Rds = rdsw / (1e6 Weffcj)^wr · (t + sqrt(t² + 0.01)) / 2`.
  The body dependence `prwb` adds its term to the reciprocal gate factor
  before that floor: `t = 1 / (1 + prwg vgsteff) + prwb (sqrt(Φs − Vbseff)
  − sqrt(Φs))`, the body helper of the width at bias (1.3.2a), with `Φs`
  at `tnom`. `resistance_body.sp` holds this at `2e-4` and
  `resistance_body_temperature.sp` at 125 °C. Recovering `Rds` from
  `Vdsat` on that deck's `base`, `up` and `down` cards (`rdsw = 200`,
  `prwg = 0`, `vsat = 8e4 m/s`, `W = 10 µm`, `L = 1 µm`) gives
  `Rds / (20 Ω)` of 1.002490 at `Vbs = 0` for every `prwb`; of 1.048145
  and 0.956845 at `Vbs = −0.3 V` for `prwb = 0.3` and `−0.3`; of
  1.088027 and 0.916990 at `Vbs = −0.6 V`; and of 0.947479 and 1.057515
  at `Vbs = +0.3 V`. Each pair is the floor of the `prwb = 0` value plus
  `prwb` times 0.152547, 0.285777 and −0.183850, which are
  `sqrt(Φs − Vbseff) − sqrt(Φs)` at the three biases. With `prwg = 0.5`
  and `Vgsteff = 1.158 V` the body term adds to the gate's `0.633`:
  `Rds / (20 Ω)` is 0.682725 at `Vbs = −0.3 V` for `prwb = 0.3`, against
  0.637222 without it. A body factor applied after the floor would give
  0.666388, and one folded into the gated factor before it 0.666038.
  At `prwg = 0` the factor is `1.002494 = 1 / 0.9975132`, the scale the
  first probes measured; it also leaves a small positive resistance for
  `prwg = -1`, where `1 + prwg vgsteff` is negative. `Weffcj`
  (1.3.9) is `W/NF + XW - 2 (dwj + wlc/L^wln + wwc/W^wwn +
  wwlc/(L^wln W^wwn))`, where the C-V reductions default to `wl`,
  `ww`, `wwl`, `dwc` to `wint` and `dwj` to the effective `dwc`; an
  explicit zero is kept. At `W = 0.1 µm`, setting either `wint` or
  `dwj` to 50 or 60 nm makes ngspice-47 reject the geometry. A zero
  or negative effective channel length, channel width or junction width
  returns `Unsupported` before the bias equations are evaluated.
  A minimum `rdswmin` is added per junction width, outside the gate and
  body factors and their floor: `Rds` gains `rdswmin / (1e6 Weffcj)^wr`.
  Measured on the 10 µm × 1 µm device with `prwg` given: the operating
  point of `rdsw = 200`, `rdswmin = 100` is that of `rdsw = 299.751`,
  `rdswmin = 0` at `prwg = 0`, where the floored factor is 1.002494, and
  that of `rdsw = 358.996`, `rdswmin = 0` at `prwg = 0.5`,
  `Vgsteff = 1.2 V`, where it is 0.628975; in both the resistance the
  minimum adds is `100 / 10 Ω` to seven digits. The same addition holds
  at `prwb` from −0.3 to 1 and `Vbs` from −1.2 V to +0.3 V, at `wr` of
  0.5 and 2, with `rdsw = 0` and with `rdsw = 1000`, on a `pmos` card, on
  two and four fingers, near threshold, and at −40 °C and 125 °C: no card
  of the two PDKs writes `trdsmod`. A checked card (`paramchk = 1`) takes
  the minimum unchanged. `lrdswmin`, `wrdswmin` and `prdswmin` leave the
  oracle's operating point unchanged; they are not parameters of the
  core. A negative `rdswmin` lowers the resistance on an unchecked card.
  The oracle keeps it with or without a gated term (`resistance_negative.sp`
  and `resistance_negative_gated.sp`, below).
  `resistance_minimum.sp` holds the minimum at `2e-4` on 35
  instances at `vsat = 8e4 m/s`, and `resistance_minimum_temperature.sp` and
  `resistance_minimum_cold.sp` repeat them at 125 °C and −40 °C; the
  largest relative error is `2.5e-5` (`gmbs`, at −40 °C).
- **A negative `prwg` on a checked card (ngspice-47, 2026-12-21).** The
  oracle's parameter check prints `Warning: Prwg = -0.26 is negative. Set
  to zero.` and evaluates the card with `prwg = 0`. With `rdsw = 200` and
  `vsat = 8e4 m/s` on the 10 µm × 1 µm device at `Vds = 0.5 V`, `Vgs = 1.5
  V`, `Vbs = 0`, `prwg` of −0.26, −0.5 and −1 at `paramchk = 1` print the
  seven quantities of the card with `prwg = 0` to all fifteen digits
  (`vdsat = 0.8802783166 V`): on the internal and on the external
  resistance, in the linear region and at saturation, at a reverse body
  bias, at a higher overdrive, on a 1 µm by 0.15 µm device, on four
  fingers with `m = 3`, in reverse operation and on a p-channel card. At
  `paramchk = 0` the card keeps it (`vdsat = 0.8843060199 V`, `id` lower
  by 2.3 %), with the floored factor above where `1 + prwg Vgsteff` turns
  negative. An unchecked card with `prwg = -0.26` has no operating point
  in the oracle once the gate bias takes `1 + prwg Vgsteff` well below
  zero: the card of `nfet_20v0_reverse_iso`, unchecked and at `prt = 0`,
  bare at `Vgs = 20 V` and `Vds = 0.5 V`, fails its source stepping. The
  core keeps a negative `prwg` on an unchecked card. At `paramchk = 1`,
  `Dc::with_checked_geometry` records the drawn width, length and finger
  count at which model setup established that the check ran. The current
  calculation clamps a negative geometry-scaled `prwg` at that size, takes
  it as written at every other size of that model, as the oracle does, and
  returns `Unsupported` where no geometry is recorded. A threshold at
  intrinsic terminal biases can still be evaluated without the current.

  `resistance_gate_check.sp` holds 217 observables on 31 instances at
  `2e-4` (largest error `6.3e-8`). Each negative checked card in that
  deck has one size, and no model name is a prefix of another. The
  oracle checks only the last geometry set up for a shared model. A
  shorter model name can be skipped when it is defined before the longer
  name (`clamp` before `clamp1`). Reversing the declaration order let
  the oracle check both models. In `refused/resistance_gate_setup.sp`
  the oracle checks the narrow geometry of the shared model and skips
  `cz`, declared before `cz1`. Both the wide shared instance and the device on `cz` draw
  1.237999048 mA. The independently checked control draws 1.266926325 mA
  with the same parameters and biases. The comparison records the shared
  model at its narrow geometry, the one set up last: it checks the wide
  shared instance, as written, the control and the clamped narrow
  geometry against ngspice, and refuses the device on `cz` alone, whose
  model the check skips. The comparison uses the expanded MOSFET model
  names described below. In the oracle, a diode model `base_d` defined
  before or after the MOSFET model `base` leaves its check in place. A
  MOSFET model named `based` can cause the oracle to skip `base`.
- **The `a2` limits of a checked card at one geometry (ngspice-47,
  2026-12-21).** The parameter check applies the `a2` limits by the rule
  it applies to `prwg`: once per model, at the geometry set up last, and a
  model named before a longer name that extends it can be skipped
  altogether. Measured with `a2 = 0.9` and `la2 = 0.06` on the `kr110` card
  of `a2_clm_limits.sp` (`rdsw = 200`, `vsat = 8e4 m/s`), so that the
  scaled `a2` is 1.3 at `L = 0.15 µm` and 1.2 at `L = 0.20 µm`, on
  `W = 10 µm` devices at `Vds = 3 V`, `Vgs = 1.5 V`, `Vbs = 0`. `Vdsat` in
  volts:

  | Card, and the order of its instances | `paramchk` | m1 | m2 |
  |---|---|---:|---:|
  | One card; m1 at 0.15 µm, then m2 at 0.20 µm | 0 | 0.617736217 | 0.634330566 |
  | The same two instances | 1 | 0.617736217 | 0.556547906 |
  | One card; m2 at 0.20 µm, then m1 at 0.15 µm | 1 | 0.501523540 | 0.634330566 |
  | `kr110` for m1 and `kr110ext` for m2, both at 0.15 µm | 1 | 0.617736217 | 0.501523540 |

  For the size it checks the oracle prints `Warning: A2 = 1.2 is larger
  than 1. A2 is set to 1 and A1 is set to 0.`, and the same of 1.3 on the
  third and the fourth row. A checked size prints the `Vdsat` of
  `a2 = 1`: 0.501523540 V at 0.15 µm and 0.556547906 V at 0.20 µm. Every
  other device prints the value of its scaled `a2`, that of the unchecked
  card in the first row. The clamp is what separates a checked device
  from the unchecked one at its size: 0.556547906 V against 0.634330566 V
  at 0.20 µm, and 0.501523540 V against 0.617736217 V at 0.15 µm. The
  core used to clamp the scaled `a2` at every geometry, so the second
  row's m1 disagreed with the oracle by 19 % in `Vdsat`, the third row's
  m2 by 12 % and the fourth row's m1 by 19 %.

  `refused/a2_gate_setup.sp` holds the first three rows on three cards
  (`shared`, `plain` and `reverse`) and `refused/a2_gate_prefix.sp` the
  fourth, at `2e-4`; the largest relative error is `1.3e-14`. Since
  2026-12-26 the comparison holds every device of the setup deck, the
  earlier sizes as written beside the clamped ones: 12 values each in
  `a2_gate_setup.sp` and `a2_gate_mixed.sp` and 22 of the 24 in
  `a2_gate_library.sp`. At
  `paramchk = 1` the core refuses a positive scaled `a2` outside 0.01 to 1
  from `Dc::evaluate` and `Dc::drain_current` until a geometry is recorded.
  At the size set up last the limits apply as
  before: `a2 = 1` and `a1 = 0` from above, `a2 = 0.01` with `a1` kept from
  below (`nonsaturation_gate.sp`, `a2_clm_limits.sp`); at every other size
  of the model the core takes the scaled `a2` as written, the digits of
  the unchecked card. `paramchk` of 0 or 2
  needs no record at any `a2`: an out-of-range value is then the
  oracle's as written, and zero is refused by name at a non-positive `a1`
  ("A negative `a2` and an `a2` above 2 on an unchecked card", below). A
  threshold at intrinsic terminal biases can
  still be evaluated without the current. The comparison records a flat
  deck's card as for `prwg`: at the size set up last, unless a model name
  extends it.
  `a2_clm_limits.sp` names its two `paramchk = 2` cards `r110_sel2` and
  `r005_sel2` for that reason; as `kr110_sel2` and `kr005_sel2` they made
  the helper treat the checked `kr110` and `kr005` as unconfirmed, and the
  oracle's 192 values are the same under either name.

  A library call can have one or more MOSFETs sharing a model. ngspice's
  expanded netlist names a model declared in a subcircuit by the defining
  call's path and a colon (`xp:shared`), and leaves a global model name
  as written. `refused/a2_gate_mixed.sp` loads an unused library beside
  the flat setup probe and prints the same 12 values. In
  `refused/a2_gate_library.sp`, `xp` uses one local card for both sizes
  and `xg1` and `xg2` share a global card across separate calls. Both
  groups print 0.617736217 V and 0.556547906 V at 0.15 and 0.20 µm,
  respectively. The local cards of separate calls `x1` and `x10` print
  the clamped values of 0.501523540 V and 0.556547906 V, as do the two
  nested calls of `xnested` and the two separate bins within `xb`. Within
  `xn`, the prefix pair prints 0.617736217 V and 0.501523540 V at 0.15 µm.
  The comparison groups resolved MOSFETs by their expanded model name
  (including the selected bin) and records the size set up last on each;
  every earlier size is as written. A model whose name is a prefix of
  another is left without a record and refused, as is every model of a
  circuit with an unresolved defining scope. The flat-model
  rules also apply in mixed decks.
  The two library probes hold `id` and `vdsat` at `2e-4` and can be
  regenerated from the repository root with
  `CAPSAICIN_PDK_A2_GATE="$PWD/capsaicin/tests/bsim4_decks/refused" capsaicin/tests/bsim4_decks/update_expected.sh refused/a2_gate_mixed refused/a2_gate_library`.

  Two single-MOSFET calls of `sky130_fd_pr__pfet_01v8` in one bin (`.8`:
  `a2 = -0.58`, `la2 = 2.81e-7` at `binunit = 2`, about 1.29 at
  `L = 0.15 µm`), at `Vds = Vgs = -1.8 V` and `Vbs = 0`, print
  `vdsat = 0.781816953 V` for
  10 µm × 0.15 µm and 0.759803602 V for 20 µm × 0.17 µm, alone and
  together, in either order, and with the first call named `x1` before a
  `x10` or `xa` before `xa1`. The first is the `vdsat` of `x2` in
  `pinned_sky130_pfet_01v8.sp`, where the clamped card matches. The
  comparison confirms these calls because each owns its selected model
  at one size. Without that confirmation the gate would refuse x1 to x9
  of that deck, whose bin scales `a2` above 1.
- **The diffusion resistance: `rsh` with `nrs` and `nrd` (ngspice-47,
  2026-12-17).** The oracle does not add the squares to `Rds` of
  (5.3.2). It puts a fixed resistance of `rsh · nrs` at the source and
  `rsh · nrd` at the drain, in ohms per device, between the terminals and
  an intrinsic device at internal nodes it solves for. A terminal has its
  resistance only when the sheet resistance and its squares are both
  positive: a negative value of either, or an unwritten `nrs` or `nrd`,
  leaves none at that terminal, with no diagnostic on a checked or an
  unchecked card. Neither the fingers, the width nor `m` divide it. The
  oracle prints `vth`, `vgsteff`, `vdsat`, `vdseff`, `gm`, `gds` and
  `gmbs` of the intrinsic device, and `@m[vds]`, `@m[vgs]` and
  `@m[vbs]` at its nodes, so `Dc::evaluate`, `Dc::drain_current` and
  `Dc::vth` solve the two nodes for the terminal biases, as for
  `rdsmod = 1`, and evaluate the intrinsic device there. On the intrinsic
  card with `rsh = 10` at `W = 10 µm`, `L = 1 µm`, `Vds = 0.5 V`,
  `Vgs = 1.5 V`: with `nrs = nrd = 1` the source node sits at
  `10 Ω · id = 14.2165 mV`, which lifts `vth` from `0.3 V` to
  `0.302145 V` through the body effect and lowers `vgsteff` from `1.2 V`
  to `1.183638 V`; `vdsat` follows from `1.111790 V` to `1.098404 V` and
  `id` from `1.508605412e-3 A` to `1.421649460e-3 A`. With `nrd = 1`
  alone `vdsat` does not move and `id` is `1.476727008e-3 A`; with
  `nrs = 1` alone it is `1.451151334e-3 A`. Four fingers print the digits
  of one, and `m = 3` three times the current at the same node voltages.
  A `pmos` card prints the digits of the `nmos` card at mirrored biases,
  and a 4.6 card those of the 4.5 card. The gf180mcu `nfet_03v3` card
  writes `rsh = 7` and the sky130 `nfet_01v8` card `rsh = 1`; both
  wrappers default the squares to zero and pass a given value to their
  MOSFET, so the pinned decks reach the resistance only when the call
  writes it (`pinned_gf180mcu_nfet_03v3_squares.sp`,
  `pinned_sky130_nfet_01v8_tt_squares.sp`).
- **The currents through the terminal resistances (ngspice-47,
  2026-12-17).** The channel current crosses the source-side resistance:
  the source node sits at `Rs · id` to thirteen digits. The substrate
  current adds at the operating drain: at `alpha0 = 1e-6`, `beta0 = 10`
  and `Vds = 3 V` the drain drop is `Rd (id + isub)` to fifteen, on the
  10 µm by 1 µm device and on the 1 µm by 0.15 µm one. In reverse
  operation the operating drain is the external source, and `isub`
  crosses that side instead. The same holds for the external resistances
  of an `rdsmod = 1` card, which lifts the refusal of impact ionisation
  there. With the substrate current in the drain-side resistance, the
  core meets the oracle within `2.1e-6` on every observable at the fixed
  contacts alone, at the default external resistances of about 100 Ω on
  the 1 µm by 0.15 µm device, with the diffusion resistances in series,
  in reverse operation, on the 10 µm by 1 µm device and with a gate- and
  body-dependent external resistance (`m24` to `m30`). With the channel
  current alone in the resistance, `isub` at the default external
  resistances is `4.107411e-5 A` against the oracle's `4.041919266e-5 A`,
  `1.6 %` high, while `id` still agrees to `1e-6`.
  The voltage drops use both currents per device. Multiplicity scales the
  reported currents and conductances at the same intrinsic biases.
  `diffusion_resistance_multiplicity.sp` holds this at `2e-4` with `m = 3`,
  for forward and reverse operation in both resistance modes. The
  `aborted/diffusion_multiplier_*.sp` decks record ngspice-47 rejecting
  `m = 0` and `m = -1`; a terminal-resistance solve requires finite positive
  `m`.
- **Junction current through a terminal resistance.** The current of each
  junction crosses the resistance of its terminal and is part of the solve
  of the two internal nodes ("The source and drain junction diodes"). The
  oracle's own numbers: on `m10` from `diffusion_resistance_temperature.sp`
  with `vb b 0 0.5` and `as=10p ad=10p`, the source junction carries
  `322.1959135420598 µA` at 125 °C and `@m10[id]` is `978.0667195038171 µA`
  against `986.1282967370481 µA` without the areas.
  `junction_terminal_resistance*.sp`, their controls, the
  `junction_symmetric_*.sp`, `junction_independent_loads.sp` and
  `junction_coupled_terminals.sp` decks hold channel observables at such
  points.
  - **The cells' junction geometry (2026-12-20).** The pinned RF core decks
    of `rf_nfet_01v8`, `rf_pfet_01v8` and `rf_nfet_g5v0d10v5` carry the
    junction areas and perimeters of their cells on every call: 21 decks,
    4,457 observables above the floors within `5.9e-5` at `1e-3`. The
    cells' areas turn the fixed zero-area diode that the omitted geometry
    selected into the card's ordinary diode, which conducts less at −40 °C
    and more at 125 °C ("The cells' junction geometry").
- **Gate-induced drain and source leakage (ngspice-47, 2026-12-28).**
  For the physical drain, with the voltages of the equivalent n-channel
  device,

  `Es = (Vds − Vgs,eff − egidl) / (3 toxe)`,
  `igidl = weffcj · nf · agidl · Es · exp(−bgidl / Es) · Vdb³ / (cgidl + Vdb³)`,

  and `igisl` is the same at the physical source with `Vsd`, `Vgd` and
  `Vsb` and the source coefficients. `@m[igidl]` and `@m[igisl]` multiply
  by `m` and are magnitudes on either polarity. Probes on the intrinsic
  card (`agidl = 1e-9`, at `(2, −1, −0.5) V`) match this to the eleventh
  digit: `6.326158304673e-12 A`. What the oracle does beside the
  expression:
  - `@m[id]`, `@m[gm]`, `@m[gds]` and `@m[gmbs]` do not include the
    leakage, and it prints no conductances for it. The terminal currents
    do: it flows from the drain or the source to the body.
  - It stays with its physical terminal in reverse operation.
  - The poly-gate depletion of `Vgs,eff` is taken at the gate bias to the
    other terminal of the pair: `Vgs` for the drain, `Vgd` for the source.
  - The denominator is `3 toxe`: `epsrox`, `epsrsub`, `toxm` and `toxp`
    do not move it.
  - The exponential stops at `exp(−100)`: every `bgidl` from `2.2e10` to
    `1e13` prints `6.608662102067e-50 A` at the probe above.
  - A non-positive `agidl`, `bgidl`, `cgidl`, `Es` or terminal-to-body
    voltage prints zero.
  - Temperature does not enter: the probe prints the same current at
    −40, 27 and 125 °C.
  - The 4.5 line ignores written `agisl`, `bgisl`, `cgisl` and `egisl`
    and uses the drain coefficients for the source. The 4.6 line reads
    the source coefficients, inheriting each omitted coefficient and its
    omitted length, width and product terms from the drain counterpart;
    an explicit zero overrides.

  The DC core solves the leakage with the terminal resistances (it crosses
  the resistance of its terminal) and with the substrate-resistance
  network (it lifts the intrinsic body across the parallel body
  resistance, with `isub`). Its derivatives are analytic, in
  `OperatingPoint::gidl` and `OperatingPoint::gisl`, in the voltages of
  the equivalent n-channel device relative to the physical source; a unit
  test holds them to central differences of the currents, the oracle
  giving none to compare. `gate_leakage.sp` and its copies, 180 instances
  at each of three temperatures, agree within `3.9e-5` (on a `gds`);
  the pinned leakage decks within `3.6e-7`. The pinned sky130 `tt` card of
  `nfet_01v8` writes `agidl = 0`, so the sky130 leakage deck holds
  `pfet_01v8`, `pfet_01v8_hvt` and the two `g5v0d10v5` devices.
  `leakage/gate_induced_leakage.sp` holds each geometry term, the
  poly-gate depletion and sub-nanoampere drops across `10 MΩ`: with
  `rsh=1e7 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0` and `nrd=1` at
  `(0.1, 0, −0.4) V`, `igidl = 0.387 nA` drops 3.87 mV and moves `gds` by
  13.6 %.

- **The diffusion and the external resistances together (ngspice-47,
  2026-12-17).** With `rdsmod = 1` the diffusion resistance is in series
  with the external resistance of its terminal and takes the place of
  the fixed contact. With `rsw = rdw = 0` and `rsh = 10` the node drop is
  `10 Ω · id` exactly, where `nrs = nrd = 0` give the 1 mΩ contact. With
  the default `rsw = rdw = 100` at `W = 10 µm` the source resistance is
  `20.0249 Ω`: the `10.0249 Ω` of the external resistance plus ten. With
  `rswmin = 50` and `rdwmin = 150` the two are `25.0249 Ω` and
  `35.0249 Ω`, and with `nrs = 2` and `nrd = 0.5` they are `30.0249 Ω`
  and `15.0249 Ω`. With `rdsmod = 0` the diffusion resistance adds to
  the internal `rdsw` resistance of the intrinsic device.
  `diffusion_resistance.sp` and its 125 °C and −40 °C copies hold all of
  this at `2e-4`; the largest relative error is `2.2e-6` (`gds` at
  125 °C), the level of the intrinsic current itself.
  `Instance::default` gives `nrs = nrd = 0`: the manual's one square
  would put a resistance on every instance that does not write them.
- **`Vdsat` with a series resistance (5.6.2).** For `a1 = 0` and
  `a2 = 1`, solve `A (V - Vb)(V - 2 Vb) + (v2 + Abulk Esat Leff)V
  - Esat Leff v2 = 0`, with `v2 = Vgsteff + 2 vt`, `Vb = v2 / Abulk`
  and `A = Abulk² Rds Weff Coxe vsat(T)`. The smaller root is evaluated
  in a form that tends to the intrinsic saturation voltage as `Rds`
  goes to zero. `dc_edge_cases.sp` checks it at `vsat = 8e4 m/s`.
- **The current with a series resistance (5.4.5).** `Ids = NF Ids0 / (1
  + Rds Ids0 / Vdseff)`, with `Ids0` per finger and the scaled `Rds`
  above. The implementation evaluates `Ids0 / Vdseff` as a conductance,
  which keeps the current zero and the drain conductance finite at
  `Vds = 0`.
- **The p-channel card (2026-12-16).** A `pmos` card with `vth0 = -0.3`
  at `Vgs = -1.5 V`, `Vds = -0.5 V` prints the same fifteen digits for
  `vth`, `vgsteff`, `vdsat`, `vdseff`, `id`, `gm`, `gds` and `gmbs` as
  the `nmos` card with `vth0 = 0.3` at `+1.5 V` and `+0.5 V`, and the
  same with the body at `+1.5 V` against `-1.5 V`. `vth` is a magnitude,
  `id` and `isub` are positive, and the conductances are those of the
  equivalent n-channel device. In reverse operation, with the drain
  above the source, the oracle reports the same magnitudes relative to
  the operating source as for an n-channel card in reverse; with the
  body at the external source it gives `gmbs = -1.04276e-4 S` at
  `Vds = 1 V`, `Vgs = -0.5 V` (`m6`). The impact-ionisation `isub` is
  positive in either direction and polarity. `p_channel_terms.sp` holds
  all of this at `2e-4` on 148 observables, and its `nmos` mirror, with
  every source negated, passes against the same values.
- **Poly-gate depletion.** The oracle reads `ngate` above `1e24` in m⁻³.
  The geometry coefficients `lngate`, `wngate` and `pngate` switch units
  above `1e23`. `poly_gate_depletion.sp` checks each at `0.9999e23` and
  `1.0001e23`, on either side of the cutoff.
  At gate doping above `1e18 cm⁻³` and positive `Vgvo = Vgs - Vfb - Φs`,
  (1.2.4) to (1.2.6) give an unlimited drop `U = a (Vgvo - U)²`, with
  `a = Coxe² / (2 q NGATE εsi)` in SI units. The signed capacitance in
  `charge_poly.sp` agrees with `q = 1.6021766208e-19 C` in this coefficient.
  The depletion width and Debye length use `1.60219e-19 C`. The oracle
  subtracts a smaller drop `D` from `Vgs - Vth` in (3.1.6a). At small
  depletion the measured ratio `D/U` approaches 0.95726. At large depletion
  `D` approaches 1.12 V.
  On the intrinsic card of `poly_gate_depletion.sp` with `k1 = 0`, the
  strong-inversion drop can be read as `Vgs - @m[vth] - @m[vgsteff]`.
  At `Vds = 1 V`, `Vgs` from 2.4 to 20 V and gate dopings of `5e18`,
  `1e19`, `1e20` and `1e21 cm⁻³`, the quantity
  `(U - D)(1.12 V - D) / D` measures 0.05000 V within 3 µV. Solving this
  quadratic for the smaller root gives the observed initial slope
  `1.12 / (1.12 + 0.05)` and the bandgap limit. The deck checks the effect
  on `gds` at the saturation transition, including 2.634873 µS at
  `Vds = Vgs = 1 V` and 54.18896 µS at `Vds = 2 V`, `Vgs = 2.4 V`,
  `Vbs = −1 V`.
- **The non-saturation coefficient (5.6.2).** Given the coefficient `λ`
  of (5.6.2e), `Vdsat` is the smaller root of `a V² - b V + c` with `a =
  Abulk (Abulk K + 1/λ - 1)`, `b = Vgsteff' (2/λ - 1) + Abulk Esat Leff
  + 3 Abulk Vgsteff' K`, `c = Vgsteff' Esat Leff + 2 Vgsteff'² K`, `K =
  Rds Weff Coxe vsat` and `Vgsteff' = Vgsteff + 2 vt`. The page prints
  `Abulk Weff VSAT Coxe Rds` for the first term of `a`; with that, `Vdsat`
  at `a2 = 1` misses the oracle by 0.2 % and the `λ = 1` form above by
  a factor of `Abulk` in `b` and `c`, so the oracle carries `Abulk` on
  every term of `a`. At `a1 = 0` the form meets the oracle: without a
  resistance at `a2` of `0.5`, `0.7`, `0.9`, `0.96`, `1` and `1.1`, and
  with `rdsw = 200` at `0.5`, `0.96`, `1` and `1.1`, to `1e-8` on
  `Vdsat`; `a2 = 0.96` lowers `Vdsat` from 0.501524 V to 0.483978 V on
  the 0.15 µm device of `nonsaturation_effect.sp`.
  At nonzero `a1` the oracle smooths the linear expression
  `r = a2 + a1 Vgsteff` of (5.6.2e). To measure the coefficient,
  `nonsaturation_gate.sp` sets `Abulk = 1`, `Rds = 0` and
  `Esat Leff = 0.6 V` on its first two cards. Solving the saturation
  equation above for `λ` gives `S (2U − S) / ((U − S)(Esat Leff + S))`,
  where `S` is the printed saturation voltage and `U = Vgsteff + 2 vt`.
  At `a2 = 0.5` and `Vgsteff = 0.499901 V`, the two cards give
  `λ = 0.9929294` for `a1 = +1/V` and `0.0070706` for `a1 = −1/V`.
  The points on either side of this knee give the same dimensionless
  smoothing constant `δ = 1e-4` in two quadratics.

  - For positive `a1`, `(λ − r)(λ − 1) = δ (λ − a2)`. The smaller root
    tends to one as overdrive increases.
  - For negative `a1`, `λ (λ − r) = δ (a2 − λ)`. The positive root tends
    to zero and remains positive beyond the zero of the linear expression.

  The deck also exercises the pair `a1 = 0.37848/V`, `a2 = 0.54362`
  from the five pinned sky130 20 V n-channel cards on a synthetic device
  with series resistance, CLM and impact ionisation. At 125 °C,
  `nonsaturation_gate_temperature.sp` varies channel length and width
  per finger to move the effective `a1` through zero. The decks compare
  nine operating-point quantities on 24 devices at 27 °C and eight at
  125 °C. The 27 °C deck also compares body conductance on four devices
  at 1.58 V gate bias. Both decks use a relative tolerance of `2e-4`.
  The saturation Early voltage (5.8.4) carries the same `λ` in its
  denominator, `2/λ - 1 + Rds vsat Coxe Weff Abulk`; the factor
  `1 - Vdsat/(2 Vbsat)` in its numerator takes no `λ`. With
  `pclm = 1.3` the form meets the oracle to `2e-4` on the current and the
  conductances at `a2` of `0.5`, `0.96` and `1.1`, with and without
  `rdsw = 200` (`a2_clm_limits.sp`); the `λ = 1` form missed `id` by 0.77 %
  at `a2 = 0.96`, and by 11 % at `a2 = 0.5`. The default selector
  `paramchk = 1` clamps positive `a2` to the interval [0.01, 1].
  Below 0.01 the check preserves `a1`. Above 1 it also sets `a1 = 0`.
  At exactly 1 a negative `a1` still moves the coefficient. The same
  check sets a negative `prwg` to zero at the geometry it reaches (the
  source/drain resistance above), and it reaches these `a2` limits at
  that geometry alone (the `a2` limits of a checked card, beside it). On the
  resistive card in `a2_clm_limits.sp`, `a2 = 1.1` and `0.005` produce saturation voltages
  of 0.501524 V and 0.004743932 V. Selectors 0 and 2 use the card values,
  giving 0.543296 V and 0.002369309 V at the same bias. The core refuses a
  zero `a2` at a non-positive `a1` by name and takes a negative `a2`, and
  one above 1, as the oracle takes it: the Early voltage takes either sign,
  and the core refuses the point where the operand of the channel-length
  modulation is not positive or the Early voltage infinite ("A negative
  `a2` and an `a2` above 2 on an unchecked card", below). On the 1 µm
  intrinsic device with unchecked `a2 = 2.1`, whose `Cclm` is large, the
  oracle prints a finite `Vdsat` but NaN current at `Vds = 3 V`,
  `Vgs = 1.5 V`.
- **The geometry scaling of a card.** The oracle accepts `l<p>`, `w<p>`
  and `p<p>` for most continuous parameters of the DC core and uses `p +
  lp/Leff + wp/Weff' + pp/(Leff Weff')` in place of `p`. No manual lists
  these names: the 4.5.0, 4.6.0 and 4.6.4 manuals and section 7.6.3.4 of
  the ngspice manual were searched for `lu0` on 2026-12-16 and none has
  it. `Leff` is (1.3.5) and `Weff'` is (1.3.6), of one finger, in
  micrometres when `binunit = 1`, and metres at 0 and 2. All three terms
  follow the selector. In `geometry_units.sp` the same coefficients add
  0.6 V to the threshold in metres and only 0.3 µV in micrometres.
  An omitted `dsub` takes the unscaled `drout` before its own coefficients
  are added. The same deck crosses the `u0` unit boundary in both directions.
  The sum of the base and geometry terms is multiplied by `1e-4` when it
  exceeds 1. On the intrinsic card: `lu0 = 0.02` raises the linear
  current of a 1 µm device by 47 %, and `wu0 = 1e-4` at `W = 1`, `10` and
  `100 µm` by `2.4e-3`, `2.4e-4` and `2.4e-5`, each the change `wu0/W` of
  `u0` predicts. With `lint = 0.1 µm` the term sees `Leff`: a 0.5 µm
  device with `lu0 = 0.02` reproduces the 0.3 µm one digit for digit.
  With `nf = 4` it sees the width of one finger: `wu0` acts ten times more
  strongly on four 2.5 µm fingers than on one 10 µm finger. The divisor
  is the unbiased `Weff'`: with `dwg = -1e-8` and `wu0 = 1e-2` the current
  ratio is 1.024031, the unbiased prediction against 1.02386 for the
  width at bias. A term of a parameter left at zero acts on the default,
  and the two add: `ldvt0w = 0.5` reproduces `dvt0w = 0.5`, and with
  `dvt0w = 0.1` it gives the `dvt0w = 0.6` threshold. The oracle refuses
  the names of the device geometry itself (`llint`, `lxl`, `lll`,
  `ltoxe`, `ltnom`), `rsh`, `voffl`, the `*min` resistances and the
  stress, junction and tunnelling parameters, and `llambda` changes
  nothing on a card that leaves `lambda` at or below zero (the
  velocity-overshoot note above has the card that writes it).
  `Params::scaled` applies the form before temperature mapping,
  and the threshold and current support checks see the effective values. This scaling is why the pinned
  `nfet_06v0` card disagreed: its `lu0 = 0.02` raises `u0` from 0.0525 to
  0.0713 m²/(V s) at `L = 1 µm`, and its `lpclm = 0.89` raises `pclm`
  from 0.01 to 0.88.
- **A negative `dvt0`, a zero `dvt1`, and the degenerate threshold cards
  (ngspice-47, 2026-12-21).** The oracle evaluates (2.4.3) and (2.4.7) as
  written at a negative `dvt0`, so that the short-channel effect raises
  the threshold: on the `sce` card of `threshold_terms.sp`, a 1 µm by
  0.15 µm device has `@m[vth] = 0.3362112350 V` at `dvt0 = -2.2` against
  `0.2637737990 V` at `+2.2`. Its parameter check warns on a checked card
  (`Warning: Dvt0 = -0.1 is negative.`) and an unchecked one prints the
  same operating point. With `dvt1` or `dvt1w` at exactly zero and `dvt0`
  or `dvt0w` active, the oracle does not divide by zero: the length
  factor of (2.4.5) takes an exponential floor. From `dvt1 = 0` up to
  `1e-15` it prints the same threshold, `-1.19334369780996e+14 V` at
  `dvt0 = 2.2`, and above `dvt1 = 1e-6` a shift that falls with the
  inverse square of `dvt1`: on a 10 µm by 0.15 µm device
  `-1.72381540554325e+10 V` at `1e-6`, `-1.72406409204986e+06 V` at
  `1e-4` and `-1.72072371093843e+02 V` at `1e-2`. The core's floor of
  `e^-34` is the same to `3.2e-10`. A `dsub` or `drout` below zero is
  fatal on a checked and an unchecked card alike, whether or not the
  card gives `drout` (`aborted/dsub_negative.sp`, `aborted/drout_negative.sp`).
- **DIBL at the length-factor floor (ngspice-47, 2026-12-26).** Write
  `x = dsub Leff / lt0`. The denominator of the length factor in
  (2.4.11) is `2 (cosh(x) − 1) + 2 exp(−34)` near zero. At zero
  the shift therefore vanishes at zero drain bias and can be enormous
  elsewhere. With `eta0 = 0.08` at `Vds = Vgs = 1.5 V` and `Vbs = 0`,
  ngspice prints `−3.50077045627180e13 V` for the threshold of the
  1 µm × 0.15 µm device in `threshold_dibl_floor.sp`. The decks check
  both polarities, reverse operation, a body bias, two fingers under
  stress, and cancellation of the card's `dsub` by `ldsub`.

  At zero drain bias, (5.4.4) and (5.6.3) give
  `gds = G Vdsat / (Vdsat + delta)` with `G` the conductance multiplying
  `Vdseff`. The drain derivative of the threshold drops out because
  `Vdseff = 0`. Differentiating the rationalized expression for
  `Vdseff` gives this result at zero and stays in the same operating
  frame at small nonzero drain biases. In `refused/threshold_degenerate.sp`,
  m3, m4 and m6 have
  identical thresholds at `Vgs = 1.5 V`, `Vbs = −0.5 V` and `Vds = 0`.
  The oracle prints `1.4022400391e-3 S` with `dsub = 0.56` and
  `1.4018818007e-3 S` with `dsub = 0` or `1e-15`. The difference of
  `2.56e-4` exceeds the deck tolerance. With `dsub = 2e-8` and the electrical
  oxide thickness derived from `toxp` (m7), the oracle gives
  `1.4022305275e-3 S` while the earlier finite difference gave
  `4.140408540e-6 S`. The DIBL shift can be steep even when the floor
  supplies less than half the denominator. Both current entry points
  return `Unsupported` if the magnitude of the DIBL threshold shift over
  `1e-8 V` reaches the thermal voltage. The intrinsic threshold still agrees
  at zero and at `0.05 V` (m7 and m9). The supported controls compare `id`
  and `gds` at `dsub = 0.01` and `0.001`, at zero drain bias and at
  `Vds = ±1 µV` for `dsub = 0.01`.

  In `near_zero_gds.sp` at 27 °C, m2 uses `dsub = 0.003` with
  `Vds = 110 µV`, `Vgs = 0.35 V` and `Vbs = −0.5 V`. The 10 µV
  difference gave `1.425565778e-4 S`, outside the `2e-4` tolerance.
  The chain rule gives `1.424180183e-4 S`, matching ngspice-47.
  The same card at 9.99 and 10.01 µV checks both sides of the former
  change in step size.
- **Oxide defaults (ngspice-47, 2026-12-26).** On both BSIM4 lines,
  `toxm` defaults to the written `toxe` or 3 nm before the oracle
  resolves the missing thickness. With only `toxp` given it uses
  `toxe = toxp + dtox`. With only `toxe` given it uses
  `toxp = toxe − dtox`. With both given it keeps them, and with neither
  given both stay at 3 nm even for `dtox = 4 nm`.

  Each odd instance in `threshold_oxide.sp` sits next to a control
  with all three thicknesses written. At 27 °C on m1, `toxp = 4 nm`
  alone gives `toxe = 4 nm`, `toxm = 3 nm` and `Vth = 0.3830505859 V`.
  On m17, the `base` card of `current_terms.sp` with `toxe` omitted and
  `toxp = toxm = 4 nm`, the threshold is `0.3000000000 V` and the
  current is `2.188741664 mA`. The earlier report of `3e11 V` for that
  case was incorrect. The three decks compare threshold, overdrive,
  saturation and effective drain voltages, current and all three
  conductances at −40, 27 and 125 °C. Reproduce both families with
  `CAPSAICIN_BSIM4_DECK=threshold_oxide,threshold_dibl_floor cargo test -p capsaicin --test bsim4_oracle`.
- **The terms the core refused until 2026-12-20 (ngspice-47).** `ud`,
  `ud1` and `prt` in the current and `dvt0w`, `dvt1w` and `dvt2w` in the
  threshold follow the same form. Each agrees with its explicit control
  within the deck's relative tolerance of `2e-4`. For example, rounding
  `dvt0w` to `6.33333333333` on the control changes the 27 °C threshold
  from `0.1334335863699027` to `0.1334335863700077 V` (m42 and m43).
  From `ud = 3e15` on the `mob` card of `source_velocity.sp`, `lud = 3e16`
  at `L = 1 µm`, `wud = 3e17` at `W = 10 µm` and `pud = 3e17` at
  `10 µm × 1 µm` each reproduce
  `ud = 3.3e16` at 27, 125 and −40 °C, and `lud = 1e16`, `wud = 1e17` and
  `pud = 2e17` together `ud = 4.3e16` at `10 µm × 1 µm` and `1.23e17` at
  `5 µm × 0.5 µm`. From `ud = 3e16` and `ud1 = 1e15`, `lud1 = 1e16`,
  `wud1 = 1e17` and `pud1 = 2e17` reproduce `ud1 = 4.1e16` at `10 µm ×
  1 µm` and `1.21e17` at `5 µm × 0.5 µm` at 125 and −40 °C; the sum is
  taken before the temperature mapping, so a term of `ud1` is inert at
  `tnom`. From `prt = 0` on the `resistance_prt` card, `lprt = 20`,
  `wprt = 200` and `pprt = 400` reproduce `prt = 80` at `10 µm × 1 µm`
  and `prt = 350` at `4 µm × 0.4 µm` on the internal resistance, and
  `lprt = 10`, `wprt = 100` and `pprt = 200` the `prt = 40` on the
  external resistances. The narrow-width short-channel terms act only on
  a short and narrow device: at `0.15 µm × 0.1 µm` and `Vbs = -1 V`,
  `dvt0w = 1` against `0` moves the threshold by 3.15e-2 V, where the
  same step at `5 µm × 0.15 µm` moves it by 6.6e-6 V. There `ldvt0w = 2`
  reproduces
  `dvt0w = 21`, `ldvt1w = 1e7` the `dvt1w = 1.053e8`, `ldvt2w = 0.05` the
  `dvt2w = 0.468`, `wdvt0w = 0.8` the `dvt0w = 6.3333` and `pdvt0w = 0.6`
  the `dvt0w = 41`, at zero and at reverse body bias.
  In `threshold_length_limits.sp`, the length term reduces `dvt1w` from
  `5.3e6` to 1. At `Vbs = −1 V` the oracle gives `Vth = 0.211635328 V`
  and `Id = 30.8691135 µA`. The narrow-width shift uses the swing factor's
  exponential floor as its argument approaches zero. The deck also probes
  effective `dvt1w = 0.01` and isolates the same floor in the longitudinal
  short-channel shift (`dvt1 = 1e-8`) and in DIBL (`dsub = 1e-8`).
  The oracle aborts for negative effective `dvt1w` or nonpositive effective
  `nsub` at both settings of `paramchk` (`aborted/dvt1w_scaled.sp`, `aborted/nsub_scaled.sp`
  and `aborted/nsub_scaled_zero.sp`). The threshold and current entry
  points apply these limits after geometry scaling. Each coefficient
  multiplies a rounded inverse length, width or area. At `binunit = 1`
  these factors are `1e-6/Leff`, `1e-6/Weff′` and `1e-12/(Leff Weff′)`
  with dimensions in metres. For `nsub = 6e16`, the oracle reports zero
  with `lnsub = -8.22e16` at `L = 1.37 µm` and aborts. With
  `lnsub = -7.8e15` at `L = 0.13 µm` it reports 8 and solves
  (`nsub_scaled_positive.sp`). With positive effective
  `nsub`, the `nsub` and `xt` probes agree with their controls within
  `3e-16` on threshold and current. The cards give `k1`, `k2` and `vth0`
  explicitly, so the oracle skips the derivation that uses `nsub` and `xt`.
  A term of `vbm` scales the body-bias limit, which has been held
  since `body_limit_vbm.sp` ("The body-bias limit with `vbm`"). No card
  of either PDK writes a nonzero
  term of the nine. `geometry_scaling_residual.sp` and its
  `_temperature` and `_cold` copies hold 63 instances each at 27, 125 and
  −40 °C on `vth`, `Vgsteff`, `Vdsat`, `Vdseff`, `id`, `gm`, `gds` and
  `gmbs`: 504 observables each, within `7.6e-8`, `1.3e-7` and `5.1e-7`
  at `2e-4`, the last a `gds` of the external resistances.
- **`vfb` given with `vth0`.** The card's `vfb` enters the charge
  thickness (3.1.3 to 3.1.5) as given, for either polarity: a `pmos`
  card with `vfb = -0.9` prints `id = 1.515902e-3 A`, the same as the
  `nmos` card with `vfb = -0.9`, while `vfb = 0.9`, `0` and `-0.3` on
  either card all print `1.486404e-3 A`, the current at the clamp of
  `vth0 - vfb - Φs` at zero (`m30` to `m32`).
- **Degenerate card values (2026-12-16, review of #177).** Each row below
  changes one parameter of the `base` card with `pclm = 0.5` and
  `paramchk = 0`, on a 10 µm × 1 µm device at (2, 1.5, 0) V and 27 °C.
  Each abort needs its own deck because it stops the operating point of
  the whole circuit. The committed abort decks are in
  `tests/bsim4_decks/aborted/`: each names the parameter in a `* refuse:`
  comment and carries the diagnostic the oracle printed in a `.abort`
  file (`aborted/update_abort.sh`).

  | Override | ngspice-47 | `Dc::evaluate`, `Dc::drain_current` |
  |---|---|---|
  | `xj = 0` | `Fatal: Xj = 0 is not positive.`; operating point aborted | `Unsupported` naming `xj` |
  | `toxp = 0` | `Fatal: Toxp = 0 is not positive.`; aborted | `Unsupported` naming `toxp` |
  | `xj = -1e-7` | `Fatal: Xj = -1e-07 is not positive.`; aborted | `Unsupported` naming `xj` |
  | `toxe = 0` | `Fatal: Toxe = 0 is not positive.`; aborted | `Unsupported` naming `toxe` |
  | `vsat = 0` | `Fatal: Vsat at current temperature = 0 is not positive.`; aborted | `Unsupported` naming `vsat` |
  | `u0 = 0` | `Fatal: u0 at current temperature = 0 is not positive.`; aborted | `Unsupported` naming `u0` |
  | `ndep = 0` | `Fatal: Ndep = 0 is not positive.`; aborted | `Unsupported` naming `ndep` |
  | `nsd = 0` | card accepted; `Error: The operating point could not be simulated successfully.` | `Unsupported` naming `nsd` |
  | `epsrox = 0` | card accepted; the operating point could not be simulated | `Unsupported` naming `epsrox` |
  | `xj = 1e-9` | `id = 2.143753e-3 A`, `gm = 3.518292e-3 S`, `gds = 1.924325e-6 S`, `gmbs = 3.628968e-4 S` | `id = 2.1437545e-3 A` from both entry points; finite conductances |

  `paramchk = 0` does not switch the oracle's parameter check off: seven
  rows are fatal there, after which it prints zeros for the device, and it
  accepts two whose operating point then fails to converge, printing
  `-nan`. Neither is a solved operating point. Before the check was added,
  the two current entry points returned `Ok(NaN)`, conductances included,
  for `xj = 0` and `toxp = 0`; `Unsupported` naming a saturation voltage
  without a positive root for `xj = -1e-7`, `toxe = 0`, `vsat = 0` and
  `u0 = 0`; and the doping errors and a non-finite threshold voltage for
  the last three. The positive control is `m8` of `current_terms.sp`,
  held at `2e-4` with the current and conductance floors of the other
  decks.

  The oracle checks the values after the geometry scaling and the
  temperature mapping, and so does the core. With `vsat = 1e5` and
  `at = 4e5` at 127 °C it prints `Fatal: Vsat at current temperature =
  -33266.7 is not positive.` (`vsat_at.sp`); with `lu0 = -0.08`, which
  scales `u0` to `-0.04` at `L = 1 µm`, `Fatal: u0 at current temperature
  = -0.04 is not positive.` (`u0_scaled.sp`); and with `toxp` omitted and
  `dtox = 5e-9`, `Fatal: Toxp = -1e-09 is not positive.`
  (`toxp_dtox.sp`), so the thickness checked is the effective one. Each is
  refused by name at both current entry points. `Dc::vth` refuses `toxe`,
  `epsrox`, `ndep` and `nsd` with the same message, since they enter the
  threshold; `xj`, `toxp`, `vsat` and `u0` do not, and it returns the
  control's threshold for them, as it does for the deferred current
  features.

  The pocket-implant factor `1 − up × exp(−Leff / lp)` reverses the sign
  of the low-field mobility at `up = 4`, `lp = 1 µm` and `Leff = 1 µm`.
  With `u0 = −0.04`, ngspice-47 solves at `id = 1.033076768 mA`. Both
  current entry points match it at the deck's `2e-4` relative tolerance
  (`current_terms.sp`, device `m9`). With `u0 = 0.04`, the oracle reports
  an effective mobility of `−0.0188607` and aborts. Both entry points
  return `Unsupported` naming `u0` (`aborted/u0_pocket.sp`).

  On the same base card with `epsrox = −1`, `u0 = 0.04` and `up = 0`,
  ngspice-47 solves at `id = −5.991137827e-4 A`. The DC core requires
  positive gate permittivity and returns `Unsupported` naming `epsrox`.
  With positive infinity passed through `Params::set` for any one of
  `xj`, `vsat`, `u0`, `ndep` or `nsd`, geometry scaling returns
  `Unsupported("a geometry-scaled parameter outside the finite range")`
  before the parameter-specific checks.

- **A negative `drout` (2026-12-19).** The oracle's parameter check is
  fatal on a `drout` that is negative after the geometry scaling, on a
  checked and an unchecked card alike, with `dsub` given or omitted, and
  on a card that omits `drout`, whose default of `0.56` its terms scale.
  With `drout = 0.56` and `ldrout = -0.1` on the `base` card at
  `paramchk = 0`, a 10 µm × 0.15 µm device at (2, 1.5, 0) V prints
  `Fatal: Drout = -0.106667 is negative.` and the operating point aborts,
  with `dsub = 0.56` written and at `paramchk = 1` alike, where the oracle
  also warns `Pscbe2 = 0 is not positive`; `drout = -0.5` prints
  `Fatal: Drout = -0.5 is negative.` `aborted/drout_scaled.sp` records
  the diagnostic. A `dsub` below zero is fatal in the same way, given
  (`aborted/dsub_negative.sp`) or taken from `drout` when `dsub` is
  omitted (`aborted/drout_negative.sp`, which prints both `Dsub` and
  `Drout`); `dsub` enters the threshold, so all three entry points refuse
  it. `Dc::evaluate` and `Dc::drain_current` refuse the card by
  `drout`, which enters the DIBL output conductance (5.7.9) and not the
  threshold, so `Dc::vth` returns the threshold there. The check is on the
  sign alone: zero passes it. With `dsub = 0.56` fixed, `drout = 0`
  reaches the exponential floor of the DIBL output-conductance length
  factor (5.7.9). On the 1 µm × 0.15 µm device of `threshold_limits.sp`
  at `Vds = Vgs = 1.5 V`, the oracle prints `gds = 8.2813712249e10 S`
  for `drout = 0` and `8.2244441852e10 S` for `drout = 1e-9`.
  The threshold stays at `0.291020403570 V` for both, as `dsub` is fixed.
  The deck holds both observables to the oracle at `2e-4` relative
  tolerance. With `dsub` omitted, `drout = 0`
  sets `dsub` to zero too. The core follows the oracle's threshold
  of `-4.67e13 V` and refuses current at the DIBL floor. On
  the same scaled card a 10 µm × 10 µm device, where `drout` is `0.55`,
  solves at `id = 3.5937772516e-4 A`.

### What the oracle settled for the stress effect (ngspice-47, 2026-12-16)

Chapter 13 of the manual, probed on the intrinsic card of
`stress_effect.sp` (`vth0 = 0.3`, `toxe = toxm = toxp = 4e-9`, `u0 = 0.04`,
`k1 = 0.275`, `k2 = 0`, `vsat = 1e5 m/s`, every other coefficient zero)
with the stress coefficients of the pinned sky130 `nfet_01v8` card:
`saref = sbref = 3e-6`, `kvth0 = 9.8e-9`, `wkvth0 = 2e-7`, `wlodvth = 1`,
`ku0 = -2.7e-8`, `kvsat = 0.2` and `wlodku0 = 1` unless varied below.

- **When it applies.** Only when the instance gives both `sa` and `sb`
  above zero, and `sd` above zero with several fingers. With `sa = 1 µm`
  alone, with `sb` alone, or with `nf = 2` and `sd = 0`, the operating
  point is that of the instance without stress, to the last digit, even at
  `sa = sb = 1 µm`.
- **The threshold shift (13.1.6).** `ΔVth0 = Kvth0 × (Inv − Invref) /
  sqrt(Kstress_vth0² + 1e-9)` with `Inv = 1/(SA + L/2) + 1/(SB + L/2)` and
  `Invref` the same at `SAref`, `SBref`, the drawn length `L` in metres. The
  root is the base of every shift of the threshold (below): divided by it,
  the shift is that of `Kvth0 (Inv − Invref) / Kstress_vth0` to
  `5e-10 / Kstress_vth0²` (1.25e-6 at 0.02), and a card with its `vth0`
  moved by it prints the oracle's operating point to `1e-12` from
  `Kstress_vth0` of 10 down through 0 to −9. At `W = 10 µm`,
  `L = 1 µm`, where `Kstress_vth0 = 1.02`, the oracle prints `vth` of
  0.300000000 at `sa = sb = 3 µm` (the reference distances), 0.307320261
  at 1 µm, 0.313725490 at 0.5 µm, 0.315254011 at `sa = 0.3 µm`,
  `sb = 0.6 µm`, 0.296339869 at 10 µm, and 0.293012478 at `sa = sb = 3 µm`
  on a card with `saref = sbref = 1.04e-6`.
- **Several fingers (13.1.8).** The effect is the mean over the fingers,
  the distance of finger `i` growing by `i (SD + L)`: `Inv` is the mean of
  `1/(S + L/2 + i (SD + L))` over `i` from 0 to `NF − 1`. At `W = 10 µm`
  the shift in units of `Kvth0/Kstress_vth0` is 0.380952, 0.317460 and
  −0.103896 µm⁻¹ for two fingers with `sd` of 1 µm and 2 µm at `sa = sb =
  1 µm`, and at `sa = sb = 3 µm` with `sd = 1 µm`, and 0.062338, −0.012698
  and −0.218364 µm⁻¹ for the same three cases with four fingers.
- **The stress factors (13.1.3, 13.1.5).** Both use the adjusted width of
  one finger, `Wf = W/NF + XW + max(WLOD, 0)`, in metres (the oracle uses zero for a
  negative `wlod`). The threshold factor
  includes `wkvth0 / Wf^wlodvth` and the mobility factor includes
  `wku0 / Wf^wlodku0`. An omitted exponent defaults to zero, leaving the
  coefficient undivided. A threshold factor at zero or below it is held,
  since the base of each shift is the root of its square and `1e-9`, even
  in the factor (`stress_effect_k2_eta0.sp`: 1e-4, 0, −1, 1 and −0.1; the
  0.95% seen at 1e-4 on 2026-12-16 came from dividing by the factor
  itself). A finger count below one or fractional, and `saref` or `sbref`
  at or below zero return `Unsupported`. In `stress_effect.sp`, `m22` and `m30` have the
  same card (`wlodvth = 0.5`, `wkvth0 = 2e-3`, `kvth0 = 9.8e-8`),
  length and bias. At 10 µm and 1 µm the width terms are 0.63246 and 2,
  and ngspice prints `vth` of 0.345738867 V and 0.324888889 V.
- **Length and product exponents**, held since the references increment of
  #120 (2026-12-21). Each stress factor is `1 + lk / (L + XL)^llod +
  wk / Wf^wlod + pk / ((L + XL)^llod Wf^wlod)`, with the drawn length and
  the adjusted width of one finger in metres, for the threshold factor
  (`llodvth`, `wlodvth`) and for the velocity factor (`llodku0`,
  `wlodku0`) alike. An exponent the card omits is zero, which leaves its
  coefficient undivided, and a zero or a negative one is carried as
  written; the parameter check says nothing of either. Measured by
  inverting the shift of the threshold on the intrinsic card at
  `Vds = 0`: `Kstress_vth0 − 1` is `lkvth0 / L^llodvth` at `llodvth` of
  0.5, 1, 2 and 3 and from 0.15 µm to 10 µm, within the resolution of the
  printed threshold (`2.5819888974e-4` against `2.5819888975e-4` at
  `llodvth = 0.5` and `L = 0.15 µm`), with `XL` in the reference
  (`lkvth0 / (L + XL)^llodvth` at `XL = 0.1 µm`), and undivided at
  `llodvth = 0`. The product term takes both exponents and the width of
  one finger: on two and four fingers of a 10 µm device at `wlodvth = 2`
  it is four and sixteen times the single-finger term, and `xw` and
  `wlod` enter it as in the width term, a negative `wlod` as zero. The
  references of the velocity factor were measured against a plain card
  whose `ku0` is divided by the term, which prints the same `vdsat` to the
  last digit at every length probed. Earlier, the implementation supported
  a nonzero length coefficient at exponent 1 alone and a product
  coefficient at both exponents 1.
  `stress_effect_references.sp` and its 125 °C and −40 °C copies hold it
  on 187 instances each, every card next to the control with its
  coefficients folded into exponent 1 (`lk / (L + XL)^(llod − 1)` and
  `pk / ((L + XL)^(llod − 1) Wf^(wlod − 1))`), which the oracle prints
  alike to `4.3e-15` on every observable: the length reference at 0.5, 2,
  3, 0 and −1 at five lengths, with `xl`, on two and four fingers, beside
  the width term, with `delvto`, `m = 3` and in reverse operation; the
  product term with each exponent away from 1 and both, on fingers, with
  `xw`, `wlod` and a negative `wlod`, beside the length term; the three
  terms together, with negative exponents too; the shifts of `k2` and
  `eta0` over the references; the velocity factor's length and product
  references, with `tku0`, on fingers, beside the width term and the
  threshold shift; p-channel cards at the mirrored biases; and a card
  whose `tnom` is 25 °C. Each deck has 2,992 values, of which 2,978, 2,992
  and 2,952 are above the floors; the largest relative error of the core
  is `8.7e-7`, a `gds` of 8.9e-14 S in reverse operation, at `2e-4`.
- **Temperature dependence of the stress factor.** With `ku0 = 1e-7`,
  `kvsat = 1`, `tku0 = 0.01` and `tnom = 27 °C`, the oracle matches a
  control card with `tku0 = 0` and `ku0` divided by
  `1 + tku0 (T/Tnom − 1)` (temperatures in kelvin). On the intrinsic
  card with `W = L = sa = sb = 1 µm`, `kvth0 = 0`, `Vgs = 1.5 V`
  and `Vds = 1 V`, both cards give `vdsat = 0.970865194 V` at 77 °C
  and `1.012940990 V` at 127 °C. Held since the `tku0` increment of #120
  (2026-12-19): the law is the same at −40, 0, 60 and 127 °C, on a card
  whose `tnom` is 25 °C, with a negative and a large coefficient, and on
  a p-channel card; the card with `tku0` and its control agree to `6e-12`
  or better on every observable (`stress_effect_tku0*.sp`). A
  coefficient that makes the factor negative is carried with its sign
  (`tku0 = -3.5` at 127 °C on `stress_effect_tku0_temperature.sp`);
  where the velocity factor then turns negative the oracle prints `nan`
  and the core refuses the card. A zero factor is refused. At `tnom`
  the coefficient is inert.
- **The shifts of `k2` and `eta0` (`stk2`, `steta0`), held since the
  `k2`/`eta0` increment of #120 (2026-12-19).** Each is its coefficient
  times `Inv − Invref` over the base of the threshold shift raised to
  `lodk2` and to `lodeta0`; an omitted exponent is 1, a written 0 leaves
  the shift undivided and draws `LODK2 = 0 is not positive` from the
  parameter check, and a negative exponent is carried (`lodk2 = -1` with
  `lodeta0 = -2`). The
  exponent is on the root: with `lkvth0 = 1e-7` on the card
  (`Kstress_vth0 = 1.12`) the shift is the undivided one over `1.12` to
  the exponent. The shifted `k2` is the card's `k2` everywhere: in the
  threshold term, scaled by `toxe/toxm`, in the body-bias limit of a
  negative `k2` and in the bulk charge factor (5.1.2). The shifted `eta0`
  is the card's in the DIBL term (2.4.11): `etab` is not shifted, and the
  smooth floor of the coefficient sees the shifted sum. Both are off
  without `sa` and `sb`, and on fingers without `sd`. On the intrinsic
  card at `W = 10 µm`, `L = 1 µm`, `sa = sb = 1 µm` and `Vbs = −1 V`,
  `stk2 = 1e-9` raises `vth` by 7.465201493e-4 V, twice that at `stk2 = 2e-9`,
  half of it on two fingers with `sd = 1 µm`, by 7.614505527e-4 V with
  `lodk2 = 0`, 7.539483937e-4 V at 0.5, 7.318824990e-4 V at 2 and
  6.246546633e-4 V at 10; nothing moves at `Vbs = 0 V`, to `2e-16 V` on
  `stress_effect_k2_eta0.sp`, and `Vbs = +0.1 V` lowers `vth` by
  7.458e-5 V. With `steta0 = 1e-9`, `eta0 = 0.08` and the default `dsub`,
  the 0.15 µm device at `Vds = 1 V` loses 6.070182141e-3 V of threshold,
  a twentieth of it at `Vds = 0.05 V`. A card that carries the shifts prints
  the same operating point as the card without them and with `vth0`, `k2`
  and `eta0` moved by the law, to `3e-15` or better on every observable
  (`stress_effect_k2_eta0.sp`, `stress_effect_k2_eta0_temperature.sp` and
  `stress_effect_k2_eta0_cold.sp`: 126 instances each at 27, 125 and
  −40 °C, 1008 observables each, largest error of the core `1.7e-7`, a
  `gmbs` of −2.4 µS where the body limit of a negative `k2` acts): with
  `etab` given and inside the smooth floor of the DIBL coefficient, at
  another `toxm`, on a `k2` the shift makes negative, at `Vbs = −5 V`,
  with the length and the product term of the stress factor, with `xw`,
  `wlod` and `wlodvth = 0.5`, at 0.15 µm and 10 µm, on two and four
  fingers, in reverse operation, with `delvto`, with `m = 3`, on a
  p-channel card at the mirrored biases and on a card whose `tnom` is
  25 °C. Those decks write `vfb`: an omitted one follows the `vth0` of the
  card before the stress shift, so a control with its `vth0` moved would
  otherwise take another flat-band voltage, and its current would differ
  by up to `1.6e-3`. Active `stk2` or `steta0` is held at any
  `vbm`, including when the shift leaves `k2` non-negative ("The
  body-bias limit with `vbm`" below). In `stress_k2_vbm.sp`,
  `stk2 = 2e-8` moves the
  card's `k2 = -0.01` to about +0.00494. At `Vbs = -35 V`, ngspice-47
  prints `vth = 1.7328265250 V` with `vbm = -3` and `1.8766921779 V`
  with `vbm = -40`. Starting at `k2 = 0` gives `2.0327568623 V` and
  `2.2266125076 V`, respectively. The deck, a refusal probe under
  `refused/` until the limit was held, compares all six instances at
  `2e-4`, with the reference distances, where the shift of `k2` is
  zero, and a card with `steta0` alone among them; its 125 °C and
  −40 °C copies repeat them.
  The saturation velocity keeps its own factor: `Kstress_u0` enters the
  velocity factor as the factor itself, not through that root. It enters
  it as `Kstress_u0 − 1e-9 (Kstress_u0 − 1)`: measured by bisecting the
  `ku0` of a plain card until its `vdsat` is that of a card with a width
  term, at `Kstress_u0` of 0.02, 0.2, 1.02, 1.2 and 3. The core uses the
  factor as printed; the difference is below `1e-9` of the velocity factor
  and is not followed.
- **The mobility (13.1.4) is not applied.** The linear current at
  `Vds = 0.02 V` is the same to `1e-6` for `ku0` from `-2.7e-8` to `2e-7`,
  at every `sa`, `sb` and temperature probed. The current follows the
  threshold shift alone: with `kvsat = 0` the stressed device is the card
  at the shifted `vth0`, mobility included.
- **The saturation velocity (13.1.5).** `vsat` takes the factor
  `(1 + Kvsat ρ)/(1 + Kvsat ρref)` with `ρ = Ku0 · Inv / Kstress_u0` and the
  same `Inv` as the shift; `Kstress_u0` has the form of `Kstress_vth0`
  above. The factor multiplies the velocity after its temperature
  mapping. With `ku0 = 1e-7` and `kvsat = 1` it is 1.072072 at `sa = sb =
  1 µm`, 1.135135 at 0.5 µm and 0.963964 at 10 µm; `kvsat` of 0.2, 0.5
  and −0.5 give 1.015066, 1.037037 and 0.960784 at 1 µm, and the same
  1.072072 is measured at 127 °C, where `at = 3.3e4` leaves `vsat(T)` of
  89005 m/s. The oracle limits `kvsat` to the interval [−1, 1]: 1.05, 1.1, 1.5, 2, 3 and 10
  all give the value at 1, and −2 gives the value at −1 (`stress_effect.sp`,
  `m31` and `m32`: `vdsat = 0.909293233 V`, `id = 1.757546865 mA` on both).
- **The flat-band voltage.** A card that omits `vfb` derives it from the
  `vth0` of the card, before the stress shift. With the shift added to it
  first, the current misses by `5.9e-4` at `Vgs = 1.5 V` and `1.1e-3` at
  `Vgs = 0.6 V` (`sa = sb = 0.5 µm`, `ku0 = 0`, `Vds = 0.02 V`); with
  `vfb = vth0 − Φs − k1 √Φs` written on the card, every bias agrees to
  `8.5e-7`.
- **A p-channel card** takes the shift on its own `vth0`: `vth0 = -0.3`
  with `sa = sb = 1 µm` prints `vth = 0.292679739` against 0.300000000
  without stress, the same 7.3203 mV the n-channel card gains.

### The pinned gf180mcu `nfet_06v0` card (ngspice-47, 2026-12-16)

The card is the first pinned card held to the oracle. It is read as the
corpus's decks read it, with `CAPSAICIN_PDK_GF180MCU` the
`models/ngspice` directory of the pinned commit, and resolved by
`capsaicin-modelcard`, which selects the corner section and the bin and
evaluates the corner parameters. The wrapper `nfet_06v0` passes `w`, `l`,
`nf` and `m` through and sets `nrd = nrs = 0`; its MOSFET is the oracle's
`m.x1.m0`:

```spice
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x1 d1 g1 0 b1 nfet_06v0 w=10u l=1u
vd1 d1 0 0.1
vg1 g1 0 3.3
vb1 b1 0 0
.op
```

The bulk needs its source even at zero bias: with the node floating, the
impact-ionisation current of `alpha0 = -1.88e-7`, `alpha1 = 19` forward
biases the body by 0.65 V and `@m[vth]` falls from 0.70635 V to 0.32442 V
at 6.6 V.

Ten decks share their first 24 instances at 27 °C, covering subthreshold,
moderate inversion, linear and saturation bias, reverse body bias, both
bins (0.65 µm against 0.7 µm and above), a 10 µm length, widths of 1 and
100 µm, `nf` of 2 and 4, and `m = 3`. `pinned_gf180mcu_nfet_06v0.sp` and
its `_ss`, `_ff`, `_sf` and `_fs` copies hold `vth`, `vgsteff`, `vdsat`,
`vdseff` and `isub` at `1e-4`; `pinned_gf180mcu_nfet_06v0_current.sp` and
its `_ss`, `_ff`, `_sf` and `_fs` copies hold `id`, `gm`, `gds` and `gmbs`
at `1e-3` with floors of `1e-12 A` for current and `1e-14 S` for
conductance. At the `ff`, `sf` and `fs` corners the internal quantities
agree within `6.4e-7` and the current and conductances within `8.9e-6`
(2026-12-18). The typical current deck adds `x25`, which
uses the wrapper defaults (10 µm × 0.7 µm) and gives 13.3914 nA in ngspice
at `Vds = 0.1 V`, `Vgs = 0.5 V` and `Vbs = 0`. To regenerate and compare:

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
(cd capsaicin/tests/bsim4_decks && ./update_expected.sh)
cargo test -p capsaicin --test bsim4_oracle
```

Without `CAPSAICIN_PDK_GF180MCU` the test skips all twelve `nfet_06v0`
decks, including the hot and cold current decks. The synthetic geometry
and source-velocity decks run in either environment.
CI does not skip them: the Corpus workflow (`.github/workflows/corpus.yml`)
materializes and verifies the gf180mcu source at the commit
`corpus/manifest.toml` pins, resolves the variable to its `models/ngspice`
directory with `capsaicin-corpus env`, and runs the harness with
`CAPSAICIN_BSIM4_REQUIRE_PDK=1`, which fails the test on a deck that would
skip: a wiring regression cannot pass on the decks that need no PDK.
`capsaicin/tests/ci_workflow.rs` holds the workflow to that step and to the
path filters that route a change to the BSIM4 implementation, the decks, the
model-card reader or the netlist scanner that reads the decks' numbers to
it. A local run can be held to the same:

```sh
CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test -p capsaicin --test bsim4_oracle
```

At the `typical` corner, on a 10 µm × 1 µm device at `Vbs = 0`, the
oracle prints the values below, with the relative error of the DC core in
brackets. Before the geometry scaling, `Vdsat` at the first point was 17 %
high and the linear current 17 % low.

| `Vds` | `Vgs` | `vth` | `vgsteff` | `vdsat` | `vdseff` | `id` |
|---|---|---|---|---|---|---|
| 0.1 V | 3.3 V | 7.252159667e-01 (`-7.7e-8`) | 2.557338809 (`1.0e-8`) | 1.283439169 (`8.8e-8`) | 9.916267296e-02 (`8e-9`) | 2.302635783e-04 (`7.6e-7`) |
| 3.3 V | 3.3 V | 7.252157293e-01 | 2.557339047 | 1.283439245 | 1.277125823 | 1.778746124e-03 (`8.9e-7`) |
| 6.6 V | 6.6 V | 7.252154844e-01 | 5.808672573 | 2.588309740 | 2.581884131 | 5.303225500e-03 (`8.4e-7`) |

Across the 120 shared operating points (24 instances at each of five
corners, 27 °C), the largest relative errors above the comparison floors
are `1.94e-7` for `id`, `2.91e-7` for `gm`, `2.61e-7` for `gds` and
`8.88e-6` for `gmbs`. Of the five internal quantities, `isub` has the
largest relative error at `6.39e-7`.

Two further decks repeat the 25 instances of the typical current deck at
other temperatures: `pinned_gf180mcu_nfet_06v0_current_cold.sp` at −40 °C
and `pinned_gf180mcu_nfet_06v0_current_hot.sp` at 125 °C, 65 °C below and
100 °C above the `tnom` of 25 °C of the card. Each passes at `1e-3` with no
change to the DC core. The largest relative errors above the floors are
`1.5e-5` for `id`, `1.3e-5` for `gm`, `1.4e-5` for `gds` and `1.4e-5` for
`gmbs` at −40 °C, and `3.5e-6`, `1.8e-6`, `4.5e-6` and `7.1e-6` at 125 °C.

The card enables the source-end velocity limit with `vtl = 200000 m/s`.
At the 0.65 µm point (`typical`, `Vds = Vgs = 3.3 V`), changing only
`vtl` to zero in the oracle raises `id` from 2.452923 to 2.456378 mA.
Both runs give `isub = 8.223650 nA`. Impact ionisation uses the
channel current before this limit.

For the unlimited current `I` of one finger, form the limiting current
`J = Weff Coxeff Vgsteff · vtl · (1 − r)/(1 + r)` using the width at bias
and `r = 1/(xn + max(lc, 0)/Leff)` (5.9.4–5.9.6). The oracle defaults
`lc` to 5 nm. The two thermal velocities in `source_velocity.sp` give
`I / (1 + (I/J)⁶)^(1/6)` for positive `J`. An explicit positive base
`vtl` enables the model. Negative `J` leaves the current unlimited.
At `W = 10 µm`, `L = 1 µm`, `Vds = 2 V`, `Vgs = 1.5 V`, and `Vbs = 0`,
the `slow` card gives 49.2846 nA with `lvtl = -19999` and 1.356801 mA with
`lvtl = -20001`. With `lvtl = -20000` the ngspice operating point fails
and both current entry points return `Unsupported`. With `xn = 0.01`,
the backscattering factor is negative, so the current is unlimited with
the base `vtl` and limited with `lvtl = -20001`.

The small-signal conductances of the limit hold
`Weff Coxeff` fixed in `J` and take the body derivative of `Vgsteff`
with respect to effective body bias. The `wide` card exercises all three
conductances with two fingers at reverse body bias.

The model differentiates the limited current `Iout` relative to the
operating source. The partial derivatives are `(Iout/I)^7` for the unlimited
current and `(Iout/J)^7` for the current limit. This retains
the drain dependence of `Vgsteff` and resolves slopes on the current
plateau. With active SCBE, `impact_ionisation_scbe.sp` checks ngspice-47's
`gds` of `3.766644982e-12 S` at `vtl = 4e4` and `3.010959537e-14 S`
at `vtl = 2e4`, both at `2e-4` relative, alongside controls with SCBE
disabled. Swapping drain and source on the NMOS devices and their mirrored
PMOS counterparts gives the same oracle slopes. In reverse operation the
external drain conductance is this slope minus the sum of the signed
external `gm` and `gmb`.

In `near_zero_gds.sp` at 27 °C the 10 µm × 1 µm device with
`vtl = 0.01 m/s`, `Vgs = 1.5 V` and `Vbs = 0` reaches the current
plateau at `Vds = 4.99 µV`. The former 10 pV one-sided difference lost
4.3% of the slope to roundoff. The derivative gives `2.647079056e-13 S`
against `2.647078926e-13 S` from ngspice-47. The deck checks both
orientations, a 1 nV bias and a second velocity at 10.01 µV. All seven
devices compare current and all three conductances at `2e-4` relative.

### The pinned gf180mcu `pfet_06v0` card (ngspice-47, 2026-12-17)

Held since the 4.6-defaults increment, at the five corners and 25 °C.
The card is the only one of either PDK that writes
`pdits` (`0.01`, with `pditsd = pditsl = 0`, so `Vadits = 200 V` at
`fprout = 0`), and it writes `prt = 454`, `vtl = 2e5`,
`prwb = 0.569552`, `ngate = 3.6e19` and `version = 4.6`; it omits
`ud`. What separated it from the DC core until that increment was a default, not an equation:

- The oracle gives an omitted `ud` the default of the code path it
  runs: `1e14` on a 4.5 card, the BSIM4.5.0 value `Params` carries, and
  `0` on a 4.6 card. Found by rebuilding the card's parameters on the
  `plain` card of `dits_output_conductance.sp`: with every parameter
  written, a 4.5 and a 4.6 card print the same values; dropping `ud`
  alone splits them (`id` by `6e-3` in subthreshold). An explicit `vfb`
  changes nothing.
- With the `prt` refusal lifted in a probe and the 25 instances of
  `pinned_gf180mcu_nfet_06v0_current.sp` negated onto the p-channel card
  at 25 °C, the card's `tnom`, the oracle meets the DC core to `1e-5` or
  better wherever the two share `ud`. Run as a 4.5 card (`ud = 1e14`):
  at `Vds = -3.3 V`, `Vgs = -3.3 V`, `Vbs = 0 V` it prints
  `vdsat = 1.687642751e+00 V` and `id = 5.024520644e-04 A` against
  `1.687642830e+00 V` and `5.024524949e-04 A` (`4.7e-8` and `8.8e-7`).
  Run as the 4.6 card it declares with `ud = 1e14` written on it:
  `vdsat = 1.687642744e+00 V` and `id = 5.024520818e-04 A` (`5.1e-8` and
  `8.2e-7`), `id = 8.090949836e-04 A` at `L = 0.65 um` against
  `8.090956791e-04 A` (`8.6e-7`), and `id = 8.878133772e-11 A` in
  subthreshold at `Vds = -0.1 V`, `Vgs = -0.5 V` against
  `8.877985336e-11 A` (`1.7e-5`).
- As the card stands, with `ud` omitted, the oracle's 4.6.5 result
  differs from its own 4.5 result: at the same points
  `vdsat = 1.687518619e+00 V` and `id = 5.027644692e-04 A` (`-7.4e-5`
  and `+6.2e-4`; `gmbs` by `1.15e-3`), `id = 8.095280761e-04 A`
  (`+5.3e-4`) and `id = 8.923079461e-11 A` (`+5.1e-3`). The difference
  falls with reverse body bias (`3e-5` at `Vbs = -3.3 V`). On the 4.6
  card, setting `vtl`, `xn`, `prwb`, `pdits`, `keta` or `prt` to 0
  leaves `vdsat` at that value to all digits, and `ngate`, `ags`, `b0`
  and `prwg` move it elsewhere; `prt` is inert at `tnom` (`prt = 0`
  prints the same 200 values).
- Two further differences between the code paths, neither reached by a
  pinned card: with `ud = 1e14` written on both, the 4.6.5 `gmbs`
  differs from the 4.5.0 one by `7e-3` on the synthetic card (`id` to
  `6e-8`); and at `epsrox = 7` the 4.6.5 current differs from the 4.5.0
  one by `4e-6`, with `vth`, `Vgsteff`, `Vdsat` and `Vdseff` equal to
  all digits, which fits the `litl` fix of 4.6.3 (open point 7). At
  `epsrox = 3.9` and with every parameter written, a 39-instance deck
  prints the same 351 values as a 4.5 and as a 4.6 card.

The harness reads the card's `version` and gives the card its release;
the DC core takes the 4.6 default of an omitted `ud` and accepts the
card's `prt = 454` at `tnom`. `pinned_gf180mcu_pfet_06v0.sp` holds the
25 instances of `pinned_gf180mcu_nfet_06v0_current.sp` with the drain,
gate and body sources negated, at the `typical` corner and 25 °C, the
card's `tnom`: `vth`, `vgsteff`, `vdsat`, `vdseff`, `isub`, `id`, `gm`,
`gds` and `gmbs`, 225 observables at `1e-3` with the floors of
`docs/models.md`. The largest relative errors are `1.7e-5` for
`vgsteff`, `1.6e-5` for `id`, `1.6e-5` for `gds`, `1.5e-5` for `gmbs`,
`1.4e-5` for `gm`, `8.1e-7` for `isub`, `5.3e-7` for `vdseff`, `4.1e-7`
for `vdsat` and `4.0e-8` for `vth`; at `Vds = -0.1 V`, `Vgs = -0.5 V`,
`Vbs = 0 V` the oracle prints `id = 8.923079461e-11 A`. The `_ss`,
`_ff`, `_sf` and `_fs` copies hold the same instances at the other
corners, within `2.3e-5`, `1.1e-5`, `1.3e-5` and `2.1e-5`. These are the
errors of the increment that added the decks, when every instance and
corner carried one common factor of about `1.5e-5` on the currents, the
conductances and `vgsteff`. Re-measured on 2026-12-29, the decks at the
five corners have `vgsteff`, `id` and the conductances within `7.7e-7`,
`isub` within `5.4e-6` and `vth` within `7e-16`. To print the error of every
observable:
`CAPSAICIN_BSIM4_REPORT=1 cargo test -p capsaicin --test bsim4_oracle --
--nocapture`.

**The 4.6 defaults.** `showmod` on bare cards at `version = 4.5`, `4.6`,
`4.62` and `4.65` (a `pmos` card too at 4.6) lists what each code path
holds after loading. Of the 742 parameters the two lines share, the
values that differ are `ud` (`1e14` at 4.5, `0` on the 4.6 line) and
`vfb` (`0` at 4.5, `-1` on the 4.6 line, the fix of the 4.6.0 release
notes); 4.6, 4.62 and 4.65 print the same values, and `ngcon` is printed
at 4.5 only. The `ud` default accounts for the difference on this card.
The `vfb` default matters when the card omits `vth0`.
`version_defaults.sp` holds both polarities of each line at `2e-4`.
Appendix A of the 4.6 manuals was not re-read for this: the oracle's
own listing is the measurement.

**Where the two code paths still differ.** The 46 synthetic decks of
`bsim4_decks/` were each rerun with `version = 4.6`: 38 print the
committed 4.5.0 digits. The others differ by the `ud` default on the two
cards that omit it (`p_channel_defaults.sp`, `1.3e-4` on `gmbs`;
`geometry_units.sp`, `6e-5` on `id`), by `1.6e-8` (`mobility_terms.sp`)
and `4.4e-7` (`mobility_ud_low_overdrive.sp`) on `id`, far below the
tolerance, and by the three effects measured below.

- `epsrox` other than 3.9, the `litl` fix of 4.6.3: `gds` by
  `1.5e-2` to `3.1e-2` on `output_conductance.sp` (`lowk3`, `lowk5`,
  `highk5`) and `4.8e-2` on `source_velocity.sp` (`m5`, the `wide`
  card). Held since "The CLM and SCBE length on the 4.6 line", below:
  the 4.6 path carries the card's dielectric in the length. No pinned
  card has another `epsrox`.
- A nonzero `ud` changes the small-signal response. On the `mob` card of
  `source_velocity.sp` (m8, `ud = 3e15`, `Vbs = -1 V`), the two versions
  differ by `5.3e-3` on `gmbs` even though `id` agrees to `6e-8`.
- The apparent stress difference on m17 and m21 of `stress_effect.sp`
  comes from the omitted `ud`. At the same zero value the versions agree.

**Mobility and stress on the 4.6 line (ngspice-47, 2026-12-26).**
For `mobmod` 0, 1 and 2 the oracle adds this term to the mobility
degradation after forming the vertical-field terms of the selected model.

```text
Dud = ud(T) [Vth Toxe / (Vgsteff + 2 sqrt(Vth² + 0.0001 V²))]²
```

Both occurrences of `Vth` follow bias in the small-signal calculation.
The smoothing acts only in this denominator. The field for `ua`, `ub`
and `uc` keeps its previous definition. On the 4.5 line the numerator
stays at the operating-point threshold, the denominator uses twice the
signed threshold, and `mobmod = 2` ignores `ud` altogether.

The saturation voltage gives an independent measurement. On the
resistance-free cards with `a2 = 1` and no other degradation, (5.6.2)
gives `1/Vdsat = Abulk/(Vgsteff + 2 Vt) + ueff/(2 vsat Leff)`.
Subtract the reciprocal on a control at `ud = 0` and the first term
cancels. On m17 and m18 of `mobility_ud_46.sp` at 27 °C, `Vdsat`
rises from `0.953383940` to `0.963149104 V` with `ud = 1e17`, giving
`Dud = u0/ueff − 1 = 0.044427993`. At matched overdrive and opposite
thresholds of ±0.3 V, m19 and m22 both give `0.0710948065 V`. The 5 mV
threshold on m21 probes the smoothing region. Instances m18 to m41
repeat these checks for all three models and include a body bias,
geometry terms, resistance and a temperature coefficient.

The first eight instances isolate the stress observation. At
`Vds = 0.02 V`, `Vgs = 0.18 V`, `Vbs = 0`, `sa = sb = 1 µm`, the
stressed 4.5 card with omitted `ud` (m5) gives `id = 2.76809798e-8 A`
and `gmbs = 1.33495583e-7 S`. With `ud = 0` (m6) it prints every
digit of the 4.62 card with omitted `ud` (m7), including
`id = 2.76919676e-8 A` and `gmbs = 1.33559359e-7 S`. Writing `1e14`
on 4.6 (m8) brings the current back within `4.2e-7` of m5 while
`gmbs` follows the 4.6 slope. The existing stress equations apply to
both lines. Instances m9 to m14 cover both polarities, multiple fingers,
reverse operation and shifts of `k2` and `eta0`. The sky130 `pfet_20v0`
card carries stress coefficients but its wrapper supplies no distances.

Instance m15 repeats the `mob` probe. On m16, the geometry terms of
`geometry_ud1_46.sp` give `ud1 = 4e16`. At 125 °C, `gmbs` agrees with
the oracle's `2.081959253e-5 S` where the 4.5 form gave
`2.001888612e-5 S`. Instances m42 and m43 cover an external resistance
with poly-gate depletion and a p-channel device. The remaining
instances cover the high-k model and exponent limits below.

**The CLM and SCBE length on the 4.6 line (ngspice-47, 2026-12-24).** The
4.5.0 code forms `litl = sqrt(3 TOXE XJ)`, the Si/SiO₂ permittivity ratio
`11.7 / 3.9` under the radical, for the CLM coefficient (5.7.5), the SCBE
exponent (5.7.14) and the velocity overshoot (5.9.3) alike. The release
note of 4.6.3 names the change, "the addition of a missing term
(3.9/epsrox)": `litl = sqrt(3 (3.9 / epsrox) TOXE XJ)` on the 4.6 line,
which at `epsrox = 3.9` is the 4.5 length. Measured as the note has it,
as a depth: on the `highk` and `lowk` cards of `output_conductance.sp`
(`a0 = b0 = 0`, `pdiblc1 = pdiblc2 = 0`, `xj = 1.5e-7`, `pclm = 0.5`,
10 µm by 1 µm at (3, 1.5, 0) V), where the junction depth enters the
current through this length alone, the oracle prints a 4.6 card at
`epsrox` as the 4.5 card whose `xj` is its own times `3.9 / epsrox`, to
all fifteen digits: at 2.5 (`xj = 2.34e-7` on the twin) `id =
1.609194008809502e-3 A` and `gds = 1.563060712427353e-6 S` on both, at
5.2 (`xj = 1.125e-7`) `id = 3.233779490132042e-3 A` and `gds =
3.060533566040872e-6 S`, and alike at 27, 125 and −40 °C. At 3.9 the two
lines print the same eight values. Against the 4.5 card at the same
dielectric the 4.6 `gds` moves by `+1.48e-2` at 2.5 and `−1.12e-2` at
5.2 at 27 °C, by `+8.7e-3` and `−6.6e-3` at 125 °C and by `+2.3e-2` and
`−1.7e-2` at −40 °C, and by `+3.8e-2` at 1 and `−8.5e-2` at 20, while
`vth`, `vgsteff`, `vdsat` and `vdseff` keep their digits: the conductance
rises below 3.9, where the length grows and `Cclm` falls, and falls
above it. Where the length enters an exponential the lines separate
further: with the SCBE term active (`pscbe1 = 6.6469e8`, `pscbe2 = 1e-3`)
the 4.6 `gds` is `63 %` below the 4.5 one at 2.5, and behind the internal
resistance (`rdsw = 200`, `prwg = 0.5`) it is `12 %` above it.
`clm_length_46.sp` and its `_temperature` and `_cold` copies hold the
length at `2e-4` on 48 instances each, 384 values each, all above the
floors, within `1.1e-7`, `3.6e-8` and `7.9e-8` (each a `gds`: in reverse
operation at 27 °C and near threshold at −40 °C): the control at 3.9 on
both lines; `epsrox` of 2.5, 5.2, 1 and 20 on both lines
at 3 V, and 2.5 and 5.2 at 5 V; in the linear region, near threshold, at a
reverse body bias, on a 0.15 µm and a 10 µm channel, on four fingers, with
`m = 3` and in reverse operation; with an active SCBE term at 3 V and 5 V;
with velocity overshoot (`lambda = 1e-9`) on a short and a long channel;
with the internal and the external resistance; on a checked card; with
another physical oxide (`toxp = 7e-9`: the length takes `toxe`) and
another junction depth (`xj = 3e-7`); on a p-channel card at the mirrored
biases; on the releases 4.62 and 4.65; with the bulk charge factor
(`a0 = 1`); as `m5` of `source_velocity.sp` (`m43` and `m44`), whose
`gds` the two lines separated by `4.8e-2` before; and beside the two
twins the law names, `m45` and `m46`.
`the_clm_length_of_a_4_6_card_is_the_4_5_length_at_a_scaled_depth` holds
the three pairs on the three decks to the oracle's own digits.
No pinned card has another `epsrox`.
Reproduce: `CAPSAICIN_BSIM4_DECK=clm_length_46 cargo test -p capsaicin
--test bsim4_oracle`.

**The external resistance on the 4.6 line (ngspice-47, 2026-12-22).** The
core refused `rdsmod = 1` on a 4.6 card without a probe behind it. The 27
committed decks with external resistances (`external_resistance*`,
`external_resistance_limits`, `diffusion_resistance*`,
`diffusion_resistance_multiplicity`, `body_resistance*`,
`body_resistance_peak*`, `body_resistance_scalable`, `resistance_prt*`,
`resistance_gate_check`, `instance_parameters*`, `temperature_model*`,
`junction_terminal_resistance*` and `mobility_body_factor`) were rerun with
each such card at `version = 4.6`: 23 print their 4.5.0 digits, 17 of them
to `1.4e-12` at most and `instance_parameters*` and `temperature_model*`
exactly. The other four differ where the two paths differ already: the
`udn` cards of `mobility_body_factor.sp` (`gmbs` by `2.7e-4`, the nonzero
`ud` above) and the written zeros of `junction_terminal_resistance.sp`,
which select the `1e-14 A` diode of the 4.5.0 path and none on the 4.6
line (`id` by `3.5e-5`; "A junction with zero area conducts in the 4.5.0
path and not in 4.6.x"). With the refusal lifted the core meets the oracle
on the probe decks within `1.4e-5` at `2e-4`, excluding the stress and `ud` cards
that the core refused at the time. `mobility_ud_46.sp` now covers both.
`external_resistance_46.sp` and
its `_temperature` and `_cold` copies hold the line at 27, 125 and −40 °C:
the 14 `rdsmod = 1` instances of `external_resistance.sp` on cards of
the line (its fifteenth is the `rdsmod = 0` control), beside
diffusion squares in series, impact ionisation across the drain-side
resistance, the substrate-resistance network on cards of either polarity, a
checked card whose negative gate factor the oracle's parameter check sets
to zero, `prt` at `tempmod` 0 and at `tempmod = 1` with `at = 0.001` (the
default `at` is fatal there above `tnom`, as `aborted/vsat_at_tempmod.sp`
records), the instance parameters `delvto` and `mulu0`, `ud = 0` written
and releases 4.62 and 4.65. 35 instances each on 287
values, largest error `5.1e-7`, a `gds` in reverse operation with impact
ionisation. No pinned card reaches the combination: every `rdsmod = 1`
group of the selector table above is a 4.5 card.

**`prt` away from `tnom` (ngspice-47, 2026-12-18).** The manual's
(12.4.1) and (12.4.2) hold as written: each of `rdsw` and `rdswmin` gains
`prt (T/Tnom - 1)` in its own unit, and (12.4.3) to (12.4.6) the same
for `rsw`, `rdw`, `rswmin` and `rdwmin` of an `rdsmod = 1` card.
Measured as the `rdsw` and `rdswmin` whose card without `prt` prints the
same operating point: on the synthetic card of the `resistance_prt`
decks (`rdsw = 200`, `rdswmin = 100`, `vsat = 8e4 m/s`, `tnom = 25 °C`,
`W = 10 µm`, `L = 1 µm`, `Vds = 3 V`, `Vgs = 1.5 V`), `prt = 454` is
`rdsw = 352.27`, `rdswmin = 252.27` at 125 °C and `rdsw = 101.02`,
`rdswmin = 1.02` at −40 °C, to all fifteen digits on `id`, `vdsat`,
`gm`, `gds` and `gmbs`, and the same at `W` of 1 and 100 µm, on four
fingers, with `prwg = 0.5` and on the external resistances `rsw = 100`,
`rdw = 300`, `rswmin = 50`, `rdwmin = 150`. The shift is not a factor on
the resistances: at 125 °C a factor `1 + 454 (T/Tnom - 1)` on both
gives `id = 2.02209e-4 A` where the oracle prints `1.09569e-3 A`. At
`tempmod = 1` a factor replaces the shift, `1 + prt (T - Tnom)` with the
difference from `tnom` in kelvin, on the internal and the external
resistances alike ("`tempmod = 1`" under the drain current;
`temperature_model*.sp`).

What the oracle does with a resistance the shift makes negative is not
one rule. On the external resistances it sets it to zero, at every
geometry of the model and on an unchecked card too: `rsw = rdw =
rswmin = rdwmin = 50` at −40 °C prints the operating point of the card
without resistances. On an unchecked card it keeps a negative internal
one. On a checked card it sets it to zero at one geometry of the model
only, the instance it sets up first, and keeps it at the others: with
`rdsw = 200`, `rdswmin = 50`, `prt = 454` and `tnom = 25 °C` at −40 °C,
a deck whose last instance of the model is 10 µm wide prints
`vdsat = 7.92779e-1 V` for that width, the minimum at zero, and
`7.88684e-1 V` for the 1 µm and 100 µm instances, the minimum kept; put
the 100 µm instance last and it is the one set to zero. The DC core
holds the first rule, and the third where the deck confirms that the
check ran at the one geometry of the model: a wrapper that fixes the size
of its MOSFET sets the model up at one geometry, so the clamp there is
the oracle's. `resistance_prt_clamp.sp` and its 125 °C and −40 °C copies
hold it on 16 instances each at `2e-4`, 288 values within `5.7e-8`: with
`tnom` 43 C, 65 C and 65 C above the temperature, the shift takes a
minimum of 50 ohm·µm below zero, and the oracle prints the control that
writes the sum with the negative value at zero; so with `rdsw` itself,
where the control is the card without any resistance; with a negative
`prwg` that the check sets to zero too; on a p-channel card, on a 1 µm
by 0.15 µm device and on four fingers with `m = 3`. The models are set up
at one geometry each and no model name is the prefix of another's.
Elsewhere the core still refuses such a card, at a size the check did not
cover: the oracle clamps at one geometry of the model and keeps the value at
the others, and the comparison cannot tell which is which. An unchecked
card keeps both shifted values. The resulting resistance at the operating
point determines the small-signal response ("A negative internal
source/drain resistance", below).

`pinned_gf180mcu_pfet_06v0_cold.sp` and `pinned_gf180mcu_pfet_06v0_hot.sp`
hold the 25 instances at −40 °C and 125 °C. The shift is `-98.98` and
`+152.27` ohm·µm on a card whose `rdswmin` is `100` and whose `wr` is
`1`: at −40 °C the minimum nearly vanishes, at `1.02` ohm·µm. Of the
225 observables, 201 and 203 stand above the floors of `docs/models.md`,
within `3.6e-6` and `6.2e-6` (`isub`) at `1e-3`: `id` within `6.6e-7` and
`4.3e-7`, `vth` to `7e-16`. So the card is held at the three temperatures
and its corners; the common factor on its currents that the 25 °C deck
once carried is no longer there.

### The pinned sky130 `nfet_01v8` card (ngspice-47, 2026-12-16)

The first pinned sky130 card is held at the `tt` corner and 27 °C by
`pinned_sky130_nfet_01v8.sp`. It is read as the corpus's decks read it,
with `CAPSAICIN_PDK_SKY130` the `sky130_fd_pr` directory of the pinned
commit of `corpus/manifest.toml`, and resolved by `capsaicin-modelcard`.
The wrapper passes `w`, `l`, `nf` and `m` through and writes `sa`, `sb`,
`sd`, `ad`, `as`, `pd`, `ps`, `nrd` and `nrs` as 0 unless given; its
defaults are `w = l = 1 µm`. Its MOSFET is the oracle's
`m.x1.msky130_fd_pr__nfet_01v8`:

```spice
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
x1 d1 g1 0 b1 sky130_fd_pr__nfet_01v8 w=1 l=0.15 sa=0.3 sb=0.6
vd1 d1 0 1.8
vg1 g1 0 1.8
vb1 b1 0 0
```

Two properties of the wrapper shape the deck. The card sets `rbodymod = 1`,
so the MOSFET sits behind a body-resistance network and every instance
needs its bulk source: with the bulk node floating, the impact-ionisation
current of `alpha0 = 3e-8` charges it, and `@m[vth]` of the wrapper
defaults falls from 0.615225350 V to 0.531613013 V. The forward body bias
stops at +0.5 V: at +0.9 V the source junction of the wrapper conducts
1.365486 mA in the oracle's 4.5.0 path for a zero-area junction (see the
oracle notes), the network drops 17 mV, and the intrinsic bulk sits at
0.882931420 V. At the biases the deck uses the internal bulk stays within 20 µV of
the external one (2 µV on the 1 µm devices, whose substrate current is
smaller).

The 24 instances cover subthreshold (`Vgs = 0.5 V`), moderate inversion
(`0.9 V`), strong inversion, linear and saturation bias, reverse body bias
(−0.9 V), forward body bias (+0.5 V), the off state, the wrapper defaults
(`sa = sb = sd = 0`, which leave the stress effect off), widths of 1.1,
2.5 and 10 µm, lengths of 0.5, 1, 3 and 10 µm, two and four fingers, four
fingers of a 1 µm device in saturation and in subthreshold (below), and
the stress effect with `sa = 0.3 µm`, `sb = 0.6 µm` on one finger, on a
10 µm width, and with two and four fingers. Across the 216 observables the
largest relative errors above the floors of `docs/models.md` are `2.6e-5`
for `vgsteff` (at the off state), `2.3e-5` for `gmbs`, `2.1e-5` for `gm`,
`1.9e-5` for `gds`, `4.6e-6` for `id` and `isub`, `4.4e-6` for `vth` and
`3.0e-7` for `vdsat`, against the tolerance of `1e-3`. At `Vds = Vgs = 1.8 V` on
1 µm × 0.15 µm the oracle prints `vth = 0.769267422 V`,
`vgsteff = 1.030639898 V`, `vdsat = 0.362181999 V`, `id = 5.009938752e-4 A`,
`gm = 5.322242436e-4 S`, `gds = 5.141538500e-5 S` and
`gmbs = 8.533993905e-5 S`; with `sa = 0.3 µm`, `sb = 0.6 µm` the threshold
rises to 0.788495235 V and the current falls to 4.853208360e-4 A.

The bins of this device set `saref` and `sbref` between 1.04 µm and 3 µm
and all carry `wlodvth = 1`, `llodvth = 0`, `lkvth0 = pkvth0 = 0`,
`wkvth0 = 2e-7`, `ku0 = -2.7e-8`, `kvsat = 0.2`, `lku0 = wku0 = pku0 =
tku0 = 0`, `wlodku0 = 1`, `stk2 = steta0 = 0`. The card also has a
negative `dvt0w` (−3.58), which the deck holds. To regenerate and compare:

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
(cd capsaicin/tests/bsim4_decks && ./update_expected.sh)
cargo test -p capsaicin --test bsim4_oracle
```

The six companion decks repeat the 24 instances. `pinned_sky130_nfet_01v8_ss.sp`,
`_ff.sp`, `_sf.sp` and `_fs.sp` select the other four corners of
`sky130.lib.spice` at 27 °C; `pinned_sky130_nfet_01v8_tt_cold.sp` and
`_tt_hot.sp` select `tt` at −40 °C and 125 °C, 70 °C below and 95 °C above
the `tnom` of 30 °C of the card, whose saturation velocity halves by 125 °C
at `at = 1.4e5`. Each passes at `1e-3` with no change to the DC core. The
largest relative errors above the floors are:

| Deck | `vth` | `vgsteff` | `vdsat` | `id` | `isub` | `gm` | `gds` | `gmbs` |
|---|---|---|---|---|---|---|---|---|
| `ss` | 3.4e-6 | 2.7e-5 | 2.9e-7 | 6.0e-6 | 6.1e-6 | 2.2e-5 | 2.0e-5 | 2.4e-5 |
| `ff` | 5.1e-6 | 2.4e-5 | 5.3e-7 | 2.0e-5 | 3.3e-6 | 1.9e-5 | 1.7e-5 | 4.3e-5 |
| `sf` | 5.0e-6 | 2.4e-5 | 5.0e-7 | 2.0e-5 | 2.5e-6 | 1.8e-5 | 1.7e-5 | 4.3e-5 |
| `fs` | 3.1e-6 | 2.6e-5 | 3.0e-7 | 6.3e-6 | 6.4e-6 | 2.1e-5 | 4.6e-6 | 2.3e-5 |
| `tt`, −40 °C | 1.6e-5 | 3.4e-5 | 5.5e-7 | 1.1e-5 | 7.9e-6 | 2.9e-5 | 7.6e-6 | 4.0e-5 |
| `tt`, 125 °C | 3.1e-6 | 1.9e-5 | 2.5e-7 | 1.5e-5 | 2.3e-6 | 1.4e-5 | 1.3e-5 | 1.6e-5 |

`pinned_sky130_nfet_01v8_tt_squares.sp` repeats the 24 instances at the
`tt` corner and 27 °C with `nrs = nrd = 5` on the wrapper, whose defaults
are zero. The card writes `rsh = 1`, so each terminal of most instances
carries 5 Ω; `x14` and `x15` have `nrs = 10` with `nrd = 1` and the
reverse, and `x10` keeps the wrapper defaults. The nine quantities agree
within `2.6e-5` relative at `1e-3`, the error of the deck without squares;
the resistances lower `id` by 3.2 % on `x11`, the 10 µm by 0.15 µm device.

Without `CAPSAICIN_PDK_SKY130`, as in CI, the test skips the eight decks by
name.

Four fingers of a 1 µm device (`x23` in saturation, `x24` in
subthreshold) reach the limit of the swing factor ("The DC core: feature
set and status", the swing factor): the reader puts `w = 1 µm` in the
narrow bin whose fitted `nfactor` is negative, and at a
quarter-micrometre finger the scaled swing factor falls below 0.5. The
nine quantities of both agree within `5e-8` at the `tt` corner and at
every other corner and temperature. The other corners and temperatures
take the same geometries. The `rdsmod = 1` devices need their
own decks; the core holds the external resistances on synthetic cards
(`external_resistance.sp`).

### The pinned sky130 `pfet_01v8` card (ngspice-47, 2026-12-16)

The first pinned p-channel card is held at the `tt` corner and 27 °C by
`pinned_sky130_pfet_01v8.sp`, read like the `nfet_01v8` decks. Its wrapper
has the same form and its MOSFET is the oracle's
`m.x1.msky130_fd_pr__pfet_01v8`; the biases are those of the n-channel
deck with the drain and gate sources negated and the body source positive
for reverse body bias. The card differs from `nfet_01v8` in its series
resistance, which carries a body dependence, `prwb = -0.32348` beside
`rdsw = 547.88` and `prwg = 0.1376` (the resistance bullet above), and in
its threshold: `dvt0 = 4.4955`, `dvt0w = -4.9772`, `k3 = -15.845`,
`k3b = 2`, `lpe0 = lpeb = 0`, `cdsc` and `cdscb` nonzero. Its stress
coefficients are written as `{0 + sky130_fd_pr__pfet_01v8__kvth0_diff}`
and the like, which the `tt` corner resolves to nonzero values (in bin
`.80`: `kvth0 = 3.29e-8`, `ku0 = 4.5e-8`, `kvsat = 0.5`, `wkvth0 = 2e-7`,
`wku0 = 2.5e-7`, `saref = sbref = 1.04 µm`, `wlodvth = wlodku0 = 1`), so
the stress effect is on when the instance gives `sa` and `sb`, as for
`nfet_01v8`: at 10 µm × 0.15 µm and `Vds = Vgs = -1.8 V`, `sa = 0.3 µm`
and `sb = 0.6 µm` lower the oracle's `vth` from 0.572832893 V to
0.496891109 V.

Two properties of the card shape the deck:

- **The oracle refuses the bins whose fitted `pclm` is not positive.** The
  `tt` file has 108 bins and 27 of them carry a non-positive `pclm`; on
  such a bin the operating point stops with `Fatal: Pclm = -0.441182 is
  not positive` for bin `.80` and

      Fatal error: detected during BSIM4v5.5.0 parameter checking for
          model x18:sky130_fd_pr__pfet_01v8__model.80 of device instance
          m.x18.msky130_fd_pr__pfet_01v8

  (the card writes `pclm = -3.53` in that bin; the value the oracle
  prints is not the card's). A 1 µm × 0.15 µm device lies in bin `.80`,
  one of them, so the geometries of the n-channel deck cannot all be
  repeated. The deck uses the 0.15 µm length at widths of 10, 8, 4, 2 and
  0.5 µm, the 0.25, 0.5, 1, 3 and 10 µm lengths, and widths of 0.5, 1, 2
  and 10 µm, all in bins with a positive `pclm`. The DC core returns
  `Unsupported` for a non-positive `pclm`, as the oracle refuses the
  point. The oracle runs the deck without a warning. Twenty-three bins
  write `a2` above 1, among them bin `.26` (`a2 = 2.76`, the 4 µm-wide
  0.15 µm device), where the default `paramchk = 1` limits the
  coefficient to 1, the limit `a2_clm_limits.sp` holds; bin `.8`, of x1
  to x9, scales `a2` above 1 through `la2` (the `a2` limits of a checked
  card, under the source/drain resistance). The check reaches every
  instance of a library deck. 34 write a
  negative `pdiblc2`, among them bin `.3` (`-2.16e-5`, the 3 µm device),
  which agrees with the value as written.
- **The card writes geometry terms for the gate-induced drain leakage**
  (`lagidl`, `wagidl`, `pagidl` and the terms of `bgidl`, `cgidl` and
  `egidl`). These terms are scaled with the effective channel dimensions
  and move `@m[igidl]`, not `@m[id]`.

Across the 207 observables the largest relative errors above the floors of
`docs/models.md` are `2.9e-5` for `gds`, `2.6e-5` for `vgsteff` and `gm`
(at `Vgs = -0.5 V`, `Vds = -1.8 V`, the subthreshold point),
`2.5e-5` for `id`, `2.3e-5` for `isub`, `2.1e-5` for `gmbs`, `6.0e-6`
for `vdsat` and `3.3e-6` for `vth`, against the tolerance of `1e-3`. At
`Vds = Vgs = -1.8 V` on 10 µm × 0.15 µm the oracle prints
`vth = 0.572832893 V`, `vgsteff = 1.227096779 V`, `vdsat = 0.781816953 V`,
`id = 2.066699680e-3 A`, `gm = 2.512987655e-3 S`,
`gds = 4.351339126e-4 S` and `gmbs = 4.178136988e-4 S`.

To regenerate and compare:

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
(cd capsaicin/tests/bsim4_decks && ./update_expected.sh)
cargo test -p capsaicin --test bsim4_oracle
```

The six companion decks repeat the 23 instances.
`pinned_sky130_pfet_01v8_ss.sp`, `_ff.sp`, `_sf.sp` and `_fs.sp` select the
other four corners of `sky130.lib.spice` at 27 °C;
`pinned_sky130_pfet_01v8_tt_cold.sp` and `_tt_hot.sp` select `tt` at −40 °C
and 125 °C, 70 °C below and 95 °C above the `tnom` of 30 °C of the card.
Each passes at `1e-3` with no change to the DC core. The largest relative
errors above the floors are:

| Deck | `vth` | `vgsteff` | `vdsat` | `id` | `isub` | `gm` | `gds` | `gmbs` |
|---|---|---|---|---|---|---|---|---|
| `ss` | 2.4e-6 | 2.6e-5 | 5.0e-6 | 2.6e-5 | 1.8e-5 | 2.6e-5 | 3.0e-5 | 2.3e-5 |
| `ff` | 6.7e-6 | 2.3e-5 | 1.1e-5 | 2.7e-5 | 2.3e-5 | 2.2e-5 | 2.5e-5 | 3.7e-4 |
| `sf` | 2.1e-6 | 1.9e-5 | 5.2e-6 | 1.8e-5 | 1.8e-5 | 2.0e-5 | 2.4e-5 | 1.8e-5 |
| `fs` | 9.2e-6 | 2.5e-5 | 1.1e-5 | 2.5e-5 | 2.3e-5 | 2.4e-5 | 2.7e-5 | 4.8e-5 |
| `tt`, −40 °C | 9.7e-6 | 4.0e-5 | 7.8e-6 | 3.9e-5 | 2.5e-5 | 3.8e-5 | 4.2e-5 | 3.4e-5 |
| `tt`, 125 °C | 6.8e-6 | 1.6e-5 | 6.2e-6 | 1.5e-5 | 1.5e-5 | 1.5e-5 | 1.8e-5 | 1.2e-5 |

The `gmbs` entry of the `ff` row is `x5` (`Vds = Vgs = -1.8 V`,
`Vbs = +0.9 V`), where the oracle prints `gmbs = 5.497011e-6 S` against
`1.166136e-4 S` at `tt` and `-4.443070e-5 S` at `fs`: the body
transconductance crosses zero between the two corners at this bias, so the
relative error of a quantity near its zero is the largest of the seven
decks; in conductance it is `2e-9 S`.

Without `CAPSAICIN_PDK_SKY130`, as in CI, the test skips the seven decks by
name.

The centre of every bin of the card is held, the 27 bins of the first bullet
among them (`pinned_sky130_pfet_01v8_bins.sp` and its copies, "Every bin of
the standard devices" below). Of those bins, what remains unheld are the
sizes off their centres that the oracle refuses, such as the 1 µm × 0.15 µm
device of bin `.80`: the oracle gives no value at a refused size, so there is
nothing there to hold.

The gf180mcu cards of this section and the next ones are all held:
`pfet_06v0` (a 4.6 card, with the DITS output conductance and
`prt = 454`), `nfet_06v0_nvt`, the two 3.3 V cards with `tvoff`, and the
two 4.6 `10v0_asym_core` cards through their wrappers ("The pinned
gf180mcu 10 V asymmetric pair" below).

### The pinned gf180mcu `nfet_03v3` card (ngspice-47, 2026-12-17)

The 3.3 V n-channel card is the first pinned card that needs `tvoff` and
reaches an active SCBE term. It writes `version = 4.5`, `binunit = 2`,
`paramchk = 1`, `tnom = 25 °C`, `tvoff = 0.001`, `pscbe1 = 6.6469e8` and
`pscbe2 = 1.638e-5`, `rdsmod = mobmod = 0`, `rsh = 7` with `nrs = nrd = 0`
on the wrapper, and sixteen bins over `L` from 0.28 µm to 50 µm and `W`
from 0.22 µm to 100 µm. `pinned_gf180mcu_nfet_03v3.sp` holds 29 instances
at the `typical` corner and 27 °C in eight of the bins at `1e-3`: at
3.3 V in linear and saturation bias, in subthreshold at `Vgs = 0.5 V`
and near threshold, at reverse body bias of −3.3 V, at `L` of 0.3, 0.7,
1, 10 and 20 µm and `W` of 0.3, 1, 2, 10, 40, 50 and 100 µm, on two and four
fingers, at `m = 3`, and with the wrapper defaults (`W = 10 µm`,
`L = 0.28 µm`). The threshold, the gate overdrive, `Vdsat`, `Vdseff`, the
current and all three conductances agree below `3e-5` relative. The deck
needs `CAPSAICIN_PDK_GF180MCU` and is skipped without it.

`pinned_gf180mcu_nfet_03v3_squares.sp` repeats the 29 instances at the
`typical` corner and 27 °C with `nrs = nrd = 1` on the wrapper, whose
defaults are zero and which passes both to `m0`. The card writes
`rsh = 7`, so each terminal carries 7 Ω; `x5`, `x14` and `x18` have
`nrs = 2` with `nrd = 0`, `nrs = 3` with `nrd = 0.5`, and `nrs = 0` with
`nrd = 2`, while `x25` keeps the wrapper defaults. The eight quantities
agree within `7.7e-6` relative at `1e-3`; the resistances lower `id` by
11.5 % on `x19`, the 100 µm-wide device, where 25 mA crosses 7 Ω. It is
skipped without `CAPSAICIN_PDK_GF180MCU` as well.

The same 29 instances pass at `1e-3` with no change to the DC core at the
other four corners of the library and at −40 °C and 125 °C: the `_ss`, `_ff`,
`_sf` and `_fs` copies of the deck hold them at 27 °C, and the `_cold` and
`_hot` copies at the `typical` corner, 65 °C below and 100 °C above the
`tnom` of the card. The largest relative errors above the floors are
`1.2e-5` for `id`, `1.0e-5` for `gm`, `1.1e-5` for `gds` and `1.0e-5` for
`gmbs` at the corners and `1.2e-5`, `1.1e-5`, `1.2e-5` and `1.1e-5` at −40 °C;
`vth` stays within `8.1e-7`.

The p-channel 3.3 V card is held the same way by
`pinned_gf180mcu_pfet_03v3.sp` and its six copies: the instances of the
n-channel deck with the drain and gate sources negated and the body source
positive, which is reverse body bias for a p-channel card. The wrapper is
the n-channel wrapper with the other model. At the `typical` corner and
27 °C the largest relative errors above the floors are `1.1e-5` for `id`,
`9.8e-6` for `gm`, `1.1e-5` for `gds` and `1.0e-5` for `gmbs`; over the other
corners and temperatures every observable stays within `1.9e-5`, the `ss`
and `fs` corners and −40 °C being the widest, and `vth` within `9.6e-7`.

The `pinned_gf180mcu_nfet_03v3_bins` and `pinned_gf180mcu_pfet_03v3_bins`
decks (ngspice-47, 2026-12-18) hold all sixteen bins of each card, the
eight neither deck above reaches among them: one instance at the centre
of every bin, the geometric mean of its edges in each dimension, at
saturation bias (`Vds = Vgs = 3.3 V`, negated on the p-channel card,
`Vbs = 0`): `L` of 0.3742, 0.7746, 3.4641 and 22.3609 µm by `W` of
0.3317, 0.7746, 3.4641 and 31.6229 µm. Their `_<corner>`, `_cold` and
`_hot` copies repeat the instances at the five corners and at −40 °C and
125 °C, with no engine change. The nine quantities, `isub` included, pass
at `1e-3`: on the n-channel card `vth` within `8.2e-15`, the current, the
conductances and the internal voltages within `1.3e-6`, and `isub` within
`2.1e-5` (at `ff`, on the 3.46 µm by 31.6 µm device); on the p-channel
card within `5.8e-6`, an `isub` again. Of the 1,882 observables above the
floors, 15 are above `1e-5`, all of them `isub` of the n-channel card.
The `_bins_low_drain` and `_bins_low_gate` decks of the two cards, with
the same copies, repeat the sixteen bins at a low drain bias and at a low
gate bias, within `5.44e-7` and `3.36e-6` ("Every bin at a low drain bias
and at a low gate bias" below).

### The pinned gf180mcu `nfet_06v0_nvt` card (ngspice-47, 2026-12-18)

The native 6 V n-channel device is the card of either PDK that needs the
pocket-implant shift of the threshold: it writes `dvtp0 = 1e-8` with
`dvtp1 = 0`, so the shift is `n vt ln(1 + 2e-8 / Leff)` at every drain
bias: `0.42 mV` at the shortest length and `0.06 mV` at `L = 10 µm` at
25 °C, `0.33 mV` at −40 °C and `0.56 mV` at 125 °C on the shortest, where
the threshold is `-89 mV`. The library gives the device one card, in the
section `nfet_06v0_nvt_t`, which all five corner sections load, and each
corner section sets the `u0`, `vth0`, `xl`, `xw` and `toxe` the card reads
(`nfet_06v0_nvt_u0` and the like). The decks of this section hold the
card at `typical`; the copies of its grid deck hold the other four
corners ("The corners and temperatures of the grid" below).
`nfet_06v0_nvt_stat` carries the mismatch wrappers, which the DC core
does not read. The card
is a `version = 4.6` card, which the oracle runs as 4.6.5, with
`paramchk = 1`, `tnom = 25 °C`, `binunit = 1`, one bin from `L = 1.8 µm`
to `50 µm` and `W = 0.8 µm` to `100 µm`, and, at `typical`,
`vth0 = -0.039` and `u0 = 0.0701`, with
`lint = 1e-7`, `a2 = 0.47`, `minv = -0.5`, `ngate = 1e20` and
`toxp = 1.6e-8` above `toxm = 1.52e-8`.

`pinned_gf180mcu_nfet_06v0_nvt.sp` holds the nine quantities of 25
instances at the `typical` corner and 25 °C, the `tnom` of the card, at
`1e-3`: twelve biases at `W = 10 µm` and `L = 1.8 µm`, the shortest
length, in subthreshold, linear and saturation bias, with the drain to
6.6 V and the body to −3.3 V; `L = 2 µm` and `10 µm`; `W = 1 µm`,
`0.8 µm` and `100 µm`; four fingers, two fingers and `m = 3`; and the
wrapper defaults. Of the 225 observables 213 are above the floors; the
largest relative error is `3.2e-7`, a `gds`, and the threshold agrees to
`2e-14`. The `_cold` and `_hot` copies repeat the instances at −40 °C and
125 °C, 65 °C below and 100 °C above the `tnom`: the largest relative
errors are `4.6e-7` and `4.9e-7`. They need `CAPSAICIN_PDK_GF180MCU` and
are skipped without it.

### The pinned gf180mcu 10 V asymmetric pair (ngspice-47, 2026-12-19)

`nfet_10v0_asym` and `pfet_10v0_asym` are the 10 V devices of the pinned
library, the LDMOS of each channel ("BSIM4 based HV subcircuit model for
10V LDNMOS", says the header of `smbb000149.spice`). That file gives them
alone, and `sm141064.spice` does not include it: a deck loads
`design.spice`, which binds `fnoicor` for the noise parameters, and a
corner section of that file. A corner section binds twelve multipliers
for each device (`dtox`, `dxl`, `dxw`, `dvth0`, `drdsw`, `drdrift`,
`dvsat`, `du0`, `dcgs`, `dcgd`, `dcjs` and `dcjd`) and pulls in the
section of each core, `nfet_10v0_asym_t` and `pfet_10v0_asym_t`, with
`noise_corner`; the `statistical` section adds the mismatch draws to the
same two cores. Each core is one card of the 4.6 line, from `L = 0.6 µm`
to `20.01 µm` and `W = 4 µm` to `50.01 µm`, with `paramchk = 1`,
`tnom = 25 °C`, `tempmod = 0`, `rdsmod = 0` and `rbodymod = 0`, and a
negative `a1` (`-0.065307` and `-0.07052`) below `a2`. The n-channel core
writes `ngate = 2.9861e21`, the p-channel core `1e20`. At the four
corners other than `typical` the cards give `xl` and `xw`.

The wrapper puts two resistors on the drain of the core and nothing on
the other three terminals. The n-channel one:

```
rdrift d d2 '(rdrift1*nfet_10v0_asym_drdrift)*1.2e-6/(w/nf-wa)' m=nf tc1=trx1 tc2=trx2
rd2 d2 d1 'max(1e-2,(rd*nfet_10v0_asym_drdsw*(1+trth1*(temper+dtemp-25)+trth2*(temper+dtemp-25)*(temper+dtemp-25)))/(w/nf-wb)*(tanh(ra*(v(d,s)-rb*(l-lb)/(0.6e-6-lb)))))' m=nf
m0 d1 g s b nfet_10v0_asym_core ad=ad as=as l=l m=m nf=nf nrd=nrd nrs=nrs pd=pd ps=ps sa=sa sb=sb sd=sd w=w
```

The p-channel wrapper is the same with `rd1` for `rdrift`, `v(s, d)` for
`v(d, s)`, the floor `0.1` for `1e-2` and one coefficient `trd1` in
`rd2`. Four capacitors hang from the nodes. The instance passes `dtemp`
to `rd2` and to nothing else. A `dtemp` on a MOSFET line itself moves
no operating-point quantity in the oracle, and the DC core takes it ("The
instance parameters `delvto`, `mulu0` and `dtemp`").

What the oracle settled, recorded here and held by the decks:

- **The drift resistor** is a plain one. `m = nf` divides it, and
  `tc1 = 2.8643e-3` with `tc2 = 1.0098e-5` scale it from 27 °C, the
  oracle's default `tnom`, not from the 25 °C of the card: on the 25 µm
  device at `typical` it is `74.0289 Ω` at 27 °C, and at `ss`, whose
  `drdrift` is 1.271, `129.62722 Ω` at 125 °C, which is 74.0289 Ω times
  1.271 times `1 + tc1 · 98 + tc2 · 98²`; counted from 25 °C it would be
  `130.54248 Ω`. Two fingers of 10 µm at 125 °C and `ss` give
  `323.20478 Ω`. On the p-channel device the drift resistor is
  `224.1665 Ω` at 27 °C and `302.4509 Ω` at 125 °C.
- **`rd2` reads the ports.** Its expression takes the voltage between the
  drain and the source ports, `v(d, s)`, and not that between its own
  nodes; the circuit temperature `temper`; the instance's `dtemp`; and
  `w`, `nf` and `l`. So its value is a function of the port biases alone,
  and the biases behind it are solved as those behind any other resistor.
  On the 25 µm × 0.6 µm device at `typical` and 27 °C it is `0.01 Ω`, its
  floor, at `Vds = 0.5 V` and `1 V`; `28.0093 Ω` at `2 V`, `59.7683 Ω`
  at `3 V`, `123.2772 Ω` at `5 V` and `281.9333 Ω` at `10 V`. At `ss`
  and 125 °C it is `356.5353 Ω` at `10 V`, and with `dtemp = 20`
  `360.25275 Ω`: the ratio `1.066 / 1.055` of the two temperature
  factors. The narrowest device, `W = 4 µm`, has `461.0645 Ω` of drift
  resistance and `1663.5978 Ω` from `rd2` at `10 V`. The p-channel one
  has `378.1080 Ω` from `rd2` at `Vds = -10 V` and `L = 0.6 µm`,
  `153.1632 Ω` at `-5 V`, its floor `0.1 Ω` from `-1 V` down, and
  `603.4377 Ω` at `-10 V` and `L = 20 µm`.
- **Both carry the substrate current too.** At `Vds = Vgs = 10 V` on the
  n-channel device `@m[id]` is `1.659464443e-2 A` and `@m[isub]`
  `1.742841825e-5 A`; the drain source gives `1.661207285e-2 A`; and each
  drop over that current is the resistance of its line above. The
  substrate current enters the core at `d1` and leaves by the drain port.

The DC core is unchanged: fed the biases the oracle leaves at the core's
own terminals, it agrees with every observable of both cores to `2.5e-5`
or better, at the five corners and, at `typical`, at −40, 27 and 125 °C.
The model-card reader follows both
resistors ([`modelcard.md`](modelcard.md), `ResolvedInstance::series`):
the drift resistor with its coefficients, `rd2` as an expression with the
parameters the resolver bound and the two ports it reads. The comparison
takes their sum at the temperature of the deck and at the potentials of
the ports, then solves the biases of the core behind it as behind the
resistors of the `aF` cells. That solve now brackets the channel current
between zero and the current that would leave the core no drain bias, and
bisects where a Newton step would leave the bracket: at `m = 3` on the
25 µm device the 356 Ω of the drain path starves the core, whose drain
sits at `0.514 V` under `Vdsat = 1.0475 V` while the port is at 10 V, and
the current at the port biases, which the earlier solver started from,
would drop `17.7 V`.

`pinned_gf180mcu_nfet_10v0_asym.sp` holds the nine quantities of 35
instances at the `typical` corner and 27 °C at `1e-3`, with the
`docs/models.md` floors. Twenty-three are at the default size, 25 µm by
0.6 µm: the drain at 0.1 V, 0.5 V, 1 V, 2 V, 3 V, 5 V, 7 V and 10 V
against a gate from off to 10 V, in the linear region, at saturation, in
moderate inversion and in subthreshold; a reverse body bias of 5 V and
2 V; a forward body bias of 0.3 V; and reverse operation at -0.1 V with
the gate at 10 V and at 3 V, and at -0.5 V with the gate at 10 V. Twelve
give their size, at `Vds = Vgs = 10 V`: `W = 4 µm` and `50 µm` at
`L = 0.6 µm`; `L = 1 µm`, `2 µm`, `5 µm` and `20 µm` at `W = 25 µm`;
`W = 4 µm` with `L = 20 µm`; two and eight fingers; four fingers on
`W = 10 µm` and `L = 1 µm`; `m = 3`; and two fingers with `m = 2` on
`W = 50 µm` and `L = 5 µm`. The p-channel deck mirrors the biases at the
default size of its wrapper, which is the same. Their `_<corner>` copies
hold the same instances at `ss`, `ff`, `sf` and `fs`, and their `_cold`
and `_hot` copies at -40 °C and 125 °C, 65 °C below and 100 °C above the
`tnom` of the cards. Their `_bias` decks hold a grid of 40 biases at the
default size with the body at the source, the drain at 0.1 V, 0.3 V, 1 V,
3 V and 10 V against the gate at 0.2 V, 0.6 V, 1 V, 1.5 V, 2 V, 3 V, 5 V
and 10 V, at the same corners and temperatures. Of the 9,450 values 8,599
are above the floors, within `5.42e-5` at `1e-3`: the fourteen
n-channel decks within `9.9e-6`, and the eighteen above `1e-5` p-channel
`gm` and `gmbs` between `4e-6 S` and `1.6e-4 S`. They need
`CAPSAICIN_PDK_GF180MCU` and are skipped without it.

**Reverse operation beyond half a volt** (2026-12-29). There the drain
junction of the core is forward biased behind the two resistors, and its
current crosses them with the channel current. These points were left out
while the core had no junction current. It has one now ("The source and
drain junction diodes"), and `pinned_gf180mcu_<device>_10v0_asym_reverse`
holds 24 instances of each device at the default size, the drain at -0.7,
-1, -2, -3, -5 and -10 V against the gate at 0, 1, 3 and 10 V (the signs
reverse on the p-channel device), with the `_<corner>`, `_cold` and `_hot`
copies of the other decks. The junction soon dominates: on the n-channel
device at 27 °C with the gate at 0 V, `ibd` is `0.11 mA` beside an `id` of
`0.18 mA` at -0.7 V, and `0.12 A` beside `0.60 mA` at -10 V. The 14 decks
hold `ibs`, `ibd`, `gbs` and `gbd` beside the nine quantities: 4,368
values, 3,696 above the floors, within `1.8e-4` at `1e-3`. The largest is
`ibd` and `gbd` of the n-channel instance at -5 V and a gate of 10 V at
-40 °C; every other value is within `3.7e-5`.

The junction's conductance behind the drain resistors is many times theirs,
so the comparison does not iterate on the junction current at these points.
It bisects the drain voltage of the MOSFET between the port and the source,
where the drop across the resistors less the current into the drain changes
sign (`behind_a_conducting_drain`;
`a_conducting_drain_junction_balances_behind_a_large_resistance` holds it
without a PDK). The DC core is unchanged.

### The pinned gf180mcu 5 V wrappers and the `_dss` FETs (ngspice-47, 2026-12-21)

`nfet_05v0` and `pfet_05v0` are the library's 5 V FETs: the 6 V cards
`nfet_06v0` and `pfet_06v0` behind the mismatch wrapper every gf180mcu FET
has ("The pinned gf180mcu `nfet_06v0` card"), defined once, in the `fets_mm`
section that every corner pulls in. The `_dss` FETs, `nfet_03v3_dss`,
`pfet_03v3_dss`, `nfet_06v0_dss` and `pfet_06v0_dss`, put a
salicide-blocked diffusion on the drain and on the source of the same four
cards. Each block is a call to a subcircuit of the library, `nplus_u_m1`,
`pplus_u_m1`, `nplus_u_m2` or `pplus_u_m2`, defined beside its wrapper in
the corner section. The n-channel 3.3 V wrapper and its subcircuit:

```
.subckt nfet_03v3_dss d g s b w=10u l=0.28u nf=1 m=1 par=1 s_sab=0.48u d_sab=1.78u as=0 ad=0 ps=0 pd=0 nrd=0 nrs=0 dtemp=0 sa=0 sb=0 sd=0
xr1 d d1 b nplus_u_m1 wr='w' lr='(d_sab==0)?1e-15:d_sab'
xr2 s s1 b nplus_u_m1 wr='w' lr='(s_sab==0)?1e-15:s_sab'
m0 d1 g s1 b nfet_03v3 ad=ad as=as delvto='mis_vth*sw_stat_mismatch' l='l' m=m mulu0='1-mis_k*sw_stat_mismatch' nf=nf nrd=nrd nrs=nrs pd=pd ps=ps sa=sa sb=sb sd=sd w='w'
.ends

.subckt nplus_u_m1 1 2 3 lr=lr wr=wr dtemp=0 r_rsh0=rsh_nplus_u_m r_dw=-5e-8 r_dl=0 r_vc1=0 r_vc2=0 r_tc1=1.36e-3 r_tc2=6.5e-7 r_tnom=25 r_l='lr-2*r_dl' r_w='wr-2*r_dw' r_n='r_l/r_w' r_temp='1+r_tc1*(temper+dtemp-r_tnom)+r_tc2*(temper+dtemp-r_tnom)*(temper+dtemp-r_tnom)'
d1 3 1 np_junction area='r_w*r_l' pj='2*(r_w+r_l)'
rb 1 2 r='r_temp*r_n*(r_rsh0+r_vc1*abs(v(1,2))/r_n+r_vc2*abs(v(1,2))*abs(v(1,2))/r_n/r_n)'
.ends nplus_u_m1
```

The p-channel subcircuits differ in `r_dw = 2.75e-8`, `r_tc1 = 1.375e-3`,
`r_tc2 = 1e-6`, a parameter `par = 1` that nothing reads, the diode written
`d1 1 3` and `rsh_pplus_u_m` for the sheet resistance; the `_m2`
subcircuits of the 6 V FETs are the `_m1` ones. The p-channel 6 V wrapper
passes `sa = 0 sb = 0` to its MOSFET, and the 6 V card carries no stress
parameters anyway.

What the oracle settled, recorded here and held by the decks:

- **The resistance** is `r_rsh0 r_l / r_w`: the corner's sheet resistance
  (`rsh_nplus_u_m` is 60 at `typical`, 45 at `ff`, 75 at `ss`, 48 at `fs`
  and 72 at `sf`; `rsh_pplus_u_m` 185, 145, 225, 219 and 150) times the
  block length over the width, the width corrected by `2 r_dw`, `+1e-7 m`
  on the n-type and `−5.5e-8 m` on the p-type. On the default
  `nfet_03v3_dss`, 10 µm wide, the drain block of 1.78 µm is `10.574 Ω` and
  the source block of 0.48 µm `2.8515 Ω` at 25 °C; on `pfet_03v3_dss`
  `33.11 Ω` and `8.93 Ω`; on `nfet_06v0_dss`, whose blocks are 3.78 µm and
  0.28 µm, `22.46 Ω` and `1.663 Ω`; on `pfet_06v0_dss`, 2.78 µm and 0.28 µm,
  `51.71 Ω` and `5.20 Ω`. The blocks move the linear-region current of the
  10 µm by 1 µm `nfet_03v3` at `Vds = 0.1 V` and `Vgs = 3.3 V` by `-3.1 %`,
  that of the 1 µm by 0.3 µm device by `-6.5 %`, and that of the 10 µm by
  1 µm `nfet_06v0` by `-5.1 %`.
- **The temperature law** is the subcircuit's own, counted from 25 °C in
  celsius and read through `temper`: `r_temp` is `1.1425` at 125 °C and
  `0.91435` at −40 °C on the n-type, `1.1475` and `0.91485` on the p-type.
  `dtemp` is 0 on every call.
- **`r_vc1` and `r_vc2` are zero**, so the voltage across the resistor,
  which its expression reads as `v(1, 2)`, does not enter its value.
  ngspice expands the line as a behavioural source,
  `b.x1.xr1.brb d1 x1.d1 i= v(d1,x1.d1) / (…) reciproctc=1 reciprocm=0`,
  with `temper` left to the simulation. The reader keeps the expression
  with the node it reads, which is the MOSFET's terminal, and the
  comparison takes the self-reading path, two solves where the plain one
  would do.
- **A block of no length** is `1e-15 m`: the call's expression selects it
  when the length is 0, and the resistance is `6e-9 Ω`. With both blocks at
  zero the oracle prints the plain wrapper's current to `3e-11`.
- **`m` does not reach the resistor.** The call carries no `m`, and the
  multiplier of the wrapper goes to the MOSFET alone, as the reader's rule
  for a nested call says ([`modelcard.md`](modelcard.md), multipliers of
  nested calls): at `m = 2` the behavioural source has no `m`, and the drop
  is the one device's.
- **The junction diode sits on the port.** `d1 3 1` runs from the bulk port
  to the port-side node of the resistor, so its current flows between two
  ports, crosses no block and never reaches the MOSFET: leaving it out is
  exact, as for the substrate diode of the isolated sky130 devices. A
  diode on the MOSFET's side would draw its current through the block, and
  the reader follows no such call.
- **The body junction's current crosses the source block.** The MOSFET's
  own body diode, the zero-area `1e-14 A` one of the 4.5.0 path ("A
  junction with zero area conducts in the 4.5.0 path and not in 4.6.x"),
  sits at the intrinsic source, behind the source block. At a forward body
  bias of 0.5 V and −40 °C it lifts the intrinsic source: the oracle prints
  `vth = 5.309474e-1 V` on the 10 µm by 1 µm `nfet_03v3_dss` at `Vds = 0.1 V`
  and `Vgs = 3.3 V`, where the comparison, which does not model the
  junction current (#121), gives `5.302784e-1 V`, `1.26e-3`. The guard of
  the body junctions does not see the block, as it does not see the
  resistors of the 10 V pair. The decks keep their forward body bias at
  0.3 V, where they agree within `9.2e-5`. The `_forward_body` decks below
  hold 0.5 V.

The DC core is unchanged. The model-card reader (`capsaicin-modelcard`)
follows a call to a subcircuit that is a series link, one resistor between
two of its ports with nothing but diodes and capacitors away from the
MOSFET's side, as one resistor on the way, and reads `v(1, 2)`: a node named
by digits alone is a name ([`modelcard.md`](modelcard.md),
`ResolvedInstance::series`). The comparison solves the biases of the MOSFET
behind the two blocks as behind the resistors of the `aF` cells.

`pinned_gf180mcu_nfet_05v0.sp` holds the nine quantities of 26 instances at
the `typical` corner and 27 °C at `1e-3`, with the `docs/models.md` floors:
the 24 instances of `pinned_gf180mcu_nfet_06v0_current.sp` and the
wrapper's own default size, 1 µm by 0.6 µm, in the linear region and at
saturation. `pinned_gf180mcu_pfet_05v0.sp` holds 27: the 24 instances of
`pinned_gf180mcu_pfet_06v0.sp` at the mirrored biases and the default size,
10 µm by 0.5 µm, in the linear region, at saturation and at a reverse body
bias. `pinned_gf180mcu_nfet_03v3_dss.sp` and `pinned_gf180mcu_pfet_03v3_dss.sp`
hold 44 instances each: the 28 instances of the card's deck, and the
wrapper's default size, 10 µm by 0.28 µm, at saturation and at a low drain
bias; a block of no length on the drain, on the source and on both; a drain
block of 5 µm at a low drain bias and at saturation; the narrowest width of
the card at its shortest and at a longer length, where a block a finger
wide has its largest resistance; a forward body bias of 0.3 V; `m = 2` on
its own and with two fingers; two fingers; and the default size with both
blocks at zero. `pinned_gf180mcu_nfet_06v0_dss.sp` and
`pinned_gf180mcu_pfet_06v0_dss.sp` hold 40 each: the 24 instances of the
6 V decks and the same additions on the default size, 10 µm by 0.6 µm and
10 µm by 0.5 µm, with a drain block of 10 µm. Their `_<corner>` copies hold
the same instances at `ff`, `ss`, `fs` and `sf`, and their `_cold` and
`_hot` copies at −40 °C and 125 °C, 65 °C below and 100 °C above the `tnom`
of the cards. Of the 13,923 values 12,834 are above the floors, within
`9.14e-5` at `1e-3`: the 5 V wrappers within `3.3e-5`, the n-channel 3.3 V
FET within `1.4e-5`, the p-channel ones within `7e-6`; the six above
`3.4e-5` are the `gmbs` of `nfet_06v0_dss` at the forward body bias, at
five corners and two temperatures. They need `CAPSAICIN_PDK_GF180MCU` and
are skipped without it.

**A forward body bias of 0.5 V** (2026-12-29). The core has the junction
current now ("The source and drain junction diodes"), and
`pinned_gf180mcu_<device>_forward_body` holds the six wrappers at the bias
the decks above stop short of, with the `_<corner>`, `_cold` and `_hot`
copies. A `_dss` FET has 40 instances and a 5 V wrapper 25: the default
size, `L = 10 µm`, a 1 µm width at a short length, two fingers, `m = 2` and,
on the `_dss` FETs, a second length (0.7 µm, 0.55 µm on `pfet_06v0_dss`)
and a 5 µm source block at the default and at that length; the drain at
0.1 V and at the supply, the gate at the supply and at 1.2 V, and the off state at the supply on the
drain. The p-channel signs reverse. The junction is large here: on
`nfet_03v3_dss` at its default size, −40 °C, `Vds = 0.1 V` and
`Vgs = 3.3 V`, `ibs` is `4.34e-4 A` beside an `id` of `7.03e-4 A`. The 42
decks hold `ibs`, `ibd`, `gbs` and `gbd` beside the nine quantities: 19,110
values, 18,180 above the floors, within `1.07e-5` at `1e-3`. The DC core is
unchanged.

Where a junction conducts more than the block in front of it, the
comparison's iteration at a held junction current diverges. So where
`gbs` times the source resistance plus `gbd` times the drain resistance
exceeds 0.5 at the port biases, it solves the two drops by Newton's
method with every current at the biases they leave
(`behind_conducting_junctions`;
`conducting_junctions_balance_behind_large_resistances` holds it without a
PDK).

### The gf180mcu 3.3 V and 6 V standard devices at a forward body bias (ngspice-47, 2026-12-29)

The 3.3 V cards are held at a forward body bias at the centre of every bin
("Every bin at a forward body bias, in reverse operation and at mid
overdrive") and `pfet_03v3` on its junction decks, at the `typical` corner.
The decks of each card's own instances, the wrapper's defaults and the sizes
off the bin centres among them, and every deck of the 6 V cards and of the
native one hold the body at the source and at the full reverse bias.
`pinned_gf180mcu_<device>_forward_body`
takes the instances of the card's own deck at the `typical` corner and puts
the body 0.5 V forward of the source (−0.5 V on the p-channel cards), the
drain and the gate as they are; instances that differ in the body bias alone
are written once. That is 25 instances on each 3.3 V card, 22 on each 6 V
card and 22 on the native one: the drain and gate biases of the card's
deck, subthreshold to saturation, with its long, short, narrow and wide
geometries, fingers and `m`, the wrapper's defaults included. Their
`_<corner>`, `_cold` and `_hot` copies repeat them at `ss`, `ff`, `sf` and
`fs` and at −40 °C and 125 °C; the native card, which the library gives at
one corner, has the two temperature copies alone. Every deck holds `ibs`,
`ibd`, `gbs` and `gbd` beside the nine quantities.

The junction separates the two lines of the library. On the 4.5 cards
(`nfet_03v3`, `pfet_03v3`, `nfet_06v0`) the zero-area body junction conducts
in the oracle's 4.5.0 path ("A junction with zero area conducts in the 4.5.0
path and not in 4.6.x"): on `nfet_03v3` at 10 µm by 1 µm, 27 °C, `Vds = 0.1 V`
and `Vgs = 0.5 V`, `ibs` is `2.05e-6 A` beside an `id` of `5.21e-6 A` and
`gbs` is `7.86e-5 S`. On the 4.6 cards (`pfet_06v0`, `nfet_06v0_nvt`) the
junctions carry gmin alone, `ibs` at `5e-13 A` and `gbs` at `1e-12 S`, as at
any other bias. The 31 decks hold 9,412 values, 8,938 above the floors
(2,896 of them junction values), within `9.42e-6` at `1e-3`: the channel
quantities within `9.42e-6` (an `isub` of `nfet_03v3` at 125 °C) and the
junction values within `1.8e-14`. The DC core and the comparison are
unchanged.

Reproduce with `CAPSAICIN_PDK_GF180MCU` set:
`CAPSAICIN_BSIM4_REQUIRE_PDK=1 CAPSAICIN_BSIM4_DECK=_03v3_forward_body,_06v0_forward_body,nvt_forward_body cargo test -p capsaicin --test bsim4_oracle`.
They are skipped without it.

### The default grid at the catalogue's geometry (ngspice-47, 2026-12-21)

The `device-oracle` catalogue gives each of the 28 devices a polarity, a
nominal supply and a default geometry inside the model bins of its card
([`models.md`](models.md), the reference table), and asks a first
implementation to pass over the default grid for every catalogued device,
corner and temperature. The `pinned_<pdk>_<device>_grid` decks hold that
grid at that geometry at the `tt` or `typical` corner of the library and
27 °C, the temperature of the other decks: the gate in 13 steps from 0 V to
the nominal supply, the drain in 5 steps, and the body in 3 steps from 0 V
to the reverse bias of the supply, with the sign of the on state on every
axis; the body outermost, then the drain, then the gate. The supply is
1.8 V on the 1.8 V devices, 3.3 V, 5 V on the 5 V, the 16 V and the ESD
devices, 6 V on the gf180mcu 6 V FETs and 20 V on the 20 V devices.

What the oracle settled, recorded here and held by the decks:

- **The drain's step of 0 V is no model value behind a resistance.** On
  the 19 devices whose drain is the terminal of an ideal source the oracle
  prints exactly `0` for `vdseff`, `id`, `gm`, `gmbs` and `isub` at that
  step, at all 741 gate and body biases of the decks. On the nine whose
  drain reaches the MOSFET through a resistance of the wrapper, the three
  20 V devices, the 16 V pair through its wrappers and the four `_dss`
  FETs, the drain of the MOSFET is a node the oracle's own solve converges,
  and there it prints that solve's residual, different at every instance.
  Measured on the grid with the step included, the largest over the 26
  instances of each deck at which the body is biased:

  | Deck | `vdseff` | `id` | `gm` |
  |---|---|---|---|
  | `pinned_sky130_nfet_20v0_grid` | `4.1e-8 V` | `4.0e-11 A` | `7.5e-11 S` |
  | `pinned_sky130_nfet_20v0_nvt_grid` | `3.1e-8 V` | `3.8e-11 A` | `1.9e-11 S` |
  | `pinned_sky130_pfet_20v0_grid` | `1.8e-8 V` | `2.1e-11 A` | `1.3e-11 S` |
  | `pinned_sky130_nfet_g5v0d16v0_grid` | `6.0e-9 V` | `3.2e-12 A` | `2.9e-12 S` |
  | `pinned_sky130_pfet_g5v0d16v0_grid` | `8.2e-9 V` | `2.5e-12 A` | `1.9e-12 S` |
  | `pinned_gf180mcu_nfet_03v3_dss_grid` | `2.4e-11 V` | `1.4e-13 A` | `1.0e-13 S` |
  | `pinned_gf180mcu_pfet_03v3_dss_grid` | `7.7e-11 V` | `1.3e-13 A` | `9.1e-14 S` |
  | `pinned_gf180mcu_nfet_06v0_dss_grid` | `1.2e-10 V` | `6.3e-13 A` | `2.7e-13 S` |
  | `pinned_gf180mcu_pfet_06v0_dss_grid` | `2.7e-10 V` | `3.5e-13 A` | `1.7e-13 S` |

  The current is the conductance at that residual drain, and `gm` and
  `gmbs` follow it: on `nfet_20v0` at `Vds = 0`, `Vgs = 20 V` and
  `Vbs = -20 V` the oracle prints `vdseff = 8.43e-10 V`, `id = 3.89e-11 A`,
  `gds = 4.58e-2 S` and `gm = -1.67e-12 S`. No model value holds these. The
  nine decks leave the step out and take the drain from a quarter of the
  supply: 156 instances.
- **The 16 V pair through its wrapper.** `sky130_fd_pr__nfet_g5v0d16v0`
  and `sky130_fd_pr__pfet_g5v0d16v0` put a drift resistor on the drain of
  their core, `(1/w) rdiff rdiff_mult` for the n-channel one and
  `(1/w) rdiff` for the p-channel one, each a constant at a temperature
  with its `tc1` and `tc2`, and two junction diodes; they pass `sa = 0.28`
  and a fixed `sb` to the core, `1.585` and `1.19`. The decks hold the pair
  at the catalogue's geometry, 5 µm by 0.7 µm and 5 µm by 0.66 µm, the
  wrapper's own defaults, through the wrapper: the reader follows the
  resistor, the diode at the core's drain node, `dnw2`, is left out as on
  the 20 V devices, and the one at the drain port carries no current to the
  core. The MOSFET is `m.x<N>.xmain1.msky130_fd_pr__<device>__base`. The
  two decks agree within `9.5e-8` and `3.6e-8`.
- **The internal drain diode of the wrapper conducts past its breakdown.**
  The decks leave the diode at the node next to the MOSFET out by name,
  `dnw2` on `pfet_20v0` and `dndrain2` on `nfet_20v0_nvt`, which holds
  only while it is reverse biased below its breakdown. Each wrapper's
  diode model carries its own breakdown voltage, `vb = 31 V` in
  `diode_pw2dn` of the p-channel device and `vb = 40 V` in
  `diode_ps2dn__extended_drain` of the n-channel ones. Beyond it the
  diode's current crosses the drift resistor, and the drain of the
  MOSFET is no longer the port less the current of the MOSFET. This is
  what the two earlier disagreements were; neither is a DC equation.
  - On `pfet_20v0` at `Vds = -20 V` the body terminal carries `1e-10 A`
    at `Vbs = +10 V`, `1.6e-5 A` at `+10.75 V` and `84 mA` at `+12 V`.
    Most of it is `dnw1`, between the two ports, which reaches the
    MOSFET not at all; `dnw2` carries `2.2 mA` at `+12 V` and `18 mA`
    at `+20 V`, and with `v(d1) = -18.93 V` and `-11.19 V` the MOSFET
    sits `1.07 V` and `8.8 V` above its port. The comparison, which
    leaves the diode out, gives `vth = 2.583825 V` where the oracle
    prints `2.584282 V` at `Vbs = +12 V` (`1.8e-4`), and at `+20 V`
    `id = 4.05e-4 A` against `3.88e-4 A` (`4.4e-2`) with `isub` of
    `3.15e-7 A` against `2.58e-9 A`. The grid deck stops the body at
    half the supply, where `dnw2` carries `3e-11 A`; the third step is
    held at the oracle's own drain node (below).
  - On `nfet_20v0_nvt` at `Vds = 20 V` and `Vbs = -20 V` with the gate
    at ground the device is off by the body effect, `id = 6.46e-14 A`,
    so its drain sits at the port and `dndrain2` sees the `40 V` from
    the drain port to the body port: it carries `66 µA`, and
    `v(d1) = 19.868 V`. The comparison gives `gm = 1.6306e-12 S` where
    the oracle prints `1.6270e-12 S` (`2.2e-3`). The error follows the
    drain-to-body bias, `Vds - Vbs`: `3e-9` in `id` at 39 V, `1.3e-4`
    at 39.8 V, `9e-4` at 39.9 V, `2.2e-3` at 40 V and `1.8e-2` at 41 V.
    With the gate at its next step, `1.67 V`, the MOSFET conducts
    `0.36 mA` and its drain sits low enough for the diode to stay off;
    the other twelve instances at that drain and body bias agree within
    `2e-7`. The deck takes all three steps of the body and leaves that
    one instance out: 155 instances, 1,395 values, 1,226 above the
    floors within `3.0e-6`. `nfet_20v0` takes all three steps with
    every instance and agrees within `8.9e-6`.

The solve behind the resistors of a wrapper (`behind` in the comparison)
brackets the current between zero and the current that uses up the drain
bias, and where the drain bias is below 100 nV it has no bracket and takes
Newton's steps alone. At a drain port at the source potential the seed, the
current at the port biases, is the root, and its residual of zero sent the
solve to the half of an infinite bracket, a current the core refuses; it
now stops when the step leaves the current where it is. The decks of the
resistive wrappers no longer reach that point, since they leave the zero
step out; `a_drain_port_at_the_source_potential_is_its_own_solution` holds
the solve there on the `impact_ionisation.sp` card, with the resistance on
the drain, on the source and on both.

Of the 45,972 values 37,626 are above the floors, within `1.04e-4` at
`1e-3`: the 18 sky130 decks within `1.04e-4` and the 11 gf180mcu decks
within `8.4e-5`. The largest errors are `gds` at the drain's step of 0 V,
where the comparison takes the derivative across the swap of source and
drain; no `vth` is above `2.4e-9`. The decks need their PDK variable and
are skipped without it. Their copies hold the grid at the other corners
and temperatures ("The corners and temperatures of the grid" below).

`pinned_sky130_pfet_20v0_grid_body.sp` holds the third step of the body
of the p-channel device, the full reverse bias of the supply, on the 52
instances of the grid at that step: 468 values, 393 above the floors
within `6.6e-7`, a `gm`. At the 18 instances where `dnw2` conducts, the
drain at `-15 V` with the gate from `0 V` to `-6.67 V` and all thirteen
at the drain of `-20 V`, the deck gives the drain of the MOSFET as the
oracle solved it, above its source port, in a `* drain node:` line, and
the comparison evaluates the MOSFET there, with the drop of the channel
current across the source diffusion of the wrapper as in the solve
behind the resistors; they agree within `5.2e-7`. At the other 34 the
comparison solves the biases behind the drift resistor as on the grid
deck. The drain nodes are the oracle's solution of a circuit whose
diode the comparison leaves out, so these instances hold the equations
of the MOSFET at those biases and not the network of the wrapper. The
deck has its own copies at the other corners and temperatures, each with
the drain nodes of its own solution ("The corners and temperatures of
the grid" below).

### The corners and temperatures of the grid (ngspice-47, 2026-12-21)

[`models.md`](models.md) asks for the default grid at every catalogued
device, corner and temperature. Each `pinned_<pdk>_<device>_grid` deck is
repeated at the other corners its library gives the device, at 27 °C, and
at −40 °C and 125 °C at the default corner: `_ss`, `_ff`, `_sf` and `_fs`,
with `_tt_cold` and `_tt_hot` on sky130 and `_cold` and `_hot` on gf180mcu.
The three 20 V devices take the corners of their discrete corner files:
`nfet_20v0` has `fs`, `sf`, `leak` and `wafer`, `pfet_20v0` has `fs`, `sf`
and `leak`, and `nfet_20v0_nvt` has `fs` and `sf`; `leak` and `wafer` are
corner files beside the `tt` section of the library. `nfet_06v0_nvt` takes
the four process corners as well: the sections of the gf180mcu library set
its `u0`, `vth0`, `xl`, `xw` and oxide thickness, and at the first instance
of the deck the oracle prints `vth = -0.0916 V` at `typical` and
`-0.2883 V` at `ff`. A copy is its deck with the corner or the temperature
changed and nothing else, the same instances at the same biases, observed
alike; `the_default_grid_is_held_at_every_corner_and_temperature` holds
that for the 165 copies. It compares every line after the first, whole
and in order: the `.lib` line of a copy takes the section of its corner,
an `.include` line the discrete corner file of its corner and the `.temp`
line its temperature, and every other line is the deck's own. A copy
that reads a second section, a file outside the PDK or a second
temperature is refused; the reader of the comparison, which keeps the
last section, the files under the PDK variable and the last
temperature, would not see one
(`a_copy_of_a_grid_deck_changes_the_corner_or_the_temperature_alone`).
The DC core is unchanged.

| Copies | Decks | Instances | Values | Above the floors | Largest error |
|---|---|---|---|---|---|
| `ss` | 25 | 4,641 | 41,769 | 33,461 | `1.08e-4`, a `gds` of `esd_pfet_g5v0d10v5` |
| `ff` | 25 | 4,641 | 41,769 | 34,456 | `1.05e-4`, a `gds` of `pfet_01v8_lvt` |
| `sf` | 28 | 5,056 | 45,504 | 37,126 | `2.35e-4`, a `gmbs` of `nfet_06v0_dss` |
| `fs` | 28 | 5,056 | 45,504 | 37,187 | `1.06e-4`, a `gds` of `pfet_01v8_lvt` |
| `leak` | 2 | 260 | 2,340 | 2,058 | `6.8e-7`, a `gm` of `nfet_20v0` |
| `wafer` | 1 | 156 | 1,404 | 1,187 | `1.0e-6`, a `gm` of `nfet_20v0` |
| −40 °C | 28 | 5,056 | 45,504 | 36,443 | `1.53e-4`, a `gmbs` of `nfet_06v0_dss` |
| 125 °C | 28 | 5,056 | 45,504 | 37,985 | `1.15e-4`, an `isub` of `4.4e-12 A` of `nfet_20v0` |
| all | 165 | 29,922 | 269,298 | 219,903 | `2.35e-4` |

The 99 sky130 copies hold 17,988 instances, 131,230 of their 161,892
values above the floors, within `1.40e-4`, a `gds` of `pfet_01v8_lvt` at
−40 °C; the 66 gf180mcu copies hold 11,934 instances, 88,673 of 107,406
values above the floors, within `2.35e-4`. The tolerance is the `1e-3` of
`docs/models.md`, with its floors. Two things the oracle settled:

- **The drain diode of `nfet_20v0` conducts at `leak` and `wafer`.** With
  the drain at `20 V` and the body at `-20 V`, the diode `dndrain2` of the
  wrapper, which every deck of the device leaves out by name, sees its
  breakdown of 40 V wherever the device is off and its drain sits at the
  port ("The default grid at the catalogue's geometry" has the same on
  the native device). Its current through the drift resistor then lowers
  the drain of the MOSFET. Measured at that drain and body bias:

  | Corner | `Vgs` | `dndrain2` | `v(d1)` | `@m[id]` |
  |---|---|---|---|---|
  | `leak` | `0 V` | `183 µA` | `19.878 V` | `6.8e-35 A` |
  | `leak` | `1.67 V` | `154 µA` | `19.873 V` | `3.81e-12 A` |
  | `leak` | `3.33 V` | `2.0e-11 A` | `0.230 V` | `3.00 mA` |
  | `wafer` | `0 V` | `107 µA` | `19.862 V` | `8.9e-35 A` |
  | `wafer` | `1.67 V` | `89 µA` | `19.857 V` | `6.3e-32 A` |
  | `wafer` | `3.33 V` | `67 µA` | `19.848 V` | `4.31 µA` |
  | `wafer` | `5 V` | `2.0e-11 A` | `0.082 V` | `1.57 mA` |

  Where the device is off above the floor of the currents, the comparison
  at the drain of the port disagreed: `id = 3.823e-12 A` against
  `3.810e-12 A` at `leak` and `Vgs = 1.67 V` (`3.5e-3`), and
  `isub = 4.744e-8 A` against `4.631e-8 A` at `wafer` and `Vgs = 3.33 V`
  (`2.4e-2`). The two copies give the drain the oracle solved,
  `v(x<N>.d1)`, in a `* drain node:` line at the instances where the diode
  conducts, two at `leak` and three at `wafer`, as
  `pinned_sky130_pfet_20v0_grid_body.sp` does, and agree within `6.8e-7`
  and `1.0e-6`. As there, those five instances hold the equations of the
  MOSFET at those biases and not the network of the wrapper. The deck and
  its `fs`, `sf` and −40 °C copies name no drain node and agree within
  `9.8e-6`, a `vdseff` at that drain and body bias; the 125 °C copy agrees
  within `1.15e-4`.
- **The largest error is the stencil of the body conductance inside the
  floor of the DIBL coefficient.** The `2.35e-4` is the `gmbs` of
  `nfet_06v0_dss` at `sf` at `Vds = 6 V` and `Vgs = 1 V` with the body
  port at the source port, where the other eight quantities agree within
  `7.2e-8`. The wrapper is not the cause: a bare MOSFET of the card at the
  biases the oracle solved, `vds = 5.996677 V`, `vgs = 0.999808 V` and
  `vbs = -1.917e-4 V`, the drop of the channel current across the source
  block, prints the same `id` and `gmbs` to 14 digits. The card has
  `eta0 = 0` and `etab = -0.43`, so its DIBL coefficient
  `eta0 + etab Vbseff` is below `1e-4`, on the smooth floor the oracle
  gives it ("What the oracle settled for the threshold voltage"), at a
  reverse body bias under `0.233 mV`. Across that window the oracle's
  `gmbs` rises by a tenth:

  | `vbs` | `@m[gmbs]` |
  |---|---|
  | `-0.2917 mV` | `1.984417e-4 S` |
  | `-0.2417 mV` | `1.984526e-4 S` |
  | `-0.2117 mV` | `2.047726e-4 S` |
  | `-0.2017 mV` | `2.068563e-4 S` |
  | `-0.1917 mV` | `2.085565e-4 S` |
  | `-0.1817 mV` | `2.099620e-4 S` |
  | `-0.1417 mV` | `2.137037e-4 S` |
  | `-0.0917 mV` | `2.161644e-4 S` |
  | `-0.0017 mV` | `2.182315e-4 S` |
  | `+0.8083 mV` | `2.206954e-4 S` |

  The core takes the body conductance as a central difference of 10 µV
  wherever the difference of 10 nV agrees with it within `1e-3`, and the
  truncation of that stencil is `h² f'''/6`. The three values about the
  operating point give a third derivative of the current of
  `-2.9e3 A/V³`, so `-4.9e-8 S`, `2.35e-4` of the conductance: the error
  measured, `2.085075e-4 S` here against `2.085565e-4 S`. The source block
  puts the instances of this device with the body port at the source port
  inside the window, which the decks of the plain card, at a body bias of
  exactly zero, do not sample: `nfet_06v0` agrees within `5.2e-5`, a
  `gds`, at every corner and temperature, and `nfet_06v0_dss` shows
  `1.53e-4` at −40 °C and `6.5e-5` at `typical` and `ss` on the `gmbs` of
  such an instance. The stencil is not changed here; the error is under a
  quarter of the tolerance.

`pinned_sky130_pfet_20v0_grid_body.sp`, the third step of the body of
`pfet_20v0`, is repeated in the same way at `fs`, `sf` and `leak` and at
−40 °C and 125 °C: five more copies of its 52 instances, 2,340 values,
1,975 above the floors within `1.08e-6`, an `isub` at 125 °C. Where
`dnw2` conducts moves with the corner and the temperature, so a copy does
not take the drain nodes of its deck: each names the instances at which
the oracle's own solution has the diode conducting, at the node the
oracle solved there, `v(x<N>.d1)`. In every one of the six decks the
diode carries `5.2e-5 A` or more at the instances named and `3.1e-10 A`
or less at the others.

| Deck | Drain nodes | Drain of `-15 V`, gate | Drain of `-20 V`, gate | `dnw2` there | Above the floors | Largest error |
|---|---|---|---|---|---|---|
| `tt`, 27 °C | 18 | `0 V` to `-6.67 V` | `0 V` to `-20 V` | `1.2 mA` to `18.4 mA` | 393 | `6.6e-7`, a `gm` |
| `fs` | 14 | `0 V` to `-6.67 V` | `0 V` to `-13.33 V` | `53 µA` to `22.4 mA` | 400 | `9.4e-7`, a `gmbs` |
| `sf` | 19 | `0 V` to `-8.33 V` | `0 V` to `-20 V` | `0.34 mA` to `13.1 mA` | 389 | `7.5e-8`, a `gmbs` |
| `leak` | 14 | `0 V` to `-6.67 V` | `0 V` to `-13.33 V` | `53 µA` to `22.4 mA` | 400 | `9.4e-7`, a `gmbs` |
| −40 °C | 19 | `0 V` to `-8.33 V` | `0 V` to `-20 V` | `1.4 mA` to `26.7 mA` | 395 | `1.8e-7`, a `gmbs` |
| 125 °C | 11 | `0 V` to `-5 V` | `0 V` to `-10 V` | `0.31 mA` to `10.4 mA` | 391 | `1.08e-6`, an `isub` |

The corner file of `leak` differs from that of `fs` in `agidl_diff`
alone, and the two copies solve the same drain nodes. As on the deck, the
instances with a drain node hold the equations of the MOSFET at those
biases and not the network of the wrapper.
`the_default_grid_is_held_at_every_corner_and_temperature` holds the
instances each of the six decks names.

Reproduce with both PDK variables set:
`CAPSAICIN_BSIM4_REQUIRE_PDK=1 CAPSAICIN_BSIM4_DECK=_grid cargo test -p capsaicin --test bsim4_oracle`.

Still open on the grid: the network of the wrappers where their diodes
conduct, which the comparison leaves out.

### The pinned sky130 20 V devices (ngspice-47, 2026-12-19)

`nfet_20v0`, `nfet_20v0_nvt` and `nfet_20v0_zvt` are the 20 V n-channel
devices of the pinned library, with its native and its zero-threshold
variant. The entry point of the library does not load them: each comes in
discrete corner files beside its wrapper,
`sky130_fd_pr__<device>__<corner>_discrete.corner.spice`, which set the
corner's parameters and include the wrapper. A deck includes one of them
beside the `tt` section of the entry point, for the global parameters its
includes need alone: the entry point has no `leak` and no `wafer` section.
The base device has `tt`, `fs`, `sf`, `leak` and `wafer`, the zero-Vt one
`tt`, `fs`, `sf` and `leak`, and the native one `tt`, `fs` and `sf`. The
native and the zero-Vt cards are the base card with deltas ("The
non-saturation coefficient"), and their wrappers read the base device's
corner parameters: their decks include the base device's corner file
first.

Each wrapper is a card of the 4.5 line with one MOSFET, `m1 d1 g s b`, of
a size the instance's `w` and `l` do not reach: 29.41 µm by 2.95 µm on
`nfet_20v0`, 30 µm by 1.5 µm on the native device and 30 µm by 5 µm on the
zero-Vt one. The MOSFET has two squares of diffusion resistance on each of
its source and its drain (`nrd = nrs = 2`, `rsh = 1 Ω`), no junction area
or perimeter, `delvto = 0`, `rbodymod = 1` and `tempmod = 0`, and the
stress effect on, the three wrappers declaring `sa = 0` and `sb = 0`. A
behavioural resistor sits between the drain port `d` and the MOSFET's
drain, the node `d1`, with three parasitic diodes from the bulk: one to the
drain port, one to `d1` and one to the source. The resistor's law, in
our notation for the base wrapper (the exact implementation is the
[pinned wrapper](https://github.com/google/skywater-pdk-libs-sky130_fd_pr/blob/f62031a1be9aefe902d6d54cddd6f59b57627436/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__subcircuit.pm3.spice),
not reproduced here), with `W = w_n20vhv1`:

```
R = |  (1/W) · rdrift / (1 + vgdep·(Vgs − vth − vbdep·Vbs))
      · (1 + (|Vds + vth2 − min(Vd1s, 60)| / (hvvsat·(1 + hvvbdep·Vbs)))^avsat)  |
```

divided by the multiplier `m`, with no temperature coefficient of its own.
`Vd1s` is the voltage at `d1`, the node next to the MOSFET. The two
diodes on the drain side have half the drain area and perimeter each; the
source diode has the source area and the perimeter less the width.

`rdrift`, `vgdep`, `vth`, `vbdep`, `hvvsat` and `avsat` are parameters of
the wrapper, each its nominal value times `1 + tc1 (temper − 30) + tc2
(temper − 30)²` and a multiplier of the corner, with `temper` the circuit
temperature in °C; `vth2 = 0.1048 V`, `hvvbdep = −0.024906` and
`w_n20vhv1 = 29.41 µm` on the base device. At `tt` and 27 °C they are
`17824.316 Ω µm`, `0.0598830 V⁻¹`, `0.687721 V`, `−1.225054 V`, `3.51374 V`
and `0.937260`. The zero-Vt wrapper is the same with `vth2 = 0.5 V`, its
own coefficients and `avsat_mult = 0.984`. The p-channel wrapper
`pfet_20v0` has the shape too, with its saturation term multiplied by zero
and two n-well diodes (below).

What the oracle settled, recorded here and held by the decks:

- **The resistor is its expression at the node voltages.** The oracle turns
  the line into a current source, `v(d, d1)` over its expression, and at
  the operating point the drop over the resistor is the current through it
  times the expression at the node voltages the oracle prints: to `2e-15`
  relative at `tt` and 27 °C. At `Vds = Vgs = 20 V` the MOSFET's drain
  sits at `0.644828902 V`, the resistor is `1679.041 Ω` and `@m[id]` is
  `1.152751215e-2 A`; at `Vds = 0.5 V` with the same gate they are
  `0.071002782 V`, `329.097 Ω` and `1.303560026e-3 A`. The expression reads
  three voltages between ports and a fourth, `v(d1, s)`, at its own node
  next to the MOSFET, which is the quantity the solve is to find. `m = {m}`
  divides the resistor as it multiplies the MOSFET. The current through it
  is the drain current of the MOSFET and its substrate current, which is
  `1.2e-22 A` at 20 V.
- **`temper` is the circuit temperature.** The same law holds at −40 °C
  and 125 °C with `temper` the temperature of the deck. The reader binds
  `rdrift` and the other parameters by the expressions they are defined by
  ([`modelcard.md`](modelcard.md), `Binding::Temperature`), not by their
  values at 27 °C: with those the comparison was `2.3e-1` from the oracle
  on the cold deck.
- **Only the internal drain diode is neglected; the others may conduct.**
  The one diode the comparison leaves out is `dNDrain2`, at the node next
  to the MOSFET, exempted by name in each deck's `* open diode:` line. At
  `Vds = Vgs = 20 V` it is reverse biased and carries `6.6e-13 A`, and the
  GMIN of the MOSFET's own junctions `6.4e-13 A`: together `1.1e-10` of the
  drain current. The other two diodes are not exempted and some are
  forward biased at committed biases: in the base deck instance `x5` has
  its bulk 0.3 V above its source, which forward biases the bulk-to-source
  diode, and `x17` has its bulk at 0 V with the drain port at −0.1 V, which
  forward biases the bulk-to-drain-port diode. The decks establish
  agreement of the nine MOSFET observables within the committed tolerance
  at those points; they do not show that every diode is off. At
  `Vds = −0.5 V` the channel current lifts the node
  next to the MOSFET by less than the port falls on the native and the
  zero-Vt devices, whose resistance is the smaller, and `dNDrain2` is
  forward biased: an observable is then `4.1e-4` from the oracle on the
  zero-Vt card at −40 °C and `1.1e-3` on the native card at 125 °C, a
  `vth`. The base device keeps the node above ground there and holds
  within `2.3e-6`.
- **A deck ties the bulk to a source.** With the bulk floating, the
  leakage of the diodes lifts it by a few tenths of a volt and the gate
  term of the resistor, which reads `v(b, s)`, follows: `3e-3` on the
  current at `Vds = Vgs = 20 V`.

The model-card reader follows the resistor
([`modelcard.md`](modelcard.md), `ResolvedInstance::series`). It names the
node next to the MOSFET `SeriesResistance::TERMINAL` and asks the caller
for its potential; only the resistor next to the MOSFET may read it, since
beyond another resistor the node is neither a port nor the terminal. The
comparison decks name the internal drain diode `dNDrain2` of their own
wrapper in a `* open diode:` comment. This permits the comparison to
neglect its current at the measured biases. The reader otherwise counts
the diode as a branch. The comparison takes the resistance at the biases
the previous solve left, solves the biases behind it again, and moves the
drain the resistor reads to where it agrees with the drain solved, by the
secant method on their difference. The map from the drain read to the drain
solved is a contraction: the resistance falls as the drain rises and the
solved drain falls as the resistance rises, by less than the drain moved,
at a rate below `avsat`, 0.94 on the base card, where the saturation term
carries the resistance. So the secant takes a few solves where the plain
step would take hundreds. On the base device at `Vds = Vgs = 20 V` the
resistor starves the MOSFET, whose drain sits at `0.645 V` under
`Vdsat = 9.04 V`. The DC core is unchanged.

`pinned_sky130_nfet_20v0.sp` holds the nine quantities of 23 instances at
`tt` and 27 °C at `1e-3`, with the `docs/models.md` floors: the drain at
0.25 V, 0.5 V, 1 V, 5 V, 10 V, 15 V, 17.5 V and 20 V against a gate from
off to 20 V, in the linear region, at saturation, in moderate inversion
and in subthreshold; a reverse body bias of 10 V, 5 V and 2.5 V; a forward
body bias of 0.3 V; reverse operation at −0.1 V with the gate at 20 V and
at 10 V; and `m` of 2, 3 and 10. `pinned_sky130_nfet_20v0_nvt.sp` and
`pinned_sky130_nfet_20v0_zvt.sp` hold the same instances on their devices.
Their `_<corner>` copies hold them at the other corners of each device,
and their `_tt_cold` and `_tt_hot` copies at −40 °C and 125 °C. Of the
3,726 values 3,352 are above the floors, within `2.2e-5` at `1e-3`: the
seven base decks within `2.3e-6`, a `gmbs` at 125 °C, the five native ones
within `1.5e-5` and the six zero-Vt ones within `2.2e-5`, each family at
its largest on a `gmbs` at 125 °C. They need
`CAPSAICIN_PDK_SKY130` and are skipped without it.

The p-channel device `pfet_20v0` has the shape too (2026-12-20). Its
wrapper is a card of the 4.62 line, `30 µm` by `0.5 µm`, with `m1 d1 g s b`
and `ad=0 as=8.7e-12 pd=0 ps=60.58e-6 nrd=2 nrs=2` on a `rsh` of `1 Ω`.
The written zero drain area and perimeter would select the `1e-14 A`
diode of the oracle's 4.5.0 path; the 4.6.x path, which runs this card,
has none. The written source area and perimeter put a real junction at
the intrinsic source, behind `2 Ω`. Its saturation current is `3.1e-16 A` and the
forward body bias of the decks is `0.3 V`: the junction carries under
`2e-12 A` and its drop is below a nanovolt, where the core's estimate
holds it ("Junction current through a terminal resistance"). The card
writes the gate-induced source leakage parameters `agisl`, `bgisl`,
`cgisl` and `egisl`, whose leakage is part of the solve ("Gate-induced
drain and source leakage"), and the stress
parameters, which the wrapper does not switch on: it declares no `sa` and
`sb`. The resistor's gate and saturation terms are multiplied by zero,
so it is `(rdrift / 30 Ω µm) / m`, a constant at a temperature that reads
the voltage at its own node next to the MOSFET: `463 Ω` at `tt` and 27 °C.
The two n-well diodes `dnw1` and `dnw2` sit on the drain port and on the
node next to the MOSFET; the decks leave `dnw2` out by name.

`pinned_sky130_pfet_20v0.sp` holds the nine quantities of 23 instances at
`tt` and 27 °C at `1e-3`, with the `docs/models.md` floors: the 23
instances of the n-channel deck with its drain and gate sources negated,
the drain from `−0.25 V` to `−20 V`, a reverse body bias of `10 V`, `5 V`
and `2.5 V`, a forward body bias of `−0.3 V`, reverse operation at
`0.1 V` and `m` of 2, 3 and 10. Its `_fs`, `_sf` and `_leak` copies hold
them at the other corners of the device and its `_tt_cold` and `_tt_hot`
copies at −40 °C and 125 °C: six decks, 1,242 values, 1,109 above the
floors within `1.7e-6`, eight of them above `1e-6`, all at 125 °C. The
device has no `wafer` corner. They need `CAPSAICIN_PDK_SKY130` and are
skipped without it.

**The isolated devices (ngspice-47, 2026-12-21).** `nfet_20v0_iso` and
`nfet_20v0_nvt_iso` are the isolated 20 V n-channel devices, the base
card and the native one with deltas of their own, on 30 µm by 1.5 µm.
Each wrapper declares a fifth port, `sub` after `d g s b`, and puts a
diode `dDrnPsub` from it to the drain port, beside the three of the base
wrapper and the drift resistor; the MOSFET is `m1 d1 g s b` with
`ad = as = pd = ps = 0` and `nrd = nrs = 2`. The substrate diode carries
current between two ports, which their sources supply, so it never
reaches the MOSFET: leaving it out is exact. The internal drain diode
`dNDrain2` is left out as on the other devices. The decks tie `sub` to
the source. The comparison takes a line that calls a wrapper with more
than four ports by naming its nodes up to the model and its parameters
last. The entry point loads neither wrapper: the corner files of the
base device set the deltas of the isolated card and include its wrapper,
which includes `nfet_20v0_reverse_iso` in turn; the native isolated
device has three corner files of its own. The wrapper's own include of
the drain-diode models is commented out, so the decks include the two it
leaves out; the source diode's model comes with the base wrapper.

`pinned_sky130_nfet_20v0_iso.sp` holds the nine quantities of the 23
instances of the base deck at `tt` and 27 °C at `1e-3`, with the
`docs/models.md` floors; its `_fs`, `_sf`, `_leak` and `_wafer` copies
hold them at the other corners of the base device, and its `_tt_cold`
and `_tt_hot` copies at −40 °C and 125 °C.
`pinned_sky130_nfet_20v0_nvt_iso.sp` holds them at `tt`, and its `_fs`,
`_sf`, `_tt_cold` and `_tt_hot` copies at the other two corners and the
two temperatures. Of the 2,484 values, 2,213 are above the floors,
within `9e-6` at `1e-3`, each family at its largest on a `gmbs` at
125 °C in reverse operation. They need `CAPSAICIN_PDK_SKY130` and are
skipped without it.

**The cell `rf_nfet_20v0_nvt_withptap` (ngspice-47, 2026-12-21).** The
cell is `.subckt D G PSUB S` with two calls of `nfet_20v0_nvt`, `x0` and
`x1`, each `w = 30 µm`, `l = 1.5 µm`, with every terminal at a port; the
entry point does not load its file, so the decks include it beside the
corner files of the native device. Both MOSFETs share the four ports,
and each has the drift resistor of its wrapper between the drain port
and its own drain, which the comparison solves separately. At `tt` and
27 °C each prints the operating point of the single call of
`pinned_sky130_nfet_20v0_nvt.sp` at the same biases, to `1.3e-13`, the
`m` of 2, 3 and 10 on the cell's line included.
`pinned_sky130_rf_nfet_20v0_nvt_withptap.sp` holds the nine quantities
of both MOSFETs of the 23 instances at `tt` and 27 °C at `1e-3`, and its
`_fs`, `_sf`, `_tt_cold` and `_tt_hot` copies at the other corners and
temperatures: 2,070 values, 1,860 above the floors, within `1.5e-5`, a
`gmbs` in reverse operation at 125 °C. It needs `CAPSAICIN_PDK_SKY130`
and is skipped without it.

**The reverse-isolated device (ngspice-47, 2026-12-21).**
`nfet_20v0_reverse_iso` is the isolated device of an earlier card, which
the isolated wrapper includes for its card alone: `rdsw = 5237.3` with
`prwg = -0.26`, `prwb = 0.65788` and `prt = 9000`, `rdswmin = 0`, a
negative `k2`, `vsat = 9.71e4 m/s`, `u0 = 0.0753` and `alpha0 = 5e-5`.
Three things kept it out of the comparison, and none of them is an
equation: at 125 °C the bare card agrees with the core to `1e-10` at 36
biases, to a body bias of −10 V and a drain bias of 20 V. The oracle's
parameter check sets its `prwg` to zero at the geometry of every call,
the one the wrapper fixes (`Warning: Prwg = -0.26 is negative. Set to
zero.`, once per instance), and the comparison now confirms that check
for a library deck as for a flat one (the source/drain resistance,
above). Away from the card's `tnom` of 30 °C the temperature coefficient
takes `rdswmin` below zero, to −89 ohm·µm at 27 °C and −2078 at −40 °C,
and the oracle sets it to zero at that one geometry; the core does the
same where the check is confirmed (the series resistance, above). And
the card's impact ionisation lifts the intrinsic body by volts: at 125 °C
the instance at `Vds = 20 V`, `Vgs = 10 V`, `Vbs = -10 V` carries
`isub = 7.4 mA`, which leaves the body 0.185 V above the bulk, and at the
port biases the body equation has its root 5.3 V above them, beyond the
stationary point of its residual ("The root of the body equation"); the
solve of the body brackets that root, and the solve of the drain behind
the drift resistor steps back from the trial biases the guard of the body
junctions refuses on the way to the loaded point, which is held.

`pinned_sky130_nfet_20v0_reverse_iso.sp` holds the nine quantities of the
23 instances of the isolated device at the `tt` corner and 27 °C at
`1e-3`, with the `docs/models.md` floors; its `_fs`, `_sf`, `_leak` and
`_wafer` copies hold them at the other corners, and its `_tt_cold` and
`_tt_hot` copies at −40 °C and 125 °C: 1,449 values, 1,308 above the
floors, within `2.0e-5` at `1e-3`. The largest errors are at 125 °C on
the two instances in reverse operation, where the wrapper's diodes
conduct; the other six decks agree within `3.1e-7`. They need
`CAPSAICIN_PDK_SKY130` and are skipped without it.

Not held:

- The extracted cells without a subcircuit (`rf_nfet_20v0_withptap`,
  `esd_rf_nfet_20v0_hbm` and the like), whose MOSFETs sit between
  internal nodes.
- On the default grid ("The default grid at the catalogue's geometry"):
  the network of the wrapper of `pfet_20v0` beyond a body bias of half
  the supply, where the internal drain diode `dnw2` conducts past its
  breakdown of 31 V and lowers the drain of the MOSFET by up to 8.8 V
  at `Vbs = +20 V`, and of `nfet_20v0_nvt` at `Vds = 20 V`, `Vgs = 0 V`,
  `Vbs = -20 V`, where `dndrain2` does the same at the 40 V from the
  drain port to the body port, which lowers the drain of the MOSFET by
  0.13 V. Both are located and neither is a DC equation. The MOSFET of
  the p-channel device is held there at the oracle's own drain node
  (`pinned_sky130_pfet_20v0_grid_body.sp`), the deck of the native
  device holds 155 instances at the full body bias and leaves the one
  out.

### Other pinned sky130 devices (ngspice-47, 2026-12-17)

Further devices of the pinned sky130 library are held at the `tt`
corner and 27 °C, each with the instances of the deck of its 1.8 V
counterpart or at biases scaled to the device:

- `pinned_sky130_nfet_g5v0d10v5.sp`: the 22 instances of
  `pinned_sky130_nfet_01v8.sp` with the 0.15 µm and 0.25 µm lengths moved
  to 0.5 µm, the shortest the device is binned at, and the drain, gate
  and reverse body biases scaled by 2.5. The card writes `fprout =
  10.125`, the pocket-implant factor of (5.7.6), and `tvoff` as
  expressions that are zero at this corner. The nine quantities pass at
  `1e-3` and agree below `1e-4`.
- `pinned_sky130_pfet_01v8_lvt.sp`: the 23 instances of
  `pinned_sky130_pfet_01v8.sp` with the two shortest lengths moved to
  0.35 µm. Its bins write a nonzero numeric `tvoff`. The nine quantities
  pass at `1e-3` and agree below `1e-4`.
- `pinned_sky130_pfet_g5v0d10v5.sp`: the 22 instances of the n-channel
  deck with the drain, gate and body sources negated, at geometries chosen
  bin by bin. At the `tt` corner the oracle refuses the bins the n-channel
  deck reaches: `Fatal: Pclm = -2.34507 is not positive` on the 1 µm by
  0.5 µm device, and the cards around it carry a non-positive `vsat`, `u0`
  or `dsub`. The 1 µm devices move to 4 µm, the 2.5 µm device to 3.5 µm,
  the 1.1 µm device to 4.1 µm, the two-finger devices to 8 µm and the
  four-finger device to 16 µm; two fingers of 2 µm scale `pclm` below zero
  as well, and the wrapper defaults (`w = l = 1 µm`) lie in a refused bin.
  The nine quantities pass at `1e-3`, within `7.3e-7` (`gmbs` of the device
  at the forward body bias of 0.5 V). Before the DC core modelled the
  substrate-resistance network the 3.5 µm device had to stay at
  `Vds = -2.25 V` and the largest error was `1.7e-4`.

- `pinned_sky130_nfet_01v8_lvt.sp`: the 24 instances of
  `pinned_sky130_nfet_01v8.sp`. The device is binned from 0.15 µm, and
  every one-finger instance keeps its geometry: at the `tt` corner the
  core accepts every one-finger candidate probed in all 88 bins, and the
  oracle solves the deck. What the oracle refuses is a narrow finger at
  the shortest length, where the fitted width terms of the card take the
  mobility and the channel-length modulation below zero: `Fatal: u0 at
  current temperature = -0.0052531 is not positive` on `w = 1 µm`,
  `l = 0.15 µm` with two fingers, and `Fatal: Pclm = -0.361549 is not
  positive` on `w = 4 µm` with four fingers. The two-finger instances
  take 3 µm and the four-finger one 2 µm. The nine quantities pass at
  `1e-3`, within `2.6e-6`.
- `pinned_sky130_pfet_01v8_hvt.sp`: the 23 instances of
  `pinned_sky130_pfet_01v8.sp`, with the four-finger stress instance at
  4 µm instead of 8 µm, where the 2 µm fingers give `Fatal: u0 at current
  temperature = -0.0105285 is not positive`. Every one-finger instance
  keeps its geometry. The nine quantities pass at `1e-3`, within
  `5.9e-7`.
- The 16 V pair, `pinned_sky130_nfet_g5v0d16v0.sp` and
  `pinned_sky130_pfet_g5v0d16v0.sp`: 27 and 23 instances. The cards set
  `rdsmod = 1` and are binned to 0.7 µm and 2.2 µm lengths on the
  n-channel device and 0.66 µm and 2.16 µm on the p-channel one, with
  widths of 5 µm, 20 µm and 50 µm; the wrapper defaults (`w = l = 1 µm`)
  lie in no bin, so every instance gives its size. The p-channel
  instances are the n-channel ones with the drain, gate and body sources
  negated. Linear and saturation bias, reverse and forward body bias, the
  off state, subthreshold, every bin, fingers, the stress distances (both
  cards carry the stress effect), reverse operation and diffusion squares
  in series with the external resistances. The n-channel deck takes the
  drain bias to 10 V on the 0.7 µm device, the instances `x22` to `x24`
  to 12, 14 and 15 V at `Vgs = 10 V`, `x25` and `x26` to 12 V and 14 V at
  `Vgs = 5 V`, and `x27` to 16 V at `Vgs = 10 V`; the p-channel deck goes
  to 10 V on the 0.66 µm device, and `x22` and `x23` to 12 V and 16 V
  (below). The nine quantities pass at `1e-3`: within `1.3e-5` on the
  n-channel deck (`gmbs` of the reverse instance at `Vds = -0.5 V`) and
  `9.8e-6` on the p-channel one; the instances above 10 V agree within
  `7.7e-10`, and `x27`, added 2026-12-18 with the guard of the body
  junctions at the junctions' nodes, within `1.5e-5`. Before the DC core
  modelled the substrate-resistance network the n-channel deck stopped at
  7 V and its largest error was `1.2e-4`.

- `pinned_sky130_rf_nfet_01v8.sp`: the RF n-channel FETs, `rgatemod = 3`
  with `rdsmod = 1`, 28 instances. The library entry point carries the
  cores the fixed-size cells wrap (`sky130_fd_pr__rf_nfet_01v8_bM02`,
  `_bM02W3p00`, `_bM02W5p00` and the three `_bM04` ones), so the deck
  instantiates the calls of the 18 cells: `w = 1.65 µm` or the core's own
  3.01 µm and 5.05 µm, `l` of 0.15, 0.18 and 0.25 µm, `m = 2` or 4, and
  the cells' diffusion squares, 12 to 73 Ω of `rsh` in series with the
  external resistances (`rsw = rdw = 98.95` per junction width of a
  finger). The biases cycle over the cells; the first cell is taken at all
  seven, without squares and at `m = 1`. The oracle prints the MOSFETs'
  names in lower case (`msky130_fd_pr__rf_nfet_01v8_bm02`), so the harness
  finds an instance by a case-insensitive name. Each call carries the
  junction areas and perimeters of its cell, `ad = 0.231`, `pd = 1.93`,
  `as = 0.462` and `ps = 3.86` on the 1.65 µm, two-finger core, in the
  units the oracle takes them under the library's `scale` (2026-12-20;
  "The cells' junction geometry" below). The gate-resistance network
  carries no direct current.
  The nine quantities pass at `1e-3`, within `9.4e-7` on the `tt` deck and
  its four corner copies (`gmbs` of the 1.65 µm by 0.25 µm core at the
  forward body bias, X5), `3.5e-8` at −40 °C and `6.9e-9` at 125 °C, where all
  instances now take their full forward body bias (below). Before
  the calls carried the junction geometry the largest error was `6.9e-5`
  (`gmbs` of the first cell's core without squares, X27 and X28) and
  `1.18e-4` in the cold deck.

- `pinned_sky130_rf_pfet_01v8.sp`: the RF p-channel FETs, the counterpart
  of the n-channel deck on the cores `bM02` and `bM04` in the same nine
  bins, 28 instances. The cells write the same junction areas and
  perimeters, which each call carries as of 2026-12-20, and wider diffusion
  squares: `nrd = 240` and `nrs = 120` on the 1.65 µm, two-finger core,
  against `72.80` and `36.40` on the n-channel one. The card writes
  `rsw = rdw = 547.9` with a gate and a body dependence of the external
  resistance (`prwg = 0.1376`, `prwb = -0.3235`), where the n-channel card
  writes `prwg = 0`. The biases are those of the n-channel deck with the
  drain and gate sources negated and the body source positive for reverse
  body bias; the substrate current stays below `5e-10 A`. The nine
  quantities pass at `1e-3`: within `9.0e-7` on the `tt` deck and its four
  corner copies (`pinned_sky130_rf_pfet_01v8_<corner>.sp`), `1.5e-7` at
  −40 °C (`..._tt_cold.sp`) and `3.6e-9` at 125 °C (`..._tt_hot.sp`), which
  takes the forward body bias of −0.5 V (below). Before
  the calls carried the cells' junction geometry the largest error was
  `1.2e-4`, the `gmbs` of the 1.65 µm by 0.25 µm core at −40 °C, `Vds =
  -0.9 V`, `Vgs = -1.8 V` and `Vbs = -0.5 V` (`vth` `3.8e-5`), and that
  of its 0.15 µm bin `2.2e-5`: the oracle's fixed zero-area diode, which
  the omitted areas select ("A forward body bias at −40 °C" and "The
  cells' junction geometry" below).

- `pinned_sky130_rf_nfet_g5v0d10v5.sp`: the 5 V RF n-channel FETs, the
  cores `bM02`, `bM04` and `bM10` at 0.5 µm, the only length the device is
  binned at, in eight cards (the two-finger core in two bins, of 3.01 and
  5.05 µm; the others in three, to 7.09 µm), 18 instances. The cells
  write `m = 2`, `4` and `10`, diffusion squares of `17.33` to `40.44` and
  the junction areas and perimeters the calls carry (2026-12-20, "The
  cells' junction geometry" below). The card writes `rsw = rdw = 370` with
  `prwg = 0.048` and
  `prwb = 0.05626`, and a body network of another shape, `rbps`, `rbpd`
  and `rbpb` of `140 Ω` to `1000 Ω` per card (at `tt`; `rbpb` is
  multiplied by the corner parameter, 0.8 at `ff` and `sf` and 1.2 at `ss`
  and `fs`, so it is 560 Ω or 840 Ω on X3's card, where `rbps = rbpd =
  700 Ω`), where the 1.8 V RF cards write
  `0.001 Ω` and the standard cards `50 Ω`. The gate bias is 4.5 V, the
  reverse body bias −2 V and the forward body bias 0.5 V. The drain bias
  is 4.5 V at the mid gate overdrive, where the substrate current of the
  card peaks: `alpha0 = 1.447e-5` and `beta0 = 36.96` give 14.4 µA on the
  5.05 µm, ten-finger core at `Vds = 4 V` and `Vgs = 2.25 V` and 74.6 µA
  at `Vds = 4.5 V`, against 0.7 µA on the 3.01 µm one at `Vds = 4 V` and
  `Vgs = 4.5 V`; it is 4 V at the high and the low gate overdrive. The
  card's network lifts the intrinsic body by `16 Ω` times the current on
  the threshold, 1.2 mV at the peak, and the DC core models it ("The
  substrate-resistance network" below). Before it did, the deck had to
  stop at 3.5 V at the mid and low gate overdrive and its largest error
  was `1.1e-4`. The nine quantities now pass at `1e-3`, within `2.8e-8`
  on the `tt` deck. The `ss`, `ff`, `sf` and `fs` corners and −40 °C and
  125 °C repeat the instances
  (`pinned_sky130_rf_nfet_g5v0d10v5_<corner>.sp`,
  `..._tt_cold.sp` and `..._tt_hot.sp`): within `3.9e-8` at the corners,
  `3.6e-8` at −40 °C, where the substrate current of X3 rises to 0.11 mA,
  and `5.9e-5` at 125 °C, where the cell's junction carries 1.2 µA on X5
  at the forward body bias and moves its `gmbs` by that much (below);
  before the calls carried the junction geometry the last two were
  `8.5e-7` and `4.8e-8`.
- `pinned_sky130_rf_nfet_01v8_lvt.sp`: the `b` cores of the low-threshold
  RF n-channel FETs, the counterpart of `rf_nfet_01v8` on cards of their
  own, 26 instances. The ten cores the entry point carries, at their
  eighteen sizes: `bM02`, `bM02W3p00`, `bM04` and `bM04W3p00` at 0.15,
  0.18 and 0.25 µm, `bM02W5p00` and `bM04W5p00` at 0.15 µm, and the four
  `...W5p00L0p18` and `...W5p00L0p25` cores, which fix both sizes; at
  `m = 2` and `m = 4` with the biases cycling over them, then the first
  core at all seven biases and at `m = 1`. The library writes no
  fixed-size cell of this device with diffusion squares, so every
  instance sits at the fallback contact of 1000 S and the oracle prints
  its `conductance reset` warning for each. The nine quantities pass at
  `1e-3`: within `9.6e-6` at the corners (a `gmbs` of the forward body
  bias at `ss`), `9.3e-7` at −40 °C and `2.9e-7` at 125 °C. At −40 °C the
  forward body bias of 0.5 V puts 1.28 µA through the body source of
  `x12` and 0.44 µA through that of `x23`, and the intrinsic body sits
  0.19 mV below the applied bias, which the guard of the body junctions
  refused while the core did not model the junctions; the cold deck holds
  0.5 V since 2026-12-29.

The native and the ESD FETs (ngspice-47, 2026-12-18) are held the same
way, at the centre of every bin of the card. Each bin of these cards is one
size, so the wrapper defaults (`w = l = 1 µm`) lie in no bin and every
instance gives its size. The first bin is taken at nine biases, linear and
saturation bias, reverse and forward body bias, the off state and
subthreshold; every other bin in saturation; and the first bin again with two
fingers, with the stress distances and with diffusion squares on the wrapper.
The oracle solves every instance at every corner and temperature without a
warning, and no engine change was needed:

- `pinned_sky130_nfet_03v3_nvt.sp`: the 3.3 V native n-channel device, nine
  bins of 0.5 µm, 0.6 µm and 0.8 µm lengths at 0.42 µm, 0.7 µm, 1 µm, 4 µm
  and 10 µm widths, 21 instances, the biases of the 1.8 V deck scaled by
  1.83. The nine quantities pass at `1e-3`, within `9.6e-8` and, at −40 °C,
  `7.1e-6`.
- `pinned_sky130_nfet_05v0_nvt.sp`: the 5 V native n-channel device, eleven
  bins of 0.9 µm, 1 µm, 2 µm, 4 µm, 8 µm and 25 µm lengths at 0.42 µm,
  0.7 µm, 1 µm and 10 µm widths, 23 instances, the biases scaled by 2.5.
  Within `2.4e-7` and, at −40 °C, `3.8e-5`, the `vth` of the forward body
  bias.
- `pinned_sky130_esd_nfet_05v0_nvt.sp`: the ESD native 5 V n-channel device,
  which the model file of `nfet_05v0_nvt` includes beside its own card. Its
  three bins, 0.9 µm, 2 µm and 4 µm at 10 µm, print the values of the same
  sizes of `nfet_05v0_nvt` to the last digit; 15 instances, within `2.4e-7`
  and, at −40 °C, `3.8e-5`.
- `pinned_sky130_esd_nfet_01v8.sp`: the 1.8 V ESD n-channel device, three
  bins of a 0.165 µm length at 20.35 µm and 40.31 µm and of a 0.18 µm length
  at 5.4 µm, 15 instances at the biases of the 1.8 V deck. Within `2.0e-7`
  and, at −40 °C, `1.3e-5`.
- `pinned_sky130_esd_nfet_g5v0d10v5.sp` and
  `pinned_sky130_esd_pfet_g5v0d10v5.sp`: the 5 V ESD pair, eleven bins of
  0.55 µm and 1 µm lengths at 17.5 µm to 51 µm widths and of a 0.6 µm length
  at 5.4 µm on the n-channel card, eight bins of a 0.55 µm length at 14.5 µm
  to 26.5 µm on the p-channel one; 23 and 20 instances, the biases scaled by
  2.5 and negated on the p-channel card. Within `1.7e-5` on the n-channel
  decks, a `gmbs` of the forward body bias, and `4.0e-5` on the p-channel
  one, at −40 °C.

Of the 7,036 observables of these decks above the floors, nine are above
`1e-5`, all at the forward body bias, where the oracle's body junction
lowers the intrinsic body: on the ESD 5 V n-channel card at `Vds = 2.25 V`
and `Vgs = 4.5 V`, `@m[vbs]` is 0.4999922 V at 27 °C, with 0.62 µA in the
body source, and 0.498823 V at −40 °C, with 94.14 µA. The cold deck of that
card holds `x7` at 0.5 V, as the other five cold decks do (2026-12-29).

Two more standard wrappers are held the same way (ngspice-47, 2026-12-18),
at the centre of every bin, with no engine change. The entry point loads
both without a further `.include`: `corners/<corner>/specialized_cells.spice`
includes the corner file of the pass gate, which includes its card, and
`corners/<corner>/rf.spice` includes the discrete corner file of
`rf_pfet_01v8_mvt`, which includes the card of `pfet_01v8_mvt`.

- `pinned_sky130_pfet_01v8_mvt.sp`: the 1.8 V medium-threshold p-channel
  device, the core of the three `rf_pfet_01v8_mvt` cells, in two bins of a
  0.15 µm length at 1.68 µm and 0.84 µm widths; 16 instances. The biases are
  those of the `pfet_01v8` deck with the drain and gate sources negated: nine
  on the first bin, the second bin in saturation, two and four fingers, the
  two fingers with the stress distances of the RF cells (`sa = sb = 0.265 µm`,
  `sd = 0.28 µm`), other stress distances and diffusion squares. The nine
  quantities pass at `1e-3`: within `1.1e-6` at `tt`, `1.8e-6` at the other
  corners and `3.5e-8` at 125 °C; at −40 °C within `6.8e-5`, the `gmbs` of
  the forward body bias, where the body source of the oracle carries 0.85 µA
  and its `@m[vbs]` is 0.49999 V.
- `pinned_sky130_special_nfet_pass_lvt.sp`: the low-threshold n-channel
  pass gate, in one bin of a 0.15 µm length at a 0.30 µm width; 12
  instances, the nine biases of the 1.8 V deck, two stress distances and
  diffusion squares. The wrapper has no `nf`. Within `4.3e-5` at `tt`, the
  `gmbs` of the forward body bias of 0.5 V, where the body source of the
  oracle carries 31 nA; within `5.7e-6` at `ff` and `sf`, `2.9e-7` at `ss`
  and `fs`, `4.0e-7` at 125 °C and `5.5e-7` at −40 °C. At −40 °C the forward
  body bias of 0.5 V puts 2.29 µA through the body source of the oracle and
  its `@m[vbs]` is 0.49997 V; the cold deck holds `x7` there (2026-12-29).

Of the 1,764 values of these fourteen decks, 1,673 are above the floors.
Two are above `1e-5`: the `gmbs` of the forward body bias at −40 °C on
`pfet_01v8_mvt` and at 27 °C on `special_nfet_pass_lvt`.

Their `_bias` decks, `pinned_sky130_pfet_01v8_mvt_bias.sp` and
`pinned_sky130_special_nfet_pass_lvt_bias.sp`, take a grid of 40 biases on
the first bin, where `Vdseff` leaves `Vds` for `Vdsat`: the drain at 0.3 V,
0.6 V, 0.9 V, 1.2 V and 1.5 V, the gate at 0.6 V, 1.2 V, 1.5 V and 1.8 V,
and the body at 0 V and at a reverse bias of 0.9 V. Their `_<corner>`,
`_tt_cold` and `_tt_hot` copies repeat the grid. The fourteen decks hold
4,568 observables above the floors, within `1.8e-8` on `pfet_01v8_mvt` and
`1.0e-7` on `special_nfet_pass_lvt`, and none above `1e-5`.

**Every bin of the standard devices (ngspice-47, 2026-12-18).** The
`pinned_sky130_<device>_bins` decks hold one instance at the centre of
every bin of the seven binned standard devices, at saturation bias
(`Vds = Vgs = 1.8 V` on the 1.8 V devices and `4.5 V` on the 5 V pair,
`Vbs = 0`), with one finger and no stress distance: 180 bins of
`nfet_01v8` (nine lengths from 0.15 µm to 100 µm by twenty widths from
0.36 µm to 100 µm), 198 of `pfet_01v8_hvt`, 108 of `pfet_01v8`, 88 each
of `nfet_01v8_lvt`, `nfet_g5v0d10v5` and `pfet_g5v0d10v5`, and 48 of
`pfet_01v8_lvt`. The centre of a bin is the geometric mean of its edges in
each dimension, so that no instance sits on an edge. Their `_<corner>`,
`_tt_cold` and `_tt_hot` copies repeat every instance at the five corners
and at −40 °C and 125 °C. The oracle solves every instance at every
corner and temperature, and no engine change was needed. The nine
quantities pass at `1e-3`, with the `docs/models.md` floors: of the
48,182 observables above the floors, none is above `1e-6`. The largest
error is `6.2e-7`, the `gmbs` of the 0.625 µm by 0.164 µm `nfet_01v8`
device at `sf`, and the eleven `gmbs` of that device and of its two
neighbours in width above `1e-7` are the only ones above that mark. Per
device, the largest errors are `6.2e-7` on `nfet_01v8`, `3.4e-8` on
`pfet_01v8`, `4.7e-9` on `nfet_01v8_lvt`, `1.8e-8` on `pfet_01v8_lvt`,
`3.3e-8` on `pfet_01v8_hvt`, `3.0e-8` on `nfet_g5v0d10v5` and `2.0e-8` on
`pfet_g5v0d10v5`, and `vth` stays within `9e-11` on all seven. The decks
above reach these devices at 22 to 24 geometries chosen bin by bin; these
hold every bin of the card.

**Every bin at a low drain bias and at a low gate bias (ngspice-47,
2026-12-18).** The `pinned_<pdk>_<device>_bins_low_drain` and
`..._bins_low_gate` decks repeat the instances of the saturation decks at
two other points of the default grid of [`models.md`](models.md), laid
out on the supply of the saturation decks, each with the body at half of
that supply towards reverse bias: `low_drain` with the drain at a quarter
of the supply and the gate at the supply, and `low_gate` with the drain
at half of the supply and the gate at a third of it.

| Deck | 1.8 V devices | 5 V pair | gf180mcu 3.3 V cards |
|---|---|---|---|
| `_bins_low_drain` | `0.45 V`, `1.8 V`, `−0.9 V` | `1.125 V`, `4.5 V`, `−2.25 V` | `0.825 V`, `3.3 V`, `−1.65 V` |
| `_bins_low_gate` | `0.9 V`, `0.6 V`, `−0.9 V` | `2.25 V`, `1.5 V`, `−2.25 V` | `1.65 V`, `1.1 V`, `−1.65 V` |

The columns give `Vds`, `Vgs` and `Vbs`, negated on a p-channel card; the
supply of the 5 V pair is the 4.5 V of its decks. The `_<corner>` copies
and the cold and hot copies repeat them at the five corners and at −40 °C
and 125 °C. The two biases take every bin to
regions that the saturation bias does not reach. At the low drain bias
the long channels are in the linear region (the 26.46 µm by 44.72 µm bin
of `nfet_01v8`: `@m[vdsat] = 0.998 V` against `@m[vdseff] = 0.442 V`) and
the shortest sits at the knee of saturation (the first bin of
`nfet_01v8`: `@m[vdsat] = 0.416 V` at `Vds = 0.45 V`). At the low gate
bias the reverse body bias has raised every threshold, and at `tt` and
27 °C the gate is below it on the first bin of each 1.8 V device: by
0.30 V on `nfet_01v8` (`@m[vth] = 0.897 V`, `@m[vgsteff] = 5.8e-5 V`,
`@m[id] = 3.27 nA`), by 0.09 V on `nfet_01v8_lvt`, by 0.22 V on
`pfet_01v8` and by 0.40 V on `pfet_01v8_hvt` (`@m[id] = 1.81e-10 A`, and
`8.74e-13 A` at −40 °C). It is 0.24 V above it on the first bin of
`nfet_g5v0d10v5` (`@m[vth] = 1.259 V`, `@m[vgsteff] = 0.242 V`) and
0.14 V above it on the first bin of the gf180mcu `nfet_03v3`.
The oracle solves every instance at every corner and temperature without
a warning, and no engine change was needed. The nine quantities pass at
`1e-3`, with the `docs/models.md` floors. Of the 46,480 observables above
the floors at the low drain bias none is above `1e-6`: the sky130 decks
are within `9.04e-9` (a `gds` of `pfet_01v8_hvt` at −40 °C) and the
gf180mcu ones within `5.44e-7` (a `gds` of `nfet_03v3` at −40 °C). Of the
43,623 at the low gate bias none is above `1e-5`: the sky130 decks are
within `3.23e-8` (a `gm` of `nfet_01v8` at −40 °C), `pfet_03v3` within
`2.47e-7` and `nfet_03v3` within `3.36e-6` (an `id` of `1.05e-8 A` at
−40 °C). `vth` stays within `2.5e-11` on the 5,810 instances at either
bias, and no `isub` is above the floor at the low drain bias. At the low
gate bias many observables of `pfet_01v8_hvt` are below the floors: 839
of its 1,782 at −40 °C.

**Every bin at a forward body bias, in reverse operation and at mid
overdrive (ngspice-47, 2026-12-18).** The decks
`pinned_<pdk>_<device>_bins_forward_body`, `..._bins_reverse_operation` and
`..._bins_moderate` repeat the instances of the saturation decks at three
other biases of the family, on the same nine devices:

| Deck | 1.8 V devices | 5 V pair | gf180mcu 3.3 V cards |
|---|---|---|---|
| `_bins_forward_body` | `0.9 V`, `1.8 V`, `0.5 V` | `2.25 V`, `4.5 V`, `0.5 V` | `1.65 V`, `3.3 V`, `0.5 V` |
| `_bins_reverse_operation` | `−1.8 V`, `0 V`, `−1.8 V` | `−4.5 V`, `0 V`, `−4.5 V` | `−3.3 V`, `0 V`, `−3.3 V` |
| `_bins_moderate` | `1.8 V`, `0.9 V`, `0 V` | `4.5 V`, `2.25 V`, `0 V` | `3.3 V`, `1.65 V`, `0 V` |

The columns give `Vds`, `Vgs` and `Vbs`, negated on a p-channel card. In
reverse operation the external drain is the operating source, one supply
magnitude below the grounded external source on an n-channel card and
above it on a p-channel card (`vd1` is −3.3 V and +3.3 V on the gf180mcu
decks), and the body sits at the operating source, so that the saturation
bias is met with the drain and the source exchanged.
The `_<corner>` copies and the cold and hot copies repeat them at the five
corners and at −40 °C and 125 °C. No engine change was
needed. The nine quantities pass at `1e-3`, with the `docs/models.md`
floors: of the 147,009 observables above the floors none is above
`2.1e-5`. Per family, the 46,490 at the forward body bias are within
`3.9e-6`, the 50,064 in reverse operation within `2.1e-5` and the 50,455
at mid overdrive within `5.5e-7`; the fifteen above `1e-5` are all an
`isub` of the gf180mcu `nfet_03v3` card in reverse operation, with oracle
values from `1.0215e-12 A` to `1.1497e-9 A` (the current floor is
`1e-12 A`). Per device, the largest errors are
`2.0e-5` on `nfet_03v3`, `5.8e-6` on `pfet_03v3`, `3.9e-6` on
`pfet_01v8_lvt`, `6.2e-7` on `nfet_01v8`, `1.8e-7` on `nfet_g5v0d10v5`,
`1.5e-8` on `pfet_01v8_hvt`, `9.6e-9` on `pfet_01v8`, `5.5e-9` on
`pfet_g5v0d10v5` and `2.8e-9` on `nfet_01v8_lvt`. The sky130 forward body
decks also hold `ibs`, `ibd`, `gbs` and `gbd`: 22,344 values above the
junction floors, within `7.0e-11`.

What the oracle printed, recorded here and held by the decks:

- **Reverse operation is the forward operating point with the terminals
  exchanged.** At every bin, at the five corners and at −40 °C and
  125 °C, the nine quantities of the reverse-operation deck are those of
  the saturation deck: the 1,882 above-floor observables of the gf180mcu cards to
  every digit, and of the 48,182 above-floor observables of the sky130 devices 45,115 to every digit
  and the rest within `4.1e-13` (an `isub` of `nfet_g5v0d10v5`), the
  residual the back-to-back pairs of a `cM` core show above.
- **The forward body bias of the sky130 decks is 0.5 V** (2026-12-29), as
  on the first-bin decks of the family. They were written at 0.35 V while
  the core did not model the body junctions: at 0.5 V the guard then
  refused bins of the 0.8944 µm length of `nfet_g5v0d10v5` at `ff` and
  `sf` and a bin of `pfet_01v8_lvt` at `ff`. A single-device probe of the
  0.5422 µm by 0.8944 µm `nfet_g5v0d10v5` at `ff` (grounded source,
  `Vds = 2.25 V`, `Vgs = 4.5 V`, intrinsic body node
  `m.x23.msky130_fd_pr__nfet_g5v0d10v5#body`) shows what the junction
  moves. At 27 °C the node sits 7.76 µV, 0.215 µV and 0.036 µV below
  applied body biases of 0.5 V, 0.4 V and 0.35 V; at −40 °C the drops are
  1,176.7 µV, 13.258 µV and 1.318 µV. The core now solves the junction
  current through the body network, and every bin is held at 0.5 V.

**Every bin in the off state, in subthreshold and in the linear region,
and on two fingers (ngspice-47, 2026-12-19).** The decks
`pinned_<pdk>_<device>_bins_off`, `..._bins_subthreshold` and
`..._bins_linear` repeat the instances of the saturation decks at three
more biases of the family, with the body at the source, on the same nine
devices:

| Deck | 1.8 V devices | 5 V pair | gf180mcu 3.3 V cards |
|---|---|---|---|
| `_bins_off` | `1.8 V`, `0 V`, `0 V` | `4.5 V`, `0 V`, `0 V` | `3.3 V`, `0 V`, `0 V` |
| `_bins_subthreshold` | `1.8 V`, `0.3 V`, `0 V` | `4.5 V`, `0.75 V`, `0 V` | `3.3 V`, `0.55 V`, `0 V` |
| `_bins_linear` | `0.45 V`, `1.8 V`, `0 V` | `1.125 V`, `4.5 V`, `0 V` | `0.825 V`, `3.3 V`, `0 V` |

The columns give `Vds`, `Vgs` and `Vbs`, negated on a p-channel card. In
each subthreshold deck, the magnitude of `Vgs` is one sixth of the supply
used in its saturation deck. For the 5 V pair, the 4.5 V supply gives
`|Vgs| = 0.75 V`. The `_<corner>` copies and the cold and hot copies repeat
these biases at the five corners and at −40 °C and 125 °C. No engine
change was needed. The nine quantities pass at `1e-3` with the floors of
[`docs/models.md`](models.md). Of the 123,408 observables above the floors
none is above `1.2e-6` in relative error. Per family,
the 33,078 of the off state are within `3.5e-7`, the 43,850 of
subthreshold within `1.16e-6` (a `gm` of `nfet_03v3` at −40 °C) and the
46,480 of the linear region within `4.2e-7` (a `vdsat` of `nfet_03v3` at
`ff`). Per device, the largest errors are `1.16e-6` on `nfet_03v3`,
`3.1e-7` on `pfet_03v3`, `4.1e-7` on `nfet_01v8`, `3.0e-8` on
`nfet_01v8_lvt`, `2.8e-8` on `nfet_g5v0d10v5`, `2.5e-8` on `pfet_01v8`,
`3.5e-8` on `pfet_01v8_hvt`, `2.1e-8` on `pfet_01v8_lvt` and `1.5e-8` on
`pfet_g5v0d10v5`.

What the three biases hold, at the 830 bins of the nine cards, at the five
corners and at −40 °C and 125 °C (5,810 instances each):

- **The off state.** The drain current is above the `1e-12 A` floor at
  1,160 of the 5,810 instances. The largest are at 125 °C: `9.08e-7 A` on
  `pfet_01v8_lvt`, `3.86e-8 A` on `pfet_01v8`, `1.12e-8 A` on
  `nfet_01v8_lvt`, `5.40e-9 A` on `nfet_g5v0d10v5` and `1.23e-9 A` on
  `nfet_01v8`; `pfet_01v8_hvt` stays at `3.20e-11 A`. The five current and
  conductance observables are all below the floors at 2,420 instances,
  1,111 of them on `pfet_01v8_hvt`, and `gm` is above its floor at 3,390.
- **Subthreshold.** The gate is below the threshold the oracle prints at
  5,519 of the 5,810 instances, and above it at 291: at 109 of the 336
  instances of `pfet_01v8_lvt`, 120 of the 616 of `nfet_g5v0d10v5`, 44 of
  the 616 of `pfet_g5v0d10v5` and 18 of the 112 of `nfet_03v3`, at the
  corners and temperatures that lower the threshold. The drain current is
  above the floor at 4,162 instances, and reaches `1.08e-4 A` on
  `nfet_g5v0d10v5`, where the gate is above the threshold at 125 °C.
- **The linear region.** `@m[vdsat]` is above the drain bias at 5,506 of
  the 5,810 instances. At the other 304 a quarter of the supply lies past
  the knee: at 181 of the 1,260 instances of `nfet_01v8`, 113 of the 616
  of `nfet_01v8_lvt` and 10 of the 616 of `nfet_g5v0d10v5`. The drain
  current is between 0.42 and 0.96 of that of the saturation deck at the
  same bin.

**Two fingers.** `pinned_<pdk>_<device>_bins_fingers` holds the instances
at saturation bias, with `nf = 2`. The width is the total of the fingers,
as the saturation deck gives it, so that each instance stays in the bin of
that deck and each finger is half as wide; on the sky130 cards the stress
distances of the first-bin decks turn the stress effect on (`sa = 0.3 µm`,
`sb = 0.6 µm`, `sd = 0.4 µm`). The decks omit a bin across all seven
conditions if either DC entry point refuses it at any one of them. The
oracle solves all 63 decks. They cover 160 of the 180 bins of `nfet_01v8`, 79 of
the 108 of `pfet_01v8`, 70 of the 88 of `nfet_01v8_lvt`, the 48 of
`pfet_01v8_lvt`, 148 of the 198 of `pfet_01v8_hvt`, 77 of the 88 of
`nfet_g5v0d10v5`, 76 of the 88 of `pfet_g5v0d10v5` and the 16 of each
gf180mcu card. `fingers_decks_hold_every_bin_the_core_evaluates` checks
which sizes the two-finger decks cover and verifies that the seven parent
`_bins` decks hold the same sizes. For each omitted bin,
`fingers_decks_leave_out_bins_the_core_refuses_by_a_checked_parameter`
compares both entry points with ngspice on the same instance at the same
corner and temperature. The reference records either a solved operating
point or the fatal parameters from a single-instance probe. With the
verified PDK variables set, regenerate it with
`python3 capsaicin/tests/bsim4_decks/update_finger_omissions.py`.
[Single-instance measurements](../capsaicin/tests/bsim4_decks/finger_omissions.tsv)

The table counts **core refusals** over the 140 omitted bins. A bin counts
once under each named parameter seen across the seven conditions. For
128 bins the tally contains exactly one named parameter.
Set `CAPSAICIN_BSIM4_REPORT=1` to print the tally and the raw diagnostic
where the refusal does not match a measured fatal parameter.

| Device | Left out | `pclm` | `dsub` | `drout` | `u0` | `vsat` | `a2` | A stress factor |
|---|---|---|---|---|---|---|---|---|
| `nfet_01v8` | 20 | 7 | 3 | 3 | 4 | 8 | 0 | 0 |
| `nfet_01v8_lvt` | 18 | 5 | 6 | 1 | 3 | 3 | 0 | 0 |
| `nfet_g5v0d10v5` | 11 | 10 | 0 | 0 | 0 | 1 | 0 | 0 |
| `pfet_01v8` | 29 | 7 | 2 | 0 | 5 | 15 | 0 | 0 |
| `pfet_01v8_hvt` | 50 | 8 | 10 | 2 | 15 | 22 | 0 | 0 |
| `pfet_g5v0d10v5` | 12 | 1 | 2 | 1 | 0 | 8 | 0 | 0 |

Each of the 140 omissions has at least one condition where both core
refusals name a fatal parameter measured by ngspice, and no bin counts
under `a2`. On three `pfet_01v8_hvt` bins the geometry-scaled `a2` is not
positive on two fingers. ngspice-47 warns and clamps it to 0.01, and its
operating point solves in 13 of their 21 probes; the eight aborts name
`u0`, with `vsat` also fatal in two. Until the `a2` increment of #120
(2026-12-22) the core refused the three by `a2` wherever it reached that
check, the 13 solved probes included, and two of the bins were left out
on that disagreement alone. The core now clamps `a2` as the oracle does,
at the geometry the check confirms, and does what the oracle does at all
21:

| `pfet_01v8_hvt` total W × L (µm) | The oracle stops and both entry points refuse | Both solve |
|---|---|---|
| 0.3888 × 0.1643 | at `fs`, by `u0` | at the other six |
| 0.4762 × 0.2121 | at `tt` (27 °C, −40 °C and 125 °C), `ss` and `sf`, by `u0` | at `ff` and `fs` |
| 0.4762 × 0.1643 | at `ss` and `sf`: the oracle by `u0` and `vsat`, the core by `vsat` | at the other five |

Each of the three is still refused at one condition at least, so the
`_bins_fingers` decks, which hold a bin at all seven conditions or at
none, still leave them out, and
`fingers_decks_hold_every_bin_the_core_evaluates` finds no bin the core
evaluates everywhere outside them. The seven
`pinned_sky130_pfet_01v8_hvt_bins_fingers_a2` decks hold the 13 solved
operating points instead, each instance as the fingers deck of its corner
and temperature takes one: 117 values within `9.5e-10` at `1e-3` against
ngspice-47, the largest on a `gm` at `sf`.
`clamped_a2_decks_hold_the_bins_the_oracle_solves` holds the decks to the
measurements, and the coverage test requires the core's outcome to be the
oracle's at each of the 21 conditions. Reproduce, with
`CAPSAICIN_PDK_SKY130` set:
`CAPSAICIN_BSIM4_DECK=bins_fingers_a2 CAPSAICIN_BSIM4_REPORT=1 cargo test -p capsaicin --test bsim4_oracle operating_point_parameters_match_the_oracle -- --nocapture`.

For `dsub` and the stress guards, as for every other parameter, a core
message justifies omission only when the reference records the same fatal
parameter at that size and condition. For example,
ngspice solves `m9` of `stress_effect.sp` (two fingers on the `lod` card)
with `dsub = 0`, and also solves it with its original `dsub` and
`wkvth0 = −1.1e-5`. The core evaluates the first threshold but refuses
current at the DIBL floor. It evaluates both on the second card.
Since the `k2`/`eta0` increment of #120 (2026-12-19) every
shift of the threshold divides by the root of `Kstress_vth0² + 1e-9`,
even in the factor, and a threshold stress factor at zero or below is
held, not refused (`stress_effect_k2_eta0.sp`: 0, −1 and −0.1).

The ambiguous refusal `a non-positive stress factor or saturation velocity`
occurs on four omitted bins, at five bin/condition pairs. Single-instance
probes with ngspice-47 solve at all five, including the
`pfet_01v8` bin at `w = 5.9161 µm`, `l = 0.7071 µm` at `tt` and 125 °C
(`vth = 0.8052497 V`). Each of the four bins has a shared `vsat` refusal at
another condition. The comparison excludes the ambiguous refusal from the
named parameters.

The decks of the six devices held before pass
22,886 observables above the floors within `2.04e-5`, an `isub` of
`nfet_03v3` at `ff` whose oracle value is `5.84e-12 A`, just above the
floor, and the sky130 ones within `6.8e-8`; the 21 decks added with the
`drout` check pass 18,379 observables above the floors within `3.65e-7`.
On the gf180mcu cards, where the stress effect is off,
two fingers leave the threshold of the widest bin where it was and lower
that of the narrowest by 47.7 mV on `nfet_03v3` and 25.9 mV on
`pfet_03v3` at the `typical` corner and 27 °C, and the drain current, at
the same total width, is between 0.96 and 1.22 and between 0.98 and 1.32
of that of the saturation deck. On the sky130 cards the shift includes
stress. At `tt` and 27 °C the signed change in `@m[vth]` from one finger
to two ranges from −68 mV to +19 mV over the 77 bins of `nfet_g5v0d10v5`
and from −1118 mV to +99 mV over the 148 bins of `pfet_01v8_hvt`. The
largest drop is at a total width of 3.873 µm and a length of 0.1643 µm,
where the threshold crosses zero from +0.910325 V to −0.207498 V.

The three decks added with the `drout` check waited on it. With the bins
the core then refused left out, the oracle stopped their operating points
on a parameter the core did not check where the card gives `dsub`: at
`tt` and 27 °C, `Fatal: Drout = -0.32696 is negative.` on the
`w = 1.4549 µm`, `l = 0.2121 µm` bin of `nfet_01v8`, `-1.59147` on the
`w = 0.7332 µm`, `l = 0.1643 µm` bin of `nfet_01v8_lvt` and `-0.672343`
on the `w = 0.866 µm`, `l = 0.8944 µm` bin of `pfet_g5v0d10v5`. Every
sky130 card writes `dsub`, and the core checked `drout` only where the
card omits it. With the check ("A negative `drout`", above) the core
refuses those three bins by `drout` at every corner and temperature. Two
more bins of `nfet_01v8`, `w = 0.4673 µm` at `l = 0.7071 µm` and at
`1.4142 µm`, it refuses by `drout` at `ss` and `fs` alone, where the
oracle prints `Drout = -0.064889` and `-0.0109598` at `ss` and
`-0.148051` and `-0.0751536` at `fs`, and solves at `tt`. A second bin
of `pfet_g5v0d10v5`, `w = 0.866 µm` at `l = 1.4142 µm`, has a negative
`drout` as well: at `tt` and 27 °C the oracle stops on it with
`Fatal: Pclm = -0.273623 is not positive.` and
`Fatal: Drout = -0.657807 is negative.`, and the core names `pclm`, the
first of its checks to fail. The following bins also have matching
diagnostics at the named condition. At `ss`, the oracle reports
`Fatal: Dsub = -0.025468 is negative.` on the `w = 3.873 µm`,
`l = 0.7071 µm` bin of `nfet_01v8` and `Fatal: Vsat at current
temperature = -20189.4 is not positive.` on the `w = 0.866 µm`,
`l = 0.5477 µm` bin of `pfet_g5v0d10v5`. At `fs` it reports
`Fatal: u0 at current temperature = -0.0248656 is not positive.`
on the `w = 0.6248 µm`,
`l = 0.1643 µm` bin of `nfet_01v8`.

**The stress effect of the two wrappers.** The `pfet_01v8_mvt` card carries
the stress effect: `kvth0 = 3.29e-8`, `ku0 = 4.5e-8` and `kvsat = 0.5`, with
`saref = sbref = 1.04 µm`. On the 1.68 µm by 0.15 µm device, `sa = 0.3 µm`
and `sb = 0.6 µm` move `@m[vth]` from 60.6 mV to −8.6 mV at `tt` and from
−217.6 mV to −286.8 mV at `ff`: a shift of −69.2 mV at both corners, and
the drain current rises by 6.1 % and 4.9 % at `Vds = Vgs = −1.8 V`. The
`special_nfet_pass_lvt` card writes `kvth0 = 7.9e-9`, `ku0 = −2.7e-8` and
`kvsat = 0.2`, but its wrapper declares `sa`, `sb` and `sd` and passes none
of them to the MOSFET: `sa = 0.3 µm` and `sb = 0.6 µm` leave `vth` and `id`
the same to the last digit, at `tt` and at `ff`.

**The stress effect of these cards.** The two nvt FETs carry the stress
effect: `models/parameters/invariant.spice` gives `nfet_03v3_nvt` a
`kvth0` of `-2e-9`, a `ku0` of `-3e-8` and a `kvsat` of `0.3`, and
`nfet_05v0_nvt` a `kvth0` of `-7e-9`, a `ku0` of `-3e-8` and a `kvsat` of
`0.4`, and the cards write them as sums with those parameters. With
`sa = 0.3 µm` and `sb = 0.6 µm` the threshold of the 10 µm by 0.5 µm
`nfet_03v3_nvt` falls by `4.0 mV` and its current by 1.1 % at `Vds = Vgs =
3.3 V`. On the 10 µm by 2 µm `nfet_05v0_nvt` (`x21` compared with `x2`),
the threshold falls by `5.80 mV` and the drain current by 0.17 % at
`Vds = Vgs = 4.5 V`. Both corners, `tt` and `ff`, give these shifts to the
precision shown. `esd_nfet_05v0_nvt` takes the coefficients of
`nfet_05v0_nvt` through the parameters the model file includes and shows
the same shifts (`x13` compared with `x2`). The other three
ESD cards write no stress coefficient: on them `sa = 0.3 µm` and
`sb = 0.6 µm` leave `vth` and `id` the same to the last digit, at `tt` and
at `ff`.

**The other corners and temperatures (ngspice-47, 2026-12-18).** Every
device of this section is also held at the `ss`, `ff`, `sf` and `fs` corners
and at −40 °C and 125 °C, 70 °C below and 95 °C above the `tnom` of 30 °C of
the cards: `pinned_sky130_<device>_<corner>.sp`, `..._tt_cold.sp` and
`..._tt_hot.sp` repeat the instances of the `tt` deck at 27 °C, with no
engine change. The largest errors of the eight devices are `6.0e-5` on
`nfet_01v8_lvt`, `1.0e-4` on `nfet_g5v0d10v5`, `2.5e-5` on
`nfet_g5v0d16v0`, `4.6e-5` on `pfet_01v8_hvt`, `1.2e-5` on
`pfet_01v8_lvt`, `4.4e-5` on `pfet_g5v0d10v5`, `1.0e-5` on
`pfet_g5v0d16v0` and `1.18e-4` on `rf_nfet_01v8` (2026-12-18, after the
guard of the body junctions took the junctions' nodes). Of the 33 relative
errors above `1e-5` in their 48 decks, 31 occur where the body junction is
forward-biased. They comprise 19 `gmbs`, five `vth`, three `id`, three
`vgsteff` and three `gds`. The `vgsteff` and `gds` errors occur at X12 and
X23 in the cold `rf_nfet_01v8` deck. At X12 they are `3.202e-5` and
`3.386e-5`, respectively. See “A forward body bias at −40 °C” below for
the effect of the oracle's body junction. The two others are the `gmbs` of
X23, at 14 V, in the `ff` and `sf` decks of the 16 V n-channel device,
`2.5e-5` and `1.0e-5`: there the junction at its node carries `0.17 µA`
and `0.05 µA`. The `rf_nfet_01v8` errors are gone since its decks carry
the cells' junction geometry (2026-12-20): the seven decks of that device
are within `1.2e-5`, and its cold deck takes X5 at 0.5 V again ("The
cells' junction geometry" below).

Two adaptations keep the unmodelled body junction from moving the
intrinsic body by more than the guard's `1e-4 V`:

- **The reduced biases are gone (2026-12-29).** The cold decks took 0.35 V
  in place of a forward body bias or a reversed drain bias of 0.5 V
  wherever the junction then conducted, and the hot decks of the 1.8 V RF
  cards did so on three instances each. All sixteen of those decks now
  take 0.5 V and hold `ibs`, `ibd`, `gbs` and `gbd` beside the channel
  quantities.
- On the 16 V n-channel device the `ff`, `sf` and cold decks hold the
  instance `x24`, at 15 V, where the substrate current lifts the intrinsic
  body to 1.62 V, 1.54 V and 0.96 V and the junction at its node carries
  3.0 mA, 1.8 mA and 37 µA. They run under `.options reltol=1e-8`: at the
  default tolerance the oracle stops short of the solution of a lifted
  body. On `ff` it then prints `vth = 0.262283 V` and `gmbs = 1.368e-5 S`
  where the converged run and the core give `0.261741 V` and `6.93e-6 S`.
  The instance `x27`, at 16 V, was left out of the three decks until
  2026-12-29. It is held now: the lift is 2.51 V, 2.40 V and 1.60 V and the
  junction at its node carries 18.6 mA, 16.7 mA and 8.2 mA; the core agrees
  within `5.4e-7` (a `gmbs` of the `sf` deck) and every other value of the
  instance within `3e-10`.
- Over the eighteen decks changed here, 33,321 values are above the
  floors, 9,252 of them junction values: the channel quantities are within
  `1.6e-6` (the `gmbs` of the pass gate at the forward body bias) and the
  junction values within `4.5e-9`, at `1e-3`.

All of them need `CAPSAICIN_PDK_SKY130` and are skipped without it. Not
held: the extracted 20 V cells ("The pinned sky130 20 V devices"); and
the four other special devices the entry point
loads, which are BSIM3 cards (`level = 49`, `version = 3.2`, at the pin) and
outside this model.

**The cells with series resistors (ngspice-47, 2026-12-18).** Fifteen `aF`
cells put a gate, a drain and a source resistor and three capacitors
around a standard wrapper: seven of `rf_nfet_01v8_lvt` around
`nfet_01v8_lvt`, five of `rf_pfet_01v8` around `pfet_01v8` and three of
`rf_pfet_01v8_mvt` around `pfet_01v8_mvt`, all three `rdsmod = 0` cards,
with two to eight fingers, the stress distances of the RF cells where the
card carries the effect, and the cell's junction areas and perimeters.
The entry point carries them all: `models/all.spice`, which
`sky130.lib.spice` includes, includes the five RF cell files. Their
resistors, in ohms at `tt`, are:

| Cell | `rd` | `rs` |
|---|---|---|
| `rf_pfet_01v8_mvt_aF02W1p68L0p15`, `rf_pfet_01v8_aF02W1p68L0p15` | 154 | 76 |
| `rf_pfet_01v8_mvt_aF02W0p84L0p15`, `rf_pfet_01v8_aF02W0p84L0p15` | 306 | 152.5 |
| `rf_pfet_01v8_mvt_aF04W1p68L0p15`, `rf_pfet_01v8_aF04W1p68L0p15` | 78 | 50.6 |
| `rf_pfet_01v8_aF02W5p00L0p15` | 50 | 24 |
| `rf_pfet_01v8_aF02W3p00L0p15` | 78 | 38.5 |
| `rf_nfet_01v8_lvt_aF02W0p42L0p15` | 195 | 95.8 |
| `rf_nfet_01v8_lvt_aF02W0p84L0p15` | 97 | 48 |
| `rf_nfet_01v8_lvt_aF04W0p84L0p15` | 50 | 32 |
| `rf_nfet_01v8_lvt_aF04W3p00L0p15` | 14 | 8 |
| `rf_nfet_01v8_lvt_aF02W3p00L0p15` | 26 | 12 |
| `rf_nfet_01v8_lvt_aF08W0p84L0p15` | 24.9 | 19.2 |
| `rf_nfet_01v8_lvt_aF08W3p00L0p15` | 7 | 4.8 |

What the oracle settled, recorded here and held by the decks:

- **The drops.** The channel current crosses the source resistor and,
  with the substrate current, the drain resistor; the gate resistor
  carries no direct current, so the intrinsic gate sits at the terminal.
  At `Vds = Vgs = -1.8 V`, 27 °C and `tt`, the `aF02W0p84L0p15` cell of
  `rf_pfet_01v8_mvt` prints `@m[id] = 4.332338372e-4 A`, its source node
  `x1.3` at `-6.606816e-2 V`, which is 152.5 ohm times that current, and
  its drain node `x1.1` at `-1.667430 V`, the terminal less 306 ohm times
  it; `@m[vth]` is `-9.68 mV` against `-58.66 mV` of the wrapper at the
  port biases, because the drop forward-biases the body by 66 mV. The
  resistors are not scaled by the library's `.option scale=1.0u`. Against
  the wrapper at the port biases the drops lower the current by 10.7 %
  on that cell, by 5.6 % on the `aF02W0p84L0p15` cell of `rf_nfet_01v8_lvt`
  (`8.830774094e-4 A` against `9.350639645e-4 A`) and by 0.5 % on the
  `aF02W1p68L0p15` cell of `rf_pfet_01v8`.
- **The parsing mode.** The cells are binned on the width per finger,
  which the oracle does under HSPICE compatibility alone, the setting
  sky130's own `spinit` selects. In its default mode the `aF02W1p68L0p15`
  cell of `rf_pfet_01v8_mvt` falls outside every card (`could not find a
  valid modelname`) and the `nfet_01v8_lvt` cells take cards the
  parameter check refuses (`Fatal: Drout = -4.71346 is negative`). Their
  decks carry `* ngbehavior: hsa`: `update_expected.sh` runs the oracle
  for them from a `.spiceinit` that selects the mode, and the comparison
  reads their library with the reader's `Hspice` rule.

The model-card reader follows each terminal of the MOSFET from the node
it sits on through the linear resistors of the wrappers to the port of
the instance ([`modelcard.md`](modelcard.md), `ResolvedInstance::series`),
and the comparison solves the MOSFET's biases behind the resistors by
Newton's method on the channel current; the DC core is unchanged. Three
decks hold the cells: `pinned_sky130_rf_nfet_01v8_lvt_af.sp` (14
instances), `pinned_sky130_rf_pfet_01v8_af.sp` (12) and
`pinned_sky130_rf_pfet_01v8_mvt.sp` (10), each with the biases cycling
over the cells, the first cell at the other biases and the first cell in
reverse operation, its drain port at ground; their `_<corner>` copies and
their `_tt_cold` and `_tt_hot` copies repeat them; on `rf_pfet_01v8_mvt`
the three cells are all taken at saturation. The nine quantities pass at
`1e-3`, with the `docs/models.md` floors: of the 2,161
observables above the floors none is above `1.5e-6` below 125 °C
(`4.0e-7` on `rf_nfet_01v8_lvt`, `3.0e-7` on `rf_pfet_01v8` and
`1.5e-6` on `rf_pfet_01v8_mvt` at the corners, and `1.7e-8`, `1.2e-8` and
`7.5e-9` at −40 °C), and the reverse instances agree within `2.4e-8`. The
37 above `1e-5` are all at 125 °C at the forward body bias of 0.5 V,
where the oracle's body junction carries a current the DC core does not
model: `3.2e-4` on a `gmbs` of the first cell of `rf_pfet_01v8_mvt`,
whose body source carries 0.32 µA, and `1.4e-4` on both other decks, whose
body sources carry 2.5 µA and 0.80 µA (`rf_nfet_01v8_lvt`) and 0.93 µA
and 0.54 µA (`rf_pfet_01v8`). At 27 °C the same instances carry 6.3 nA
or less. The junction current also crosses the cell's resistors, which
the comparison does not estimate.

The `_bias` decks, `pinned_sky130_rf_nfet_01v8_lvt_af_bias.sp`,
`pinned_sky130_rf_pfet_01v8_af_bias.sp` and
`pinned_sky130_rf_pfet_01v8_mvt_bias.sp`, take every cell at the seven
biases and the first cell in reverse operation with its gate port at
+3.3 V for the n-channel cell and −3.3 V for the p-channel cells, at the
same corners and temperatures, with the forward body bias of 0.5 V kept at −40 °C: 50, 36 and 22 instances. Their 6,480 observables
above the floors pass within `4.0e-7`, `3.0e-7` and `1.5e-6` at the
corners and within `1.7e-8`, `1.5e-8` and `9.7e-9` at −40 °C, and the
reverse instances within `7.4e-9`, `4.2e-9` and `2.1e-8`. At 125 °C the
forward body bias of 0.5 V leaves 40, 38 and 19 values above `1e-5`, each
on one of the cells at that bias, within `1.4e-4`, `2.5e-4` and `3.2e-4`:
the same junction current as above.

The oracle stops on the narrow fingers above during its parameter check,
after the geometry scaling, and the core refuses the same instances by the
same parameter (`u0` at the temperature of evaluation, `pclm`), as
"Degenerate card values" records. The earlier observation that the oracle
refuses many bins of these two devices came from decks whose finger
instances carried the refusal; with one finger per instance the oracle
solves both decks, and the centre of every bin of each card, 88 and 198
instances, at the five corners and at −40 °C and 125 °C
(`pinned_sky130_nfet_01v8_lvt_bins.sp` and
`pinned_sky130_pfet_01v8_hvt_bins.sp`, above).

**The cells that put wrappers back to back (ngspice-47, 2026-12-18).**
Besides the fifteen cells with resistors, the two RF devices ship one file
per cell, and the entry point loads only those that share a name with a
cell of its own, the cells with resistors. Of the other files, 57 declare a
cell of two to eight calls of a standard wrapper and nothing else, one call
written drain at the source port for each written drain at the drain port:
26 of `rf_nfet_01v8_lvt` (nine `aF` and seventeen `aM`) and 31 of
`rf_pfet_01v8` (eleven `aF`, eighteen `aM` and the two `hcM04`), around
`nfet_01v8_lvt` and `pfet_01v8`, both `rdsmod = 0` cards. `aF08` holds
eight MOSFETs, `aF06` six, `aF04`, `aM04` and `hcM04` four and `aF02` and
`aM02` two.

What the oracle settled, recorded here and held by the decks:

- **The names and the values.** The MOSFETs of a call are
  `m.x1.x0.msky130_fd_pr__nfet_01v8_lvt`, `m.x1.x1...`: the call's element
  name between the instance and the MOSFET, as `ngspice_name` builds it
  from `calls`. The two MOSFETs of a pair print the same nine quantities,
  to the last digit or within one unit of the fifteenth (334 of the 8,001
  pairs of values differ there, on the iteration of the body network): the
  oracle reports each relative to its operating source, so the call written
  drain at the source port prints the forward call's values while it
  conducts in reverse. Every pair is therefore a comparison of the core's
  forward and reverse paths at one bias.
- **The ports.** The per-cell files of `rf_pfet_01v8` write their ports
  `BULK DRAIN GATE SOURCE` and those of `rf_nfet_01v8_lvt`
  `DRAIN GATE SOURCE SUBSTRATE`. The reader follows each terminal of each
  MOSFET through its call to the port of the cell
  ([`modelcard.md`](modelcard.md), `ResolvedInstance::series`), and the
  comparison takes the terminal's bias at that port; a deck's line wires
  the cell's ports in their own order.
- **The size on the call.** The files write the size on the call in the
  library's unit, `w=420000u l=150000u` under `.option scale=1.0u`, with
  one finger, and the cells bin on the width per finger as the cells with
  resistors do, so their decks carry `* ngbehavior: hsa`.
- **A redefinition is ignored.** A per-cell file whose name the entry
  point also defines does not give the cell of the file: the oracle warns
  `redefinition of .subckt ..., ignored` and keeps the first definition,
  the one with the resistors. Those twelve names (seven of
  `rf_nfet_01v8_lvt`, five of `rf_pfet_01v8`) and the one of
  `rf_pfet_01v8_mvt` are held by the decks above.
- **What stays out.** `aM02W5p00L0p25` of `rf_nfet_01v8_lvt` declares
  `GATE` as its only port and connects its pair between two internal
  nodes, and `mcM04W5p00L0p15` of `rf_pfet_01v8` connects the bulk of its
  four wrappers to a node of its own, `w_n10_0#`, under a fourth port,
  `Bulk`, that nothing meets. The `cM` cores and the other `mcM04` cell
  are held below.

The model-card reader gained `Library::resolve_each`, which returns every
MOSFET below an instance in the order the subcircuits write them
(`Library::resolve` is the first), and the comparison evaluates each at
the biases of the ports its own call is wired to; the DC core is
unchanged. Two decks hold the cells:
`pinned_sky130_rf_nfet_01v8_lvt_back_to_back.sp` (the 26 cells and the
first at all seven biases and in reverse operation: 34 instances, 118
MOSFETs) and `pinned_sky130_rf_pfet_01v8_back_to_back.sp` (31 cells, 39
instances, 136 MOSFETs), with the biases cycling over the cells as the
decks with resistors take them; their `_<corner>` copies and their
`_tt_cold` and `_tt_hot` copies repeat them. The nine quantities pass at
`1e-3`, with the `docs/models.md` floors: of the 15,122 observables above
the floors none is above `1e-5`, and 25 are above `1e-6`, all a `gmbs` at
the forward body bias or a `gds` of the off state, below `1e-10 S`. The
n-channel decks are within `2.6e-6` at `fs` (a `gmbs` at the forward body
bias), `2.0e-6` at `ss`, `1.2e-6` at `tt`, `ff` and `sf`, `3.0e-7` at
−40 °C and `5.3e-7` at 125 °C; the p-channel decks within `1.4e-6` at
`sf`, `1.2e-6` at `ss` and at −40 °C, `9.7e-7` at `ff`, `8.9e-7` at `fs`
and `6.5e-7` at 125 °C. Both cold decks take the forward body bias of 0.5 V. The
reverse instances agree within the same bounds.

Their `_bias` decks, `pinned_sky130_rf_nfet_01v8_lvt_back_to_back_bias.sp`
(the 26 cells at the seven biases and the first in reverse operation: 183
instances, 716 MOSFETs) and `pinned_sky130_rf_pfet_01v8_back_to_back_bias.sp`
(31 cells, 218 instances, 842 MOSFETs), with their `_<corner>` copies and
their `_tt_cold` and `_tt_hot` copies, take every cell at every bias:
92,260 observables above the floors, none above `1e-5`. The n-channel
decks are within `2.6e-6` at `fs` and `2.0e-6` at `ss` (a `gmbs` at the
forward body bias), `1.2e-6` at `tt`, `ff` and `sf`, `9.2e-7` at −40 °C
and `5.4e-7` at 125 °C, and the p-channel decks within `1.5e-6` at `sf`,
`1.4e-6` at −40 °C, `1.2e-6` at `ss`, `1.1e-6` at `ff`, `9.0e-7` at `fs`
and `7.9e-7` at 125 °C; the 91 values above `1e-6` are a `gmbs` at the
forward body bias or a `gds` of the off state.

**The `cM` cores and the `mcM04` cell (ngspice-47, 2026-12-18).** Nineteen
other per-cell files of the two RF devices put every terminal of every
wrapper at a port. `rf_nfet_01v8_lvt` ships eighteen `cM` cores around
`nfet_01v8_lvt`, `cM02` and `cM04` at `W1p65`, `W3p00` and `W5p00` and at
`L0p15`, `L0p18` and `L0p25`: a `cM02` file holds four calls and a `cM04`
file six, in an order that differs from file to file. Each is a pair back
to back, one call written drain at the source port for the other at the
drain port (two pairs in `cM04`), beside two dummies with their gate, and
one more terminal, at the substrate port: `SOURCE SUBSTRATE SUBSTRATE
SUBSTRATE` and `SUBSTRATE SUBSTRATE SOURCE SUBSTRATE`. The cores take the
length of the cell and the dummies 0.15 µm, at the cell's width.
`rf_pfet_01v8` ships the `mcM04W3p00L0p15` cell, four calls of `pfet_01v8`
at 3.01 µm by 0.15 µm, two written drain at the drain port and two drain
at the source port, with its ports written `DRAIN GATE SOURCE BULK`, in
the order of a MOSFET's terminals where the device's other per-cell files
write `BULK DRAIN GATE SOURCE`; its sister `mcM04W5p00L0p15` writes a
fourth port `Bulk` that none of its calls meets.

What the oracle settled, recorded here and held by the decks:

- **The names and the values.** The MOSFETs are `m.x1.x0...` in the order
  of the file. Two MOSFETs that share a role print the same nine
  quantities: the two dummies of a core, whichever way round they are
  written; the forward and the reverse call of a pair; and the two pairs
  of a `cM04` core or of the `mcM04` cell. Of the 4,977 pairs of values of
  the seven `cM` decks, 4,867 are equal to the last digit and the other
  110 differ within `1.2e-14` relative, on the iteration of the body
  network; of the 216 of the `mcM04` deck, 207 and 9, within `9.5e-15`.
- **The dummies.** A dummy is the off state at the voltage between the
  source port and the substrate port. Where the substrate port sits at
  the source potential, the oracle prints `vdseff`, `isub`, `id`, `gm`
  and `gmbs` as zero and `gds = 1.662575e-11 S` (the first core at `tt`
  and 27 °C, `vth = 0.6116391 V`, `vgsteff = 8.50e-9 V`). At the reverse
  body bias of −0.9 V it prints `vth = 0.5520334 V`, `vgsteff = 3.76e-8 V`,
  `id = 3.01e-12 A`, `gm = 7.44e-11 S`, `gds = 5.51e-12 S` and `gmbs =
  1.68e-11 S`. At the forward body bias of 0.5 V the terminal at the
  source port is the operating source, 0.5 V below the gate and the
  body: `vth = 0.4729042 V`, `vgsteff = 1.89e-2 V` and `id = 1.52e-6 A`,
  the dummy in weak inversion. In the reverse operation of the cell, with
  the source port at the supply and the substrate port at ground, the
  dummy sits at 1.8 V and prints `vth = 0.4924276 V`, which the core of
  the pair prints at the same drain bias within `1.2e-7`, `vgsteff =
  1.66e-7 V` and `id = 1.51e-11 A`.

`pinned_sky130_rf_nfet_01v8_lvt_cm.sp` holds the eighteen cores at the
cycling biases and the first at all seven and in reverse operation (26
instances, 122 MOSFETs), and `pinned_sky130_rf_pfet_01v8_mcm04.sp` the
cell at the seven biases and in reverse operation (8 instances, 32
MOSFETs), each with its `_<corner>` copies and its `_tt_cold` and `_tt_hot`
copies; the reader and the comparison are those of the back-to-back cells
and the DC core is unchanged. The nine quantities pass at `1e-3`, with
the `docs/models.md` floors. On the `cM` decks, 6,102 observables above
the floors, none above `7.9e-5` (at −40 °C), `7.1e-5` at `sf`, `6.7e-5` at
`ff`, `6.1e-5` at `fs` and `6.0e-5` at `tt` and `ss`, and `4.3e-5` at
125 °C; the 36 values above `1e-5` of each deck are all a `gds` of the
off state, between `1e-14 S` and `1e-9 S`. On the `mcM04` decks, 1,920
observables above the floors, none above `3.4e-7`. At −40 °C the `cM` deck
takes its forward body bias at 0.5 V, as the back-to-back decks do.
`pinned_sky130_rf_nfet_01v8_lvt_cm_bias.sp` and its copies take every
core at the seven biases and the first in reverse operation (127
instances, 634 MOSFETs): 31,824 observables above the floors within
`7.9e-5` at −40 °C, `7.1e-5` at `sf`, `6.7e-5` at `ff`, `6.1e-5` at `fs`,
`6.0e-5` at `tt` and `ss` and `4.3e-5` at 125 °C; the 180 values above
`1e-5` of each deck are all a `gds` of the off state, between `3.9e-14 S`
and `7.5e-9 S`.

**`rf_pfet_01v8_lvt` and the emission coefficient of the drain junction
(ngspice-47, 2026-12-18).** `rf_pfet_01v8_lvt` was the one standard-wrapper
RF device no deck held. It ships eight per-cell files and nothing that
the entry point of the library loads: `aM02` and `aM04` at `W3p00` and
`W5p00` (3.01 µm and 5.05 µm on the call) and at `L0p35` and `L0p50`, each
two or four calls of `sky130_fd_pr__pfet_01v8_lvt` back to back, one in
each direction, with their ports written `BULK DRAIN GATE SOURCE`. The
oracle bins them alike in its default mode and under HSPICE
compatibility: the two runs on the `tt` deck agree within `2.8e-9`, so
the deck carries no `* ngbehavior: hsa`.

What the oracle settled for the junctions, recorded here and held by the
deck and `body_resistance_junction.sp`:

- **An unwritten `njd` is `njs`.** In the 4.5.0 path a zero-area junction
  carries `1e-14 · exp(V / (n Vt))` with the emission coefficient of its
  own terminal, and a card that leaves `njd` unwritten gives its drain
  junction the coefficient of its source junction. On the intrinsic card
  of the probes, 10 µm by 1 µm, at 27 °C, with the junction areas
  written as zero and both junctions forward-biased by 0.5 V, the gate at
  the source potential:

  | Card | `@m[ibs]` | `@m[ibd]` |
  |---|---|---|
  | `njs = 1.3632` | 1.441491524e-08 | 1.441491524e-08 |
  | `njs = 1.3632`, `njd = 2.0` | 1.441491524e-08 | 1.581916583e-10 |
  | `njs = 1.3632`, `njd = 1.0` | 1.441491524e-08 | 2.486981793e-06 |
  | `njd = 2.0` | 2.486981793e-06 | 1.581916583e-10 |
  | neither | 2.486981793e-06 | 2.486981793e-06 |
  | `njs = 2.0`, `njd = 0.5` | 1.581916583e-10 | 9.729894573e-01 |
  | `version = 4.6`, `njs = 1.3632` | 5.0e-13 | 5.0e-13 |

  The last row is the junction shunt from `gmin` alone. In the row before it the
  exponential would give `619 A`; the oracle prints `0.97 A`. Of the 77
  BSIM4 card files of the pin, 77 write `njs`, 1.077 to 1.58, and one,
  `pfet_g5v0d16v0`, writes `njd` as well. On the 3.01 µm by 0.35 µm
  `pfet_01v8_lvt` at `tt` and 27 °C the source junction and the drain
  junction each carry 8.457e-10, 1.4415e-8, 2.457e-7 and 4.17e-6 A at
  0.4, 0.5, 0.6 and 0.7 V.
- **What the guard had wrong.** The core does not model the current; its
  guard estimates the drop of each junction with the junction's own
  coefficient, and it took the manual's default of 1 for an unwritten
  `njd`. At 0.5 V and 27 °C that overstates the current by
  `exp(V (1 − 1/njs) / Vt)`: 4 times at `njs = 1.0773`, 172 times at
  `njs = 1.3632` and 1,200 times at `njs = 1.5764`. In a
  back-to-back pair, the 0 V source port of the cell forward-biases the
  drawn source junction of one MOSFET and the drawn drain junction of the
  other. The oracle prints the same nine quantities for both calls. The
  old guard passed the forward call and refused the reverse call of two
  cells at `tt` and `ff` and of six at `fs`. On the first cell at `tt`, 3.01 µm by 0.35 µm with
  the drain port at −0.9 V, the gate at −1.8 V and the body at −0.5 V, it
  estimated the reverse call's drop at `3.1e-5 V` against the forward
  call's `1.8e-7 V`, and refused it for moving `gmbs` by `6.2e-4`. The
  oracle's `gmbs` is within `3.6e-6` of the core's there and its threshold
  within `5.0e-7`. `Params::drain_emission_coefficient()` resolves an
  omitted `njd` to the current `njs`. Writing the public `njd` field or
  calling `Params::set("njd", value)` supplies an explicit coefficient,
  including 1.0. At 1.0 the guard refuses the estimated drop of
  `1.2e-3 V` on the 500 Ω network.
- **`body_resistance_junction.sp`** holds the rule on the `net` card of
  `body_resistance.sp` on 500 Ω, with `njs = 1.3632` and the areas
  written as zero: the source junction forward-biased by 0.5 V with the
  channel off, the drain junction by 0.5 V with the channel off, in
  reverse operation, and the drain junction by 0.5 V in reverse operation
  with the channel on, the bias that was refused. The oracle's junction
  carries `1.4409e-8 A` on each, and the guard estimates the body
  `7.1e-6 V` lower. Of the 20 observables above the floors none is above
  `1.3e-4` at `2e-4`: the unmodelled current's own effect, on a
  `vgsteff` of `2.3e-18 V`.
- **Explicit junction geometry.** In `junction_probes/junction_drain_area.sp`,
  `m3` operates in reverse with `ad = 1e-11 m²` and `jsd = 0.1 A/m²`.
  ngspice-47 gives `gmbs = 2.620064528e-4 S`. Omitting the junction
  current gives `2.613131458e-4 S`, a relative error of `2.65e-3` at a
  tolerance of `2e-4`. The guard refuses this point. It estimates the
  saturation current from the bottom area, isolation perimeter and gate
  edge of each terminal, scaled to the operating temperature. With the
  body network disabled, the oracle measures the drain junction current
  at 0.5 V as 3.015 nA at −40 °C, 1.441 µA at 27 °C and 365.4 µA at
  125 °C. Each omitted drain density (`jsd`, `jswd`, `jswgd`) and the
  temperature exponent `xtid` inherit their source counterparts. A
  written drain value wins, including zero.
- **Omitted and written drain perimeters.** At the same bias, with
  `ad = 0` and `jswd = 1e-6 A/m`, ngspice-47 gives
  `gmbs = 2.665252960e-4 S` when the layout supplies the drain
  perimeter. Ignoring that sidewall current misses by 1.96%. The guard
  refuses a forward-biased junction with an omitted perimeter and a
  positive isolation-sidewall density because it does not compute the
  layout perimeter. Writing `pd = 0` gives `2.613203774e-4 S`.
  In BSIM4.5, zero effective area and perimeter select the fixed
  saturation current of `1e-14 A`, even with `jswgd = 1e-6 A/m`.
  `junction_probes/junction_drain_perimeter.sp` checks the refusal, and
  `body_resistance_junction_geometry.sp` compares the nine operating-point
  quantities for the written perimeter, the gate-edge density and a
  written `jsd = 0` on a nonzero drain area at `2e-4` relative tolerance.
  With `diomod = 1` and the drain and bulk both at 0 V, the junction
  current is zero regardless of the perimeter. `body_resistance_junction_zero_bias.sp`
  compares all nine quantities at that bias with `pd` still omitted.
- **Reverse leakage at 125 °C.** For `diomod = 1`, a reverse-biased
  junction leaks toward the terminal and raises the body. The bound
  includes the ordinary diode current and the `gmin` shunt. The guard
  refuses where reverse breakdown or trap-assisted tunnelling can
  contribute current to the body network. In
  `junction_probes/junction_reverse_leakage.sp` (`njs = 1`, `jss = 0.1`, `jsd = 0`,
  `as = 1e-11 m²`, body 0.3 V below the source, 125 °C), the oracle's
  source junction carries 220.53 nA and gives
  `gmbs = 4.889321499e-5 S`; ignoring it gives `4.910746586e-5 S`, a
  relative error of `4.4e-3`. The guard bounds the leakage by the
  saturation current and checks the displacement in each direction.
  The zero-area control, `body_resistance_junction_reverse.sp`,
  leaks 0.31 pA and compares at `2e-4`. A reverse-biased junction whose
  geometry cannot be bounded is refused at either bias polarity.
- **Opposing junction currents.** In `junction_probes/junction_opposing_currents.sp`,
  setting `jss = 5` and `jsd = 1.27e-7` on the 125 °C probe gives
  `gmbs = 4.786113692e-5 S` in ngspice-47. The estimate that omits the
  junctions misses by 2.60%. The current estimates at the unloaded
  junction nodes nearly cancel. With the junctions conducting, the oracle
  gives −11.03 µA at the drawn source and +9.75 µA at the drawn drain.
  The guard sums the drops that act in each direction and checks both
  limits against the displacement and observable tolerances.

`pinned_sky130_rf_pfet_01v8_lvt.sp` holds the eight cells at the seven
biases and the first in reverse operation (57 instances, 170 MOSFETs),
with its `_<corner>` copies and its `_tt_cold` and `_tt_hot` copies: 9,772
observables above the floors. The maximum relative errors are `1.415e-5` at
`fs`, `6.443e-6` at `ff`, `3.609e-6` at `tt`, `2.606e-6` at `ss`,
`2.318e-6` at `sf`, `1.934e-6` at −40 °C and `4.125e-7` at 125 °C.
All 18 values above `1e-5` are at `fs`, a `gmbs` or a `vth` at the
forward body bias. The comparison uses the same reader and intrinsic
observables as the other back-to-back cells.

### What the parameter check does with a selector, a negative resistance and a small `a2` (ngspice-47, 2026-12-22)

The oracle's parameter check runs before the operating point, on a checked
and an unchecked card alike, for everything recorded here except the clamp
of `a2`, which is the checked card's alone.

- The oracle reads `mobmod` and `rdsmod` as integers before the check sees
  them: the nearest integer, a half taken upward. `selector_fraction.sp`
  holds each fraction beside the control that writes the integer, which the
  oracle prints alike to the last digit at the three temperatures, on 10 µm
  by 1 µm at (`Vds`, `Vgs`, `Vbs`) of (3, 1.5, −0.3) V. On the cards with
  `ub = 1e-18` and `ua`, `uc` and `uc1` omitted, `mobmod` of 0.4 is 0, of 0.5
  and 1.4 is 1 and of 1.5 and 2.4 is 2: `id` of `1.238301942757032e-3 A`,
  `1.236147281007537e-3 A` and `6.067100452629502e-7 A` at 27 °C. On the
  cards with `rsw = rdw = 50`, `rdsmod` of 0.4 is 0 and of 0.5, 1.1 and 1.4
  is 1: `1.415179078440040e-3 A` and `1.400728291823468e-3 A`. The decimal
  `0.49999999999999994`, the double next below a half, is 1 on both
  selectors: its sum with a half rounds to one in double precision, so the
  core takes the floor of the value plus a half (`Params::integer_selector`)
  and not the nearest integer of the value itself. A second write is read
  the same way: `mobmod = 2 mobmod = 0.5` is `mobmod = 1` with its defaults.
  On the 4.6 line a `mobmod` of 2.5, 2.6, 3.4 and 3.49 is the high-k model:
  on the `mmu` card of `selector_reset.sp` with `version = 4.6`, at that
  bias and 27 °C, the oracle prints the `2.061902256114808e-3 A` of
  `mobmod = 3` for each, against `1.415179078440040e-3 A` at `mobmod = 0`
  and at 3.5, which is read as 4 and reset. The core reads the four as 3,
  the high-k model it holds (`a_fractional_selector_is_the_nearest_integer`
  in `dc.rs`).
  The oracle reads `paramchk` and `binunit` the same way: on the `mmu` card
  at that bias, with `a2 = 0.005` for `paramchk` and `lvth0 = 1e-8` for
  `binunit`, it prints each at 0.5, 0.6 and 1.4 as it prints 1, and at 0.4
  and 1.5 as it prints 0 and 2, which it prints alike. The core reads
  `paramchk` as the oracle does, and `selector_fraction.sp` holds it: on its
  cards with `a2 = 0.005`, which a checked card sets to 0.01, `paramchk` of
  0.5, 1.4 and `0.49999999999999994` is the checked card of 1
  (`id = 1.448384095400590e-3 A` at 27 °C) and of 0.4, −0.6 and 1.5 the
  unchecked card of 0 and 2 (`1.440636698137129e-3 A`), on the 4.6 line and
  on p-channel cards alike. A card is a checked one at 1 alone, so the
  fraction dropped would make `paramchk = 1.5` a checked card where the
  oracle runs no check: with `a2 = 0` it fails the operating point at
  `paramchk` of 2 and of 1.5 as at 0 (`aborted/a2_zero_paramchk_2.sp`,
  `aborted/a2_zero_paramchk_fraction.sp`), and the core refuses the card by
  `a2`.
- The oracle reads `binunit`, `tempmod`, `diomod`, `geomod`, `permod` and
  `rbodymod` the same way (probed 2026-12-24), the nearest integer with a
  half taken upward, and the core reads every integer selector as the
  oracle does (`Params::set`). `selector_fraction_unit.sp`,
  `selector_fraction_tempmod.sp`, `selector_fraction_body.sp` and
  `junction_probes/selector_fraction_junction.sp` hold each fraction beside the
  control that writes the integer, on 10 µm by 1 µm at (`Vds`, `Vgs`,
  `Vbs`) of (3, 1.5, −0.3) V. `binunit` of 0.4 and −0.4 is 0, of 0.5, 1.4
  and `0.49999999999999994` is 1 and of 1.5 is 2, metres as 0 is, on the
  4.6 line and on p-channel cards alike (`selector_fraction_unit.sp`, at
  27 °C, with `lvth0 = 1e-8`): `vth` of 3.519503851438943e-01 V and `id` of
  1.389259177403631e-03 A at 0 and at 2, against 3.419503951438942e-01 V
  and 1.415179052380654e-03 A at 1; the fraction dropped would make 0.5
  metres and 1.5 micrometres, each the other's control.
  `tempmod` of 0.5, 1.4 and the double next below a half is 1 and of 1.5
  is 2; 3, written so or as the 2.5 it reads, is the reset to 0 on the 4.5
  line, whichever of `tempmod` and `version` the card writes first, as
  `mobmod = 3` is (`Params::temperature_model`). `selector_fraction_tempmod.sp`
  at 125 °C and its `_cold` copy at −40 °C carry the coefficients of
  `temperature_model.sp`, under which the two models differ: `id` of
  1.118401951032024e-03 A at 0 and 1.096839783804708e-03 A at 1 at 125 °C,
  and 1.848543787612819e-03 A and 1.891675719831166e-03 A at −40 °C.
  `rbodymod` of 0.5 and 1.4 is 1, of 1.5 is 2, and 3, 2.5 and −0.6 are the
  reset to 0 (`selector_fraction_body.sp`, at 27 °C, the five resistances
  at 5e5 Ω beside impact ionisation): `id` of 1.415179078440040e-03 A at 0,
  1.420874761425474e-03 A at 1 and 1.415180218275640e-03 A at 2, the
  scalable network of a card that writes no prefactor.
  `diomod` of 0.5 is 1 and of 1.5 is 2, and 3 and −0.6 are reset to 1;
  `permod` of 0.5 is 1, and 1.5, read as 2, 3 and −0.6 are reset to 1;
  `geomod` the oracle keeps as it reads it, 3 and −1 included, with a
  warning for the −1 (`junction_probes/selector_fraction_junction.sp`, at 125 °C).
  These three move the bulk current alone: `@m[id]` moves only through the
  drop of that current across the terminal resistances, by 1.8e-3 at the
  most here, so the deck compares `ibs` and `ibd`. Behind `rsw = rdw = 50`
  the drain junction of `diomod` 0 and 2 breaks down, `ibd =
  -7.15545899686873e-05 A` against `-1.32372051222960e-08 A` at 1, and at
  `permod = 0` the isolation sidewall of a perimeter equal to the gate
  width carries `ibs = -2.20533554964261e-04 A` where `permod = 1` has
  none, `-3.04747469624219e-13 A` of gmin. The core does not model those
  currents: it refuses each card as its control, by the current that would
  cross the resistance of its terminal or by the gate-edge density, and it
  evaluates the cards at 1, which it holds to the oracle's `id`. The
  `tempmod` of 2, and of 3 on the 4.6 line, the oracle keeps and prints
  here as `tempmod = 1`, `id = 1.125737928080607e-03 A` for each, and the
  core evaluates as the card at 1, alike to the last bit at 2 and within
  `3e-10` at 3, the power law on the card's default `ua1` ("The temperature
  models of the later manuals" below). With the fraction dropped,
  `diomod = 0.5` would be refused as 0 and `diomod = 1.5` evaluated as 1,
  and `permod = 0.5` refused as 0; `tempmod = 1.5` is 2 and its control,
  the model of 1, is what the core evaluates it as
  (`junction_selector_fractions_take_the_model_the_oracle_reads` in
  `bsim4_oracle.rs`,
  `the_other_integer_selectors_are_read_as_the_oracle_reads_them` in
  `dc.rs`).
- A selector it has no model for is reset to its default with a warning:
  `rdsmod` to 0 at any integer other than 0 and 1, `mobmod` to 0 at any
  integer other than 0 to 3, `rbodymod` and `tempmod` to 0, `diomod` and
  `permod` to 1, each as above. `mobmod = 2.5` and `rdsmod = 1.5`, read as 3
  and 2, are therefore reset on the 4.5 line (`mmq` and `rrq` of
  `selector_reset.sp`), and `mobmod = 2.4` and `rdsmod = 1.1`, read as 2
  and 1, are not. `mobmod = 3`, the
  high-k model of the 4.6 line, is reset the same way on the 4.5 line, where
  an omitted `ua`, `uc` and `uc1` then take the defaults of `mobmod = 0`. On
  the 4.6 line the oracle computes the high-k model described below.
  The reset of a value neither line has a model for is applied when the card
  is read (`Params::set`), so a card that writes `rdsmod = 2 rdsmod = 1`
  keeps 1 as it keeps the last of any parameter. The reset of `mobmod = 3`
  depends on the line, which a card may declare after the selector: the card
  keeps the 3 it wrote, takes the defaults of `mobmod = 0` for an omitted
  `ua`, `uc` and `uc1` at that write, and the model is 0 on the 4.5 line and
  the high-k model on the 4.6 line whichever of `mobmod` and
  `version` comes first (`Params::mobility_model`). A card that writes
  `mobmod = 2 mobmod = 3` with `ua` omitted is therefore the card that
  writes `mobmod = 0`, with `ua = 1e-9` and not the `1e-15` of `mobmod = 2`:
  the oracle prints `mmt`, `mmo` (`mobmod = 3`) and `mmu` (`mobmod = 0`) of
  `selector_reset.sp` alike to the last digit at the three temperatures,
  `id = 1.507536807537699e-3 A` at 27 °C against `1.736116124719874e-3 A`
  on `mm2`, the `mobmod = 2` card. `selector_reset.sp` holds each reset card
  beside the control the oracle prints alike, at 27, 125 and −40 °C.
  A selector a caller writes to the public field of the card, past
  `Params::set`, is taken as the value a card writes last: the reset, and
  the defaults it gives an omitted `ua`, `uc` and `uc1`, are applied where
  the card is scaled for an instance (`Params::scaled`). `mobmod = 2` and
  then a field of 3, 4 or −1 on the `mmu` card is therefore `mmt`, not the
  `mobmod = 0` path with the `ua = 1e-15` of `mobmod = 2` left in place
  (`2.170555181e-3 A` at 27 °C), and an `rdsmod` field of 2 on `rr0` is
  `rr2` (`a_selector_written_to_the_field_is_reset_as_the_card_that_writes_it`
  in `bsim4_oracle.rs`); a field of 3 on the 4.6 line is the high-k model
  itself, with the `ua` of `mobmod = 2` left in place, as no reset runs
  (`a_selector_the_oracle_resets_takes_its_default` in `dc.rs`). A
  `tempmod`, `diomod`, `permod` or `rbodymod` in the field is reset the
  same way where the card is scaled (`Params::reset_selectors`): the
  `tempmod` of 3 to 0 on the 4.5 line and to the model of 3 on the 4.6
  line, `diomod` and `permod` outside their models to 1 and `rbodymod` to
  0; a `binunit` or `geomod` in the field is the integer written.
- An external resistance of an `rdsmod = 1` card that is negative at the
  temperature of evaluation is set to zero with a warning, each of `rsw`,
  `rdw`, `rswmin` and `rdwmin` on its own: a negative `rsw` with a positive
  `rdw` leaves the drain resistance in place. The check comes after the
  `prt` shift, so a negative `rsw` with a shift that turns it positive at
  125 °C keeps the shifted value (`external_resistance_negative_temperature.sp`).
- An `a2` below 0.01, zero and a negative value alike, is set to 0.01 with a
  warning on a checked card, at the one geometry of the model the check
  reaches, as the limits above (`nonsaturation_zero.sp`). On an unchecked
  card the oracle uses a positive `a2` below 0.01 as written, and a
  negative `a2`, and one above 1, as written too: on the
  `nonsaturation_zero.sp` card with `rdsw = 200` and `a1 = 0`, 10 µm by
  1 µm at (`Vds`, `Vgs`, `Vbs`) of (3, 1.5, 0) V, it prints
  `Vdsat = 1.1147 V` at `a2 = -0.5` against `1.1122 V` at `a2 = 1`
  (`nonsaturation_negative.sp`). The Early voltage takes either sign
  there, and the oracle has no operating point where the operand of the
  channel-length modulation is not positive: at zero and at −0.005
  (`aborted/a2_zero.sp`, `aborted/a2_negative.sp`), and in the band each
  negative value has near its own zero, which the core refuses as it
  refuses those ("A negative `a2` and an `a2` above 2 on an unchecked
  card", below). A confirmed geometry does not make the card a checked
  one: the confirmation says which geometry of a model the check reaches,
  and the clamp is the check's, which needs `paramchk = 1` as the oracle
  reads it: at 2, and at 1.5, read as 2, there is no check
  (`aborted/a2_zero_paramchk_2.sp`, `aborted/a2_zero_paramchk_fraction.sp`).
- A non-positive `pclm` and a negative `fprout` are fatal.

### A negative `a2` and an `a2` above 2 on an unchecked card (ngspice-47, 2026-12-25)

The item "a negative `a2` on an unchecked card" of the deferred row, which
the core refused by name until now. With the two refusals lifted, the
core's saturation voltage, effective drain voltage and current already held
the oracle at `a2 = -0.5` to `1e-10` and its conductances to `1e-7`; what
it refused was the sign of the Early voltage (5.8.4). Located on the card of
`nonsaturation_zero.sp` with `rdsw = 200`, `pclm = 0.5` and `paramchk = 0`,
10 µm by 1 µm, at (`Vds`, `Vgs`, `Vbs`) of (3, 1.5, 0) V unless named:

- **The coefficient is the card's value, with either sign.** At `a1 = 0`,
  `λ = a2`. Under a positive `a1` it is the smaller root of
  `(λ − r)(λ − 1) = δ (λ − a2)`, `r = a2 + a1 Vgsteff`: negative below the
  overdrive that zeros `r` and positive above it. Under a negative `a1` it
  is the root next to zero of `λ (λ − r) = δ (a2 − λ)`, which a negative
  `a2` gives the sign of `r − δ`; between its two zeros,
  `(r − δ)² < −4 δ a2`, there is no real root and the oracle prints `nan`.
- **The Early voltage takes either sign.** Its denominator,
  `2/λ − 1 + Rds vsat Coxe Weff Abulk`, is negative under a negative `λ`
  and above 2 without a resistance. The channel-length modulation keeps its
  multiplier `1 + ln(1 + Cclm (Vds − Vdseff)/VAsat)/Cclm`, which with a
  negative Early voltage lowers the current as the drain rises and turns
  `gds` negative. `a2 = 1` prints `Vdsat = 1.112198 V`, `id = 1.507537e-3 A`
  and `gds = 1.150880e-5 S`; `a2 = −0.5` prints `1.114685 V`,
  `1.504204e-3 A` and `1.094854e-5 S`; `a2 = −0.05` prints `1.129610 V`,
  `1.466340e-3 A` and `−2.297159e-6 S`; and `a2 = −0.5` without the
  resistance prints `gds = −7.462283e-6 S`. As `λ` rises to zero from below
  the Early voltage is small and negative, and as `λ` falls to zero from
  above the saturation voltage falls with it: `Vdsat = 7.6805e-4 V` at
  `a2 = 1e-6`.
- **The oracle solves the point where the operand is positive and prints
  `nan` where it is not.** It prints a finite `Vdsat` and `nan` for the
  current: at zero and at −0.005 (`aborted/a2_zero.sp`,
  `aborted/a2_negative.sp`); at `a2 = −0.1` without the resistance in
  saturation (`aborted/a2_negative_operand.sp`), where the same card solves
  in the linear region; and across the overdrive that zeros a
  gate-dependent coefficient (`aborted/a2_gate_crossing.sp`: `a1 = 0.5`,
  `a2 = −0.5`, from `Vgs = 1.0 V` to 1.30 V, solved at 0.9 V and from
  1.31 V). The band belongs to the bias, not to the card: `a2 = −0.2`
  without the resistance solves at `Vds = 0.5 V` and prints `nan` at
  `Vds = 3 V`.
- **`a2 = 2` exactly, without a resistance.** The denominator is zero and
  the Early voltage infinite; the oracle prints `nan` at every drain bias
  tried, 0.05 V to 5 V, where 1.99, 2.01 and 2.1 solve
  (`aborted/a2_two.sp`). With a resistance the term in `Abulk` keeps the
  denominator positive.
- **Zero under a gate coefficient.** At `a1 > 0` the smaller root is
  positive at every overdrive and the oracle solves the card: on the
  intrinsic device with `a1 = 0.1`, `id = 2.188611e-3 A`. At `a1 < 0` the
  root next to zero is zero and the oracle prints `nan` at every bias.
- **In one deck.** An instance the oracle leaves at `nan` took the card with
  the external resistance of the same deck to `nan` at every observable,
  `vth` included, at biases it solves alone. The committed decks hold
  solved points only.

Held: `Dc::evaluate` and `Dc::drain_current` refuse a zero `a2` at a
non-positive `a1` by name, a point whose operand is not positive and an
infinite Early voltage, and form every other point with no new equation.
`nonsaturation_negative.sp` and its 125 °C and −40 °C copies hold 114
instances each on 915 values, all above the floors, within `5.43e-6`,
`1.28e-6` and `1.01e-6` at `2e-4` (the largest a `gds` of `na6`): `a2` of
−0.05, −0.1, −0.5, −2 and −5 with the internal resistance, and of −0.1, −0.5
and −5 without it, in saturation, in the linear region, in subthreshold, at
a reverse body bias, at a high and at a low drain bias and in reverse
operation; `a2` of 2.1 and 3, above one, where the Early voltage turns
negative beyond 2; `a1` of 0.1 with `a2` of −0.5, −0.01 and 0, `a1` of 0.5
on both sides of the band the oracle does not solve, and `a1` of −0.1 in
the linear region, with and without the resistance; a p-channel card at the mirrored biases; the 4.6
line; `pclm` with `pvag` and DIBL; impact ionisation; the external
resistance; four fingers with `m = 3`; a short and narrow device; and
`mobmod = 1`. `gds` is negative in 30, 27 and 31 of the values. The
confirmation of a geometry changes nothing on these cards: both entry
points print the same operating point with and without it.

### The high-k mobility model, `mobmod = 3`, on the 4.6 line (ngspice-47, 2026-12-24)

`mobility_high_k.sp` isolates the vertical-field term.
`mobility_high_k_ud.sp` and `mobility_ud_46.sp` add `ud`.
The manual's (5.13)
has the degradation `(ua + uc Vbseff) Eeff^eu + ud [0.5 / (1 + Vgsteff /
Vgsteff,Vth)]^ucs`, with `Eeff = (Vgsteff + C0 (VTH0 − VFB − Φs)) / (6
Toxe)`. Each number below is the drain current of a 100 µm by 10 µm
n-channel device at `Vds = 50 mV`, where the current is proportional to
the mobility, written as `D = id0 / id − 1`, the degradation the oracle
formed, with `id0` that of `mobmod=0 ua=0 ub=0 uc=0 ud=0` at the same
bias. `X` is its `ua` term over `ua` at `eu = 1`. Away from `tnom` the
temperature coefficients `ua1`, `ub1` and `uc1` have non-zero defaults,
which writing `ua = ub = uc = 0` does not remove: there the control has
to write `ua1=0 ub1=0 uc1=0` as well.

```spice
* EXTRA, VG, VB and TEMP are substituted for each run; .temp leads the deck when TEMP is not 27
.model n1 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 EXTRA
vg g 0 VG
vd d 0 0.05
vb b 0 VB
m1 d g 0 b n1 w=10u l=100u
.control
op
print @m1[id] @m1[vth] @m1[vgsteff]
quit
.endc
.end
```

At 27 °C, `Vgs = 1.5 V`, `Vbs = 0` (`Vgsteff = 1.2 V`), the row
`mobmod=0 ua=0 ub=0 uc=0 ud=0` gives `id0 = 1.905710695256833e-6 A`.

- **The `ua` term is the manual's with its field in MV/cm**, on a card
  that omits `vfb`. `mobmod=3 ua=1e-9 ub=0 uc=0 ud=0 eu=1` gives `D =
  7.076446095766e-10`, so `X = 0.7076446`; with `eu` omitted `D =
  5.612956766043e-10`, which is `0.7076446^1.67`. Over the gate bias
  `X` is `(Vgsteff + 0.498347 V) / 2.4`: `0.457637` at `Vgsteff` of
  `0.6 V`, `0.582644` at `0.9 V`, `1.124311` at `2.2 V` and `1.540978`
  at `3.2 V`, each to six digits. The `2.4` is `6 Toxe` in units of
  10 nm, and a card with `toxe = toxm = toxp = 2e-9` gives `1.415290` at
  `1.2 V`: the field is `(Vgsteff + A) / (6 Toxe)` in V/m, counted in
  MV/cm. The `0.498347 V` is `2 K1 √Φs` with `Φs = 0.820996 V`, which
  is `C0 (VTH0 − VFB − Φs)` for the `VFB` that follows `VTH0` (2.2.9)
  at `K2 = 0`, with `C0 = 2`. An omitted `ua` is `1e-9` (`mobmod=3
  ub=0 uc=0 ud=0` gives the `D` of `ua = 1e-9` and `eu` omitted) and an
  omitted `uc` is `-4.65e-11`. `ub` is inert: written `0` or omitted,
  the current is the same at `Vbs` of 0 and −1.5 V.
- **`uc` enters as `(ua + uc Vbseff)`.** At `Vbs = -1.5 V` (`Vth =
  0.4697 V`, `Vgsteff = 1.030281 V`) with `ua = 1e-9` and `eu = 1`:
  `uc = 0` gives `D = 6.36931e-10`, `uc = -1e-10` gives `7.324230111294e-10`
  and `uc = 1e-10` gives `5.414348969168e-10`, the ratios `1.14994` and
  `0.85006` of `Vbseff = -1.4994 V`.
- **A p-channel card that omits `vfb` takes `C0 = 2.5`.** With
  `vth0 = -0.3` at the mirrored biases and `ua = 1e-9`, `eu = 1`, `D =
  7.595559736728e-10`: `2.4 X − 1.2 V = 0.622934 V = 2.5 K1 √Φs`.
- **A written `vfb` enters as the manual prints it.** Between two cards
  that both write the same `vfb`, at `mobmod` 0 and at `mobmod` 3, the
  difference is the `ua` term with `A = 2 (VTH0 − VFB − Φs)`, floored at
  zero: `A = -2 VFB − 1.041992 V` at `vth0 = 0.3 V`, which is
  `0.958008 V` at `vfb = -1 V`, `1.358008 V` at `-1.2 V` and `1.558008 V`
  at `-1.3 V`, and `0` from `vfb = -0.52 V` up. Against the card that
  omits `vfb`, a card that writes it moves its current through the
  charge thickness (3.1.5), whose flat-band term a written `vfb`
  changes, at `mobmod` 0 as at `mobmod` 3: at `mobmod = 0`, with `ua =
  uc = ud = 0`, `vfb = -1.3` gives `D = -1.431901116087e-2` against the
  card without it, `vfb = -1.2` gives `-1.244389682814e-2`, `vfb = -1.0`
  gives `-7.782343778594e-3` and `vfb = -0.5` gives `1.493660322592e-2`;
  the `mobmod = 3` card with `ua = 1e-9` gives the same at each to the
  `ua` term (`-1.431901002816e-2` at `-1.3`). The order in which the card
  writes `vfb`, `vth0`, `k1`, `mobmod`, `ua` and `eu` changes nothing
  (nine orders tried).
- **The `ud` term is `ud X2^ucs`**, at `ua = 0`: with `ud = 1e16`, `ucs
  = 1` gives `D / ud = 3.326767319716e-2`, `ucs = 0` gives
  `9.999993996930e-1` and `ucs = 0.5` gives `1.823942247615e-1`, the
  square root of the first to `3.1e-7`; `ucs` omitted gives
  `3.402339342092e-3`, within `4.1e-7` of its `1.67`-th power. The list
  that followed here, of `X2` at other `vth0`, `toxe` and temperatures,
  was read off a control card that did not carry the change it described:
  beside a control that carries it, the term is the same at every `vth0`,
  `toxe` and temperature (`tnom`), and it is located below.
- **Away from `tnom`, with `tempmod = 0`, `ua1` and `uc1` enter and
  `ub1` is inert.** With `dT = T / Tnom − 1` (kelvin) the term is `[(ua +
  ua1 dT) + (uc + uc1 dT) Vbseff] X` at `eu = 1`. Against the control
  with `ua1=0 ub1=0 uc1=0`, the `mobmod = 3` card with `ua = uc = 0` and
  `ua1` omitted gives `D = -1.556731e-10` at −40 °C and `2.359302e-10` at
  125 °C, the `1e-9 dT X` of a default `ua1 = 1e-9`. A written `ua1 =
  1e-6` gives `D / (ua1 dT X) = 1` within `7e-6` at −40, 0, 28 and
  125 °C. `uc1 = 1e-6` at `Vbs = -1.5 V` gives `D / (uc1 dT X) = -1.4993`,
  the `Vbseff`. `ub1 = -1e-15` with `ua1 = uc1 = 0` gives `D = 0`, and
  with all three written zero `D = 0` at every temperature tried. With
  `uc1` omitted (`-5.6e-11`), `ua = 1e-9` and `uc = -1e-10`, the printed
  `D` matches the law within `1.4e-5` at −40 °C and 125 °C, at `Vbs` of 0
  and −1.5 V.
- **The flat-band term does not move with temperature.** `X` at `ua =
  1e-9` is `0.6974139` at −40 °C and `0.7226051` at 125 °C, and `2.4 X −
  Vgsteff` stays within `1.2e-5 V` of its 27 °C value, on the card that
  omits `vfb` and on those that write `-1`, `-1.2` and `-1.3 V`. The
  p-channel card with `C0 = 2.5` gives the same, and the same `1e-9 dT X`
  for the default `ua1`.
- **A control that keeps its default temperature coefficients is not a
  zero.** The `mobmod = 0` card applies `ua1` and `ub1` under its own
  field, so against `mobmod=0 ua=0 ub=0 uc=0 ud=0` the `mobmod = 3` card
  with `ua = 0` reads `D = -8.24e-4` at 28 °C and `-7.45e-2` at 125 °C.
  That is the control's own degradation, not a term of the high-k model.

**Held (ngspice-47, 2026-12-24).** The `ua` and `uc` terms with `ud = 0`
are the universal model's own over a field in MV/cm: the degradation is
`(ua + uc Vbseff) Eeff^eu` with `Eeff = (Vgsteff + C0 (VTH0 − VFB − Φs))
/ (6 Toxe)` in MV/cm, `C0` 2 on an n-channel card and 2.5 on a p-channel
one; the flat-band term is the one of `mobmod = 2` and of the charge
thickness, floored at zero, with `VFB` written or following `VTH0` and
the two moved together by `delvto`; `ub` and `ub1` are inert. So every
`hk_` card of `mobility_high_k.sp` prints, to the oracle's digits, the
`mobmod = 2` card beside it whose `ua` and `uc` are multiplied by
`(1e-8 / 6)^eu`, and the core forms the two the same way (`Dc::evaluate`
and `Dc::drain_current`, `mobmod` 3 beside 2). The deck holds the model
at 27 °C on 109 instances and its 125 °C and −40 °C copies on 137 each:
the omitted coefficients and the given exponent, `uc` of both signs,
`vfb` written at 0 V and −0.3 V, where the flat-band term is floored,
and at −1 V and −1.2 V, under `delvto` on cards of both polarities, a
checked card, the internal and the external resistance, a negative `ua`
below the denominator limit, the geometry terms of `ua` and the length
term of `eu`, a thinner oxide, `ub` and `ub1` written, four fingers,
`m = 3`, subthreshold and reverse operation, and p-channel cards at
mirrored biases; away from `tnom` the default and the written temperature
coefficients at `tempmod` 0 and the factors of `tempmod` 1. Its 872
values and the 1096 of each copy are all above the floors and within
`1.44e-6` at `2e-4` (a `gds` of `5.27e-9 S` in saturation on the thinner
oxide). At `tempmod = 1` the cards `tm1`, `tm1u` and `tm1b` of the copies
are held: the first two print their `tempmod = 0` controls `tm1c` and
`tm1uc` with the factors folded in to the last digit, `ua1` and `uc1`
multiplying the card's `ua` and `uc` by `1 + x1 (T − Tnom)` in kelvin as
at `mobmod = 2`, and `tm1b` prints its `mobmod = 2` twin within
`1.2e-10`. An omitted `ua`, `uc` and `uc1` take `1e-9`, `−4.65e-11` and
`−5.6e-11` on the 4.6 line, the defaults of `mobmod = 0` (`dflt` is
`base` at `tnom`), and an omitted `ud` is 0 there. The oracle and core
reset a negative scaled `eu` to zero on checked and unchecked cards
alike, as at `mobmod = 2`.

**Held at `tnom`: the `ud` term (ngspice-47, 2026-12-24).** With the
control card carrying every change the `ud` card carries, `1 / X2` is
linear in the printed `Vgsteff` from deep subthreshold to `Vgsteff` of
6 V, at the nominal temperature:

```text
1 / X2 = 0.5 + Vgsteff / (2 Vgsteff,Vth),   X2 = 2 / (1 + Vgsteff / Vgsteff,Vth)
```

`Vgsteff,Vth` is the overdrive of (3.1.6) at the threshold with the body
bias at zero, `n Vt ln 2 / (m* + n Cox / Cdep0 exp(Voff / n Vt))`, with
the exponential limited to `exp(34)`, the swing factor of (3.2.3) at zero
body and drain bias after its limit below 0.5, and the usual `m*` and
`Voff`. On the base card without poly-gate depletion, this agrees to
seven digits with the oracle's `Vgsteff` at `Vgs = Vth` and `Vbs = 0`.
The factor is
1 at `Vgs = Vth` (`F = 1.0000005` at `Vgs = 0.3 V`), 2 in deep
subthreshold and 0.5 at three times `Vgsteff,Vth`. The manual's (5.13)
prints the prefactor 0.5; the oracle's is 2, four times it. On the base
card `Vgsteff,Vth = 0.0202983 V` and `1 / X2 = 30.05921` at `Vgsteff` of
1.2 V; at `Vgs` of 0, 0.5, 1, 3 and 6 V it is `0.5005971`, `5.303600`,
`17.74274`, `67.00822` and `140.9063`, the line to `2.6e-5`.

- **What moves `Vgsteff,Vth`:** `nfactor` (`0.0224452` at 0, `0.0179712`
  at 2), `voff` (`0.0000947` at 0.1 V, `0.0375896` at −0.15 V) and its
  length term `voffl / Leff`, `minv` (`0.0196844` at 0.1), `cit`
  (`0.0201195` at `1e-4`) and `toxe` through `Cox` (`0.0148418` at 2 nm,
  `0.0259614` at 8 nm), each the slope `1 / (2 Vgsteff,Vth)` to six
  digits. `vth0` of 0, 0.3, 0.6 and 1.2 V, `k1`, `k2`, a written `vfb`,
  `toxp`, `toxm` and the poly-gate depletion (`ngate = 5e18`) leave it,
  and so do the body bias (the same `0.0202983` at `Vbs` of −1.5 V, where
  the oracle prints `0.0212273` for `Vgsteff` at `Vgs = Vth`), the drain
  bias and the `cdscd Vds` term: the reference is formed at zero body and
  drain bias, with the threshold itself not entering.
- **The exponent:** `ucs` is 1.67 on an n-channel card and 1.0 on a
  p-channel one when omitted, and `0.5` and `2` give the root and the
  square of the record. `lucs` scales it like every parameter:
  `lucs = 100` on a 100 µm channel is the `ucs = 2` card.
- **The deck.** `mobility_high_k_ud.sp` holds the term at 27 °C on 38
  cards and five controls, 43 instances: `ud` of 30, 300 and 3; the `ua` term beside it
  at a reverse body bias; `ucs` of 0.5, 2 and 1; `vth0`, `nfactor`,
  `voff`, `voffl`, `minv`, `cit` and `cdscd`; the four oxide thicknesses;
  the poly-gate depletion; a reverse body bias; saturation; the threshold
  and subthreshold; reverse operation; a 1 µm channel; two fingers at
  `m = 3`; `delvto`; a negative `ud` at and below the limit of the
  denominator; the internal and the external resistance; `lucs`; and
  p-channel cards at mirrored biases. Its 344 values are within `3.2e-6`
  at `2e-4` (the `reverse` instance; the others within `6.1e-8`). The
  `_temperature` and `_cold` copies write `tnom = 125 °C` and `−40 °C` on
  every card and run there, where the thermal voltage of the evaluation
  is in `Vgsteff,Vth`: 344 values each within `3.2e-6`.

**Temperature and short channels (ngspice-47, 2026-12-26).** Two effects
account for the earlier residuals. The exponent itself changes with
temperature, and the current ratio used on the 100 µm device measures
more than mobility on a short channel. The pairs m44/m45, m48/m49 and
m52/m53 in `mobility_ud_46.sp` use the reciprocal saturation-voltage
measurement above at 1, 0.15 and 0.05 µm. With `Dud` measured there,
solve for the reference overdrive from

```text
ucs(T) = max(0, ucs) (T/Tnom)^ucste
X2 = (Dud / ud(T))^(1 / ucs(T))
Vgsteff,Vth = Vgsteff / (2 / X2 − 1)
```

The inversion uses positive coefficients. At 27 °C the three references
are `0.020298254`, `0.020260322` and `0.019751877 V`. The length
dependence follows the `cdsc` term of the zero-bias swing factor
already used in the core. At 125 °C the 1 µm reference is
`0.018238612 V`, and at −40 °C it is `0.021701854 V`. At each length
the reference stays the same across the gate sweep to the digits shown.
The earlier estimate from `id0 / id` neglected the mobility dependence
of the saturation field.

`showmod` reports the default `ucste = -0.004775`. In kelvin this takes
the default NMOS exponent of 1.67 to 1.667748 at 125 °C and 1.672016 at
−40 °C for `tnom = 27 °C`. Instances m58 to m67 compare `ucste = 0`,
`ucste = 0.5` at all four `tempmod` values, and a card whose length,
width and product terms bring `ucste` to 0.5. The power law holds in
each case. Instances m70 to m81 compare negative `ucs` and `eu`,
written directly or reached through a length term, with explicit zero
controls. The oracle resets either exponent after geometry scaling,
including on an unchecked card. A non-finite temperature-adjusted
exponent still gives `Unsupported`.

**The reference overdrive at large offsets.** The oracle limits the
exponential in the denominator of `Vgsteff,Vth` to `exp(34)`, just as
it does for the overdrive at the applied gate voltage. The two reach
the limit at different biases. To isolate the reference, m82 to m86
hold `Vgs = 4.5 V` on a 0.15 µm channel and sweep `voff` from 0.75 to
1.6 V. With `ucste = 0`, the exponent stays at 0.1. At −40 °C, raising
`voff` from 0.75 to 0.8 V moves `id` from 64.393 to 75.274 µA. Raising
it again to 1.2 V leaves the printed current unchanged. At 27 °C and
1.2 V (m84), the unbounded exponential gave `Vdsat = 2.512826 V`.
The limit gives the oracle's `3.058621 V`.

The three `mobility_ud_46` decks compare 86 instances each at 27, 125
and −40 °C. All 2,064 values are above the floors. The largest relative
error is `1.254e-6` (`gds` on m42, tolerance `2e-4`). The two
former refusal probes are now `mobility_high_k_ud_extreme.sp` and
`mobility_high_k_ud_extreme_short.sp`. The additional integration test
checks both current entry points and all three conductances without
the usual floors. At 125 °C on m1, the oracle reports
`id = 4.699779062509305e-18 A` and `gmbs = 1.463813774083206e-18 S`.
On the 0.15 µm channel at 27 °C it gives `id = 3.755242333608819e-17 A`.
All 28 currents and conductances agree within `2.26e-10` at `2e-4`.
Neither PDK selects `mobmod = 3`.

Run these commands from the repository root to regenerate and compare
the five decks.

```sh
capsaicin/tests/bsim4_decks/update_expected.sh mobility_ud_46 mobility_ud_46_temperature \
  mobility_ud_46_cold mobility_high_k_ud_extreme mobility_high_k_ud_extreme_short
CAPSAICIN_BSIM4_DECK=mobility_ud_46,mobility_high_k_ud_extreme \
  cargo test -p capsaicin --test bsim4_oracle
```

### A negative internal source/drain resistance (ngspice-47, 2026-12-24)

An internal resistance of an `rdsmod = 0` card that is negative at the
temperature of evaluation, written so or made so by `prt`, follows two
rules. On a checked card the oracle's parameter check sets it to zero at
the one geometry of the model it checks, `rdsw` with `Warning: Rdsw = -50
is negative. Set to zero.` and `rdswmin` with `Warning: Rdswmin at current
temperature = -5 is negative. Set to zero.`, the ohms of the instance, and
keeps it at the others; the core clamps at a confirmed geometry and refuses
any other, as for the shift alone. On an unchecked card the oracle keeps
the value as written and solves the point, and the core computes the same
`Vdsat`, `Vdseff` and current with no new equation
(`resistance_negative.sp`).

**Conductances on an unchecked card (ngspice-47, 2026-12-26).** The sign
that matters is that of the total resistance of one finger at bias. Write
`x = 1 / (1 + prwg Vgsteff) + prwb (sqrt(Φs − Vbseff) − sqrt(Φs))`.
After geometry and temperature scaling, (5.3.1) gives

```text
Rds = (rdswmin + rdsw (x + sqrt(x² + 0.01)) / 2) / (1e6 Weffcj)^wr
```

At positive `Rds` the conductances follow the bias dependence of the
gated term. At negative `Rds` the printed conductances agree with holding the
operating value of `Rds` fixed in the saturation voltage (5.6.2) and the
Early voltage at saturation (5.8.4). The width in those products still
responds to bias. The channel conductance (5.4.5) and the factor
`1 + Rds gch / (1 + Rds gch)` in (5.7.5) still use the varying resistance.
This changes only the small-signal calculation. The current at each
operating point uses the full resistance at that bias.

`resistance_negative_gated.sp` measures the difference on a 10 µm × 1 µm
device at 27 °C, `Vds = 3 V`, `Vbs = 0`. The centred slope uses the
oracle's own `id` at gate biases 1 mV either side. The cards omit `prwg`,
whose default is 1 (compare m2 and m13).

| Device | `rdsw`, `rdswmin` (Ω·µm) | `Vgs` (V) | `Rds` (Ω) | Printed `gm` (mS) | Centred slope (mS) | Relative difference |
|---|---|---|---|---|---|---|
| m2, m5–m6 | −1000, 0 | 1.5 | −45.998 | 2.815332 | 2.819334 | `1.42e-3` |
| m4, m7–m8 | 200, −80 | 2.5 | −1.594 | 3.731319 | 3.727188 | `1.11e-3` |
| m9–m11 | 200, −80 | 1.5 | 1.200 | 2.519534 | 2.519534 | `4.49e-8` |

The 27, −40 and 125 °C decks each hold 257 values on 32 instances at
`2e-4`. The largest relative error is `8.81e-8` on the `gds` of m9 at
125 °C. The first four cases were formerly refused. With `pclm = 1.4`,
m15 distinguishes the response of the saturation Early voltage from
that of the saturation voltage alone. The decks also exercise `prwb`,
`dwg`, `dwb`, reverse operation, fingers, sign changes with `prt` and
`lrdsw`, impact ionisation, a card with `rdsmod = 1` where the internal
terms are unused, and p-channel devices on the 4.6 line.

Small internal resistances can leave the saturation-voltage quadratic
ill-conditioned in the oracle. In `refused/resistance_cancellation.sp`
at 27 °C, a 1 µm × 1 µm device with `Vgs = 1.5 V`, `Vds = 3 V` and
`Vbs = 0` has a gated term of 471.0199996 Ω on m1. Moving the minimum
from −471.01 to −471.01999 Ω changes `id` by less than two parts per
million, while `gm` moves from 0.258213 to 0.279858 mS. On m5,
`rdsw = 0.1` and `rdswmin = −0.0459975` give a residual of about
`5.47e-7 Ω` and a `gm` error of `1.43e-3` before the guard. On m6,
`rdsw = −1e-12` alone gives an `id` error of `3.59e-3`.

For the quadratic `a Vdsat² − b Vdsat + c`, write `s = |a c / b²|`.
The discriminant correction is `4s` relative to `b²`. A small correction
leaves few significant digits in the subtraction that gives the smaller
root. The guard checks two sources of sensitivity independently.

- A gated term large relative to the coefficient `a` amplifies the
  conductance error near cancellation. The guard refuses
  `s |a| / max(|a|, |a_gated|) ≤ 1e-11`, where `a_gated` is the gated
  resistance's contribution to `a`.
- In saturation, the drain slope of `Vdseff` gets small as the drain
  voltage exceeds `Vdsat`. The relative error in `gds` can grow with
  `(Vds − Vdsat) / delta`. The guard budgets one binary64 epsilon in
  the discriminant and refuses when
  `epsilon (Vds − Vdsat) ≥ 4s delta × 2e-4` for `Vds > Vdsat`.
  This estimate uses the root correction directly so the gated term
  does not count twice. It applies only at `s ≤ 1e-8`: its bound goes to
  zero with `delta`, which alone does not make the saturation voltage
  less accurate. `resistance_minimum.sp` holds ordinary resistance at
  `delta = 0` and `1e-12`.

Both current entry points refuse these cases with either resistance
term present. The intrinsic threshold remains available. The controls
at −471.01 and −471.03 Ω and at `rdsw = 0` and `−1e-6` with zero
minimum match at `2e-4`.

**The printed conductance at the cancellation (ngspice-47, 2026-12-29).**
The refusal stands on the oracle's own current, which
`refused/resistance_cancellation_slope.sp` reads at 1 mV and 10 mV
either side of `Vgs = 1.5 V` on the six cards, at `Vds = 3 V` and
`Vbs = 0`. At the cancellation the printed `gm` is not the centred
slope of that current. The slope agrees at both steps to `6e-6` and
is the control's printed `gm`; the printed value departs from it. The
table's slope is the extrapolation `(100 s1 − s10) / 99` of the
centred differences `s1` at 1 mV and `s10` at 10 mV:

| Device | `rdsw`, `rdswmin` (Ω·µm) | Total `Rds` (Ω) | Printed `gm` (S) | Centred slope (S) | Relative departure |
|---|---|---|---|---|---|
| m1 | 1024, −471.01999 | `+9.603e-6` | 2.798583618e-4 | 2.582135100e-4 | `7.73e-2` |
| m2 | 1024, −471.0199 | `+9.960e-5` | 2.579951469e-4 | 2.582135033e-4 | `8.46e-4` |
| m5 | 0.1, −0.0459975 | `5.47e-7` | 2.518719048e-4 | 2.515125939e-4 | `1.43e-3` |
| m3 | 1024, −471.01 | 0.01 | 2.582127848e-4 | 2.582127612e-4 | `9.1e-8` |
| m8 | 0, 0 | 0 | 2.515117452e-4 | 2.515117452e-4 | below `1e-12` |
| m4 | 1024, −471.03 | −0.01 | 2.585918420e-4 | 2.582142602e-4 | `1.46e-3` |

The currents at 1.5 V are their controls' within `4e-6` on every
card. The total `Rds` is the gated term at the device's own gate
bias, `471.019999603 Ω` for `rdsw = 1024` at 1.5 V, plus the minimum.
With the guard lifted, the core's `gm` on m1, m2 and m5 is the
1 mV slope of the oracle's current to `3e-8` on m1 and m2 and `8e-7`
on m5, and its own centred slope at 0.1 mV to `6e-10`: the model here has that
conductance, and the oracle's printed value is the artefact. The core
refuses the three because the reference has no conductance to hold
there. On m4 the core holds the printed value to `2e-10`, and that
value departs from the slope of the current by `1.46e-3` in the core
as in the oracle: the total resistance is negative, and the printed
conductances of a negative resistance are those of the small-signal
rule above, not the slope. m3 and m8, with a positive and a zero
resistance, print their own slopes. On m6, m7 and m10 the operating
point itself is noise: a resistance of `±1e-12 Ω·µm` moves the printed
`Vdsat` from `0.8707 V` to `0.8892 V` or `1.1856 V`, turns `gds`
negative (`−1.78e-7 S` on m7 and m10) and leaves the centred slope of
`id` in `Vgs` without a limit, `2.36e-4`, `−8.58e-2` and `2.36e-4 S` on
m6 at 10 mV, 1 mV and 0.1 mV against a printed `gm` of `2.49e-4 S`,
where the core gives the zero-resistance point to `1e-12`.

At `vsat = 2e7 m/s`, `rdsw = −1e-6` and `Vgs = 0.3 V` (m11),
`s = 1.222e-11`. The current agrees with the zero-resistance control
m12 within `2e-4`, yet the oracle reports `gds = 1.651808402e-12 S`
against `1.654750308e-12 S` for m12. The guard refuses m11 and the
0.6 V case m15, where the difference is still `4.13e-4` relative.
At 1.5 V the same resistance (m13) gives `s = 9.919e-11` and
`gds` agrees with the oracle within `4.77e-5`. The test compares
all three zero-resistance controls and m13 at the deck tolerance.

The difference at m11 and m15 is not an error of the oracle's
small-signal calculation alone: a five-point slope of its own `id`
10 mV either side of `3 V` returns the printed `gds` on both cards
(`1.13e-8` and `1.57e-9` relative), as it does on m12 and m16. The
current the oracle solves carries the displacement, and it is noise:
the resistance is `−9.8e-7 Ω` on m11 and `−7.7e-7 Ω` on m15, its
coefficient in the quadratic is below `1e-9`, and the oracle's `Vdsat` on m11 and m15 departs from the
control's by `6.1e-6` and `1.6e-6` relative, where the core moves it
by less than `1e-11` for the same resistance. The printed `gds`
follows that displacement. At m15 the slope no longer returns the
printed value 30 mV away (`4.45e-3` relative, where the control's is
within `1.8e-7`). With the guard lifted the core gives the
zero-resistance point on both, its `gds` within `5e-9` of the
control's, so it has no value to hold to the printed one.

A negative resistance also has a limit of its own. The CLM factor of
(5.7.5), `1 + Rds gch / (1 + Rds gch)`, is not positive once `Rds gch`
passes −1/2, where `gch` is the channel conductance of one finger: at
`rdswmin = -1000` on 10 µm and `Vgs = 3 V` the oracle prints `id = -nan`.
The core refuses such a point by name. At high saturation velocity a
negative resistance can also leave the logarithm of (5.8.1) without a
positive argument. The oracle aborts at `rdsw = −100` and `vsat = 2e7`
in `aborted/resistance_negative_operand.sp`.

`resistance_negative.sp` and its 125 °C and −40 °C copies hold 69 instances
each on 418 values at `2e-4`, within `2.6e-6`, `1.8e-6` and `1.5e-6`. The
unchecked cards are all at `rdsw = 0`: `rdswmin = -50` at saturation, in the
linear region, at a low drain bias, at a reverse and a forward body bias,
in subthreshold, at a high overdrive, in moderate inversion, in reverse
operation, on four fingers with `m = 3`, on a short and narrow device and on
a 1 µm device; `-100`, `-200` and `-1000`, the first two up to a high
overdrive; under `prwg = 2` and `prwb = 0.3`, at `wr` of 0.5 and 2; a
minimum of 50 that the `prt` shift at `tempmod = 1` takes below zero at each
temperature, beside the card that writes the shifted minimum; with impact
ionisation; on the 4.6 line; at `mobmod` 1 and 2; and on p-channel cards at
the mirrored biases. The checked cards, each set up at
one geometry, print their controls with the negative value at zero: the
minimum under `rdsw = 200`, `rdsw` alone, both, the shifted minimum,
four fingers with `m = 3` and impact ionisation.
`refused/resistance_negative_check.sp` is `resistance_negative_check.sp`
now, at both geometries ("The geometry the parameter check reaches",
below).

### The geometry the parameter check reaches (ngspice-47, 2026-12-26)

The oracle's parameter check runs once per model, at the geometry the deck
sets up last, and evaluates every other size of that model as written, as
an unchecked card. The rule was measured for `a2` and `prwg` on
2026-12-21 (above); until now the core took a second size of a checked
model as unknown and refused it, and the comparison confirmed a model only
at one geometry.

`resistance_negative_check.sp` holds the rule for an internal resistance
written negative. A checked card (`paramchk = 1`) with `rdsw = -50` is set
up at 10 µm × 1 µm (m1), then at 1 µm × 0.15 µm (m2), at `Vds = 3 V`,
`Vgs = 1.5 V`, `Vbs = 0`, with the same card unchecked at both sizes (m3
and m4). The oracle warns once and sets the value to zero on m2 alone:
m2 prints 5.211244095e-4 A against 5.294222507e-4 A for the unchecked m4,
and m1 prints 1.720373597e-3 A, the digits of the unchecked m3, to all
fifteen. A second checked card, `shifted`, writes a positive minimum of
50 Ω·µm with `prt = -200`, beside its unchecked twin `control`: at `tnom`
and at −40 °C the shifted minimum is positive and no check is needed, and
at 125 °C it falls to −15.27 Ω·µm, where m6, the size set up last, takes
the clamp and m5 keeps the shifted value, the digits of the unchecked m7.
The deck and its `_temperature` and `_cold` copies hold 48 values each at
27, 125 and −40 °C within `1.42e-10`, `2.23e-10` and `1.16e-10` at
`2e-4`.

In the core, `Dc::with_checked_size` records the geometry the check
reaches for a model, and `Dc::with_checked_geometry` that of one instance.
At the recorded size the core clamps a negative `prwg`, applies the `a2`
limits and sets a negative internal resistance to zero; at any other size
it takes the card as written; without a record it returns `Unsupported`
where it would have to know. The comparison records every model of a deck
at the size set up last, unless another model's name extends its own, as
the oracle can then skip the model. With it the earlier sizes of the four
`refused/` setup decks are held beside the clamped ones: all six devices of
`a2_gate_setup.sp` and of `a2_gate_mixed.sp`, eleven of the twelve of
`a2_gate_library.sp`, and four of the five of `resistance_gate_setup.sp`,
within `1.3e-14` at `2e-4`; the skipped names stay refused.

### The temperature models of the later manuals, `tempmod = 2` and `3` (ngspice-47, 2026-12-24)

The 4.7.0 and 4.8.0 manuals give `tempmod` 2 and 3 their meanings; no card
of either PDK writes them. The oracle runs `tempmod = 2` on the 4.5.0 and
the 4.6.5 code alike and `tempmod = 3` on the 4.6.5 code alone, resetting
the 3 to 0 with a warning on the 4.5 line and any integer from 4 up on both
lines.

- **`tempmod = 2` is `tempmod = 1` with one change.** The velocity, the
  resistances and the four mobility coefficients keep the factors of
  `tempmod = 1` ((13.13) to (13.17) of the 4.8.0 manual print the two
  alike), and the pocket-implant DITS shift of the threshold (2.3.3) has no
  temperature dependence: it sits at the thermal voltage of `tnom`, `n
  v_t,nom ln(1 + dvtp0 (1 + exp(-dvtp1 Vds)) / Leff)`, its (2.21) in place
  of its (2.20). Every `t` card of `temperature_model.sp` is held at
  `tempmod = 2` as the `u` card beside it, at 27, 125 and −40 °C: the oracle
  prints the two alike to the last digit, the pocket implant being off,
  through `mobmod = 1`, the external resistances, a p-channel card, the
  4.6 line, a card whose `tnom` is 25 °C, negative coefficients and each
  coefficient alone. On the `tu` card, which writes the pocket implant, the
  two differ by the term alone: on `za`, `zb` and `zc`, the `ta` card with
  `dvtp0 = 5e-8`, `dvtp1 = 0.5` and `nfactor = 1.5` at `tempmod` 1, 2 and
  3, from subthreshold to strong inversion, at drain biases of 0.05, 0.5
  and 3 V, at body biases of 0, −1 and +0.5 V and on a 0.15 µm channel,
  `(vth(zb) - vth(za)) / (vth(za) - vth(ta))` is `Tnom/T - 1`, to
  `6e-14` on every bias of the block and on both lines:
  `-0.246138390054` at 125 °C and `+0.287368646794` at
  −40 °C, so the shift at `tempmod = 2` sits a quarter below the one at the
  temperature of evaluation at 125 °C and `29 %` above it at −40 °C. The
  thermal voltage of `Vgsteff` stays that of the evaluation: in
  subthreshold, at `Vgs = -0.2 V` and `Vgsteff` of `2.5e-8 V` at 125 °C,
  the cards at 1 and 2 print alike to the last digit, as the manuals
  replace `Vt` by `Vtnom` in the gate tunnelling currents alone.
- **`tempmod = 3`, on the 4.6 line, is `tempmod = 2` with the mobility
  coefficients under a power law.** `ua`, `ub`, `uc` and `ud` are
  multiplied by `(T/Tnom)^x1` ((13.20) to (13.23) of the 4.8.0 manual, the
  exponent `UA1` and not its reciprocal), and nothing else moves: the
  velocity and the resistances keep the factor `1 + x1 (T - Tnom)` of
  `tempmod = 1`, the threshold coefficients, `ute`, `tvoff` and the
  thermal voltage are as at `tempmod = 1`, and the DITS shift is at the
  thermal voltage of `tnom` as at `tempmod = 2`: `zc` prints `zb` to
  `6e-12`. Located on the probe card with each coefficient alone and large
  (`ua1 = 1e-3`, `ub1`, `uc1` and `ud1` of `1e-2`) at −40, 60, 125 and
  200 °C, from the linear region to saturation and at a reverse body bias:
  the card at `tempmod = 3` is the card at `tempmod = 1` whose coefficient
  carries the power, to the last digit at `mobmod` 0, 1 and 3 and to
  `6e-11` at `mobmod` 2, where the exponent of the field is `1.67`; with `at = 2e-3`, `prt = 0.02`, `kt1`,
  `kt2`, `ute` and `tvoff` written large, the cards at 2 and 3 print the
  card at 1 to the last digit. On the 4.5 line, where the additive law
  would not match, the reset to 0 is what prints. Fifteen `t` cards are
  held on the 4.6 line as the `v` cards beside the `q` controls, the cards
  at `tempmod = 2` whose `ua`, `ub` and `uc` carry the power at the
  temperature of the deck (`ud` is zero on these cards): alike to the last
  digit at 27 °C and to `8.1e-12` at 125 °C and −40 °C, the pocket implant
  included (`vu` and `qu`).
- **The resets.** A `tempmod` of 3 on the 4.5 line prints the card at 0
  to the last digit on the `w` cards, the eighteen `tempmod = 0` cards of
  `temperature_model.sp` with the 3 written, and a `tempmod` of 4 on both
  lines (`xa`, `xv`) the same. A card that writes the 2 as `1.5` is read as
  2 and evaluated as the card at 1 (`junction_probes/selector_fraction_junction.sp`,
  whose junction cards stay refused).

The core: `at_temperature` takes the factor at `tempmod` 1, 2 and 3,
`mobility_at_temperature` the power at 3 alone, and
`Dc::pocket_dits_thermal_voltage` the thermal voltage of `tnom` at 2 and 3.
`temperature_model_later.sp` and its `_temperature` and `_cold` copies hold
the three blocks at 27, 125 and −40 °C: 229 instances and 1832 values each,
the largest relative error `2.8e-7` at `2e-4`, a `gm` and a `gds` of the
`tu` card, the error of `temperature_model.sp` itself.
`the_temperature_models_of_tempmod_2_and_3_hold_the_oracle` in `dc.rs`
holds the laws as the core forms them. Reproduce:
`CAPSAICIN_BSIM4_DECK=temperature_model_later cargo test -p capsaicin --test bsim4_oracle`.

#### Conducting wrappers with terminal resistance

`charge_ac/resistive_gf180mcu.sp` takes the four `_dss` FETs, whose
salicide-blocked diffusions put a resistor on the drain and on the source
("The pinned gf180mcu 5 V wrappers and the `_dss` FETs"), at the seven
biases of the sections above, `typical` and 27 °C: `nfet_03v3_dss` 10/0.28
(`x1` to `x7`), `pfet_03v3_dss` 10/0.28 (`x8` to `x14`), `nfet_06v0_dss`
10/0.6 (`x15` to `x21`) and `pfet_06v0_dss` 10/0.5 (`x22` to `x28`), each at
the default block lengths. That is 28 points, 8 of them in reverse. The last
card is 4.6, the others 4.5. The comparison is that of "Conducting wrappers
at their ports", with these differences.

**Network.** The MOSFET's drain and source are internal nodes behind the
block resistances, which the model-card reader reports and the DC solve
drops the current across. Each block also has a junction diode from its port
to the body (`np_junction`, `pn_junction`). The reader leaves it out, as it
carries no current that crosses a resistor, but its depletion capacitance is
part of the port matrix. The test evaluates it with `capsaicin::diode`, on
the two cards written out in the test from the library at `typical`, with
the area and perimeter of the block. Of the port entries outside the
exceptions, 296 miss with the resistances removed from the AC network and
195 with the block diodes removed.

**Charge derivatives.** A step of the body port moves the current, and with
it `vds`, `vgs` and `vbs` of the MOSFET behind the resistors, so it does not
give the derivative at fixed intrinsic biases. `update_ac.py` first has the
oracle solve each wrapper (`x*o` of `resistive_gf180mcu_charge.sp`). The
same deck then holds three copies of the card without the blocks,
`nfet_03v3` for `nfet_03v3_dss` and so on, at those `vds` and `vgs` and at
`vbs` with the body step to each side. The reference records the intrinsic
biases of each `x*o`, in the n-channel frame. The test holds this code's
solve to them at `1e-6` (floor `1e-9 V`), and the four charges of the copy
without blocks to those of `x*o` at `1e-6` (floor `1e-19 C`).

**Residuals.** The 4.6 card matches the raw AC response within `1.2e-7`.
The entries of the 4.5 cards outside the exceptions are within `1.9e-4`.
Here a port column moves the internal drain and source, so the conductances
and every intrinsic column reach it.

**Exceptions.** Of the 448 port entries, 444 match the raw AC response. The
other 4 are at one point, `nfet_06v0_dss` in reverse, the bias at which the
bare `nfet_06v0` has its difference too (`conducting_gf180mcu` `x20`). They
pass the three checks of "The reference of an excepted entry". `d` is the
operating source.

| Point | `vd`, `vg`, `vb` at the ports (V) | Entry | Raw AC (fF) | Adjusted reference (fF) | Raw residual, relative |
|---|---|---|---|---|---|
| gf180mcu `x20` `nfet_06v0_dss` 10/0.6 | (-0.6, 1.2, -1.0) | `cgd` | -9.420209 | -9.403283 | 1.8e-3 |
| gf180mcu `x20` `nfet_06v0_dss` 10/0.6 | (-0.6, 1.2, -1.0) | `cgb` | -1.033301 | -1.050620 | 1.7e-2 |
| gf180mcu `x20` `nfet_06v0_dss` 10/0.6 | (-0.6, 1.2, -1.0) | `csd` | 3.658829 | 3.640264 | 5.0e-3 |
| gf180mcu `x20` `nfet_06v0_dss` 10/0.6 | (-0.6, 1.2, -1.0) | `csb` | -8.853963 | -8.834965 | 2.1e-3 |

The printed terms reproduce the four raw entries within `1.2e-4`, and this
code is within `1.1e-4` of the adjusted references.

### The external source/drain resistance (ngspice-47, 2026-12-17)

`rdsmod = 1` leaves `rdsw` and `rdswmin` out of the channel-current
equation. The series resistance at each terminal is
`Rcontact + (Rw F + Rmin) / ((10^6 Weffcj)^wr nf)`, with `Rw` and `Rmin`
from `rsw` and `rswmin` at the source and `rdw` and `rdwmin` at the drain.
`Weffcj` is the junction width in metres of one finger (1.3.9). The oracle
uses a fallback contact conductance of 1000 S when the diffusion
conductance is zero. A diffusion resistance (`rsh` with positive squares,
"The diffusion resistance" above) takes the place of `Rcontact` and adds
to the rest of its terminal's resistance. With `rsw = rdw = rsh = 0` on
the 300 µm device in `external_resistance_limits.sp`, the two 1 mΩ
contacts drop the applied 0.5 V to an intrinsic `@m3[vds]` of
0.499388878 V, and `@m3[id]` is 0.305560975 A.

Write `Sε(x) = (x + sqrt(x² + ε²)) / 2`. At either internal node with
voltage `V`, the oracle uses
`F = S0.1(1 / (1 + prwg G) + prwb (V − Vbody))`, with
`Vbody` the voltage of the intrinsic body node, which the
substrate-resistance network lifts, and
`G = S0.01(Vgate − V − VfbSD)`. The gate-to-diffusion flat-band voltage
`VfbSD` is zero with `ngate = 0` and is `(k Tnom / q) ln(ngate / nsd)`
with positive `ngate`. At `ngate = 1e21` and `nsd = 1e20` the measured
offset is 0.05955449 V. The gate smoothing keeps `G` near zero when the
drain exceeds the gate. At `Vgs = 1.5 V` and `Vds = 3 V` or `3.5 V`, the
1 µm by 0.15 µm `gated` device reports intrinsic `gds` of
`1.0528254e-7 S` and `5.9604635e-8 S`, respectively.

The channel current crosses both resistances. The oracle reports `vth`,
`vgsteff`, `vdsat`, `vdseff`, `gm`, `gds` and `gmbs` of the intrinsic
device at the voltages the resistances leave it, and `@m[id]` as the
current through them, with the conventions above; `@m[vds]`, `@m[vgs]`
and `@m[vbs]` print those intrinsic voltages. So `Dc::evaluate`,
`Dc::drain_current` and `Dc::vth` solve the two internal nodes for the
terminal biases and evaluate the intrinsic device there. The three
temperature decks use ngspice's `reltol=1e-8` to select the same
operating branch for `m12` near the negative-`prwg` pole. At 27, 125
and −40 °C its current is 2.12129, 1.32561 and 3.19865 mA. The largest
relative discrepancy across the four decks is `1.6e-6`, on `gds` at
3.5 V. To reproduce the comparison, run
`CAPSAICIN_BSIM4_REPORT=1 cargo test -p capsaicin --test bsim4_oracle -- --nocapture`.

Impact ionisation on these cards is held since the diffusion-resistance
increment of #120: the substrate current crosses the drain-side resistance
("The currents through the terminal resistances" above). At `alpha0 =
1e-6`, `beta0 = 10`, `Vds = 3 V` and `Vgs = 1.5 V` on the 1 µm by 0.15 µm
device with the default external resistances the oracle prints `isub =
4.041919266e-5 A`; with the channel current alone in the resistance the
core gave `4.107411e-5 A`, `1.6 %` high, and with the substrate current
added it agrees within `2e-6`. The earlier probe that found `isub` `20 %
off on such a card (`4.125872e-5 A` against `3.416354e-5 A`) does not
reproduce on these cards. `m24` to `m30` of `diffusion_resistance.sp`
hold it: at the fixed contacts alone, at the default external
resistances, with the diffusion resistances too, in reverse operation,
on the 10 µm by 1 µm device, and with a gate- and body-dependent external
resistance; the largest relative error is `2.1e-6`, on `gds`.

The pinned 16 V pair, `pinned_sky130_nfet_g5v0d16v0.sp` and
`pinned_sky130_pfet_g5v0d16v0.sp`, is held ("Other pinned sky130
devices" above). The n-channel card writes `rdw = 1` and no `rsw`, and
the wrapper's squares default to zero, so the oracle prints `Warning:
Drain conductance reset to 1.0e3 mho` and the fallback contact of 1000 S
carries the current at both terminals. The p-channel card writes
`rsw = 100` and `rdw = 10` with `prwb = -4e-4`, and the instances with
`nrd = 2`, `nrs = 1` on either deck put the diffusion resistances in
series with the external ones. The n-channel instance at `Vds = -0.5 V`
holds reverse operation through the resistances within `1.3e-5`.

The RF n-channel FETs are held by `pinned_sky130_rf_nfet_01v8.sp`
("Other pinned sky130 devices" above): `rdsmod = 1` with `rsw = rdw =
98.95` per junction width of a finger and the cells' diffusion squares in
series, on 1.65 µm, 3.01 µm and 5.05 µm widths with `m = 2` and `m = 4`.
Their `rgatemod = 3` network carries no direct current and moves nothing
in the operating point.

The RF p-channel FETs (`pinned_sky130_rf_pfet_01v8.sp`) and the 5 V RF
n-channel FETs (`pinned_sky130_rf_nfet_g5v0d10v5.sp`) are held the same
way ("Other pinned sky130 devices" above). The p-channel card writes
`rsw = rdw = 547.9` with `prwg = 0.1376` and `prwb = -0.3235`, a gate and
body dependence of the external resistance that the n-channel card all but
omits (`prwg = 0`, `prwb = 0.008`), and its cells write wider diffusion
squares; the deck agrees within `3.8e-6` at 27 °C and `1.2e-4` at −40 °C.
The 5 V card writes `rsw = rdw = 370` with `prwg = 0.048` and
`prwb = 0.05626`, at `m = 2`, `4` and `10`; it agrees within `1.8e-7` at
27 °C and `8.5e-7` at −40 °C since the DC core lifts the intrinsic body by
the substrate current and forms the body term of each external resistance
with the lifted node ("The substrate-resistance network" below).

### The substrate-resistance network (ngspice-47, 2026-12-17)

Every sky130 card sets `rbodymod = 1`; on the `tt` bins of the seven binned
devices of the library the resistances are `rbsb = rbdb = rbps = rbpd =
rbpb = 50 Ω`, with `gbmin = 1e-12`. The gf180mcu cards set `rbodymod = 0`.
Section 8.3.2 of the manual gives the topology: the intrinsic body
(`bNodePrime`), the source-side and drain-side body nodes, and the external
bulk node, with `rbpb` from the intrinsic body to the bulk node, `rbsb` and
`rbps` in series on the source side and `rbdb` and `rbpd` on the drain side,
and `gbmin` in parallel with each. The impact-ionisation current enters the
intrinsic body. The oracle's `@m[...]` are the observables of the intrinsic
device at that body node, and the DC core solves for it (`Dc::evaluate`,
`Dc::drain_current` and `Dc::vth`); until the increment of #120 that
added this section it took the external body bias and the pinned decks kept
the substrate current small.

**The lift.** On the card of `impact_ionisation.sp` with `alpha0 = 1e-6` and
`beta0 = 10` (10 µm × 1 µm, `Vds = 3 V`, `Vgs = 1.5 V`, `Vbs = 0`, a
substrate current of `2.11196734e-5 A`), `@m[vbs]`, which prints the
intrinsic body against the source node of the device, the external one
here, gives the resistance the substrate current crosses:

| Network | `@m[vbs]` | Resistance |
|---|---|---|
| five 50 Ω resistances | 5.27991873e-4 V | 25.00000177 Ω, `50 ‖ 100 ‖ 100` |
| `rbpb = 10` | 1.75997193e-4 V | 8.333 Ω, `10 ‖ 100 ‖ 100` |
| `rbps = 10`, and the same for `rbsb`, `rbpd` or `rbdb` | 4.525644e-4 V | 21.4286 Ω, `50 ‖ 60 ‖ 100` |
| the four side resistances at `1e9` | 1.05598463e-3 V | 50.000001 Ω |
| all five at 0 | 1.05598288e-8 V | 5.0e-4 Ω, the 1 mΩ floor |
| `rbpb = -50` | 2.11192352e-8 V | 1.0e-3 Ω: the floor takes a negative value |
| all five at 1 MΩ, `gbmin = 1e-3` | 1.05495860e-2 V | 499.5005 Ω, `999.001 ‖ 1998.002 ‖ 1998.002` |
| all five at 1 MΩ, `gbmin = 0` | — | the oracle warns `Gbmin = 0 is too small` |

The resistance is that of the whole device: a 1 µm × 0.15 µm device and one
of four 8 µm fingers give the same 25.0000 Ω, and with `m = 3` the shift is
`25 Ω / 3` of the printed `@m[isub]`, which sums the three devices. A
reverse drain bias and a reverse body bias of −1 V change nothing (the lift
at −1 V is 5.5136e-4 V). `rbodymod = 0` leaves the resistances inert, and
`rbodymod = 2`, the scalable network the manual describes, gives 50.000007 Ω
with its defaults (below; a probe of 2026-12-17 had recorded 18.5185 Ω,
which the oracle does not give). No pinned card selects it. The
oracle also takes the five resistances on an instance line; the core reads
them from the card.

The observables are those of the card without the network at the lifted
body bias, exactly: with `Vbs = 5.27991873e-4 V` on the plain card, `vth`,
`vgsteff`, `vdsat`, `vdseff`, `isub`, `id`, `gm`, `gds` and `gmbs` equal the
network card's values to the last digit, `gmbs` included. So the conductances
are the intrinsic ones at the operating point, not derivatives in the
external body voltage.

**The scalable network (`rbodymod = 2`, ngspice-47, 2026-12-19).** Section
8.3.2 of the manual scales the five resistances from the prefactors
`rbps0`, `rbpd0`, `rbpbx0`, `rbpby0`, `rbsbx0`, `rbsby0`, `rbdbx0` and
`rbdby0`, in ohms, each with exponents `l`, `w` and `nf` of the length, of
the width and of the number of fingers (8.1.10 to 8.1.13). The manual
prints `RBPBNF` for the finger exponent of the first path of `rbpb` and
`RBSBX` twice in (8.1.13); Appendix A names the first `rbpbxnf`, and
`rbsdbxl`, `rbsdbxw` and `rbsdbxnf` scale the first paths of both `rbsb`
and `rbdb`, `rbsdbyl`, `rbsdbyw` and `rbsdbynf` the second paths. A card
that writes `rbpbnf` gets `unrecognized parameter (rbpbnf) - ignored`. The
oracle forms each resistance as its prefactor times
`(Leff / 1 µm)^l (Weff' / 1 µm)^w NF^nf`, with `Leff` and the effective
width of one finger of (1.3.5) and (1.3.6): `xl`, `xw`, `lint` and `wint`
are in them and `dwc`, `dwg` and `dwb` are not. `rbpb`, `rbsb` and `rbdb`
are the first and the second path in parallel, floored at 1 mΩ as one
resistance with one `gbmin` across the pair. The classic `rbpb`, `rbps`,
`rbpd`, `rbsb` and `rbdb` are inert, and the network holds the resistances
whose prefactor the card writes:

| The card writes | The network holds |
|---|---|
| neither `rbps0` and `rbpd0`, or one of the two | `rbpb` alone: `rbsb` and `rbdb` at `gbmin` and `rbps` and `rbpd` at the floor of 1 mΩ |
| both, and neither prefactor of `rbsb` or neither of `rbdb` | `rbps`, `rbpd` and `rbpb`: `rbsb` and `rbdb` at `gbmin` |
| both, and at least one prefactor of `rbsb` and at least one of `rbdb` (the other takes its default) | the five resistances |

On the card of the table above (10 µm × 1 µm, `Vds = 3 V`, `Vgs = 1.5 V`,
`Vbs = 0`), `@m[vbs]` over `@m[isub]` gives the resistance the substrate
current crosses:

| Card | Resistance | Formed as |
|---|---|---|
| nothing written | 50.000007 Ω | `rbpb = 100 ‖ 100`; the side paths carry `gbmin` alone |
| nothing written, `gbmin = 1e-3` | 43.478271 Ω | `1 / (1/50 + 1e-3 + 2 · (1e3 ‖ 1e-3))` |
| `rbpbx0 = 300`, and the same for `rbpby0` | 75.000011 Ω | `300 ‖ 100` |
| `rbpbx0 = rbpby0 = 300` | 150.000021 Ω | `300 ‖ 300` |
| `rbpbx0 = 300`, `rbpby0 = 1e6` | 299.910069 Ω | `300 ‖ 1e6` |
| one of the two at 0 | 1.0000e-3 Ω | the floor, on the pair |
| `rbps0 = rbpd0 = 50`, `rbps0 = 50` with `rbpd0 = 200`, or `rbps0` with `rbpbx0 = 300` | 50.000007 Ω and 75.000011 Ω | the contacts at `gbmin` carry nothing; one prefactor alone leaves one resistance |
| `rbps0 = rbpd0 = 50`, `gbmin = 1e-3` | 43.650800 Ω | `1 / (1/50 + 1e-3 + 2 · ((1/50 + 1e-3) ‖ 1e-3))` |
| the 26 parameters at their defaults | 25.000002 Ω | `50 ‖ 100 ‖ 100`, the network of five 50 Ω |
| the same, `gbmin = 1e-3` | 23.809526 Ω | `1 / ((1/50 + 1e-3) + 2 · ((1/50 + 1e-3) ‖ (1/50 + 1e-3)))` |
| `rbps0 = 0` | 20.000161 Ω | the floor on `rbps` |

Each exponent moves its own resistance with the effective dimensions. On
the five-resistance network at its defaults, with one parameter moved:

| Parameter | 10 µm × 1 µm | 1 µm × 1 µm | 10 µm × 5 µm | 10 µm on two fingers |
|---|---|---|---|---|
| none | 25.000002 Ω | 25.000018 Ω | 25.000042 Ω | 25.000002 Ω |
| `rbpsw = 1` | 31.428574 Ω | 25.000018 Ω | 31.428625 Ω | 30.000002 Ω |
| `rbpsw = -1` | 20.754718 Ω | — | — | 21.428573 Ω |
| `rbpsnf = 1`, `rbpbynf = 1` or `rbpbxnf = 1` | 25.000002 Ω | 25.000018 Ω | 25.000042 Ω | 27.272729 Ω, 28.571431 Ω and 28.571431 Ω |
| `rbpdl = 1` | 25.000002 Ω | 25.000018 Ω | 30.000017 Ω | 25.000002 Ω |
| `rbpbxl = 1` | 25.000002 Ω | 25.000018 Ω | 31.250053 Ω | 25.000002 Ω |
| `rbsdbxnf = 1` or `rbsdbynf = 1` | 25.000002 Ω | 25.000018 Ω | 25.000042 Ω | 26.923079 Ω |
| `rbsdbxl = 1` | 25.000002 Ω | 25.000018 Ω | 28.571489 Ω | 25.000002 Ω |
| `rbsdbxw = 1` or `rbsdbyw = 1` | 29.245286 Ω | 25.000018 Ω | 29.245347 Ω | 28.571431 Ω |
| `rbsbx0 = rbsby0 = 300` | 28.571431 Ω | 28.571449 Ω | 28.571477 Ω | 28.571431 Ω |
| `rbdbx0 = rbdby0 = 300` | 28.571432 Ω | 28.571459 Ω | 28.571501 Ω | 28.571432 Ω |
| `rbsbx0 = 300` alone | 26.315791 Ω | 26.315808 Ω | 26.315834 Ω | 26.315791 Ω |
| `rbps0 = 300` | 30.434785 Ω | 30.434804 Ω | 30.434834 Ω | 30.434785 Ω |
| `rbpd0 = 300` | 30.434783 Ω | 30.434789 Ω | 30.434797 Ω | 30.434783 Ω |

The width is the one of a finger: at 10 µm on two fingers `rbpsw = 1`
gives `250 + 50` on the source side. The dimensions are the effective
ones: on the one-resistance network `rbpbxw = 1` gives `980 ‖ 100`,
90.740754 Ω, with `wint = 0.1 µm` and `1010 ‖ 100`, 90.991004 Ω, with
`xw = 0.1 µm`, and `rbpbyl = 1` gives `80 ‖ 100`, 44.444449 Ω, with
`lint = 0.1 µm` and `110 ‖ 100`, 52.380961 Ω, with `xl = 0.1 µm`. With
`m = 3` the resistance is a third, as on `rbodymod = 1`; a 4.6 card gives
the same digits and a p-channel card 50.000034 Ω on the one-resistance
network, and at −40 °C and 125 °C it is 50.000004 Ω and 50.000013 Ω: the
resistance does not move with the temperature.

A negative prefactor (`rbpby0 = -100`, `rbps0 = -50` or `rbsbx0 = -100`)
and both paths of `rbpb` at zero leave the oracle without an operating
point: its gmin and source stepping fail and it aborts
(`aborted/body_resistance_negative.sp`). The core refuses such a card at
the three entry points. A `rbodymod` other than 0, 1 and 2 is 0 on a card,
as the oracle sets it with a warning ("What the parameter check does with
a selector" above; `selector_fraction_body.sp`). The guard of the body junctions takes
the nodes of the scalable network as it takes those of the fixed one, with
the contacts at `gbmin` next to the body on the one- and the
three-resistance network. Two biases of the deck follow from it: the
lifted card is not taken to two fingers, where the loop gain of the body
solve reaches the fold, and its reverse operation stops at −0.1 V, where
the junction leaves it alone at −40 °C.

**The body term of an external resistance sees the intrinsic body.** With
`rdsmod = 1` the factor of (5.3.1) that each external resistance takes is
`S0.1(1 / (1 + prwg G) + prwb (V − Vbody))` with `Vbody` the voltage of the
intrinsic body node, lifted by the network. On a card with `rbps = rbpd =
rbpb = 500 Ω`, `rbsb = rbdb = 1e5 Ω`, `alpha0 = 1e-5` (a lift of 0.0866 V),
`rsw = rdw = 100` and `prwb = 0.3` at `Vds = 3 V` and `Vgs = 1.5 V`, the
source-side resistance comes out as `0.982879` times its nominal value and
the drain-side one as `1.862440`: `S0.1(1 + 0.3 (0.0210 − 0.0866))` and
`S0.1(1 + 0.3 (2.9569 − 0.0866))`. With the external body in the term they
would be 1.008786 and 1.888. This was the last error of the 5 V RF decks:
at `Vds = 4.5 V` and `Vgs = 2.25 V` the lift is 52 mV at 27 °C and 78 mV at
−40 °C, and the threshold was `5e-6` V and the substrate current `1.1e-4`
and `1.8e-4` off until the core followed. The internal resistance `rdsw`
takes its body term from the model's `Vbseff` and needs no rule of its own.
`body_resistance.sp` holds both.

**Conducting junctions on the network (ngspice-47, 2026-12-29).** The
six `body_resistance` and `body_resistance_scalable` decks take their
forward body bias and the reverse operation beside it from 0.35 V to
0.5 V, on 3 and 12 instances of each deck, and write `ad`, `as`, `pd` and
`ps` as zero on those instances. An unwritten junction geometry leaves
`gmin` alone, and the written zeros give the `1e-14 A` diode of the
4.5.0 path. All instances now hold `ibs`, `ibd`, `gbs` and `gbd` too.
The junction current matters to the comparison: on `m4` of
`body_resistance_cold.sp` the source junction carries `3.70e-4 A` with
`gbs = 1.84e-2 S`, and against the same bias without the written geometry
the oracle's `vth` moves by `4.9e-3` and its `gmbs` by `3.5e-2`; at 27 °C
`gmbs` moves by `2.8e-4`. The six decks hold 5,868 channel values within
`3.1e-8` and 2,067 junction values within `1.1e-8` above the floors, at
`2e-4`, with no change to the DC core. Reproduce:
`CAPSAICIN_BSIM4_DECK=body_resistance cargo test -p capsaicin --test bsim4_oracle`.

**The root of the body equation (ngspice-47, 2026-12-21).** The body bias
is the root of `Vbody = Vbs + R Isub(Vbody)`, with `R` the resistance of
the network. The residual, `Vbody − Vbs − R Isub(Vbody)`, is `-R Isub` at
the unloaded bias and need not rise from there to its root: on a card
with a strong body effect the substrate current rises as the body rises
from a reverse bias, while the threshold falls and the device conducts
more, and falls again once the body is forward of about half a volt,
where the drain bias left over shrinks. The residual then has a
stationary point of its own, and where the unloaded drop is deep enough
it lies between the unloaded bias and the root. A damped Newton from the
unloaded bias ran into that point and stayed there, volts short of the
root, and reported no convergence where the oracle solves the network.
The core brackets the root first: it probes from the drop the unloaded
current would give, doubles the distance until the residual changes
sign, and closes on the root by regula falsi, halving the residual kept
at the end that stays when the other moves twice in a row. Where the
residual crosses zero between two adjacent floating-point biases, with a
slope in the thousands as at −40 °C on the instance at `Vbs = -2 V`, the
closer of the two is the root to the precision of the arithmetic and the
solve returns it, within a nanovolt of the equation; a larger jump is
still refused.

`body_resistance_peak.sp` and its 125 °C and −40 °C copies hold 19
instances each at `2e-4`, 513 values, 501 above the floors, within
`1.5e-5`: `alpha0 = 4e-5` and `beta0 = 37` with `k1 = 1`, a negative `k2`
and `prwb = 0.6` on 30 µm by 1.5 µm. A body 10 V reverse is lifted by
5.0 V to 6.4 V on `m2` over the three temperatures, and the oracle's `#body` equals the root the core
finds to the ten digits it prints (`-4.141403985 V` at 27 °C); at a gate
bias of 5 V the current lifts the body to forward of the source, to
`5.523497252e-1 V`, whatever the applied body bias, and the damped Newton
is trapped on all of these but the two at 125 °C. The decks also hold the
far side of the stationary point, a p-channel card, four fingers with
`m = 3`, the wider network of 100 Ω resistances, the fixed external
contacts of `rdsmod = 1`, the diffusion resistance, a 4.6 card and
reverse operation. The oracle's junctions carry gmin alone on these
cards, which write no area, so a body forward of the source moves
nothing there.

Not held: a body-dependent external contact at a body lifted forward by
volts. On that card with `rsw = rdw = 100` and `prwb = 0.6` at −40 °C the
equations have a second solution, with both contacts floored at
milliohms, the drain at its port bias, `isub = 1.38 A` and the body
34.6 V above the bulk, which the core's two-dimensional Newton reaches
from the unloaded biases; the oracle's solution has a lift of 3.7 V and
lies near another root of the core's equations without lying on it, so
the body term of a contact at so forward a body is not held either. The
deck takes the contact without a body term, and the core refuses a body-dependent
contact whose body is lifted more than a volt forward of the source
(`a_body_dependent_contact_at_a_lifted_body_is_not_answered_wrongly`).

**The junction current, which the core does not model.** The junction
current of a forward-biased body junction crosses the network as well. The
wrappers of both PDKs write `ad`, `as`, `pd` and `ps` on their MOSFET, and
in the oracle's 4.5.0 path zero effective area and perimeter select the
diode with `1e-14 A` of saturation current ("A junction with zero area
conducts in the 4.5.0 path and not in 4.6.x"). Omitted geometry can also
select that diode when the layout gives both values as zero. With the
channel off (`Vds = 0.1 V`, `Vgs = 0`) the current into the external body
is the same for a 3 µm × 0.5 µm device and a 20 µm × 0.7 µm
one, and follows `1e-14 · exp(V / (njs · Vt))` per device:

| Card | `njs` | 0.4 V | 0.5 V | 0.6 V | 0.7 V | 0.5 V at −40 °C | 0.5 V at 125 °C |
|---|---|---|---|---|---|---|---|
| `nfet_01v8` | 1.2928 | 1.65e-9 A | 3.28e-8 A | 6.52e-7 A | 1.28e-5 A | 2.34e-6 A | 8.7e-10 A |
| `nfet_g5v0d10v5` and `nfet_g5v0d16v0` | 1.0773 | 1.76e-8 A | 6.38e-7 A | 2.26e-5 A | 4.95e-4 A | 9.51e-5 A | 8.0e-9 A |
| `pfet_01v8` | 1.3632 | 8.96e-10 A | 1.53e-8 A | 2.60e-7 A | 4.42e-6 A | 8.70e-7 A | 4.9e-10 A |

The current is larger at a colder temperature and turns on fastest on the
cards with the smaller `njs`. The drain junction follows the same law with
`njd`, and a card that leaves `njd` unwritten gives it `njs`: the current
is the same at either terminal of the sky130 cards, and the guard of the
body junctions judges each with the coefficient the oracle gives it
("Other pinned sky130 devices"). It lowers the intrinsic body: on
`nfet_g5v0d10v5` at an external body bias of +0.5 V the 0.62 µA leave
`@m[vbs]` at 0.4999922 V, 12.5 Ω times the current, the figure the probe
that opened this point measured at 8.95 mA. The core refuses a body
junction whose estimated current would move the body by more than `1e-4 V`
(the estimate is below). At 27 °C the guard admits the 0.5 V forward body
bias in `pinned_sky130_nfet_g5v0d10v5.sp`, where the relative error in
`gmbs` is `8.9e-5`. Beyond it, a comparison at a forward body bias or a
reverse drain bias of more than about 0.5 V is a known gap until the
junction current is modelled. The estimate takes the bias of the
junction's node against the intrinsic source and drain, where the oracle
puts the junction, so the 5 V RF instances at +0.5 V, whose source
resistance lifts the intrinsic source to 0.22 V, pass it. The synthetic
`body_resistance` decks kept their forward body bias at 0.35 V then. The gap
and the guard described here closed when the core took the junction
currents ("The source and drain junction diodes"); the measurements below
record why the biases had been reduced.

On the 1 µm × 0.5 µm `nfet_g5v0d10v5` at `tt`, with `Vds = Vgs = 0`
and `Vbs = +0.5 V`, the current magnitude through the external body voltage
source rises from 1.2414 µA at 27 °C to 183.918 µA at −40 °C, a factor
of 148.

The table gives this current magnitude at `tt` and −40 °C. The
forward-body probes set `Vds = Vgs = 0` and sweep `Vbs` (positive for
n-channel, negative for p-channel). The reversed-drain probes set
`Vbs = Vgs = 0` and sweep `Vds` (negative for n-channel, positive for
p-channel). Column headings give the magnitude of the swept voltage.

| Card and device | 0.35 V | 0.4 V | 0.5 V |
|---|---|---|---|
| `nfet_g5v0d10v5`, 1 µm × 0.5 µm | 0.21 µA | 2.1 µA | 184 µA |
| `nfet_g5v0d16v0`, 20 µm × 0.7 µm, body forward | 0.21 µA | 2.1 µA | 184 µA |
| `nfet_g5v0d16v0`, 20 µm × 0.7 µm, drain reversed | 0.11 µA | 1.1 µA | 94 µA |
| `pfet_g5v0d16v0`, 20 µm × 0.66 µm, drain reversed | 0.10 µA | 1.0 µA | 91 µA |
| `pfet_01v8_hvt`, 10 µm × 0.15 µm | 0.021 µA | 0.15 µA | 8.1 µA |
| `rf_nfet_01v8_bM02`, 1.65 µm × 0.15 µm, `m = 2`, no diffusion squares | 0.028 µA | 0.19 µA | 8.0 µA |

Until 2026-12-29 the cold decks reduced the affected forward-body or
reversed-drain bias to 0.35 V in magnitude. For example, X7 of `nfet_g5v0d10v5` has
`Vds = 2.25 V` and `Vgs = 4.5 V`. There the current magnitude falls from
94.14 µA at `Vbs = 0.5 V` to 0.1054 µA at `Vbs = 0.35 V`.

**The junction of a lifted body sits at the source-side node.** When the
substrate current lifts the intrinsic body, `rbsb` and `rbps` divide
the lift in half at the source-side junction while its current is small.
On the drain side `rbdb` and `rbpd` form the corresponding divider. The
table shows the node voltages relative to the source on the 20 µm × 0.7 µm
`nfet_g5v0d16v0` device at `Vgs = 10 V` and `Vbs = 0`.

| Corner, temperature | `Vds` | `#body` | `#sbody` | `@m[isub]` | body source |
|---|---|---|---|---|---|
| `tt`, 27 °C | 14 V | 0.2332 V | 0.1166 V | 9.330 mA | 9.330 mA |
| `tt`, 27 °C | 16 V | 1.0334 V | 0.5167 V | 41.335 mA | 41.334 mA |
| `ff`, 27 °C | 12 V | 0.1960 V | — | 7.843 mA | 7.843 mA |
| `ff`, 27 °C | 14 V | 0.9281 V | 0.4640 V | 37.122 mA | 37.122 mA |
| `ff`, 27 °C | 15 V | 1.6222 V | 0.7363 V | 66.365 mA | 63.391 mA |
| `sf`, 27 °C | 14 V | 0.8547 V | 0.4273 V | 34.188 mA | 34.188 mA |
| `sf`, 27 °C | 15 V | 1.5356 V | 0.7224 V | 62.319 mA | 60.517 mA |
| `tt`, −40 °C | 14 V | 0.4535 V | 0.2268 V | 18.141 mA | 18.141 mA |

At 14 V the body supply current and `@m[isub]` agree to the displayed
precision at each corner and temperature shown. At `ff` and 27 °C the
difference grows from 0.171 µA at 14 V to 2.97 mA out of 66.365 mA at
15 V as the junction conducts. At `sf` the difference reaches 1.80 mA at
15 V, and at −40 °C 37 µA, at `#sbody` = 0.4767 V. Until 2026-12-18 the
core's estimate took the lift itself as the junction's forward bias, and
the guard refused 14 V and 15 V alike at `ff`, at `sf` and at −40 °C. The
estimate now takes this node (next paragraph): the three decks then held `x23`
and `x26` at 14 V and left out `x24` at 15 V, which they hold since
2026-12-29.

**Where the oracle puts the junctions, and what their current moves
(ngspice-47, 2026-12-18).** Each junction sits at the node between two
resistances of its side: `rbsb` joins the source-side node to the external
bulk node and `rbps` joins it to the intrinsic body, and `rbdb` and
`rbpd` do the same on the drain side. On the card of the lift above, at a
lift of `5.27991873e-4 V`, `#sbody` and `#dbody` sit at `2.63996e-4 V`;
with `rbsb = 10 Ω` at `7.54274e-5 V`, a sixth of the lift, with
`rbps = 10 Ω` at `3.77137e-4 V`, five sixths, and the same on the drain
side for `rbdb` and `rbpd`. The junctions connect to the intrinsic source
and drain: on a card with `rdsmod = 1` and 100 Ω contacts, whose channel
current lifts the intrinsic source to 0.0224 V at an external body bias
of 0.5 V, `@m[ibs]` is `1.0457e-6 A`, the current of 0.4776 V.

With the channel off at an external body bias of 0.5 V and `Vds = 0.1 V`,
the junction current lowers the intrinsic body by the drop it leaves
across the network. The oracle's `v(#body)` on six networks of the card,
with the junction areas written, and the response of the body to the
current of each junction that follows from it:

| Network | `v(#body)` | lowered by | source side | drain side |
|---|---|---|---|---|
| five 50 Ω | 0.4999683557352070 | 3.16444e-5 V | 12.5 Ω | 12.5 Ω |
| `rbsb = 10 Ω` | 0.4999905678661560 | 9.43213e-6 V | 3.57 Ω | 10.71 Ω |
| `rbps = 10 Ω` | 0.4999551318843801 | 4.48681e-5 V | 17.86 Ω | 10.71 Ω |
| `rbpb = 10 Ω` | 0.4999894476200326 | 1.05524e-5 V | 4.17 Ω | 4.17 Ω |
| `rbpd = 10 Ω` | 0.4999725028004488 | 2.74972e-5 V | 10.71 Ω | 17.86 Ω |
| `rbdb = 10 Ω` | 0.4999732453940730 | 2.67546e-5 V | 10.71 Ω | 3.57 Ω |

The last two columns are the response of the linear network to a current
injected at a side node. Of the five conductances, `x` and `y` from the
node of that side to the bulk node and to the body, `x'` and `y'` the same
on the other side and `z` across `rbpb`, it is
`y / ((x + y) (z + y + x' y' / (x' + y')) − y²)`: the junction's current
does not all reach the body, and which of the two resistances of its side
is lowered decides how much does. With each junction's current taken at
the bias its node has before its own current lowers it, the core's
estimate of each row is above the oracle's displacement, by `0.3 %` at
most.

The displaced body moves the substrate current, which the body solve
takes back across the network, so the displacement is amplified by
`1 / (1 − R dIsub/dVbody)`, with `R` the resistance the substrate current
crosses: the loop gain of the solve. On the 40 Ω network at `Vds = 10 V`
and `Vgs = 5 V`, a lift of 0.8179 V, the junction carries `7.36e-8 A` at
`#sbody` = 0.4090 V and the body sits `8.34e-7 V` below the
`0.8179069746 V` of the probe without the junction areas, an eighth more
than 10 Ω times the current: the loop gain is 0.117 there. A junction
biased beyond the exponential's range, `1.03 V` at `njs = 1`, is not
estimated: at the 1 mΩ floor the oracle's junction carries 2.9 A at 1.5 V
and lowers its body by `7.2e-4 V`.

**Sensitivity to a small junction drop.** For displacements up to 100 µV,
the guard evaluates the intrinsic device at the solved body bias and at
that bias minus the estimated displacement. It allows a relative change
of `5e-4` in each of `vth`, `vgsteff`, `vdsat`, `vdseff`, `id`, `isub`,
`gm`, `gds` and `gmbs`, reserving half of the `1e-3` tolerance for other
model and numerical errors. The comparison uses the current and conductance
floors in [the oracle metric](models.md#the-metric-and-tolerances). In
reverse operation it checks both the intrinsic drain conductance and the
conductance referred to the applied drain terminal. The estimate covers
displacement of the intrinsic body at fixed intrinsic source and drain
voltages.

The two [single-device probes](../capsaicin/tests/bsim4_decks/refused/)
gave the following ngspice-47 results with written zero junction geometry,
when all three DC entry points refused both biases.

| Card and bias `(Vds, Vgs, Vbs)` in volts | Observable | Without junction current | ngspice-47 | Relative error |
|---|---|---:|---:|---:|
| `body_resistance.sp` model `net`, 27 °C, (3, 1.8, 0.525) | `gmbs` | −23.75224 µS | −23.45274 µS | 1.28% |
| sky130 `pfet_01v8_hvt`, `tt`, −40 °C, (−0.9, −0.5, −0.514) | `id` (oracle convention) | 9.024745 nA | 9.014721 nA | 0.111% |

**A forward body bias at −40 °C.** The largest error left on the sky130
decks, `1.2e-4` on `gmbs` at a forward body bias of 0.5 V, is located, and
it is not in the DC equations: it is the oracle's body junction. On the
1.65 µm × 0.15 µm core of `rf_nfet_01v8` (`m = 2`, `Vds = 0.9 V`,
`Vgs = 1.8 V`), the relative error of `vth` and of `gmbs` against the
applied body bias is:

| `Vbs` | 0 | 0.2 V | 0.3 V | 0.4 V | 0.45 V | 0.5 V |
|---|---|---|---|---|---|---|
| `vth`, 27 °C | 1.7e-10 | 7.2e-12 | 2.4e-9 | 5.5e-8 | 2.6e-7 | 1.2e-6 |
| `vth`, −40 °C | 1.5e-10 | 1.4e-10 | 1.2e-8 | 6.2e-7 | 4.4e-6 | 3.2e-5 |
| `gmbs`, 27 °C | 4.6e-10 | 3.1e-11 | 8.0e-9 | 1.7e-7 | 7.8e-7 | 3.5e-6 |
| `gmbs`, −40 °C | 8.8e-10 | 7.2e-10 | 5.0e-8 | 2.4e-6 | 1.7e-5 | 1.2e-4 |

Fed the oracle's own printed intrinsic biases (`@m[vbs]`, `@m[vds]` and
`@m[vgs]`), with the terminal resistances and the network taken off the
card, the core returns the oracle's `vth` to `3e-16` and its `vgsteff`,
`vdseff` and `id` to `1e-9` at every bias of the table, so the difference
is in the node voltages. At `Vbs = 0.5 V` and −40 °C the oracle's `#body`
and `#sbody` sit at 0.499918 V, 82 µV below the applied bias, and its body
source carries 0.19 µA where `@m[isub]` is `1.6e-15 A`: a current of the
junction alone, which the core does not model. With `dvth/dvbs` at −0.26
there, the `2.3e-5 V` of `vth` are an intrinsic body bias `8.8e-5 V` above
the oracle's. The estimated drop and the change in each observable pass
the guard, and the deck holds the instance at `1e-3`. The same instance
gives `gmbs` to `1.2e-4`.

**The cells' junction geometry (ngspice-47, 2026-12-20).** That residual
is an artefact of the decks, not of the cards. The RF core decks left the
cells' junction areas and perimeters out, and in the 4.5.0 path an omitted
area selects the fixed diode of `1e-14 A`, which at some temperatures
conducts more than the cell's own junction. On the same 1.65 µm × 0.15 µm
core of `rf_nfet_01v8` (`m = 2`, `Vds = 0.9 V`, `Vgs = 1.8 V`,
`Vbs = 0.5 V`), with `ad = 0.231`, `as = 0.462`, `pd = 1.93` and
`ps = 3.86` as its cell writes them (µm² and µm under the library's
`scale`), the oracle prints:

| Quantity | 27 °C | −40 °C | 125 °C |
|---|---|---|---|
| `ibs`, the areas omitted | 14.0 nA | 556 nA | 0.59 nA |
| `#body`, the areas omitted | 0.49999381 V | 0.49975421 V | 0.49999974 V |
| `ibs`, the cell's areas | 2.5 nA | 3.4 pA | 1.15 µA |
| `#body`, the cell's areas | 0.49999889 V | 0.499999999 V | 0.49949206 V |

The cell's junction is the ordinary diode of the card (`jss = 2.75e-3
A/m²`, `njs = 1.293`, `xtis = 2`): it drops the intrinsic body by 1.1 µV
at 27 °C, by nothing measurable at −40 °C and by 0.5 mV at 125 °C, where
`vth` moves by `2.8e-4` relative and `gmbs` by `4.8e-4`. On the p-channel
card at `Vbs = -0.5 V` and 125 °C the junction carries 0.29 µA on the
1.65 µm by 0.25 µm core (`gmbs` `3.2e-4`) and 0.47 µA on the four-finger
3.01 µm one; on the 5 V card it carries 1.2 µA on X5 of
`pinned_sky130_rf_nfet_g5v0d10v5.sp`, moving its `gmbs` by `5.9e-5`.

The 21 decks of `rf_nfet_01v8`, `rf_pfet_01v8` and `rf_nfet_g5v0d10v5`
now carry the areas and perimeters on every call, as the cells write them:
4,662 values, 4,457 above the floors, within `5.9e-5` at `1e-3`. With the
junction geometry the guard accepts every instance of the cold decks, so
X5 of the cold `rf_nfet_01v8` deck is back at 0.5 V, and the two cold
decks agree within `3.5e-8` and `1.5e-7` where they were `1.18e-4` and
`1.2e-4` off. The hot decks of the 1.8 V cards are the other way round:
there the cell's junction conducts more than the fixed diode on X5, X12
and X23, which took 0.35 V while the core did not model it and take 0.5 V
since 2026-12-29 (−0.5 V on the p-channel card). The hot deck of the 5 V card keeps 0.5 V, which the
guard accepts, and its largest error is the `5.9e-5` of that junction. No
cell of `rf_nfet_01v8_lvt` writes a junction area: its fixed-size cells
call the standard wrapper at their size alone, so that deck is unchanged.

**A forward body bias of 1.25 V**, as the probe that opened this point
applied to the p-channel 5 V device, is beyond that: the external body
source carries 8.95 mA and the oracle's `#body`, `#dbody` and `#sbody` sit
at −1.138 V, −1.194 V and −0.970 V against the external −1.25 V, which the
core refuses.

**Where the lift goes.** The 16 V n-channel card (20 µm × 0.7 µm, `Vgs =
10 V`, 27 °C) has `alpha0 = 3.03e-5` and `beta0 = 75`, and its substrate
current lifts the body by 25 Ω times itself:

| `Vds` | 8 V | 10 V | 11 V | 12 V | 13 V | 14 V | 15 V | 16 V |
|---|---|---|---|---|---|---|---|---|
| `@m[isub]` | 0.17 µA | 62.1 µA | 364 µA | 1.405 mA | 4.05 mA | 9.33 mA | 20.2 mA | 41.3 mA |
| `@m[vbs]` | −2.0e-5 V | 1.53e-3 V | 9.07e-3 V | 0.0351 V | 0.1013 V | 0.2332 V | 0.5043 V | 1.0333 V |
| `@m[vth]` | 0.78526 V | 0.78459 V | 0.78208 V | 0.77352 V | 0.75116 V | 0.70314 V | 0.58193 V | 0.36445 V |
| body current less `isub` | 8e-12 A | 1e-11 A | 1e-11 A | 1e-11 A | 1e-11 A | 2e-11 A | −7e-11 A | −1.13e-6 A |

The core follows to 15 V: the instances `x22` to `x26` of
`pinned_sky130_nfet_g5v0d16v0.sp`, at 12, 14 and 15 V and at `Vgs = 5 V`,
agree within `7.7e-10`. At 16 V the body-source junction is forward-biased
by 0.52 V at the source-side node and carries 1.1 µA, which moves the
body by about `1e-5 V`; the core refused the instance while its estimate
took the lift as the junction's bias, and since it takes the node
(2026-12-18) `x27` of the `tt` deck holds the 16 V within `1.5e-5`, on
`gmbs`. The p-channel 16 V card (`alpha0 = 2e-7`) carries 39 µA
at 16 V, a lift of 1 mV.

The pinned decks now take the biases the network used to deny them, and
their largest errors fell with it: `pinned_sky130_rf_nfet_g5v0d10v5.sp`
from `1.09e-4` to `1.8e-7` with the drain bias at 4.5 V where the substrate
current peaks, its `ss`, `ff`, `sf`, `fs`, −40 °C and 125 °C copies from
`1.5e-4` and less to `8.5e-7` and less, `pinned_sky130_pfet_g5v0d10v5.sp`
from `1.70e-4` to `7.3e-7` with the 3.5 µm device at −4.5 V, and
`pinned_sky130_nfet_g5v0d16v0.sp` from `1.15e-4` to `1.3e-5`. What is left
of the `1e-4` class on the sky130 decks is not the network: the `gmbs` of
`nfet_g5v0d10v5` at 0.5 V. The `gmbs` of `rf_pfet_01v8` at −40 °C and a
forward body bias of 0.5 V (`1.2e-4`) was the fixed zero-area diode and
left with the cells' junction geometry (2026-12-20, above).

### The instance parameters `delvto`, `mulu0` and `dtemp` (ngspice-47, 2026-12-19)

The oracle's BSIM4 instance carries `delvto` and `mulu0` and reads `dtemp`.
The probes use the `base` card of `operating_temperature.sp` and the cards
in the `instance_parameters` decks.

- **`delvto` adds to the card's signed `vth0`.** Add it to a given NMOS
  `vfb` and subtract it from a given PMOS `vfb`. The effective threshold
  and flat-band voltage shift by the same amount in the equivalent NMOS
  convention, preserving `Vth0 - Vfb - Φs` in the charge thickness
  (3.1.3 to 3.1.5). Poly-gate depletion (1.2.4) uses the shifted `vfb`.
  With `vfb` omitted, the base NMOS card at `delvto = 0.01 V` matches the
  card with `vth0 = 0.31 V` to every printed digit. With `vfb = -0.9 V`
  given, the equivalent card has `vth0 = 0.31 V` and `vfb = -0.89 V`,
  also with `ngate = 5e18 cm⁻³`. Keeping `vfb = -0.9 V` in the equivalent
  card changes `id` by `1.5e-3` relative at `Vds = Vgs = 3 V`.
  On the 10 µm × 1 µm PMOS `pflat` card (`m21` in `instance_parameters.sp`)
  at 27 °C and `Vds = Vgs = -3 V`, `delvto = 0.01 V` on
  `vth0 = -0.30 V` and `vfb = -0.90 V` gives the same
  `id = 0.0110427876545240 A` as the card with `vth0 = -0.29 V` and
  `vfb = -0.91 V` at `delvto = 0`. Using `vfb = -0.89 V` on that card
  changes `id` by `3.71e-4` relative.
  An omitted `vfb` follows from the shifted `vth0` before the stress
  shift. In the NMOS stress probe, the shifted instance matches to
  `1e-5` in `id` a stress-free card with both `delvto` and the measured
  stress shift added to `vth0` and with `delvto` added to the unshifted
  derived `vfb`. Omitting `delvto` from either card value changes `id`
  by `8e-5` to `3e-4`.
- **`mulu0` multiplies the `u0` of the card after its geometry scaling.**
  `mulu0 = 1.1` matches the card with `u0`, `lu0` and `wu0` each multiplied
  by 1.1 to `1e-15` at 27, 125 and −40 °C. Multiplying `u0` alone changes
  the current by `4.5e-9`. The identity holds with the stress effect on,
  at `mobmod = 1` with `ud`, with `rdsw`, on the 4.6 line and with `up`,
  `lp`, `ute` and `ua1`. The parameter check is fatal on a multiplier that
  leaves the mobility at or below zero: `mulu0 = 0` and `mulu0 = -1` print
  `Fatal: u0 at current temperature = 0 is not positive.` and
  `= -0.04` (`aborted/mobility_multiplier_zero.sp` and
  `aborted/mobility_multiplier_negative.sp`), and the core refuses them as it
  refuses a non-positive `u0`.
- **`dtemp` moves nothing.** `dtemp = 20`, `300` and `-40 °C` on a 4.5
  card, `150 °C` on a 4.6 card and `-100 °C` on a p-channel card, at
  `paramchk` 0 and 1, print the values of the instance without it: `vth`,
  `vgsteff`, `Vdsat`, `Vdseff`, `id`, the three conductances, the junction
  currents, `isub`, the GIDL current and the capacitances. The DC core no
  longer refuses it. A wrapper that passes `dtemp` to the expression of a
  resistor, as the gf180mcu 10 V pair does, is unaffected: its MOSFET line
  does not carry it.

### What the oracle settled for the threshold voltage (ngspice-47, 2026-12-16)

The cards in `capsaicin/tests/bsim4_decks/threshold_terms.sp`
isolate individual terms of (2.5.5) at
`vth0 = 0.3`, `toxe = 4e-9`, `u0 = 0.04`, `k1 = 0.275`, `k2 = 0`.

- **Threshold parameter domains.** The oracle rejects nonpositive
  effective `ndep` and pocket lengths `lpe0` or `lpeb` below `-Leff`.
  On the 10 µm × 1 µm `slow` card of `source_velocity.sp`, the
  combinations `ndep=1e17 lndep=-2e17`, `llpe0=-2e-6`, and
  `llpeb=-2e-6` each fail the operating point. The evaluator checks these
  domains after geometry scaling at all three public entry points.

- **The narrow-width term carries `Φs`, not its square root.** With
  `lpe0 = 0`, `dvt0 = 0`, `eta0 = 0`, `k3 = 80` and `W = 1 µm`, the
  oracle raises `Vth` by 0.0750624 V: `k3 · toxe / (W + w0) · Φs`.
  The square root the page shows would give 0.0828 V.
- **DIBL's length factor has no `Leff` in the numerator.** With `dvt0 = 0`
  and `eta0 = 0.08`, the drop at `L = 0.15 µm` is 0.0089796 V at
  `Vds = 1.5 V` and 0.0029929 V at `Vds = 0.5 V`, and 0.0005169 V at
  `L = 0.3 µm`: `0.5 / (cosh(dsub · Leff / lt0) − 1) · (eta0 + etab ·
  Vbseff) · Vds`, linear in `Vds`. The short-channel term does carry
  `Leff`, as (2.4.7) shows. Below `η = 10⁻⁴`, where
  `η = eta0 + etab · Vbseff`, the oracle uses
  `5×10⁻⁵ + 2.5×10⁻⁹ / (1.5×10⁻⁴ − η)`. With `eta0 = 0` and zero body
  bias, varying `Vds` from 0 to 1.5 V shifts the threshold of the
  0.1 µm device in `threshold_potentials.sp` by 23.12 µV.
- **`ud` sits inside the mobility denominator with `toxe²`.** `ud = 1e14`
  against `ud = 0` changes the drain current by 4.2e-5 relative; with
  `toxe` to the first power it would change it by a factor of thousands.
- **`k1` and `k2` of the body effect, `Vbc`, `dlc` and temperature.** The
  first term of (2.5.5) is `k1ox √(Φs − Vbseff) − k1 √Φs`, so `toxm`
  shifts `Vth` at zero bias; `Vbc` is `-30 V` for `k2 ≥ 0` and is
  limited to `-3 … -30 V` otherwise. The smoothing toward `Vbc` feeds the
  smoothing toward `0.95 · Φs` for either sign of `Vbs`. With
  `toxe/toxm = 2` and `k2 = 0.3`, the threshold at `Vbs = −1 V`
  is 1.392540070 V and both smoothing steps are measurable.
  A `vbm` below either limit takes its place, and a `vbm` above it
  changes nothing ("The body-bias limit with `vbm`" below).
  `dsub` takes the value of `drout` when the card omits it, and `dvt1w`
  multiplies `Weff · Leff`.
  the DC length and width reductions are `lint` and `wint`, not `dlc` and
  `dwc`; the temperature enters as `(kt1 + kt1l/Leff + kt2 Vbseff)(T/Tnom − 1)`
  with `Φs` taken at `tnom`; the stress shift applies only when the
  instance gives `sa` and `sb`; and a reversed `Vds` interchanges drain and
  source. The oracle's `@m[vth]` is a magnitude for a p-channel card.
- **An omitted `toxm` takes the initial `toxe`.** A written `toxe` of
  4 nm gives the body effect of the card's `k1 = 0.275`. The same
  electrical thickness derived from `toxp` alone gives the body effect
  of `0.275 · 4/3` (see the oxide defaults above).
- **The defaults the oracle resolves** on a bare `version = 4.5` card
  differ from common recollection in `ngate 0`, `vfb 0`, `xw 0`,
  `lpe0 1.74e-7`, `lpeb 0`, `minv 0`, `ua 1e-9`, `ub 1e-19`,
  `uc -4.65e-11`, `ud 1e14`, `lp 1e-8`, `prwg 1`, `rdsw 200`, `rsw 100`,
  `rdw 100`, `fprout 0`, `pscbe2 1e-5`, `beta0 0`, `bgidl 2.3e9` and
  `kvsat 0`. `capsaicin/src/bsim4/params.rs` carries these.

- **Nominal thermal voltage.** In `threshold_potentials.sp` the last two
  cards set `k3 · toxe / (W + w0) = 1` and zero drain and body bias,
  leaving `Vth − vth0 = Φs`. At `tnom = 27 °C` and
  `ndep = 1.7×10¹⁷ cm⁻³`, this yields 0.820995508 V. Varying `ndep` at
  fixed `tnom` gives a slope of `8.617087×10⁻⁵ · Tnom` against
  `ln(ndep)`. Using that thermal voltage in (12.7.4), (2.2.7) and (2.4.2)
  reproduces the measured surface potential to the precision shown here.
  With the short-channel term isolated at zero drain bias, varying
  `nsd` gives the same built-in voltage as (2.4.2).

### The printed conductance at the DIBL floor (ngspice-47, 2026-12-29)

`refused/threshold_degenerate.sp` keeps the current of a card whose DIBL
shift crosses a thermal voltage within 10 nV refused. The reason is in
the oracle's own current, which `refused/threshold_degenerate_slope.sp`
reads on four of its cards at `Vds = 0` and at 0.1 µV and 1 µV either
side, on the 0.15 µm device at `Vgs = 1.5 V` and `Vbs = −0.5 V`. At
zero drain bias the cards at `dsub` of 0, `1e-15`, 0.01 and 0.56 µm
print one operating point, `vth`, `vgsteff` and `vdsat` alike to
`1e-12`. The two degenerate cards print a `gds` of `1.401881801e-3 S`
against the control's `1.402240039e-3 S`, `2.56e-4` apart. The
secants of the degenerate current do not reach that value: at 0.1 µV
the degenerate cards print `vth = −3.35e6 V` and `id = 1.09e-14 A`,
`8e-5` of the control's `1.40e-10 A`, and at 1 µV `1.10e-14 A`. The
current does not stay collapsed toward zero, though: at 1 pV
(m21, m22) `dsub = 0` prints `6.77e-14 A`, `48.25` times the
control's `1.40e-15 A`. These probes establish the discrepancy at
0.1 µV and 1 µV and leave the derivative at zero unresolved. On the
control and on the card at `dsub = 0.01`, which the core holds, `id`
over `Vds` approaches the printed `gds` as the bias shrinks, from
`1.3e-6` and `4.7e-5` relative at 1 µV to `1.3e-7` and `4.7e-6` at
0.1 µV. The degenerate cards have no such approach to their printed
`gds`, so the core keeps the point refused.

With its guard lifted, the core gives the control's `gds` at zero
bias on all four cards, `1.402240039115e-3 S`, and reproduces the
oracle's degenerate `Vdsat` at 0.1 µV and 1 µV to `1e-9` and better.
The degenerate current agrees less well. As the relative error
`|core / oracle − 1|`, taken without a floor since these currents are
below the `1e-12 A` floor of the compared decks, it is `3.50e-3` at
±0.1 µV (`1.098178706e-14 A` against `1.094351726e-14 A` at +0.1 µV
on `dsub = 0`), `1.62e-3` at +1 µV and `4.6e-12` at −1 µV. To
reproduce, remove the `return Err(STEEP_DIBL)` check in
`capsaicin/src/bsim4/dc.rs` in a scratch build and call `Dc::evaluate`
at the bias of each instance of the deck. The core does not reproduce
the oracle's conductances between `1e-14 V` and `1e-8 V`, and no floor separates them: on `dsub = 0`
the oracle prints a `gds` from `2.41e-3 S` at 10 fV through zero to
`−1.31e-8 S` at 1 nV, `−1.37e-6 S` at −0.1 nV and `−1.48e-6 S` at
+0.1 nV, while its current is the same at either sign to `1e-11`; the
core's differs from each by `4e-5` to its own size. The refusal of
the card is kept.

### A card that omits `k1`, `k2` or `vth0` (ngspice-47, 2026-12-24)

Each statement comes from running the oracle on the `body` card of
`threshold_terms.sp` at `k2 = 0.3`, on devices of 1 µm and 10 µm, at
`Vds = 1 mV` and `Vgs = 1.5 V`, solving the printed thresholds for the `k1`
and `k2` of the card on body biases from 0 to −40 V; where the pair is a
constant one the fit is exact.

- **One coefficient omitted takes the default of the manual.** `k2 = 0.3`
  with `k1` omitted is `k1 = 0.53 V^½`, with `Warning: k2 should be
  specified with k1.`; `k1 = 0.275` with `k2` omitted is `k2 = -0.0186 V`,
  with `Warning: k1 should be specified with k2.` The default takes none of
  the geometry terms the card writes for the omitted coefficient: `lk1 =
  0.1` at 1 µm leaves `k1 = 0.53`, where a written 0.53 is 0.63 there. A
  written coefficient is scaled as everywhere.
- **`vth0` omitted follows from the flat-band voltage**, that of the
  equivalent n-channel device: `vfb + Φs + k1 √Φs`, with `Φs` at `tnom`,
  `phin` included, and the `k1` the card holds at the instance, written and
  scaled (`lk1 = 0.1` at 1 µm gives 0.375), the default, or the derived
  pair. On a p-channel card the value is negated: the oracle prints the same
  digits for a `pmos` card that omits `vth0` and for one that writes
  `vth0 = -(vfb + Φs + k1 √Φs)` at the mirrored biases. The value takes no
  geometry term of `vth0`: `lvth0 = 0.05` moves nothing. A card that omits
  `vfb` together with `vth0` has the flat-band voltage at `-1 V`, on either
  release line, its geometry terms inert (`lvfb = 1`, `wvfb = 2`); with
  `vth0` written, an omitted `vfb` follows from it as before.
- **Both omitted take the pair (2.2.8) to (2.2.12) derive**, from the
  doping, the profile depth and the body bias at which the depletion width
  reaches it: `γ1 = sqrt(2 q εsi NDEP) / Cox`, `γ2 = sqrt(2 q εsi NSUB) /
  Cox`, `Φs - Vbx = q NDEP XT² / (2 εsi)`, `k2 = (γ1 - γ2)(sqrt(Φs - Vbx) -
  sqrt(Φs)) / (2 sqrt(Φs) (sqrt(Φs - Vbm) - sqrt(Φs)) + Vbm)` and `k1 = γ2 -
  2 k2 sqrt(Φs - Vbm)`. The denominator is the negative square of the
  overdrive of `vbm` below the surface potential. The derivation reads the
  geometry-scaled `ndep`, `nsub`, `xt` and `vbm` (`lvbm = -37` is the
  `vbm = -40 V` of the explicit card at 1 µm and `-6.7 V` at 10 µm), `Φs` at
  `tnom` and `toxe`, once: the pair does not move with the temperature of
  evaluation. `Vbc` is then that of (2.5.9), `0.9 (Φs - (k1 / 2 k2)²)`
  limited to `-3 … -30 V`, the lesser with `vbm`, and the body effect
  saturates: at the default `vbm` the threshold rises to `0.3421759 V` and
  stays there from −8 V on.
- **Two departures from the manual's constants, measured and not located.**
  The oracle forms `γ1` and `γ2` at `0.99851608796026` of (2.2.10) and
  (2.2.11) and the depletion term of (2.2.12) at `1.00022952483786` times
  what the constants of the rest of the model give. With the two factors the
  pair of thirteen cards is reproduced to `1e-13`: `vbm` of −3, −5, −10 and
  −40 V; `nsub` of `1e16`, `1e17` and `2e17 cm⁻³`; `xt` of `1e-7`, `1.55e-7`,
  `3e-7` and `1e-6 m`; `ndep` of `1e17`, `1.7e17` and `5e17 cm⁻³`; `phin` of
  0.3 V; `epsrox` of 7; and the card at `tnom = 125 °C` to `1e-10`. A card
  that writes `vbx` leaves the second factor out: its pair is the manual's
  with the first alone. Neither factor is a constant of the rest of the
  model: the poly-gate depletion reads `εox² / (2 q NGATE εsi)`, the inverse
  of the first combination, and scaling it by that inverse fails the
  comparison of the committed decks. The core carries the two as
  `DERIVED_GAMMA` and `DERIVED_VBX_DEPLETION`.
- **The zero of the denominator is fatal.** At `vbm = 0` the oracle fails
  the operating point (`aborted/threshold_omitted_vbm_zero.sp`); the core
  refuses a card that omits both coefficients at a `vbm` at or above zero,
  by name, at its three entry points.

`threshold_omitted.sp` and its 125 °C and −40 °C copies hold 94 cards on 470
instances each: 3,646 values, 3,548, 3,610 and 3,494 of them above the
floors, within `2.7e-6`, `1.5e-5` and `1.7e-6` at `2e-4`. Every `o_` card
omits a value and sits beside the `c_` control that writes what the oracle
gives it: `k1` omitted at five biases in the linear region, in saturation
and in subthreshold, at zero, at a reverse and at a forward body bias, with
`lk1`, on a p-channel card at the mirrored biases, with `toxm`, on the 4.6
line, on a short and narrow device on two fingers with `m = 3`, under
`delvto`, and with `vth0` omitted at `vfb = -0.9 V` and at the `-1 V` of an
omitted `vfb`; `k2` omitted in the same range, with `lk2`, at `k1 = 0.05`,
where (2.5.9) puts `Vbc` at its `-3 V` limit and the body effect saturates
there, and with `vth0` omitted; `vth0` omitted with `k1` and `k2` written,
at `vfb = -0.9 V`, at the `-1 V` of an omitted `vfb` on both lines, on a
p-channel card, with another doping and `phin`, at `tnom = 125 °C`, with
`lk1`, with `lvth0`, under `delvto`, at `mobmod = 2` and on the short device;
and both omitted at `vbm` of −5, −10 and −40 V, with `nsub`, `xt`, `ndep`
and `lvbm` at 1 µm and 10 µm, on a p-channel card, on the 4.6 line, with
`vth0` omitted at `vfb = -0.9 V` and with `vfb` omitted too, with `toxm`, at
`tnom = 125 °C`, on the short device, under stress, at `mobmod = 2` and
under `delvto`, on the five deep biases. At −60 V the body effect has
saturated and the oracle's printed conductances are its own roundoff, so the
eight quantities are held to −20 V and the five operating-point quantities
to −60 V.

### The body-bias limit with `vbm` (ngspice-47, 2026-12-22)

Each statement comes from running the oracle on the `k2neg` card of
`threshold_limits.sp` (`vth0 = 0.3`, `toxe = 4e-9`, `u0 = 0.04`,
`k1 = 0.275`, no other term of the current) with `k2` and `vbm` set, at
`Vds = 1 V`, `Vgs = 1.5 V` and body biases from 0 to −200 V.

- **The manual gives `Vbc` one limit.** (2.5.9) puts it at
  `0.9 (Φs − k1² / (4 k2²))`, the body bias where `dVth/dVbs = 0`, and
  names `vbm` only in the derivation of `k1` and `k2` (2.2.8 to 2.2.12).
  The oracle reads `vbm` into the limit itself.
- **`vbm` bounds `Vbc` from above; it is not a new law.** At the default
  of `-3 V`
  the oracle keeps `Vbc` where "What the oracle settled for the threshold
  voltage" found it: `-30 V` for a non-negative `k2`, and
  `0.9 (Φs − k1² / (4 k2²))` limited to `-3 … -30 V` for a negative one.
  A `vbm` below that value takes its place. With `k2 = 0`, `vbm = -40 V`
  moves the limit from `-30 V` to `-40 V` and `vbm = -30.5 V` to
  `-30.5 V`, while `vbm` of `-10 V`, `-5 V`, `-2 V`, `-1 V`, `0 V` and
  `+2 V` leave every threshold at the digits of the default. With
  `k2 = -0.05`, whose limit is `-6.07 V` at 27 °C, `vbm = -5 V` leaves
  it there and `vbm = -8 V`, `-10 V` and `-40 V` move it to each of
  those. With `k2 = -0.1`, limited to `-3 V`, `vbm = -2 V` leaves it and
  `-5 V` and `-10 V` move it. So `Vbc` is the lesser of its default and
  `vbm`, for either sign of `k2`, and (2.5.8) smooths `Vbseff` toward it
  as before; the smoothing toward `0.95 Φs` (2.5.10) follows.
- **The 432 thresholds of the probe agree with the core.** `k2` of 0,
  0.05, 0.3, −0.05, −0.01 and −0.3; `vbm` of −40, −10, −5, −3, −2, −1, 0
  and 2 V; nine body biases: the largest relative difference is
  `3e-15`. `body_limit_vbm.sp` holds the eight operating-point
  quantities of its 35 instances at 27, 125 and −40 °C.
- **`vbm` scales with the geometry like every parameter**, in
  micrometres at the default `binunit`: `lvbm = -37` at `L = 1 µm`,
  `lvbm = -18.5` at `L = 0.5 µm`, `wvbm = -74` at `W = 2 µm` and
  `pvbm = -370` at `L · W = 10 µm²` each give the `vbm = -40 V` of the
  explicit card, threshold for threshold; `lvbm = -3.7e-2` at `L = 1 µm`
  and `wvbm = -37` at `W = 10 µm` give `-3.04 V` and `-6.7 V`, above the
  `-30 V` of the card, and leave the limit where it is. At
  `L = 0.15 µm`, `lvbm = -37` gives `-249.7 V`: the threshold at
  `Vbs = -60 V` is then that of a card without a limit in reach.
- **A distant lower limit preserves the body conductance.** In
  `body_limit_vbm_large.sp`, metre-based binning with `pvbm = -1e-5` at
  `L = 1 µm` and `W = 10 µm` gives a limit of about `-1e6 V`. The deck
  also checks an explicit `vbm = -1e8 V`. At `Vbs = -2 V`, the core
  adds the rationalized smoothing correction to the applied bias above
  the lower limit. This preserves the small bias steps used to compute
  `gmbs`, which the deck checks against ngspice at `2e-4` relative tolerance.

### The pocket-implant shift of the threshold (ngspice-47, 2026-12-18)

Each statement comes from running the oracle on the `plain` card of
`threshold_pocket_dits.sp` (`vth0 = 0.3`, `toxe = 4e-9`, `u0 = 0.04`,
`k1 = 0.275`, `k2 = 0`, no other term of the current) with `dvtp0` added,
against the same card without it; the deck re-checks each on the gate
overdrive, the current, the conductances and the other terms of the
threshold.

- **The form.** The shift is
  `n vt ln(1 + dvtp0 (1 + exp(-dvtp1 Vds)) / Leff)`, with `Leff` in
  metres and the forward drain bias relative to the operating source.
  The page prints the logarithm of the square root of the quotient, half
  the oracle's shift. With `dvtp0 = 1e-7` and `dvtp1 = 0` at zero body
  bias the oracle raises the threshold by `0.0252963 V` at `L = 0.15 µm`,
  `0.0054317 V` at `1 µm` and `0.00058995 V` at `10 µm`, where the square
  root gives `0.0126482 V`, `0.0027158 V` and `0.00029498 V`. With
  `dvtp1 = 1` the shift at `L = 1 µm` falls from `0.0054317 V` at
  `Vds = 0` to `0.0053103 V` at `0.05 V`, `0.0044384 V` at `0.5 V` and
  `0.0034377 V` at `1.5 V`.
- **The swing factor is that of (3.2.3).** `nfactor = 2` raises the shift
  at `L = 0.15 µm` to `0.0286240 V`; `nfactor = -10`, below the limit,
  gives `n = 0.3887` and `0.0085181 V`; an omitted `cdsc` is the manual's
  default of `2.4e-4 F/m²`, as in the gate overdrive. The `cdsc` term
  keeps its short-channel factor with the body factor of `lt`, and the
  `cdscd` term makes the swing factor depend on the drain bias.
- **The thermal voltage is that of the evaluation** at `tempmod = 0`
  (and at `tempmod = 1`, where nothing else moves either; "`tempmod = 1`"
  under the drain current): the shift at `L = 10 µm` and zero body bias
  is `7.8257e-4 V` at 125 °C, `5.8995e-4 V` at 27 °C and `4.5826e-4 V` at
  −40 °C.
- **Off at or below zero.** A negative `dvtp0` leaves the threshold
  unchanged to the last digit. The test is on the binned value: `dvtp0 = 0`
  with `ldvtp0 = 2e-7` gives the shift of `2e-7` at `L = 1 µm`,
  `0.0100241 V`, and `dvtp0 = 1e-7` with `ldvtp0 = -1e-7` gives none.
- **The geometry terms of both coefficients scale them like every
  parameter**: `ldvtp0`, `wdvtp0`, `pdvtp0`, `ldvtp1`, `wdvtp1` and
  `pdvtp1` enter as `p + lp / Leff + wp / Weff' + pp / (Leff Weff')`, in
  micrometres at `binunit = 1` and in metres at `binunit = 2`. With
  `dvtp0 = 1e-7` and `ldvtp0 = 2e-7` at `L = 1 µm` the shift is that of
  `3e-7`, `0.0140022 V`; with `ldvtp1 = 1` beside `dvtp1 = 0.5` the drain
  dependence is that of `1.5 V⁻¹`.
- **The same on both code paths and either polarity.** A `version = 4.6`
  card takes the same shift to `2e-13`. A p-channel card prints the same
  digits at mirrored biases, and a reversed drain takes the shift of
  `|Vds|` with the swing factor at the body bias of the operating source.
- **The drain slope under the source-end velocity limit.** The slope of
  the shift in the drain, and the drain dependence the `cdscd` term gives
  the swing factor, reach the drain slope of the gate overdrive: on the
  `velocity` and `velocity_coupled` instances `gds` agrees to `1e-10`.

`threshold_pocket_dits.sp` and its 125 °C and −40 °C copies hold 110
instances each at `2e-4`: 861 observables above the floors at 27 °C and
125 °C and 862 at −40 °C, the largest relative error `7e-7`, a `gds`.

## Oracle notes (ngspice-47, 2026-12-15)

Each note was obtained by running the oracle on a small deck written for the
purpose. The decks are given so the result can be re-checked.

### Selector names

The gate-resistance selector is `rgatemod` and the substrate-network
selector is `rbodymod` in the manuals, in every card and in ngspice. There is
no `rgomod`: on

```spice
* rgomod is not a BSIM4 parameter
.model n1 nmos level=54 version=4.5 rgomod=0
m1 d 0 0 0 n1 w=1u l=0.15u
vd d 0 1.0
.op
.end
```

ngspice-47 answers `unrecognized parameter (rgomod) - ignored`. With
`rgatemod = 0` there is no warning.

### An unwritten selector takes the manual's default

`showmod` on a bare card at `version = 4.5` prints `capmod` 2, `diomod` 1,
`rdsmod` 0, `trnqsmod` 0, `acnqsmod` 0, `mobmod` 0, `rbodymod` 0,
`rgatemod` 0, `permod` 1, `geomod` 0, `rgeomod` 0, `fnoimod` 1, `tnoimod`
0, `igcmod` 0, `igbmod` 0, `tempmod` 0, `wpemod` 0, `paramchk` 1 and
`binunit` 1, which are the defaults of Appendix A.

```spice
* showmod lists the selectors as the oracle resolved them
.model n1 nmos level=54 version=4.5 rgatemod=0
m1 d 0 0 0 n1 w=1u l=0.15u
vd d 0 1.0
.control
op
showmod
quit
.endc
.end
```

### The stress effect is on for sky130 and off for gf180mcu

The sky130 cards carry the stress coefficients of chapter 13 and their
subcircuits pass `sa`, `sb` and `sd` to the device, defaulting them to 0.
The exception is three ESD cards, `esd_nfet_01v8`, `esd_nfet_g5v0d10v5` and
`esd_pfet_g5v0d10v5`, which write none: on them the distances leave `vth`
and `id` the same to the last digit ("Other pinned sky130 devices"). With
the `sky130A` build of the PDK install and a `.spiceinit` of
`set ngbehavior=hsa` and `set ng_nomodcheck`:

```spice
* SA is substituted for each run
.lib "sky130A/libs.tech/ngspice/sky130.lib.spice" tt
X1 d g 0 0 sky130_fd_pr__nfet_01v8 w=1 l=0.15 SA
vg g 0 1.2
vd d 0 1.2
.control
op
print i(vd)
quit
.endc
.end
```

| `SA` on the instance | Drain current |
|---|---|
| `sa=0 sb=0 sd=0` (the subcircuit default) | −1.63238e-04 A |
| `sa=1u sb=1u sd=0.3u` | −6.73878e-05 A |
| `sa=100u sb=100u sd=200u` | −6.74995e-05 A |

The default is the stressed device: its current is more than twice that of a
device a micrometre or more from the isolation edge. The gf180mcu card does
not respond:

```spice
* SA is substituted for each run; the library is the gf180mcuC build of the pinned commit
.include "gf180mcuC/libs.tech/ngspice/design.spice"
.lib "gf180mcuC/libs.tech/ngspice/sm141064.spice" typical
X1 d g 0 0 nfet_03v3 w=1u l=0.3u SA
vg g 0 1.5
vd d 0 1.5
.control
op
print i(vd)
quit
.endc
.end
```

`sa=0 sb=0 sd=0`, `sa=0.1u sb=0.1u sd=0` and `sa=1u sb=1u sd=0` all give
−1.10664e-04 A.

### The well-proximity effect needs `wpemod = 1`

Chapter 13 takes `sa`, `sb` and `sc` on the instance; chapter 14 takes `sca`,
`scb` and `scc`. On a bare card with `kvth0we = 1e6`:

```spice
* WPE and SCC are substituted for each run
.model n1 nmos level=54 version=4.5 vth0=0.5 toxe=4e-9 u0=0.04 kvth0we=1e6 WPE
vg g 0 1.5
vd d 0 1.5
m1 d g 0 0 n1 w=1u l=1u SCC
.control
op
print i(vd)
quit
.endc
.end
```

| `wpemod` | `sca` = 0 | `sca` = 1e-7 | `sca` = 3e-7 |
|---|---|---|---|
| unwritten | −7.16138e-05 A | −7.16138e-05 A | −7.16138e-05 A |
| 0 | −7.16138e-05 A | −7.16138e-05 A | −7.16138e-05 A |
| 1 | −7.16138e-05 A | −5.70871e-05 A | −3.28521e-05 A |

The oracle follows Appendix A here: the effect is off until the flag is 1.
No card of either PDK writes the flag or any coefficient of the effect.

### A junction with zero area conducts in the 4.5.0 path and not in 4.6.x

The 4.6.5 release note says earlier releases gave the source and drain diodes
an arbitrarily high saturation current when the effective area and perimeter
are zero. The oracle shows it. With the channel off (`l` = 1 µm, `vth0` = 0.5
V, gate at −3 V) and the drain-bulk diode forward biased:

```spice
* VERSION and VD are substituted for each run
.model n1 nmos level=54 version=VERSION toxe=4e-9 u0=0.04 vth0=0.5
vg g 0 -3
vd d 0 VD
m1 d g 0 0 n1 w=1u l=1u ad=0 as=0 pd=0 ps=0
m2 d2 g 0 0 n1 w=1u l=1u ad=1p as=1p pd=2u ps=2u
vd2 d2 0 VD
.control
op
print i(vd) i(vd2)
quit
.endc
.end
```

| `version` | drain at −0.7 V | drain at −0.9 V | same, with `ad` = `as` = 1 µm², `pd` = `ps` = 2 µm |
|---|---|---|---|
| 4.5 | 5.674682e-03 A through the zero-area diode | 5.863544e-01 A | 5.674682e-05 A at −0.7 V, 1.258374e-01 A at −0.9 V |
| 4.6 | 7.000000e-13 A | 9.000000e-13 A | the same as at 4.5 |

The 4.5 numbers are a 1e-14 A saturation current times the diode
exponential; the 4.6 numbers are the current through gmin alone. The sky130
and gf180mcu subcircuits default `ad`, `as`, `pd` and `ps` to 0, so every
such FET has a conducting body diode in the oracle's 4.5.0 path whenever a
junction is forward biased. A model that turns the diode off there will not
match the oracle.

The 4.5 fixed diode requires zero effective area and perimeter. The layout
can supply zero perimeter for a shared diffusion when the instance omits
it (the two-finger drain above). On the same single-finger card
with the drain at −0.7 V and the channel off, `ad=0 as=0 pd=0 ps=0` gives
`5.674681986661739e-3 A`, and adding `nrd=2` on a card with `rsh = 10 Ω` gives
`1.620640510758532e-3 A` through the same diode behind `20 Ω`. With the area
and perimeter omitted the drain carries `7.000000000000000e-13 A`.
Writing `ad=0 as=0` and omitting the perimeters gives the same current
through gmin alone on this card with zero sidewall and tunnelling densities. A
nonzero sidewall density can give an omitted perimeter a substantial
current, as the terminal-resistance review probes show. The written
zeros select the fixed diode; the subcircuits write
them on every MOSFET (`ad = {ad} as = {as} pd = {pd} ps = {ps}`), which is
why their FETs conduct. With the channel on, a 10 µm by 1 µm device of
the `dif` card at `(0.5, 1.5, 0.5) V` and `rsh = 10 Ω` carries
`ibs = 1.880373660013268e-6 A` at 4.5 against `4.927868556054850e-13 A`
at 4.6, and `vth` differs by `6.5e-6 V` between the two while the omitted
zeros give the same digits at 4.5 and 4.6. In the cold the diode
conducts more at the same bias, the thermal voltage being the smaller:
`2.7e-4 A` at `0.485 V` and −40 °C. The core uses the same
junction-current bound for the body network and terminal resistances. It
includes the `gmin` shunt when the omission leaves no diode current.

### `binunit` did not change the bin selection

The manuals give no meaning for the values of `binunit`. Two two-bin cards
of my own were run with `binunit` at 0, 1 and 2 on the same harness:

```spice
* the binning harness: one of the two cards below is prepended
vg g 0 1.5
vd d 0 1.5
m1 d g 0 0 nb w=1u l=0.15u
.control
op
print i(vd)
quit
.endc
.end
```

Card A, whose limits contain the 0.15 µm × 1 µm device in bin `.1` when read
in metres (1 µm to 1 mm against 1 nm to 1 µm):

```spice
.model nb.0 nmos level=54 version=4.5 binunit=BU lmin=1e-6 lmax=1e-3 wmin=1e-6 wmax=1e-3 vth0=0.3 toxe=4e-9 u0=0.04
.model nb.1 nmos level=54 version=4.5 binunit=BU lmin=1e-9 lmax=1e-6 wmin=1e-9 wmax=1e-6 vth0=1.3 toxe=4e-9 u0=0.04
```

Card B, where reading the limits in metres leaves only bin `.1` containing
the device (100 µm to 1 m against 1 nm to 1 µm) and reading them in microns
leaves only bin `.0` (0.0001 µm to 1 µm):

```spice
.model nb.0 nmos level=54 version=4.5 binunit=BU lmin=1e-4 lmax=1.0 wmin=1e-4 wmax=1.0 vth0=0.3 toxe=4e-9 u0=0.04
.model nb.1 nmos level=54 version=4.5 binunit=BU lmin=1e-9 lmax=1e-6 wmin=1e-9 wmax=1e-6 vth0=1.3 toxe=4e-9 u0=0.04
```

For both cards and all three values of `BU` the current was −9.43536e-07 A,
the value of an unbinned card with `vth0 = 1.3` (bin `.1`); an unbinned card
with `vth0 = 0.3` gives −4.20606e-04 A. Swapping the two `vth0` values
between the bins of card A gave −4.20606e-04 A, so the selection follows the
limits read in metres. The bin selection of the real sky130 bins has not
been probed; that belongs to the model-card reader.

### `paramchk` at its default loaded a sky130 card without a warning

The same `nfet_01v8` deck gave −1.63238e-04 A with and without the PDK's
`set ng_nomodcheck`, with no parameter warning in either run. So the setting
the sky130 `spiceinit` recommends is not needed for this device in
ngspice-47, and the one sky130 probe above does not show what the check does
on the other cards.

## What changed between the manuals

From the release notes in each archive, limited to what the selectors and
parameters the cards use can reach.

| Release | Change |
|---|---|
| 4.5.0 | The baseline for both PDKs. `delvto` becomes an instance parameter (gf180mcu's mismatch subcircuits pass it), and `voff` and `vfbsdoff` gain a temperature dependence. |
| 4.6.0 | Gate-induced drain and source leakage get separate parameter sets; the trap-assisted tunnelling currents of the source and drain junctions are separated; the overlap gate currents `igs` and `igd` are separated. Fix: `vfb` now defaults to −1.0 V. |
| 4.6.1 | `mtrlmod`, `cvchargemod` and their parameters (off on every card); a derivative fix for `capmod` 1 and 2; the warning limits for `noff` and `voffcv` removed from the parameter check. |
| 4.6.2 | `jtweff` (zero by default); fixes to the output-conductance term `vascbe`, to `tnoimod` 0 and 1, to a discontinuity in the source/drain junction capacitance, to `rend`, and to the drain-to-body breakdown reset. |
| 4.6.3 | A missing factor in `litl`: `sqrt(3 (3.9 / epsrox) TOXE XJ)` on the line, held by `clm_length_46*.sp`. |
| 4.6.4 | Fixes to `tnoimod = 1` and to `esat` with velocity overshoot. |
| 4.6.5 | The source and drain junction diode currents are zero when the effective area and perimeter are zero. In the oracle this separates the two code paths; see the oracle notes. |

## Open points

1. **The licence decision.** Whether the University of California BSIM terms
   join the licences an implementer may read for design ideas, and whether
   ngspice's BSIM4 directories count as Modified BSD as its `COPYING` says,
   are for an operator. This record applies the stricter reading.
3. **A card without `version`.** The oracle runs BSIM4.8.3 for it.
   Resolved by the 4.6-defaults increment of #120: the harness requires
   `version` on a PDK card, `Params::set` accepts `4.5` and the 4.6 line
   only (`Release::of`), and a synthetic deck that names another release
   fails to parse.
5. **The p-channel sign convention.** Resolved by the p-channel
   increment of #120; the observation that raised it does not reproduce.
   With `vth0 = -0.3` on a `pmos` card the oracle prints `vth = 0.3 V`
   and `id = 1.508605e-3 A` at `Vgs = -1.5 V`, `Vds = -0.5 V`, the
   digits of the `nmos` card with `vth0 = 0.3` at `+1.5 V` and `+0.5 V`.
   At `Vgs = +1.5 V`, `Vds = +0.5 V` it prints `vth = 0.2071 V`,
   `vgsteff = 2.3e-18 V` and `id = 1.6e-22 A`: the external drain is
   there the operating source, its `0.5 V` forward-biases the body of
   the equivalent n-channel device, and the gate sits `1 V` below that
   source. The p-channel card is the n-channel device with its voltages
   negated and `vth0` negated (`-0.3` on the card is `0.3` on the
   equivalent device); every other card value, `vfb` included, is used as
   given. A card that omits `vsat` or `uc` takes the oracle's default for
   either polarity, `8e4 m/s` and `-4.65e-11` (`p_channel_defaults.sp`). "The DC core: feature set and status" above has the
   convention and `p_channel_terms.sp` holds it.
6. **The resistance scale `1 / 0.9975132`.** Resolved by the review of
   #177: it is the smooth floor of the gate factor at `prwg = 0`, `(1 +
   sqrt(1.01)) / 2`, and belongs to `Rds` (5.3.1).
7. **Version-dependent fixes.** The oracle picks its code by the `version` on
   the card, so a later bug fix changes the result for a card that names an
   earlier release, as the zero-area diode shows. The seven 4.6.x cards have
   to be checked against the 4.6.5 behaviour and every other card against
   4.5.0, and each fix in the table above placed on one side or the other by
   a probe. Placed so far (2026-12-17): the defaults, `ud` (`1e14` on a
   4.5 card, `0` on a 4.6 one) and `vfb` (`0`, `-1`), the only two that
   differ; the CLM and SCBE length with another `epsrox`, where the
   `litl` fix of 4.6.3 moves `gds` by up to `5e-2`; the body conductance
   with a `ud` term, `5e-3`; and the conductances under stress, `5e-4`
   (all measured on the synthetic decks rerun as 4.6 cards, in the
   `pfet_06v0` section). Resolved for the first by the increment of #120
   that committed `clm_length_46.sp`: the release note of 4.6.3 names the
   fix, a missing `3.9 / epsrox` in `litl`, and the oracle prints the 4.6
   card as the 4.5 one whose junction depth carries that factor ("The CLM
   and SCBE length on the 4.6 line", above); the `4e-6` seen earlier at
   `epsrox = 7` is consistent with it. The `mobility_ud_46` decks resolve the other two.
   The 4.6 `ud` term follows the threshold in both factors and smooths
   its magnitude in the denominator. The change in the default explains
   the stressed devices (“Mobility and stress on the 4.6 line”).
8.  **The temperature coefficient of the offset voltage, `tvoff` (12.1.3).**
    Resolved by the offset-scaling increment of #120: the oracle scales
    `voff` by `1 + tvoff (T - Tnom)` instead of adding `tvoff (T/Tnom - 1)`,
    a pure shift of the offset; "The DC core: feature set and status" has
    the measurements and the `offset_scaling*.sp` decks hold it. The
    earlier observation that the coefficient and the offset combine other
    than by addition came from two cards at −40 °C that scale the offset
    to `+0.99 V` and `+1.14 V` (`tvoff = 0.2` at `voff = -0.08` and
    `tvoff = 0.1` at `voff = -0.2`). At `Vds = 0.05 V` and
    `Vgs = 0.1 V` the denominator exponential saturates and both cards
    give `Vgsteff = 4.0701002e-20 V`. The cold deck compares both
    values at `2e-4`, along with a scaled offset just below saturation.
9.  **The oracle checks `drout` where the card gives `dsub`.** Resolved
    by the two-finger increment of #120: the check is the oracle's own
    parameter check and does not depend on `dsub`. It is fatal on a
    `drout` that is negative after the geometry scaling on an unchecked
    card (`paramchk = 0`) and on a card that omits `drout`, and zero
    passes it; "A negative `drout`" under the drain current has the
    probes and `aborted/drout_scaled.sp` the diagnostic. The core refuses
    the card at both current entry points wherever the scaling makes
    `drout` negative, and the `_bins_fingers` decks of `nfet_01v8`,
    `nfet_01v8_lvt` and `pfet_g5v0d10v5` hold the bins left ("Other pinned
    sky130 devices").
10. **The `ud` term of `mobmod = 3`.** Resolved at `tnom` by the
    increment of #120 that committed `mobility_high_k_ud.sp`: the term is
    `ud [2 / (1 + Vgsteff / Vgsteff,Vth)]^ucs` over the overdrive at the
    threshold with the body bias at zero, and the manual's prefactor is
    the oracle's divided by four; "The high-k mobility model" has the
    record, and the earlier observation that `X2` moved with `vth0`,
    `toxe` and the temperature came from a control card that did not
    carry the change it measured. The `mobility_ud_46` decks resolve the departures
    away from `tnom` and below 1 µm through the `ucste` power law and
    the short-channel contribution to the swing factor.
