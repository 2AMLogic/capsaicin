# The ngspice oracle

`tools/oracle/ngspice` provides the ngspice that everything in this
repository is checked against: one release, built one way, on every machine
and in CI. ngspice is the reference simulator ([README](../../README.md#correctness));
a system `ngspice` of unknown version is not the oracle.

## Use

```sh
tools/oracle/ngspice --version      # build if needed; report what was resolved
tools/oracle/ngspice --path         # path of the verified binary
tools/oracle/ngspice -b deck.sp     # run the verified binary with these arguments
```

`--version` builds the oracle on first use (a few minutes; progress goes to
stderr) and then prints:

```
ngspice <version>
pin https://github.com/2AMLogic/pdks/blob/<commit>/tools/versions.lock
source <url> sha256=<checksum>
configure <configure options>
binary <path>
```

The first line is the version; the rest is where it came from and how it was
built. Any other arguments run the binary. The wrapper adds `-n` unless the
arguments already carry it, so no `.spiceinit` beside a deck or in a home
directory changes a result; a deck that needs start-up settings carries them
itself. `--path` gives tools that need the raw binary the verified one.

`capsaicin-bench` and `capsaicin-profile corpus` take a script for this
wrapper when its `--version` names a release and the binary providing it, and
refuse it when that binary's banner reports another release. Both read the
answer in one place, `capsaicin_profile::oracle::identify`. The single-deck
form of `capsaicin-profile` probes the path it is given directly and does not
check a wrapper's release.

## The pin

[`ngspice.lock`](ngspice.lock) is the one file a change of ngspice touches.
It does not name the release. It names a commit of the
[`2AMLogic/pdks`](https://github.com/2AMLogic/pdks) repository, whose
`tools/versions.lock` at that commit holds `NGSPICE_VERSION`, `NGSPICE_URL`
and `NGSPICE_SHA256`. The pdks bootstrap builds its ngspice from that same
lock, so capsaicin and pdks always share one oracle, and the release number,
URL and checksum are written in one place for both. The configure options
are in `ngspice.lock`: the ones pdks builds with.

CI installs the PDK model files from that commit too (see [CI](#ci)), so the
pin is also the one file a change of the PDKs touches.

`PDKS_REF` must be a full commit SHA; the script refuses a branch or tag
name, which would move. To move to another ngspice, point `PDKS_REF` at a
pdks commit whose lock carries it; to newer PDK model files, at the pdks
commit that pins them. That commit exists once pdks has moved, so capsaicin
follows pdks' release of ngspice.

## What the script enforces

- The source tarball's SHA-256 must equal the pin's, or nothing is installed.
- On every invocation the binary's own `-v` banner must report the pinned
  version, or the script exits non-zero. A replaced binary, a home directory
  that holds another build, or a release whose banner differs from its lock
  entry are all refused.
- The install carries a stamp of version, checksum, configure options and
  the script's recipe number; an install whose stamp differs from the pin is
  rebuilt, and one the script did not build is refused rather than replaced.

## Where it builds

`CAPSAICIN_ORACLE_HOME` (default `~/.cache/capsaicin/oracle`, or under
`$XDG_CACHE_HOME` when that is set):

| Path | Holds |
|---|---|
| `locks/pdks-<commit>.lock` | the pdks lock, cached per commit: after the first build nothing is fetched |
| `distfiles/` | the verified source tarball |
| `ngspice-<version>/` | the install, with its `.oracle-stamp` |
| `tmp/` | the build tree; removed on success, kept with its logs on failure |

`CAPSAICIN_ORACLE_JOBS` sets the parallel make jobs (default: every CPU).
Concurrent callers build once: the first holds `.lock`, the others wait and
then use its install. A lock whose holder is gone is removed.

Building needs a C toolchain with `make`, `bison` and `flex`, `curl`, and
`sha256sum` or `shasum`: on Debian/Ubuntu
`sudo apt-get install build-essential bison flex curl`, on macOS
`xcode-select --install`.

## CI

[`.github/workflows/oracle.yml`](../../.github/workflows/oracle.yml) runs on
pull requests and on `main`, on Linux x86-64 and arm64. It restores
`~/.cache/capsaicin/oracle` with `actions/cache`, keyed on `ngspice.lock`
and the script, so a change to either builds once; then it runs
`tools/oracle/ngspice --version` and the tests.

[`.github/workflows/netlist.yml`](../../.github/workflows/netlist.yml) and
[`.github/workflows/corpus.yml`](../../.github/workflows/corpus.yml) restore
that same cache and run their simulator through the wrapper, for the netlist
probe values and the deck corpus. No workflow installs ngspice from a package
or hands a job an ngspice that is not the wrapper;
`capsaicin/tests/ci_workflow.rs` holds them to that.

[`.github/workflows/device-oracle.yml`](../../.github/workflows/device-oracle.yml)
installs the PDK model files with the pdks `bootstrap.sh` at the commit
`ngspice.lock` names, read from the lock when the job runs, and runs the
device-oracle harness against the oracle the wrapper provides. The workflow
writes no pdks commit of its own, so a bump of the lock moves its simulator
and its PDKs together. That install builds an ngspice of its own, from the
same lock and with the same configure options; the job runs only the oracle
the wrapper built.

## Tests

```sh
tools/oracle/test.sh
```

The suite checks the wrapper's contract: `--version` reports the version and
checksum written in the pdks lock at the pinned commit (read again by the
test, independently of the script) and the configure options from
`ngspice.lock`; `--path` names an executable that reports the same version;
the pin is enforced (a binary reporting another version, a source with
another checksum, a branch name as `PDKS_REF` and a foreign install
directory are each refused); the oracle ignores `.spiceinit`; and the pin is
named in exactly one file, with the version number in no doc or config.
`capsaicin/tests/ci_workflow.rs` holds the device-oracle workflow to that
pin: it writes no commit of its own and reads the pdks commit from
`ngspice.lock`.

The smoke deck, [`decks/rc-lowpass.sp`](decks/rc-lowpass.sp), is a 1 V step
into an RC low-pass with R = 1 kΩ and C = 1 µF, so τ = 1 ms, plus a resistive
divider that fixes the operating point. The suite runs it through the oracle
and checks ngspice's output against the closed form: V(out) at t = τ against
1 − e⁻¹ and at t = 4.9τ against 1 − e⁻⁴·⁹, each within 0.2 %, and the
divider's 0.75 V and −0.75 mA in the initial-transient solution. ngspice
exits 0 when a `.meas` statement fails, so the test reads the values, not
the exit status.

## Licence

ngspice is fetched from its upstream release and built locally; nothing of
it is committed or redistributed here, and its licence is recorded in the
pdks repository. The deck and scripts in this directory are written in this
repository ([`CONTRIBUTING.md`](../../CONTRIBUTING.md)).
