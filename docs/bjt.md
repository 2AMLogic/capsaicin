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

## What is refused

A parameter the model does not implement is refused by name when the card is
built (`BjtError`). In particular:

- **Excess phase.** A nonzero `ptf` is refused. The sky130 `npn` cards set
  `ptf = 20`, so they do not load; the sky130 `pnp`, gf180mcu and SG13G2
  cards do.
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
