# Test fixtures

Raw files written by ngspice-47 (build of 2026-11-13) on Linux x86-64 from
the decks in `decks/`, plus the decks themselves. They are committed so the
tests run without ngspice and compare the same bytes on every platform.

Regenerate with a local ngspice:

    NGSPICE=ngspice ./regenerate.sh

A regenerated file is equivalent but not byte-identical: the `Date:` header
changes and ngspice leaves the imaginary part of the AC `frequency` vector
unset, so those bytes differ from run to run.

| File | Deck | Plot | Encoding |
|---|---|---|---|
| `op.raw`, `op_ascii.raw` | `op.cir` | Operating point, 1 point | both |
| `dc.raw`, `dc_ascii.raw` | `dc.cir` | DC sweep 0 to 5 V | both |
| `dc_descending.raw` | `dc_descending.cir` | the same sweep from 5 to 0 V | binary |
| `ac.raw`, `ac_ascii.raw` | `ac.cir` | AC, 2 points per decade, complex | both |
| `tran.raw`, `tran_ascii.raw` | `tran.cir` | 10 us transient of a pulse | both |
| `multi.raw`, `multi_ascii.raw` | `multi.cir` | AC then transient in one file | both |
| `diode_dc.raw` | `diode_dc.cir` | diode DC sweep at default `reltol` | binary |
| `diode_dc_reltol_1e-5.raw` | same deck, `reltol=1e-5` | | binary |
| `diode_dc_reltol_1e-9.raw` | same deck, `reltol=1e-9` | | binary |
| `sine_tran.raw` | `sine_tran.cir` | 20 us transient at default `reltol` | binary |
| `sine_tran_reltol_1e-6.raw` | same deck, `reltol=1e-6` | | binary |

What each one is for:

- The four analyses in both encodings check the reader against files
  ngspice actually wrote: real and complex data, ASCII and binary, and the
  two agreeing to 16 digits.
- `multi` holds two plots back to back, and a real-valued vector
  (`i(@d1[id])`) inside a complex plot.
- `dc_descending` is `dc` with the sweep run backwards, so the comparator's
  reversal is checked on simulator output.
- The `diode_dc` trio is the tolerance pair: against the `reltol=1e-9` run,
  the error of a run stays below its own `reltol` and above a tenth of it
  (measured: 6.2e-4 at the default 1e-3, 8.9e-6 at 1e-5). Both sweeps share
  one grid, so no interpolation is involved.
- The `sine_tran` pair puts two adaptive time grids (209 and 266 points) on
  one waveform, which is the alignment every later transient comparison
  will need. They agree to within 0.2 % of full scale and not to within
  0.01 %; the tests in `tests/compare.rs` say why.

The `*.raw` files are re-included by the `.gitignore` in this directory; the
repository ignores raw files everywhere else.
