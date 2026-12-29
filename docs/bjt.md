# The bipolar transistor

`capsaicin::bjt` is the built-in Gummel-Poon transistor, `level = 1` of an
`npn` or `pnp` card, as a [`newton::Block`](newton.md). It is the model the
sky130, gf180mcu and SG13G2 bipolar cards select
([`pdk-models.md`](pdk-models.md#5-what-comes-from-ngspice-itself)). It is
held to ngspice-47 by `capsaicin/tests/bjt_oracle.rs`, with the decks,
expected files and tolerances in that test and in
`capsaicin/tests/bjt_decks/`.

The model is written from the ngspice-47 manual (section 7.3, the parameter
tables) and the published Gummel-Poon equations. Where those are silent, the
law below is the one probe decks on the oracle show. No simulator source was
opened.

## What is modelled

- Transport current over the normalised base charge: Early effect (`vaf`,
  `var`) and high injection (`ikf`, `ikr`, `nkf`).
- Forward transport delay in AC and transient from the excess phase angle `ptf`.
- Ideal and leakage base currents (`bf`, `br`, `ise`, `ne`, `isc`, `nc`).
- The substrate junction (`iss`, `ns`), to the internal collector when
  `subs = 1` and to the internal base when `subs = -1`. The default follows
  the polarity: an `npn` is vertical and a `pnp` lateral.
- `rc`, `re` and `rb`. `rbb` runs from `rb` to `rbm`, by the base charge, or
  by the base current when `irb` is given. A resistance that is zero shorts
  its internal node.
- Depletion charge of the B-E, B-C (split by `xcjc`) and substrate junctions,
  and transit-time charge (`tf` with `xtf`, `vtf`, `itf`, and `tr`).
- Temperature: `xtb`, `xti`, `eg`, `tnom`, `tlevc` 0 and 1, and the first-
  and second-order coefficients.
- `area`, `areab`, `areac`, `m`, `temp` and `dtemp` on the instance.

Every conductance and capacitance is the analytic derivative of its current
or charge, the base resistance's included.

The lanes of one `BjtBlock` share a polarity and a `subs`, because a limiter
names one pair of terminals for every lane. A circuit with both takes two
blocks.

## Excess phase

The delay in seconds is `τ = tf × ptf × π/180`, with the card's nominal
`tf` in seconds and `ptf` in degrees. The DC equations are independent
of the angle. With zero delay the block uses its ordinary conductance
and charge stamps.

In AC, let `T = (IF − IR)/qb` be the transport current in NPN coordinates
and `g = ∂T/∂Vbe` at fixed `Vbc`. The controlled current from internal
collector to internal emitter acquires an additional
`g (exp(−j 2π f τ) − 1) δVbe` at frequency `f` in hertz. The base charge
retains its own bias and temperature dependence.

At 0.7 V and 100 MHz, with `tf = 1 ns`, changing `ptf` from 0 to 20 moves
the collector source current from −21.923 mA to (−21.398 + j4.770) mA.
The 12.57° lag persists at 0.65 V. Changing `xtf` from 0 to 10 moves the
imaginary base source current from −13.775 to −131.167 mA at 0.7 V for
either angle. The PNP probe compares 0° and 40° at 27 and 77 °C with
`ttf1 = 0.01`. Heating changes the diffusion charge and the conductances.
The delay continues to use the nominal `tf`. An excitation at the
collector holds `Vbe` fixed and gives the same current for both angles.
[AC probe](../capsaicin/tests/bjt_decks/phase_ac.sp) ·
[PNP temperature probe](../capsaicin/tests/bjt_decks/phase_ac_hot.sp)

In transient, only the forward part `u = IF/qb` of the collector-to-emitter
transport current is replaced by `y`. The measured response follows

```text
y + τ dy/dt + (τ²/3) d²y/dt² = u .
```

This is a second-order approximation to a delay. The time-domain model
uses backward differences for both derivatives on each physical step,
including when terminal charges use the trapezoidal or Gear-2 rule.
To check the coefficients directly on the oracle waveform, take
`w[n] = τ (y[n] − y[n−1])/h[n]` for each step of length `h[n]`. Fitting
`u−y` to `w[n]` and `τ (w[n] − w[n−1])/h[n]` using the control and
delayed collector currents gives coefficients 1.0000000 and 0.3333334.
At steady bias the state starts at `y = u` and `w = 0`. Newton iterations
and rejected trials all read the last accepted `(y, w)`. A singular DC
circuit that starts through the charge companions solves for that steady
state too, at each iterate, not from the provisional zero-bias history.

The first step after the start or a restart has no predictor. Its
step-halving estimate weighs `y` and `w` as currents, with the absolute
tolerance `abstol`; `w` adds `reltol` times the magnitude of `y`. The
terminal charges alone do not show the delay when sources prescribe every
voltage.

Later steps have a second-order predictor for the circuit unknowns, but the
two states stay first order, so the controller estimates their error
separately. For a step `h` after one of `h1`, it is `h / (2h + h1)` times the
distance of each state from the line through the two accepted points before,
with the same weights. That estimate must be at most one as well, and it
limits the next step by the first-order ratio `0.9 E^(-1/2)`.

The transient deck drives a 350 ps ramp through 10 Ω into matched devices
with 349 ps and zero delay. It resolves the response with a maximum step
of 4 ps. The collector currents differ by 225 µA at 3.758 ns during the
falling transition. The test compares both collector source currents and
the base supply current from initial bias through settling, with a limit
of `1 µA + 0.001 |Iref|` at every aligned sample.
[Transient deck](../capsaicin/tests/bjt_decks/tran_phase.sp)

### SKY130 NPN comparisons

The corpus pin supplies three cards with `ptf = 20`. The tests read the
TT non-FET parameters and the typical NPN corner, then compare the base
and collector source currents at `Vbe = 0.72 V` and `Vce = 1 V`, in DC and
at 100 MHz and 1 GHz. The two 5.5 V devices use their single-transistor
wrappers. For the 11 V device both solvers read the NPN card and its
parameter bindings in isolation from the wrapper's resistor, diode and PNP.
The oracle reports `dcap`, `gap1` and `gap2` as ignored on these cards.
The reference generator checks those diagnostics explicitly.

DC uses `1e−14 A + 1e−6 |Iref|`. Each real and imaginary AC component
uses `1e−14 A + 1e−5 |Iref|`, with the complex magnitude for `|Iref|`.
Run all the PDK cases and regenerate the references for comparison with
the pinned oracle from the repository root.

```sh
cargo run -p capsaicin-corpus -- fetch
eval "$(cargo run -q -p capsaicin-corpus -- env)"
CAPSAICIN_BJT_REQUIRE_PDK=1 CAPSAICIN_NGSPICE=tools/oracle/ngspice \
  cargo test -p capsaicin --test bjt_oracle -- --include-ignored --nocapture
```

## What is refused

A parameter the model does not implement is refused by name when the card is
built (`BjtError`). In particular:

- Negative `ptf`. The default is zero degrees.
- `level` other than 1, including 2.
- `ibe`, `ibc` (separate saturation currents), quasi-saturation (`rco` and
  its companions) and `tlev` other than 0.
- `dcap` other than 2. The sky130 `npn` cards give `dcap = 2`, which names
  the linearised forward capacitance the model has.

## What is accepted and has no effect

- `kf` and `af` set flicker noise, and there is no noise analysis. They have
  **no effect on DC, AC or transient results**.
- `gap1` and `gap2`, the `tis`, `tise`, `tisc` and `tiss` coefficients, and
  `ctc`, `cte`, `cts`, `tvjc`, `tvje`, `tvjs` under `tlevc = 0` move nothing
  in the oracle at `tlev = 0`, and nothing here.

## Where the oracle is followed although one would not expect it

- **Reverse transport current.** The oracle scales it by `area * areab` for a
  vertical device and `area * areac` for a lateral one (`areab` and `areac`
  default to `area`), while the forward current scales by `area`. At
  `area = 1` the two agree. SG13G2's `pnpMPA` sets `area` to the emitter area
  in um2 (2 by default), so this changes its saturation and reverse currents.
- **`tbf1`, `tbf2`** (and `tbr1`, `tbr2`) on a card, even at zero, replace the
  `xtb` law of `bf` (of `br`). The leakage currents keep `xtb`.
- The leakage currents' temperature exponent reads the card's `ne` and `nc`,
  without `tne1` or `tnc1`. The substrate current follows the law of `is`,
  with neither `ns` nor `xtb`.
- `irb`: the crowding function takes `14.59025` and `2.4317`, the printed
  forms of `144/pi^2` and `24/pi^2`.
- `m` multiplies `gmin` as well as the device.

## Where this differs from the oracle

Both differences are in AC analysis only, where this model uses the full
linearisation of its DC equations.

- The oracle holds the base resistance fixed in its small-signal matrix. When
  `rbb` depends on the bias and a large base current flows, the two AC
  results differ, by several percent in deep reverse on the gf180mcu `pnp`.
  Dropping the derivative here reproduces the oracle. The PDK decks therefore
  excite AC only where the base current is small.
- The oracle's small-signal matrix omits the substrate junction's conductance
  and its `gmin`. The AC decks keep that junction reverse biased and set
  `gmin = 1e-30`.
