# Monte Carlo in the open PDKs and reproducible sampling

Part of epic #20 (sweep engine and batched solve), phase 1. This note does
three things:

1. It records how the sky130 and gf180mcu model libraries express process
   variation and mismatch, and what ngspice, the oracle, actually does with
   them.
2. It specifies how capsaicin draws statistical values, so that sample `k`
   of a run is a pure function of the run's seed and `k`, whatever the
   thread count or the order of evaluation.
3. It defines the acceptance test against ngspice: agreement of
   distributions over many samples, never sample-by-sample equality.

The sampling primitives are implemented and tested in
`capsaicin/src/monte_carlo/`; the engine does not apply them to devices
yet. Section 5 lists what exists and what is left for later issues.

Everything measured below was measured on the pinned upstream files that
[`2AMLogic/pdks`](https://github.com/2AMLogic/pdks) records in its
`upstream.lock` files, with the host's ngspice-47 (installed as
`ngspice-47p1`, built 2026-11-13). The `sky130_fd_pr` revision below is
that of the install, not the corpus's pin (`f62031a1` in
[`corpus/manifest.toml`](../corpus/manifest.toml), the single source of
the pin; see [`bsim4.md`](bsim4.md#the-revision-of-the-pdk-install)),
because the cards were read from the install. The two print the same
values on every pinned sky130 deck.

| PDK | Upstream | Revision | Licence |
|---|---|---|---|
| sky130 (`sky130A`) | open_pdks build from `fossi-foundation/ciel-releases`; `sky130_fd_pr` models | open_pdks `f6eeac7dad085ffcc829ccfd721f7b4ce39edcf7`, `sky130_fd_pr` `403964dc` | Apache-2.0 |
| gf180mcu | `fossi-foundation/globalfoundries-pdk-libs-gf180mcu_fd_pr` | `b6866b82e2bd560a29f3576c19106ff7b8b41b10` | Apache-2.0 |

The two archives were checked against the SHA-256 sums in those lock files
before reading. No simulator source was opened for this note; the
ngspice behaviour comes from its manual and from running it. The source
of one non-simulator tool was read: numpy's Philox, to find why its
known-answer values differed from ours by one counter step (section 3.1).
What was read, and under which licence, is recorded in
[`docs/sources.md`](sources.md).

## 1. The primitives: ngspice's distribution functions

Both libraries are written for ngspice, and both express a random model
parameter with one of four functions from the netlist expression language
(ngspice-47 manual, chapter 2.11.5):

| Call | Result | Spread |
|---|---|---|
| `agauss(nom, avar, sig)` | `nom` plus a Gaussian variation | standard deviation `avar / sig` |
| `gauss(nom, rvar, sig)` | `nom` plus a Gaussian variation | standard deviation `nom * rvar / sig` |
| `aunif(nom, avar)` | `nom` plus a uniform variation | between `-avar` and `avar` |
| `unif(nom, rvar)` | `nom` plus a uniform variation | between `-nom*rvar` and `nom*rvar` |

Measured with 3,000 `reset` cycles of a behavioural source per call:
`agauss(0,1,1)`, `(0,1,3)`, `(0,2,3)`, `(0,1,2)` and `(5,1,3)` gave standard
deviations 1.031, 0.338, 0.664, 0.501 and 0.334 and means 0, 0, 0, 0 and
5.0008; `aunif(0,1,3)` and `aunif(10,2,3)` filled `[-1, 1]` and `[8, 12]`;
`unif(10,0.1,3)` filled `[9, 11]`; `gauss(10,0.1,3)` gave standard deviation
0.336. The third argument divides the spread of the Gaussian forms and is
ignored by the uniform ones.

When ngspice draws matters as much as what it draws:

- A random function is evaluated once per circuit load. In batch mode that
  is once per process; inside a `.control` block, `reset` reloads the
  circuit and every draw is made again. A sample is therefore one `reset`
  cycle, and a Monte Carlo run is a loop (manual chapter 18.5).
- The draws come from one sequence. `setseed n` fixes it, `option
  seed=nn|random` sets it at start-up, and the default seed is 1. Two runs
  with the same seed print the same numbers; sample `k` of the sequence has
  no meaning apart from the seed and the samples before it.
- Every use of a random function is a separate draw. A parameter whose
  expression itself holds the call (`.param f = 'agauss(0,1,1)'`) yields a
  new value at each place it is used: four resistors reading `{10+f}`,
  `{10+f}`, `'10+f'` and `{g}` with `g = '10+f'` drew four different values
  in every sample. A parameter that only *references* another one
  (`g = '10+f'`) is evaluated once per circuit load, and all uses of that
  name see the one value. Section 2 shows that this rule decides whether
  a "shared" process factor really is shared.

## 2. How the two PDKs express variation

Both libraries separate **process** variation, one draw per sample for
the whole design, from **mismatch**, one draw per device instance per
sample. Both turn them on and off with parameters, and both scale mismatch
with the Pelgrom square root of gate area.

### 2.1 sky130

`sky130A/libs.tech/ngspice/sky130.lib.spice` is a list of `.lib` sections;
each section sets two switches and includes the models for that corner:

| Section | `mc_mm_switch` | `mc_pr_switch` | Meaning |
|---|---|---|---|
| `tt`, `ss`, `ff`, `sf`, `fs`, and the `*__ll`, `*__hh`, `*__hl`, `*__lh` resistor and capacitor combinations | 0 | 0 | fixed corner |
| the same names with `_mm` | 1 | 0 | fixed corner plus mismatch |
| `mc` | 0 | 1 | process variation |

**Mismatch** is written inside each binned BSIM4 card, which lives inside
the device subcircuit. The 1.8 V nFET's threshold card for 3 to 5 µm
width and 0.15 to 0.18 µm length reads, in its `tt` set
(`sky130_fd_pr__nfet_01v8__tt.pm3.spice`, 180 cards selected by W and L):

```
vth0 = {0.5304860242 + MC_MM_SWITCH*AGAUSS(0,1.0,1)
        *(sky130_fd_pr__nfet_01v8__vth0_slope/sqrt(l*w*mult))}
```

`toxe` and `voff` carry the same term with their own slopes, and the
slopes are numbers in the corner's mismatch file
(`sky130_fd_pr__nfet_01v8__mismatch.corner.spice`: `vth0_slope` 3.356e-3,
`vth0_slope1` 7.356e-3, `toxe_slope` 3.443e-3, `voff_slope` 7e-3; which
variant a card uses is written in the card). `l`, `w` and `mult` are the
instance's values in micrometres. Because the card is evaluated per
instance expansion, each instance draws its own values: mismatch in
sky130 is a per-instance perturbation of *model* parameters. The same
construct with 23,084 uses of `MC_MM_SWITCH` covers every other FET; the
poly resistor (`r+c.mrp1monte.spice`) varies its sheet resistance with a
term in `1/sqrt(2*l*w*mult + ...)` and slope 0.12.

Measured in ngspice with `tt_mm`, 240 samples of four nFETs at L = 0.15 µm
(two at W = 1 µm, two at W = 4 µm; the cards that apply use the
`vth0_slope` variant):

| Quantity | W = 1, L = 0.15 | W = 4, L = 0.15 | Design |
|---|---|---|---|
| standard deviation of `vth0` | 8.97 mV | 4.34 mV | `3.356e-3/sqrt(W*L)`: 8.67 mV, 4.33 mV |
| correlation of `vth0` between two equal instances | 0.051 | 0.036 | 0 |
| correlation of `vth0` and `toxe` within one instance | -0.107 | | 0 |

**Process** variation replaces the corner cards with a response surface.
The `mc` section includes `parameters/critical.spice`, which defines 67
named factors, each a unit-scaled Gaussian:

```
.param lvn_threshold = 0.0 + MC_PR_SWITCH*AGAUSS(0,0.8,1)
.param lvtox         = 0.0 + MC_PR_SWITCH*AGAUSS(0,1.1,1)
```

and `parameters/montecarlo.spice` (12,728 parameter lines) writes every
model parameter as a quadratic polynomial in one or two factors, for
example `vth0 = 0.57666 + 6.563e-3 + 3.117e-3*f - 6.278e-5*f^2` with `f`
the threshold factor, for the card at W = 1 µm, L = 1 µm. Two facts
about this set matter to a simulator:

- Its cards exist only at the characterisation geometries. The nFET's 63
  cards each cover a 0.01 µm window around one W/L point (W from 0.36 to
  7 µm, L from 0.15 to 20 µm), so process Monte Carlo in sky130 is run at
  those points; anywhere else ngspice rejects the device, or with
  `ng_nomodcheck` silently keeps the wrong card.
- The factors are **not** shared between parameters in ngspice. Each
  model parameter is a separate parameter that references the factor, so
  by the rule in section 1 each is evaluated once but draws its own factor.
  Measured with `mc`, 300 samples of two nFETs (W = 1 and 3 µm, L = 1 µm)
  and one pFET (W = 1, L = 1 µm): the nFETs' `vth0` had correlation 0.013
  and the n-FET and p-FET `toxe` had correlation -0.011, although both
  `vth0` values depend on the same factor and both `toxe` values on
  another. The one exception is a parameter used under the same name by
  several cards: `sky130_fd_pr__nfet_01v8__toxe_mult` feeds every nFET
  card, and the two nFETs' `toxe` had correlation 1.000. The marginal
  distributions are as designed: standard deviation of `vth0` 2.42 mV
  against `3.117e-3*0.8` = 2.49 mV, of `toxe` 61.0 pm against
  `4.148 nm*0.013*1.1` = 59.3 pm.

The Spectre-style `statistics { process {...} mismatch {...} }` blocks in
the model files are comments (`* statistics {`) and do nothing in ngspice;
they document the same factors and slopes.

### 2.2 gf180mcu

`models/ngspice/design.spice` holds the user switches, all off by default:

```
.param sw_stat_global=0     .param sw_stat_mismatch=0
.param mc_skew=3            .param res_mc_skew=3     .param cap_mc_skew=3
```

`sm141064.spice` holds the library sections. The corner sections
(`typical`, `ff`, `ss`, `fs`, `sf`) and their `res_*`, `bjt_*`,
`mimcap_*`, `moscap_*` counterparts contain fixed numbers; the statistical
sections `statistical`, `res_statistical`, `bjt_statistical` and
`mimcap_statistical` are selected instead of the corner ones for Monte
Carlo. `fets_mm` is included by both the corner and the statistical
sections and holds the device subcircuits that apply mismatch. There are
121 `agauss` calls in the library and no uniform ones.

**Process** variation is a handful of latent factors combined linearly
into each model parameter. The `statistical` section draws each FET
factor as `agauss(0,1,3)`, which by section 1 has standard deviation 1/3,
and multiplies by `sw_stat_global*mc_skew`, so the default `mc_skew = 3`
restores unit spread:

```
.param mc_toxe2 = 'agauss(0,1,3)'           .param mc_sig_vthn2 = 'agauss(0,1,3)'
.param mc_toxe  = 'mc_toxe2'                .param mc_sig_vthn  = 'mc_sig_vthn2'
.param nfet_03v3_tox   = '8e-9+(1.6e-10*mc_toxe+0.3e-10*mc_toxen)*sw_stat_global*mc_skew'
.param nfet_03v3_vth0_13 = '0.66297571+(5e-3*mc_sig_vth+15e-3*mc_sig_vthn)*sw_stat_global*mc_skew'
```

The first factor is shared by the n-FET and the p-FET (`mc_toxe` in both
`tox` expressions), the second is n-FET only, and every one of the 16 bins
of `nfet_03v3` has its own constant. Resistors vary their sheet
resistance, width offset and temperature coefficient the same way, scaled
by `res_mc_skew`; MIM capacitors vary `cox` with `cap_mc_skew`; the BJT
parameters `is`, `bf`, `cje`, `cjc`, `rb`, `rc`, `re` each have a factor.

The second line above is an alias, and it is what makes the sharing real
in ngspice: `mc_toxe` only references `mc_toxe2`, so it is evaluated once
per circuit load and every card that names it sees the same value.
Measured with the `statistical` section, `sw_stat_global = 1`,
600 samples of one n-FET and one p-FET (W = 10 µm, L = 0.5 µm, bin 13):
the standard deviation of `toxe` was 164.8 pm and 163.4 pm against
`sqrt(1.6^2+0.3^2)e-10` = 162.8 pm designed, that of `vth0` 15.24 mV and
18.89 mV against `sqrt(5^2+15^2)` = 15.81 mV and `sqrt(5^2+18^2)` =
18.68 mV, and the n-FET and p-FET `toxe` had correlation 0.967 against
0.966 designed. The gf180mcu statistical library behaves in ngspice as
it is written.

**Mismatch** is applied by the `fets_mm` subcircuits through BSIM4
*instance* parameters. Each device draws a threshold and a current factor
whose spread follows the Pelgrom rule on the effective area:

```
.param p_sqrtarea = 'sqrt((l-par_l)*(par*(w-par_w)))'
.param var_vth    = '0.7071*par_vth*1e-06/p_sqrtarea'
.param mis_vth    = 'agauss(0,var_vth,1)'
m0 d g s b nfet_03v3 delvto='mis_vth*sw_stat_mismatch' mulu0='1-mis_k*sw_stat_mismatch' ...
```

`par_vth` and `par_k` are the pair-difference Pelgrom coefficients, for
`nfet_03v3` 7.148 mV·µm and 0.7008 %·µm with `par_l = 0.15 µm` and
`par_w = -0.1 µm`; the factor 0.7071 is `1/sqrt(2)`, so `var_vth` is one
device's standard deviation and `par_vth/sqrt(area)` the standard
deviation of the difference between two equal devices. `par` multiplies
the width in the spread only. Six FET types carry a mismatch wrapper
(`nfet_03v3`, `pfet_03v3`, `nfet_05v0`, `pfet_05v0`, `nfet_06v0`,
`pfet_06v0`); resistors have a single `mis_r` term and bipolar devices
scale theirs with `1/sqrt(par)`.

### 2.3 What capsaicin takes from this

The two libraries differ in syntax and agree in structure. capsaicin's
semantic model is the structure:

| Concept | Rule |
|---|---|
| Named statistical parameter | One value per sample, shared by every use of the name. This is what both libraries write. ngspice agrees for gf180mcu and for sky130's `toxe`, and disagrees for the rest of sky130's process factors (section 2.1). |
| Scope `process` | One draw per sample per parameter: every instance of every model that uses the parameter sees the same value. |
| Scope `mismatch` | One draw per sample per parameter per instance. |
| From draw to value | The functions of section 1, with capsaicin's standard normal `z` or uniform `u` in place of the random part: `agauss(nom, avar, sig)` is `nom + avar/sig*z`, and so on. |
| Geometry | Enters the mapping, never the draw. `var_vth` above is a number computed from the instance; the random part is a standard normal. A stream therefore addresses a *value slot*, not a device size. |
| Switches | Decide which slots exist. With both switches off no slot exists and every sample equals the nominal run. |

One consequence is a deliberate difference from the oracle. For sky130
process Monte Carlo capsaicin will draw each factor once per sample and
share it, as the library defines it, where ngspice draws it once per
referencing parameter. The marginal distribution of a single device is
the same in both, so the acceptance decks of section 4.3 compare single
devices; the correlation between devices is checked against the library
definitions, not against ngspice. This is the "shown otherwise" of the
oracle rule, and it should be raised with the sky130 and ngspice projects.

A second, smaller difference: a parameter written with a random call in a
*user* deck (`r1 1 0 {10k*(1+agauss(0,0.1,1))}`) is one slot per
element in capsaicin, as in ngspice, but a named parameter used on two
elements is one value in capsaicin and two draws in ngspice. Write two
calls to ask for two draws.

## 3. Sampling specification

Implemented in `capsaicin::monte_carlo`. The module is small and has no
state that changes after construction; everything below is a pure
function.

### 3.1 Generator

The random bits come from Philox4x64-10, a counter-based generator
published by Salmon, Moraes, Dror and Shaw, "Parallel Random Numbers: As
Easy as 1, 2, 3", SC11, 2011, section 4.3. It is a keyed bijection: for a
128-bit key it maps a 256-bit counter to four 64-bit words, and distinct
counters give distinct outputs. The key is the run's seed; the counter is
the address of a draw. Being counter-based is what makes a sample
addressable: no sample depends on any other sample having been drawn
first. The paper reports that the generator passes the TestU01 BigCrush
battery.

`capsaicin::monte_carlo::philox` implements it from the paper's
description. Its seven known-answer vectors were produced with numpy
2.5.5's `np.random.Philox`, an independent implementation of the same
algorithm (numpy advances the counter before emitting a block, so its
user counter `c` is our counter `c + 1`).

### 3.2 Addressing

A run has a 128-bit `Seed`. Every statistical value of the run has a
64-bit **stream index** `s`, and belongs to sample `k`. The four words of
value `(k, s)` are

```
words(k, s) = Philox4x64-10(key = seed, counter = [k, s, 0, 0])
```

The two high counter words are reserved and must stay zero. The sweep
description of `docs/sweeps.md` names a run by an integer, `seed`, and
its `count` samples are `k = 0 .. count-1`; the integer becomes the key
with word 0 equal to it and word 1 zero, so `.sweep monte_carlo
count=1000 seed=1` addresses counters `[k, s, 0, 0]` under the key
`[1, 0]`. From the words:

- `uniform(k, s)` is word 0 shifted right by 11 bits and scaled by
  2^-53: a number in `[0, 1)` on the grid of 53-bit fractions.
- `normal(k, s)` is the Box-Muller transform of words 0 and 1: with
  `u1` the 53 bits of word 0 with the lowest bit set to 1, scaled to
  `(0, 1)`, and `u2` the 53 bits of word 1 scaled to `[0, 1)`, it is
  `sqrt(-2 ln u1) * cos(2*pi*u2)`, a standard normal bounded by
  8.57 in magnitude.

Box-Muller is chosen because it consumes a fixed two words per value, so
the address of a value does not depend on how many random numbers an
earlier value needed. A stream provides one value; calling both
`uniform` and `normal` on one stream gives two numbers that share a
word and are not independent.

### 3.3 Stream assignment

Which slot gets which index is fixed by a sort, never by order of
encounter: the slots are ordered by scope, then model name, parameter
name and instance name, and numbered from zero in that order. The
assignment therefore depends only on the design and the selected library
sections, and a hash map or a parallel loop cannot change it. Two rules
keep it stable. The slots are every statistical parameter the selected
library sections define, whether or not a switch enables it, so an index
does not depend on the corner or on the switches. And a draw is centred
on what the corner and the other axes leave in force, as `docs/sweeps.md`
puts it: the nominal and every other number in the mapping are evaluated
for the variant before the random part is added. So sample `k` draws the
same standard values for the same slot in every corner of one library
file, and two corners of one sample differ only in their nominal values.
The `variation` of the sweep description says which variation applies; it
sets the library switches of section 2, and so which slots are applied.
A slot's value is `f(words(k, s))` for the slot's distribution and
parameters, and nothing else.

### 3.4 Guarantees

| | Guarantee | Pinned by |
|---|---|---|
| G1 | Every draw is a pure function of `(seed, k, s)`. Asking twice gives the same bits. | `monte_carlo::tests::a_draw_depends_only_on_seed_sample_and_stream` |
| G2 | The draws of a run are the same for any thread count, any partition of the samples over threads and any order of evaluation. | `tests/monte_carlo_threads.rs`: 4,096 samples x 64 streams generated on one thread, in reverse, shuffled, interleaved and in 1 to 342 threads, compared bit for bit |
| G3 | Different slots and different samples never share a block: Philox is a bijection, so distinct counters give distinct 256-bit outputs. | `philox::tests::distinct_counters_give_distinct_blocks` |
| G4 | The uniform is on a known grid in `[0, 1)` and the normal has known moments and a known bound. | `uniforms_fill_the_unit_interval_on_its_53_bit_grid`, `normals_have_standard_normal_moments` |
| G5 | On one build and one machine the result is bit-identical. Across machines the words and uniforms are identical (integer arithmetic); the normal can differ in its last bit where `libm` differs. | by construction; no cross-machine test exists yet |

### 3.5 What the guarantees do not cover

G2 is about *draws*. A Monte Carlo report also contains reductions over
samples, and floating-point addition is not associative: a mean summed
thread by thread depends on the partition. capsaicin's statistics over
samples must therefore be reduced in a fixed order, by sample index; the
test `a_reduction_in_sample_order_is_independent_of_the_partition` pins
this for the sampler, and the sweep engine must do the same for its
outputs. Batched device evaluation and the linear solver are outside this
note; they must be lane-independent for G2 to survive to the far end of a
run, which is the subject of the sweep job model note (issue #21).

## 4. Acceptance test against ngspice

### 4.1 Principle

capsaicin's samples come from its own sequence and ngspice's from another,
and ngspice's are not even addressable (section 1). So sample `k` of one
is meaningless next to sample `k` of the other, and the oracle test
compares **distributions**: both sides run the same deck `N` times with
the same statistical configuration, one scalar figure of merit is taken
from each run, and the two samples of the figure of merit are compared.
Three checks are made, each sized to fail with probability about 1e-4
when both sides do sample the same distribution
(`capsaicin::monte_carlo::acceptance`):

| Check | Statistic | Limit |
|---|---|---|
| mean | Welch's `t` of the difference of means, `|m_a - m_b| / sqrt(v_a/n_a + v_b/n_b)` | 3.891 |
| spread | `|ln(v_a / v_b)|`, `v` the unbiased variances, divided by `sqrt(2/(n_a-1) + 2/(n_b-1))` | 3.891 |
| shape | two-sample Kolmogorov-Smirnov distance, divided by `sqrt((n_a+n_b)/(n_a n_b))` | 2.225 |

The two limits are the 1e-4 quantiles of the standard normal and of the
Kolmogorov distribution. The mean and spread checks assume a figure of
merit close to normal, which the decks are chosen to give; a figure of
merit far from normal should be transformed first, or judged by the shape
check alone. The deck passes when all three statistics are within their
limits. A figure of merit that is the same in every run means the
statistical configuration is off, and `compare` refuses it rather than
report agreement.

**Sample size: `N = 10,000` runs per side.** What that detects, with
probability 0.999, is a mean shifted by 0.1 standard deviations or a
standard deviation wrong by 8 %. The quick tier `N = 1,000` detects 0.3
standard deviations and 25 %.

| `N` per side | mean shift at the limit | standard deviation ratio at the limit | KS distance at the limit |
|---|---|---|---|
| 10,000 | 0.0550 | 0.9618 to 1.0397 | 0.0315 |
| 1,000 | 0.174 | 0.884 to 1.131 | 0.0995 |

Measured false-fail rate: at `N = 1,000`, over 100,000 independent pairs
drawn from the sampler, the mean, spread and shape checks failed 6, 11
and 7 times, and 22 pairs failed any check
(`cargo test --release --lib -- --ignored --nocapture`, which also checks
that each statistic rejects 5 % of pairs at its 5 % level: 5.17 %,
5.33 %, 5.00 %). So a correct deck fails about 2 times in 10,000 runs, and
the three checks catch what the table above says they catch.

### 4.2 Oracle procedure

One ngspice process per deck, one `reset` per sample, a fixed seed:

```
.control
setseed 1
setplot const
let k = 0
while k < 10000
  reset
  run
  echo SAMPLE $&i(vd)
  setplot const
  let k = k + 1
end
quit
.endc
```

Two rules for whoever scripts this. Read vectors in the plot that `run`
just made, without `setplot`: `setplot op1` selects the plot of the
*first* run, which `reset` does not delete, and every later sample then
silently repeats the first. And compare capsaicin's and ngspice's figures
of merit with the same sign convention; ngspice reports the current
through an independent voltage source as negative when it flows out of
its positive terminal. `$&` prints six significant digits, which is
enough for these statistics; the reference values below were taken from
such lines.

### 4.3 Decks

Five decks define the test. Each prints one line per sample; the figure of
merit is the drain current magnitude or the resistor current magnitude.
The decks name the library roots by the placeholders `@SKY130_A@` and
`@GF180_MODELS@`.

**Distribution functions, no PDK** (`distribution-functions.cir`). Checks
that capsaicin's four functions mean what ngspice's mean. Four 10 kOhm
resistors under 1 V:

```
r1 1 0 '10k*(1+agauss(0,0.1,1))'
r2 2 0 '10k*(1+aunif(0,0.1))'
r3 3 0 'gauss(10k,0.1,1)'
r4 4 0 'unif(10k,0.1)'
```

**gf180mcu process** (`gf180mcu-process.cir`). The `statistical` section
with process on and mismatch off; one `nfet_03v3`, W = 10 µm, L = 0.5 µm,
at Vgs = 1.2 V, Vds = 1.8 V, 27 °C.

**gf180mcu mismatch** (`gf180mcu-mismatch.cir`). The `typical` section
with mismatch on and process off; same device and bias.

**sky130 mismatch** (`sky130-mismatch.cir`). Section `tt_mm`; one
`sky130_fd_pr__nfet_01v8`, W = 0.9 µm, L = 0.15 µm, at Vgs = 1.0 V,
Vds = 0.1 V, 27 °C. W = 1 µm would sit on the edge of two model cards.

**sky130 process** (`sky130-process.cir`). Section `mc`; one
`sky130_fd_pr__nfet_01v8` at the characterisation point W = 1 µm,
L = 1 µm, at Vgs = 0.8 V, Vds = 0.1 V, 27 °C. A single device, because of
the oracle difference in section 2.1.

The decks are in the repository under
`capsaicin/tests/fixtures/monte-carlo/`, with `run.sh`, which renders the
library paths and the sample count, runs a deck with `ngspice -b -n` and
collects its `SAMPLE` lines. Running each deck once gives the oracle
side; the harness of epic #8 will run them against capsaicin and apply
`acceptance::compare`.

### 4.4 Reference values

ngspice-47p1, seed 1, `ngspice -b -n <deck>`. Currents in amperes, as
`|i|`; `s` is the sample standard deviation and `cv` its ratio to the
mean.

| Deck | Figure of merit | `N` | mean | `s` | `cv` | 1st, 50th, 99th percentile |
|---|---|---|---|---|---|---|
| distribution-functions | `\|i\|`, `agauss` 10 % | 10,000 | 1.009585e-4 | 1.0358e-5 | 10.26 % | 8.0965e-5, 9.9945e-5, 1.2957e-4 |
| distribution-functions | `\|i\|`, `aunif` 10 % | 10,000 | 1.003965e-4 | 5.8267e-6 | 5.80 % | 9.1084e-5, 1.0008e-4, 1.1087e-4 |
| distribution-functions | `\|i\|`, `gauss` 10 % | 10,000 | 1.011001e-4 | 1.0370e-5 | 10.26 % | 8.1253e-5, 1.0011e-4, 1.2981e-4 |
| distribution-functions | `\|i\|`, `unif` 10 % | 10,000 | 1.003858e-4 | 5.7655e-6 | 5.74 % | 9.1108e-5, 1.0016e-4, 1.1083e-4 |
| gf180mcu-process | `\|Id\|` | 10,000 | 3.401627e-4 | 3.1427e-5 | 9.24 % | 2.7074e-4, 3.3946e-4, 4.1741e-4 |
| gf180mcu-mismatch | `\|Id\|` | 10,000 | 3.388333e-4 | 3.3063e-6 | 0.98 % | 3.3122e-4, 3.3883e-4, 3.4653e-4 |
| sky130-mismatch | `\|Id\|` | 1,000 | 2.751693e-5 | 1.8685e-6 | 6.79 % | 2.3084e-5, 2.7415e-5, 3.2171e-5 |
| sky130-process | `\|Id\|` | 1,000 | 3.301467e-6 | 2.1818e-7 | 6.61 % | 2.8188e-6, 3.2988e-6, 3.8322e-6 |

The sky130 rows are a preliminary reference at the quick tier; the
harness regenerates them at `N = 10,000`. Two checks on these numbers:
splitting each sample in half and comparing the halves with the three
checks gave a largest statistic of 0.64 against the limit 1, and the pairs
that must fail do: gf180mcu process against mismatch 1.1, 57.9, 12.7;
Gaussian against uniform resistors 1.2, 14.8, 5.0. The uniform resistor's
`cv` of 5.77 % is `0.1/sqrt(3)` as it should be.

What a run costs, measured 2026-12-15 on one thread of a shared host
(Intel Xeon Platinum 8488C, load average about 11), for the decks above
with `ngspice -b -n <deck>`: 16 ms per sample for `distribution-functions`,
31 ms for the gf180mcu decks, 71 ms for `sky130-mismatch` and 191 ms for
`sky130-process`. A sky130 deck at `N = 10,000` is therefore a 12 to
32 minute single-process job and belongs on the batch fleet, not on a
worker.

### 4.5 Exact checks that need no oracle

The statistical test cannot see an error below its detection limits, so
the parts of the mapping that have closed forms are checked exactly when
the library reader (issue #18) and the device models (epic #16) land:

- With both switches off, every sample equals the nominal run bit for bit.
- A sky130 mismatch `vth0` has standard deviation
  `slope/sqrt(W*L*mult)` and a gf180mcu `delvto` has standard deviation
  `0.7071*par_vth*1e-6/sqrt(leff*weff)`; the sampler's `z` has unit
  standard deviation by G4, so these follow from the arithmetic.
- Every instance of a model shares its process values within a sample,
  and no two instances share a mismatch value.
- A rerun with the same seed gives the same bits (G1), and a run with
  another seed gives other values.

## 5. What this issue delivers, and what it does not

Delivered here:

- `capsaicin/src/monte_carlo/philox.rs`: Philox4x64-10 with seven
  known-answer vectors.
- `capsaicin/src/monte_carlo/mod.rs`: `Seed`, `Sampler`, `Sample` and the
  uniform and normal draws, with the moment and independence tests.
- `capsaicin/src/monte_carlo/acceptance.rs`: the three checks of section
  4 with their limits, the detection-limit table, and the ignored
  calibration test.
- `capsaicin/tests/monte_carlo_threads.rs`: G2 end to end.
- `capsaicin/tests/fixtures/monte-carlo/`: the decks and the procedure of section 4.

Left for later issues: reading the statistical parameters out of the two
libraries (#18), applying a draw to a BSIM4 instance (#14, epic #16),
running the decks in capsaicin (phase 2 of epic #20), and wiring the
decks into the differential harness (epic #8). Open questions recorded
here for the maintainers: the sky130 process-factor sharing of section
2.1, and whether `N = 10,000` is the right price for a per-change gate.

## References

- J. K. Salmon, M. A. Moraes, R. O. Dror and D. E. Shaw, "Parallel Random
  Numbers: As Easy as 1, 2, 3", Proceedings of SC11, 2011. The Philox
  generator, section 4.3.
- ngspice-47 manual: chapter 2.11.5 (functions), chapter 18
  (statistical circuit analysis).
- sky130 files under `sky130A/libs.tech/ngspice/` and
  `sky130A/libs.ref/sky130_fd_pr/spice/` at the revision in the table
  above; gf180mcu files under `models/ngspice/` at its revision.
