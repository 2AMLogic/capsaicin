# The OSDI interface: licence status and declaration routes

Facts and options for a maintainer decision, as filed in #26. Nothing in
this repository loads a compiled model yet, and none is written until the
maintainers choose a route from this page. Like the spec route in
[`CONTRIBUTING.md`](../CONTRIBUTING.md), this is the project's working
practice, not legal advice.

## Summary

- The Open Source Device Interface (OSDI) is the binary interface between
  a circuit simulator and Verilog-A models that the OpenVAF compiler turns
  into shared libraries. ngspice 43 and later load such models.
- Three artefacts carry three different copyright notices, and none is a
  licence this repository's rules already admit:
  1. the written specification (version 0.3, 2022): "Copyright © 2022
     SemiMod GmbH. All rights reserved." and no licence grant;
  2. the header inside the compiler repositories: no notice of its own, so
     the repository's GPL-3.0 applies, which the owner confirmed in
     writing ("GPLv3+");
  3. the copy of that header given to ngspice: MPL-2.0, © SemiMod GmbH.
- The licence of the header was put to the project in November 2023 and
  was never answered.
- **Recommendation:** declare the interface independently from the
  published specification (route B), and ask the maintainers for an
  explicit licence in parallel (route A). Whether to avoid the interface
  (route C) is an engineering decision for #27; the licence status alone
  does not force it.

## What was read, and what was not

Read on 2026-12-15, from public sources only:

| Source | What was opened | Revision |
|---|---|---|
| [OSDI specification 0.3 (PDF)](https://openvaf.github.io/osdi/osdi_v0p3.pdf) | the whole document (79 pages) | `sha256 b247e462…`, last modified 2024-12-04 |
| [OpenVAF website](https://openvaf.github.io/docs/details/osdi/) | the OSDI page, FAQ, the June 2024 blog post, the CLA page | repository last pushed 2024-12-04 |
| [pascalkuthe/OpenVAF](https://github.com/pascalkuthe/OpenVAF) (the original compiler) | `README.md`, file listing, commit metadata, issues [#85](https://github.com/pascalkuthe/OpenVAF/issues/85) and [#95](https://github.com/pascalkuthe/OpenVAF/issues/95) | `master`, tree `a9697ae7`, last push 2024-08-20 |
| [OpenVAF/OpenVAF-Reloaded](https://github.com/OpenVAF/OpenVAF-Reloaded) (the community fork) | `README.md`, `CHANGELOG_OSDI.md`, `internals.md`, `Verilog-A.md`, file listing, commit metadata, issue titles and bodies | branch `mob`, tree `74ac5a66`, last push 2026-12-13 |
| The header file in each compiler repository | the first 13 lines only, to see whether a notice exists; none does | `openvaf/osdi/header/osdi_0_3.h`, `osdi_0_5.h` |
| [ngspice](https://github.com/ngspice/ngspice) (BSD; reading is allowed by the licence boundary) | `README_OSDI.md`, the `COPYING` classification, the notice at the top of `src/osdi/osdi.h`, commit metadata | `master`, tree `a80f6e3e` |

**No OpenVAF compiler source was opened**: no file under `openvaf/osdi/src/`,
no `build.rs`, no `stdlib.c`, and no declaration below line 13 of either
header. The ngspice copy was read only for its notice and its provenance,
not for its declarations, and nothing in this document reproduces it. The
register in [`sources.md`](sources.md) carries the rows for OpenVAF and
for the specification.

## Facts

### The interface

- OSDI stands for Open Source Device Interface. SemiMod GmbH developed it
  as "a simulator independent interface"; OpenVAF compiles Verilog-A into
  shared libraries that export it ([OpenVAF, OSDI page](https://openvaf.github.io/docs/details/osdi/),
  read 2026-12-15).
- A compiled library exports four symbols: `OSDI_VERSION_MAJOR`,
  `OSDI_VERSION_MINOR`, `OSDI_DESCRIPTORS` and `OSDI_NUM_DESCRIPTORS`. A
  simulator implementing version X.Y must load libraries with major X and
  minor at most Y; while the major version is 0, only minor Y has to be
  supported ([specification 0.3](https://openvaf.github.io/osdi/osdi_v0p3.pdf),
  §2.1).
- The simulator allocates the model and instance data with `calloc`, to
  sizes the descriptor gives, and calls function pointers held in the
  descriptor. Two callback symbol groups, `osdi_log` and
  `OSDI_LIM_TABLE`, are supplied by the simulator instead (specification
  0.3, §3 and §4).
- Versions in use on 2026-12-15, from the
  [Reloaded README](https://github.com/OpenVAF/OpenVAF-Reloaded/blob/mob/README.md):
  ngspice 43 supports 0.3; ngspice 44 and later 0.3 and 0.4; ngspice 48
  and later 0.3 to 0.5. SPICE OPUS 3.0 supports 0.3; VACASK supports 0.4
  and 0.5 from version 0.3.3.
- According to that README, 0.4 and 0.5 change the descriptor only, by
  appending members, and 0.5 adds one exported symbol,
  `OSDI_DESCRIPTOR_SIZE`. Appending members keeps each descriptor's 0.3
  prefix but changes the array stride, so a simulator written against 0.3
  reads a 0.5 library only by applying minor changes: it must read
  `OSDI_DESCRIPTOR_SIZE` and step through the descriptor array by that
  size instead of `sizeof(OsdiDescriptor)`.

### The written specification

- The only published specification is version 0.3, marked "Working
  Draft", dated July 27, 2022. Its running footer reads "Copyright © 2022
  SemiMod GmbH. All rights reserved." Its text contains no licence grant
  and never mentions the GPL.
- It is hosted in the [website repository](https://github.com/OpenVAF/openvaf.github.io),
  which has no licence file of its own. The website links no later
  version, and `osdi_v0p4.pdf` and `osdi_v0p5.pdf` do not exist there.
- Chapters 2 to 7 describe 0.3 normatively: 14 routines, 2 callback
  symbol groups, 12 structure types with every field named, typed and
  described, and 8 groups of named constants. Chapter 8 prints `osdi.h`
  and two example files.
- The project's stated intent is open: "OpenVAF and the OSDI
  specification will always remain open-source projects"
  ([FAQ](https://openvaf.github.io/docs/help/faq/)). Intent is not a
  licence.
- For 0.4 and 0.5 there is no specification document. `internals.md`
  describes some 0.4 descriptor additions;
  [`Verilog-A.md`](https://github.com/OpenVAF/OpenVAF-Reloaded/blob/mob/Verilog-A.md)
  refers to "the OSDI 0.5 header file" for the rest. On those versions
  the header is the documentation.

### The header

- The header lives at `openvaf/osdi/header/osdi_0_3.h` in the original
  repository (4,772 bytes) and `osdi_0_5.h` in the Reloaded fork (9,158
  bytes). No licence file sits beside either.
- Both begin directly with `#pragma once`: no copyright line and no
  licence notice (read 2026-12-15). The header has carried three
  different notices, depending on where it is found:

  | Where | Notice | Date |
  |---|---|---|
  | Compiler repository, current | none; the repository licence applies | read 2026-12-15 |
  | Printed in specification 0.3, §8.1 | "Copyright © 2022 SemiMod UG. All rights reserved." | 2022-07-27 |
  | ngspice `src/osdi/osdi.h` | MPL-2.0, "Copyright© 2022 SemiMod GmbH" | notice read 2026-12-15 |

- The repository licence is GPL-3.0: the root `LICENSE` file, GitHub's
  licence detection, and the README of both repositories ("This work is
  free software and licensed under the GPL-3.0 license").
- The owner settled the default for files without a notice in
  [#85](https://github.com/pascalkuthe/OpenVAF/issues/85) (2023-09-02): "I
  don't plan to add a disclaimer to the top of every file. … It's also not
  required from a legal perspective. Everything outside of the integration
  tests is licensed under GPLv3+." The header is outside the integration
  tests, so it is GPL-3.0-or-later by the owner's statement.
- The MPL-2.0 copy came from the same author. The ngspice commit that
  added it, ["prototype for Verilog-A integration using OSDI and
  OpenVAF"](https://github.com/ngspice/ngspice/commit/acfaf023b3d014ae4f2f01f3ea02cb1a2734863e),
  was authored by Pascal Kuthe from a semimod.de address and committed by
  the ngspice maintainer (author date 2022-04-20, commit date 2022-12-27,
  per the GitHub mirror). The same commit records "all files in
  ngspice/src/osdi" as "MPLv2.0" in ngspice's `COPYING`.
- [#95](https://github.com/pascalkuthe/OpenVAF/issues/95), "Use of model
  in proprietary simulator" (2023-11-06), asks: "What is the licensing for
  the shared library that is being generated, as well as any header files
  that may need to be included to interface with your API?" It is still
  open. A collaborator replied that there is no general legal consensus;
  the owner never answered. A scan of the Reloaded tracker's issues on
  2026-12-15 found none about the header's licence.

### Who can change it

- The copyright in the specification and the 0.3 header is SemiMod's: the
  specification footer and the ngspice notice name SemiMod GmbH, the 2022
  printed header SemiMod UG. The project's
  [contributor agreement](https://openvaf.github.io/cla/) exists so that
  SemiMod "retain[s] rights to use OpenVAF in a commercial setting".
- SemiMod [stopped supporting OpenVAF](https://openvaf.github.io/blog/pascal/)
  on 2024-06-25; the post says the main developer, Pascal Kuthe, has left
  the company and the project. The original repository's last push was
  2024-08-20.
- The Reloaded fork was started by Árpád Bűrmen in early 2024 (README).
  On branch `mob`, all 17 commits that touch `osdi_0_5.h` carry his name as
  author, from 2026-08-19 to 2026-12-10. The fork's README repeats the
  GPL-3.0 statement. A permissive licence for the 0.5 header therefore
  needs both SemiMod, for the 0.3 base, and the fork's contributors, for
  the additions.

### Copyright in an interface

This section summarises public sources; counsel has not reviewed it.

- **European Union.** Article 1(2) of [Directive 2009/24/EC](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32009L0024)
  says that "ideas and principles which underlie any element of a computer
  program, including those which underlie its interfaces, are not
  protected by copyright". In [case C-406/10](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:62010CJ0406)
  (2012) the Court of Justice held that neither the functionality of a
  program, nor its programming language, nor the format of data files it
  reads can be protected. Article 5(3) permits observing and testing a
  lawfully used program to determine the ideas and principles behind any
  of its elements.
- **United States.** [17 U.S.C. §102(b)](https://www.copyright.gov/title17/92chap1.html#102)
  withholds protection from "any idea, procedure, process, system, method
  of operation". *Computer Associates v. Altai* (2d Cir. 1992) filters out
  elements dictated by external factors, among them compatibility with
  other programs. In [*Google v. Oracle*](https://www.supremecourt.gov/opinions/20pdf/18-956_d18f.pdf)
  (2021) the Supreme Court assumed for argument that 11,500 lines of
  declaring code were copyrightable and still found fair use in a
  reimplementation that kept a platform interoperable. The protection of
  interface declarations is therefore unsettled in the United States, and
  a reimplementation there rests on merger or fair use rather than on a
  bright line.
- **GPL-3.0.** [§2](https://www.gnu.org/licenses/gpl-3.0.html) permits
  making, running and propagating a covered work that is not conveyed,
  and says the output of running a covered program is covered "only if the
  output, given its content, constitutes a covered work". §5 requires a
  modified version that is conveyed to keep its notices and be licensed
  as a whole under the GPL. §10 forbids adding restrictions.
- **MPL-2.0.** [§3.3](https://www.mozilla.org/media/MPL/2.0/index.txt)
  lets a larger work be distributed "under terms of Your choice"; §3.4
  forbids removing or altering licence notices in the covered source. The
  obligations attach to the covered file, not to the work that includes
  it.
- **Precedents for excepting an interface.** The Linux kernel publishes
  its userspace ABI headers under GPL-2.0 with the
  [Linux-syscall-note](https://spdx.org/licenses/Linux-syscall-note.html)
  ([kernel licence rules](https://www.kernel.org/doc/html/latest/process/license-rules.html));
  GCC pairs its runtime with the GCC runtime exception, referred to in
  the #95 thread. The MPL-2.0 copy in ngspice is the same move, made for
  this interface.

## Options

### A. Obtain a statement from the maintainers

Ask for an explicit licence on the header and the specification, and for
an answer to #95. The request goes to the Reloaded issue tracker, which
is active, and to SemiMod (`info@semimod.de`, the contact on the
[website](https://openvaf.github.io/docs/help/integration/)), which owns
the 0.3 base.

**Legal cost**

- None once granted in writing by every rights holder, which is the only
  outcome that removes the question entirely.
- The risk is the chain of title: SemiMod is inactive and must answer for
  0.3, and the fork's contributors for 0.4 and 0.5. The fork's tree shows
  no contributor agreement; confirm before relying on its maintainers
  alone.
- An MPL-2.0 answer, the likeliest one given the ngspice copy, is not on
  the list in `CONTRIBUTING.md` ("MIT, Apache-2.0, BSD, Zlib, Unicode-3.0").
  The dependency rule would need MPL-2.0 added, or an exception written
  for this one file.

**Engineering cost**

- None. With the header's own licence settled, the header can be read
  freely and used to check a declaration field by field.
- The wait is unbounded. The 2023 question is still open.

A request that would settle everything asks for: a licence notice inside
the header in the repository, not only in a copy sent to one simulator; a
licence for the specification document and a 0.4 or 0.5 revision of it;
an answer on the licence of compiled models; and a sentence saying the
interface may be redeclared independently.

### B. Declare the interface independently from the specification

Write this repository's own declaration: `#[repr(C)]` structures,
`extern "C"` function types, the exported symbol names and the constants,
taken from chapters 2 to 7 of the published specification. No session that
writes it has the header open.

**Legal cost**

- Reading a document and implementing what it describes does not copy it.
  The specification is documentation, which the licence boundary lets
  anyone read. Its "all rights reserved" notice means it is not
  redistributed and its prose is not copied; the declaration cites it.
- Field names, order and types, symbol names and constant values are the
  interface itself. In the European Union they are expressly unprotected;
  in the United States the position rests on merger and on *Google v.
  Oracle*, which is a fair-use holding, not a rule.
- Undocumented parts (0.4 and 0.5) can be determined by running compiled
  models and observing them, which Article 5(3) permits, instead of by
  opening the header.
- The spec route's rule against mirroring identifiers
  (`CONTRIBUTING.md`, step 3) cannot apply to a binary interface: the
  exported symbol names are looked up by name. The maintainers should
  record that carve-out before a declaration is written.

**Engineering cost**

- Version 0.3 is about 200 lines of C in total (the ngspice copy is 209
  lines); the Rust declaration is of the same order. That is enough to
  load 0.5 models, because the 0.3 descriptor is their prefix and
  `OSDI_DESCRIPTOR_SIZE` is published in the Reloaded README.
- The check on the declaration is behavioural, the same as for every
  device model: a differential test of ngspice against this simulator on
  the same OpenVAF-compiled model. OpenVAF is run as an external program,
  which the licence boundary allows ("a model compiler is a tool, not a
  dependency").
- The risk is a layout mistake that no document flags, such as padding or
  a type width on a platform the specification does not name. Every such
  mistake shows up as a wrong result or a crash in the differential test,
  but finding it is slower with a document than with a header.
- Each new OSDI version arrives without a specification, so the gap
  between the written description and the interface widens over time
  unless route A succeeds.

### C. Avoid the interface

Ship no code that loads `.osdi` files. Device models are written here
from their manuals, in batched form, as milestone 3 of the
[README](../README.md) plans for BSIM4, or by the compile route that #27
studies.

**Legal cost**

- Cleanest for this question: nothing from OpenVAF or SemiMod is read
  except the model manuals, which are always in bounds. The licence of
  each model's reference implementation still has to be recorded before
  its code is read (`CONTRIBUTING.md`, open questions).
- It does not answer the #95 question for users: a model compiled by
  OpenVAF is a shared library whose licence the compiler's author has
  never stated. Avoiding the interface only means this project never
  loads one.

**Engineering cost**

- The largest. Every model the open PDKs need beyond BSIM4 (PSP,
  BSIM-CMG, HICUM, VBIC; the inventory is #25) is written by hand from
  its manual and differentially tested, or a Verilog-A front end is built
  for the alternative route in #27.
- Models that a PDK or a user ships only as compiled libraries cannot be
  loaded.
- Per-instance evaluation would be batched, which the OSDI interface is
  not designed for; #27 weighs that against the scalar-call cost of route
  B.

### Variants considered and rejected

- **Copy the MPL-2.0 header from ngspice.** Permitted by MPL-2.0 in
  principle, but the licence boundary forbids copying from any simulator
  whatever its licence, MPL-2.0 is not on the dependency list, the copy
  is 0.3 only, and its notice names it part of ngspice.
- **Include the GPL header at build time and never convey it.** GPL-3.0
  §2 allows private use, and the built program contains only layout facts
  and numbers. But every build would depend on a GPL artefact, against the
  dependency rule, and whether the binary is a work based on the header is
  exactly the kind of question this page exists to avoid.
- **Open the header under the spec route.** The spec route is for
  behaviour that prose can carry. A layout specification is a restatement
  of the header with the same names, so it would not add distance; route
  B from the published specification is the shorter path to the same
  declaration.

## Recommendation

1. **Treat the licence status as no blocker for the loading route.** #27
   should choose between loading compiled models and compiling to batched
   code on engineering merit alone.
2. **Declare independently (route B), from the published 0.3
   specification.** Before the declaration is written, the maintainers
   record the carve-out from the no-mirrored-identifiers rule and confirm
   that the specification PDF counts as documentation under the licence
   boundary. The declaration lands with its differential test against
   ngspice.
3. **Ask in parallel (route A).** One issue on the Reloaded tracker and
   one message to SemiMod, with the four requests listed under route A.
   If the header gets an explicit licence, the independent declaration is
   verified against it field by field, and the ABI-mismatch risk of route
   B goes away. If the answer is MPL-2.0, decide then whether the
   dependency list admits it.
4. **Keep route C as #27's option, not this page's answer.**

## Decision record

For the maintainers to complete; nothing below is decided yet.

- [ ] Route for the interface declaration: A, B, both, or C
- [ ] The published specification may be read as documentation under the
      licence boundary
- [ ] A binary interface's names, constants and layout are behaviour, and
      the spec route's rule against mirroring identifiers does not apply
      to them
- [ ] MPL-2.0 is, or is not, admitted to the dependency rule
- [ ] `CONTRIBUTING.md`'s open question and milestone 5 of the README are
      updated to point at the decision
