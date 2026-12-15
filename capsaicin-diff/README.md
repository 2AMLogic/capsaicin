# capsaicin-diff

Reads the raw files ngspice writes and compares two runs of one circuit
signal by signal. It is the gate every capsaicin analysis is checked with:
the command exits non-zero when a signal leaves its tolerance.

## Usage

```
cargo run -p capsaicin-diff -- reference.raw actual.raw [options]
cargo run -p capsaicin-diff -- --list file.raw
```

```
usage: capsaicin-diff [options] <reference.raw> <actual.raw>
       capsaicin-diff --list <file.raw>

options:
  --atol <abs>                  absolute tolerance for every signal (default 1e-6)
  --rtol <rel>                  relative tolerance for every signal (default 1e-3)
  --tol <signal>=<atol>,<rtol>  tolerance for one signal (repeatable)
  --signals <a,b,...>           compare only these signals
  --x <name>                    independent variable (default: the first variable)
  --xscale lin|log              interpolate in the variable or in its logarithm
                                (default lin)
  --plot <n>                    plot to compare in a file holding several
  --quiet                       print only the failing signals
  --list                        print the plots and signals of a file
  -h, --help                    print this help
```

Exit status: `0` when every compared signal is within tolerance, `1` when a
signal is outside tolerance or present in only one of the files, `2` for an
unreadable file or a usage error.

Two ngspice runs of one deck, written once as binary and once as ASCII, so
on two different adaptive grids:

```
$ capsaicin-diff tran.raw tran_ascii.raw
reference: tran.raw (Transient Analysis, 85 points)
actual:    tran_ascii.raw (Transient Analysis, 85 points)
x = time (linear axis), overlap 0.000e0 .. 1.000e-5, 108 samples
signal               max_abs     max_rel       atol       rtol  verdict
v(in)              8.470e-13   9.411e-13   1.000e-6   1.000e-3  ok
v(out)             8.882e-16   1.108e-15   1.000e-6   1.000e-3  ok
i(v1)              8.470e-16   9.072e-12   1.000e-6   1.000e-3  ok
PASS
```

The same diode sweep run at `reltol` 1e-9 and at the default 1e-3, held to
the tighter of the two: two signals fail, and each names the sweep point
where it exceeds its limit by the most.

```
$ capsaicin-diff diode_dc_reltol_1e-9.raw diode_dc.raw --atol 1e-12 --rtol 1e-4
reference: diode_dc_reltol_1e-9.raw (DC transfer characteristic, 21 points)
actual:    diode_dc.raw (DC transfer characteristic, 21 points)
x = v(v-sweep) (linear axis), overlap 0.000e0 .. 5.000e0, 21 samples
signal               max_abs     max_rel       atol       rtol  verdict
v(in)                0.000e0     0.000e0  1.000e-12   1.000e-4  ok
v(out)              3.024e-4    6.206e-4  1.000e-12   1.000e-4  FAIL at v(v-sweep)=1.000e0 (limit 3.706e-5)
i(v1)               3.024e-7    6.206e-4  1.000e-12   1.000e-4  FAIL at v(v-sweep)=1.000e0 (limit 3.706e-8)
FAIL: 2 of 3 signals outside tolerance
```

## How two runs are compared

1. **Alignment.** Both files name the same independent variable, by default
   the first one (`time`, `frequency`, the DC sweep source). The comparison
   covers the overlap of the two ranges. Each signal is evaluated on the
   union of both sample grids, so every file is exact on its own samples and
   straight-line interpolated onto the other's. `--xscale log` interpolates
   in the logarithm of the variable, which suits a decade-swept AC analysis.
   A descending sweep is reversed first. Two single-point plots (operating
   points) are compared as they are.
2. **Verdict.** A signal passes when every aligned sample `a` of the actual
   run and `b` of the reference satisfies `|a - b| <= atol + rtol * |b|`,
   with the magnitudes of complex samples. This is the form SPICE tests
   convergence in: `rtol` scales with the signal and `atol` keeps a zero
   crossing from failing on rounding noise. A `NaN` sample fails. A signal
   present in only one file fails the comparison unless `--signals` names the
   ones to compare.
3. **Report.** For each signal the largest absolute error, the largest error
   relative to the reference (infinite where the reference is zero and the
   actual run is not), and the sample that exceeds its limit by the largest
   factor. The maxima are diagnostics; the verdict comes from the inequality
   above.

Tolerances are `atol = 1e-6` and `rtol = 1e-3` unless set. `--tol` overrides
them for one signal, which is how a current gets an `atol` of its own.

## Reading raw files from Rust

```rust
use capsaicin_diff::compare::{self, CompareOptions};
use capsaicin_diff::raw;

let reference = raw::read_file("ngspice/tran.raw")?;
let actual = raw::read_file("capsaicin/tran.raw")?;
let result = compare::compare(&reference, &actual, &CompareOptions::default())?;
assert!(result.passed());
```

`raw::read_file` returns the one plot in a file; `raw::read_file_all`
returns every plot, in file order, for a deck that ran several analyses.
`Plot::signal` lends a column as `Signal::Real(&[f64])` or
`Signal::Complex(&[Complex])`.

## The file format as read

The layout is the one the ngspice user manual describes (ngspice-47 manual,
sections 14.6.2.1 *Rawfile* and 13.5.108 *Write*), with the details the
manual leaves open fixed against the output of ngspice-47:

- An ASCII header of `Key: Value` lines: `Title`, `Date`, `Command`,
  `Plotname`, `Flags` (`real` or `complex`), `No. Variables`, `No. Points`.
  Unknown lines are ignored.
- One line per variable: index, name, type, then any further `key=value`
  fields (an AC analysis writes `grid=` on the frequency).
- Then `Values:` and ASCII text, or `Binary:` and a block of native `f64`s.
  ASCII points start with their index; a complex value is `real,imag`, and a
  real-valued vector inside a complex plot is written as one number. Binary
  data holds, for each point, every variable as one little-endian `f64`, or
  two in a complex plot.
- Several analyses in one run are written one after another with no
  separator.

Two things ngspice does that a reader has to know: it leaves the imaginary
part of the AC `frequency` vector unset, so that number is arbitrary (the
comparator takes the real part), and ASCII output carries 16 significant
digits, so ASCII and binary output of one run agree to about 1e-15 rather
than exactly.

Not handled: a file written on a big-endian host, and the padding and
`dims=` markers ngspice writes for vectors of unequal length.

## Test fixtures

`tests/fixtures` holds ngspice-47 output for an operating point, DC, AC and
transient runs, in both encodings, plus two decks run at two tolerances
each. `tests/fixtures/README.md` lists them and the command that
regenerates them.

Nothing in this crate is taken from the ngspice source. The reader was
written from the manual and from our own files; see `CONTRIBUTING.md` for
the licence boundary.

## Limits

Linear interpolation between samples of an adaptive transient grid misses
by the chord error of the coarser grid, so two runs of one deck at
different tolerances disagree most where the waveform curves fastest and
where the steps are longest. The report names that sample. Early in a
transient, where a signal is still tiny, the same absolute miss is a large
relative error; judge such a run with `atol` set from the signal's full
scale, not by `rtol` alone. There is no option to compare a window of the
range.
