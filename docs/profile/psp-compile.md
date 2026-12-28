# Compiling the generated PSP block

What rustc spends on the block
[`tools/oracle/psp-device`](../../tools/oracle/README.md#the-psp-block)
generates, before and after the emitter cut its long methods into parts
(#550). These are records of one host on one day. They are compile figures
only: nothing here measures, or claims, the speed of the block at run time.

## Conditions

| Item | Value |
|---|---|
| Circuit | the quasi-static `PSP103VA` at the `PSP_REF` of `tools/oracle/osdi.lock` |
| Hardware | a shared cloud host, Intel Xeon Platinum 8488C, 16 hardware threads, 61 GiB, no swap, x86-64 Linux |
| Threads | `cargo -j2`; rustc's default code-generation units |
| Load | other work ran on the host, with a one-minute load average between 12 and 50, so wall times are not comparable more closely than about a factor of two and a half |
| Toolchain | rustc 1.100.0 (LLVM 23.1), default stack (`ulimit -s` 8192, `RUST_MIN_STACK` unset), no `RUSTC_WRAPPER` |
| Memory cap | every build in its own scope: `systemd-run --user --scope -p OOMPolicy=continue -p MemoryMax=<cap> -p MemorySwapMax=0` |
| Unsplit block | generated at commit `17a439f`: 156,778 lines, `evaluate` about 100,000 of them with 96,049 `let`s |
| Split block | generated at the commit that added this file: 214,923 lines, 185 parts of `evaluate` and 46 of `evaluate_charge` |
| Date | 2026-12-28 |

Peak RSS is what `/usr/bin/time -v` reports, the largest single process,
unless stated.

## Commands

`tools/oracle/psp-device --keep` writes the crate and prints its path. In a
copy of it, under the cap above:

```sh
# the whole test build, as a user runs it
CARGO_PROFILE_DEV_DEBUG=<level> CARGO_PROFILE_TEST_DEBUG=<level> \
    CAPSAICIN_PSP_REPO=<repository> /usr/bin/time -v cargo test -j2
CAPSAICIN_PSP_REPO=<repository> /usr/bin/time -v cargo test -j2 --release

# the block alone, with rustc's passes; its dependencies built beforehand
RUSTC_BOOTSTRAP=1 /usr/bin/time -v cargo rustc -j2 [--release] --lib -- -Ztime-passes
```

`<level>` is `0`, `line-tables-only` or `2` (full). The environment variables
override the crate's manifest, so state them with any result.

## The unsplit block

`cargo rustc --lib`, the block alone:

| Profile | Outcome | Wall | Peak RSS |
|---|---|---|---|
| dev, `debug = 0` | compiles | 18 s | 5.2 GiB |
| dev, `line-tables-only` | SIGSEGV, stack overflow | 45 s | 5.2 GiB |
| dev, full | SIGSEGV, stack overflow | 2 min 40 s | 5.2 GiB |
| release | killed at a cap of 20 GiB | about 2 min | over 20 GiB |
| release, `-Zmir-opt-level=0` | compiles | 3 min 55 s | 5.2 GiB (sampled) |

- **Dev, time.** Of 17.8 s, `MIR_borrow_checking` took 10.4 s and
  `LLVM_passes` 1.7 s.
- **Dev, memory.** Sampling rustc's RSS once a second puts the peak of
  5.2 GiB inside `MIR_borrow_checking`, which ends at 1.9 GiB.
- **Debug information.** The backtrace of both failures recurses in LLVM's
  `DwarfCompileUnit::createAndAddScopeChildren`. Each `let` opens a scope
  inside the previous one, so the depth of the recursion grows with the
  `let`s of one function.
- **Release.** The last pass reported before the kill was
  `misc_checking_3`, at 1.9 GiB; the next, `generate_crate_metadata`, is
  where MIR is optimized. With MIR optimization off that pass takes 0.5 s
  and adds nothing, and the build completes, `LLVM_passes` taking 126 s and
  `LLVM_thinlto` 76 s. So the memory is rustc's own MIR optimization of one
  very large function, not LLVM. `-Zmir-opt-level` is unstable, so it is a
  diagnosis and not a way for a user to build the block.

## The split block

| Command | Profile | Wall | Peak RSS |
|---|---|---|---|
| `cargo rustc --lib` | dev, `debug = 0` | 12 s | 1.0 GiB |
| `cargo rustc --lib` | dev, `line-tables-only` | 18 s | 1.0 GiB |
| `cargo rustc --lib` | dev, full | 20 s | 1.3 GiB |
| `cargo rustc --lib` | release | 74 s | 1.6 GiB |
| `cargo test` | dev, `line-tables-only` | 31 s | 1.1 GiB |
| `cargo test` | dev, full | 36 s | 1.3 GiB |
| `cargo test --release` | release | 68 s to 2 min 49 s | 1.6 GiB |

Each `cargo test` starts from an empty target directory and includes the
dependencies; all of its tests pass. The two release times are two runs, at
load averages of about 13 and 41.

The dev comparison of `psp-device` and the release one report the same
largest differences from the oracle's currents, digit for digit.

`psp-device` still builds on the dev profile with debug information off: it
is the quickest of these builds, and the comparison needs neither.

## What was done, and what was not

- **The cut.** A method body longer than a part is written as
  `#[inline(never)]` methods of whole statements
  (`capsaicin-verilog-a/src/emit/split.rs`). Without the attribute LLVM
  would inline a part with one caller back. A part's size counts the locals
  its statements name as well as its lines: a part of few long lines that
  read thousands of values cost rustc gigabytes again. Bodies under the
  limit, the committed smoke devices among them, are written as before.
- **One loop is one statement**, so a model with a very long `while` body
  would still have a very long function.
- **Not cut:** `bind`, `resolve` (2,640 `let`s), `new` and
  `missing_simparameter` (which the PSP block does not have). The block
  builds with them as they are.
- **Dead values** are not a lever: of the 96,049 `let`s of the unsplit
  `evaluate`, 134 are never read, and 2 of the 23,070 of `evaluate_charge`.
- **Run time** of the split block against the unsplit one was not measured.
  A benchmark of the optimized block comes before any tuning of the part
  size.
