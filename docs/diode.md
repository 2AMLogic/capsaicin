# The SPICE junction diode, `level = 1` and `level = 3` (ngspice-47)

`capsaicin::diode` is the built-in SPICE `D` device as a batched
[`newton::Block`](newton.md). It serves the operating point, the small-signal
analysis around it and the transient analysis. Netlist parsing of `D` and
`.model` cards is not part of it: a caller gives each instance a
[`Model`] and an [`Instance`] by parameter name.

The equations are those of the ngspice-47 user manual, sections 7.2, 7.2.1
and 7.2.2 (eqs. 7.1 to 7.18). No simulator source was opened. Where the
manual is silent, or the oracle does something else, the rule below was taken
from probe decks run on the pinned oracle, and the differential decks of
`capsaicin/tests/diode_decks/` hold it.

[`Model`]: ../capsaicin/src/diode/model.rs
[`Instance`]: ../capsaicin/src/diode/model.rs

## The block

Each instance has three terminals: anode, cathode and the internal node
between the series resistance and the junction. A lane with `rs = 0` shorts
the internal node to the anode, so lanes with and without series resistance
share a block. A block in which some lane has a
[sidewall resistance](#sidewall-resistance) has a fourth terminal, the node
behind it; every other lane shorts that to the anode, so it adds no unknown.
`connections` names one node per terminal. `gmin` is across each junction,
once per instance, and is not scaled by `m`. Evaluation reads precomputed
per-lane values and allocates nothing.

The limiter is `Limiter::Breakdown`: junction limiting in forward bias, and
near and beyond `-BV_eff` the same limiting of the reversed voltage
`-(v + BV_eff)`.

## Parameters

Anything not listed is refused with `DiodeError`, never ignored.

| Model parameter (other names) | Default | Meaning |
|---|---|---|
| `level` | 1 | 1 or 3 |
| `is` (`js`), `jsw` (`isw`) | 1e-14, 0 | Bottom and sidewall saturation current |
| `n`, `ns` | 1, `n` | Emission coefficients |
| `rs` | 0 | Series resistance, divided by the area |
| `bv` (`vb`, `vrb`, `var`), `ibv` (`ib`), `nbv` (`nz`) | none, 1e-3, `n` | Breakdown |
| `ikf` (`ik`), `ikr`, `ikp` | 0 | Knee currents: forward, reverse, sidewall |
| `cjo` (`cj`, `cj0`), `vj` (`pb`), `m` (`mj`), `fc` | 0, 1, 0.5, 0.5 | Bottom depletion capacitance |
| `cjp` (`cjsw`), `php` (`vjsw`), `mjsw`, `fcs` | 0, 1, 0.33, 0.5 | Sidewall depletion capacitance |
| `tt` | 0 | Transit time |
| `isr`, `nr` | 0, 2 | [Recombination current](#recombination) and its emission coefficient |
| `jtun`, `jtunsw`, `ntun` | 0, 0, 30 | [Tunnelling currents](#tunnelling), bottom and sidewall, and their emission coefficient |
| `xtitun`, `keg` | 3, 1 | Tunnelling temperature exponent and gap factor |
| `rsw` | none | [Sidewall series resistance](#sidewall-resistance), divided by the perimeter |
| `kf`, `af` | 0, 1 | Flicker noise: accepted, no effect on DC, AC or transient |
| `tnom` (`tref`), `eg`, `xti` | circuit, 1.11 (1.16 at `tlev = 2`), 3 | Temperature of the card, gap, exponent |
| `trs` (`trs1`), `trs2`, `ttt1`, `ttt2`, `tm1`, `tm2`, `tcv` (`tbv1`) | 0 | Temperature coefficients |
| `tlev`, `tlevc` | 0 | Temperature equation selectors: `tlev` 0, 1, 2; `tlevc` 0, 1 |
| `gap1`, `gap2` | 7.02e-4, 1108 | Band gap law of `tlev = 2` |
| `cta` (`ctc`), `ctp`, `tpb`, `tphp` | 0 | Capacitance and potential laws of `tlevc = 1` |
| `area`, `pj` | 1, 0 | Defaults for the instance |
| `w`, `l`, `xw` | 0 | `level = 3` drawn geometry |
| `lm`, `wm`, `xm`, `xom`, `lp`, `wp`, `xp`, `xoi` | 0 | `level = 3` metal and polysilicon overlap |

Instance parameters: `area`, `pj` (`perim`), `m`, `temp`, `dtemp`, and at
`level = 3` `w`, `l`, `lm`, `lp`, `wm`, `wp`. `temp` overrides `dtemp`.

The manual's `pta` and `ptp` are not names the oracle recognises; the
junction potential coefficients are `tpb` and `tphp`.

`isr`, `jtun`, `jtunsw` and `rsw` must be `>= 0`, `nr` and `ntun` `> 0`;
`xtitun`, `keg`, `kf` and `af` may be any finite number. A card that does not
give `isr` has no recombination current, whatever default the manual's table
prints.

**Refused**: soft recovery (`vp`), self-heating, the safe-operating-area
limits, `scalm`, and the instance's `off` and `ic`. Noise is not analysed.

## Rules the manual does not state

Each was probed on the oracle.

**Scaling.** `area` scales `is`, `ikf`, `ikr`, `cjo` and divides `rs`; `pj`
scales `jsw`, `cjp` and `ikp`; `m` multiplies both. `ibv` is scaled by `m`
alone at `level = 1` (not by the area, unlike the manual's table) and by the
whole area, `m` included, at `level = 3`. At `level = 3`, when both `w` and
`l` are positive they replace `area` and `pj` with
`(w + xw)(l + xw)` and `2 (w + l + 2 xw)`.

**Regions.** The forward expression holds for `v >= -3 n v_t`, the reverse
one down to `-BV_eff` inclusive. The forward knee applies for `v > 0`, the
reverse knee below `-3 n v_t`, breakdown included. A knee current below
`1e-28` A on the card is no knee. `ikf` and `ikr` act on the bottom current
and `ikp` on the sidewall's.

**Breakdown.** `BV_eff` is `BV` (after temperature) when
`IBV < I_s BV / v_t`, with `I_s` the sum of the bottom and sidewall
saturation currents; otherwise it is the fixed point of
`BV_eff = BV - NBV v_t ln(IBV / I_s + 1 - BV_eff / v_t)`, started at
`BV - NBV v_t ln(1 + IBV / I_s)`. Without `ns` on the card the sidewall
carries no current beyond `-BV_eff`.

**Sidewall.** Its voltage exponent is `ns`, or `n` without one. Its
saturation current's temperature factor is divided by `ns`, 1 by default,
even where the exponent reads `n`.

**Temperature.** `T` is the instance's, `T_nom` the card's `tnom`, else the
circuit's.

- `I_s` follows eqs. 7.9 to 7.11 with a constant `eg`. At `tlev = 2` the gap
  at each temperature is `E0 - gap1 T^2 / (T + gap2)`, where `E0` is the
  card's `eg`, or 1.16 eV without one (not the 1.11 of the other `tlev`).
  `isr` and `jtun` ([below](#recombination)) move with the same gap.
- `tlevc = 0`: eq. 7.12 is applied from 300.15 K. The potential at 300.15 K
  is found by inverting it at `T_nom`, with the band gap at 300.15 K equal to
  1.1150877 eV. The band gap at `T` and `T_nom` in eq. 7.12 is
  `E0 - gap1 T^2 / (T + gap2)`; `E0` is 1.16 eV, except that at `tlev = 2` a
  given `eg` replaces it (the gap at 300.15 K stays). The capacitance is
  scaled by
  `F(T, VJ(T)) / F(T_nom, VJ)`, where
  `F(t, v) = 1 + M (4e-4 (t - 300.15) - (v / VJ(300.15) - 1))`.
- `tlevc = 1`: `CJ (1 + cta (T - 300.15))` and `VJ - tpb (T - 300.15)`,
  measured from 300.15 K whatever `tnom` is. The sidewall likewise.
- `tm1` and `tm2` scale `m` and not `mjsw`.
- `BV - tcv (T - T_nom)` at `tlev = 0`, `BV (1 - tcv (T - T_nom))`
  otherwise.
- `rs`, `tt`: eqs. 7.18 and 7.16 about `T_nom`. Knee currents do not move.
- `k = 1.38064852e-23`, `q = 1.6021766208e-19`.

### Recombination

On the bottom junction only, scaled by the area:

```text
I_rec = isr (exp(v / (nr v_t)) - 1) ((1 - v / vj)^2 + 0.005)^(m/2)
```

`vj` and `m` are the bottom wall's at temperature, whether or not the card
has `cjo`. Below `v = -3 n v_t` (`n`, not `nr`) the current keeps its value
at that voltage, breakdown included. `isr` moves with temperature as `is`
does, with `nr` in place of `n`. The forward and reverse knees act on the sum
of the ideal, recombination and bottom tunnelling currents. Recombination
does not enter the matching of `BV_eff`.

### Tunnelling

```text
I_tun = -j (exp(-v / (ntun v_t)) - 1)
j(T) = j exp((keg (E(T_nom)/v_t(T_nom) - E(T)/v_t(T)) + xtitun ln(T/T_nom)) / ntun)
```

at every voltage, `E` the gap `I_s` uses. `jtun` is scaled by the area and
joins the bottom current, `jtunsw` by the perimeter and joins the sidewall's,
where `ikp` acts on the sum. Neither enters `BV_eff`.

### Sidewall resistance

`rsw` acts only on a card with `ns`. The diode is then two junctions in
parallel between anode and cathode: the bottom behind `rs / area`, the
sidewall behind `rsw / pj`, both moving with `trs` and `trs2`. The sidewall
junction has its own `gmin`, its `jsw`, `jtunsw`, `ikp` and depletion charge.
As in the oracle:

- it carries no current beyond `-BV_eff` (without `rsw`, a sidewall with `ns`
  does);
- it stores no diffusion charge: `tt` multiplies the bottom current alone;
- `rsw = 0` **given on the card** removes the sidewall altogether: no
  current, tunnelling or capacitance. Leave `rsw` off a card to have an
  ordinary sidewall. A card without `ns` is not affected.

Without `ns`, or with no perimeter, `rsw` has no effect.

**Charge.** Depletion (eqs. 7.4, 7.5), diffusion `tt * I` with `I` the DC
current including its knee, and at `level = 3` a linear overlap capacitance
`m eps_ox [(lm + xm)(wm + xm) / t_om + (lp + xp)(wp + xp) / t_oi]`, with
`eps_ox = 3.9 * 8.854187817e-12` F/m. A thickness on the card is in
angstroms; the oracle takes the default as 1e4 metres, so without `xom` or
`xoi` that plate's capacitance is negligible.

## Where the block leaves the oracle

1. **Sidewall charge above `fcs * php`.** The oracle's sidewall charge uses
   the bottom wall's `vj`, `m` and `fc` in its constant term there, so its
   charge jumps at `fcs * php` while its capacitance stays continuous. With
   `cjp = 2e-12 php = 0.6 mjsw = 0.3 fcs = 0.3` the jump is 0.79 pC, and a
   transient that crosses it can stop with "timestep too small". The charge
   here is the integral of the capacitance. DC and AC agree with the oracle
   everywhere; transient agrees where the two constants are equal.
2. **`m` with drawn `level = 3` geometry.** With `w` and `l` given, the
   oracle applies `m` to the area and perimeter twice (`m = 2` gives four
   times the current). Here `m = k` is `k` parallel instances.
3. **`gmin` in the diffusion charge.** The oracle's charge is `tt` times a
   current that includes `gmin * v`. A block's charge takes no `gmin`; the
   difference is `tt * gmin`.
4. **The slope of the recombination current.** With `u = 1 - v / vj`,
   `s = u^2 + 0.005` and the generation factor `s^(m/2)`, the oracle's
   conductance takes the factor's derivative to be `-m u s^(m-1)`; it is
   `-(m / vj) u s^(m/2 - 1)`. The currents agree; the oracle's small-signal
   conductance, and `tt` times it in the diffusion capacitance, do not match
   a finite difference of its own current. With
   `d(is=1e-14 n=1.4 isr=3e-11 nr=2.6 vj=0.7 m=0.4 ikf=2e-6)`, `area = 2`,
   at 0.6 V, the oracle's conductance is 7.402 uS and the derivative 7.110 uS,
   4 % less. The stamp here is the derivative. The AC tests add the
   difference before comparing (`oracle_excess` in the test).
5. **Tunnelling behind `rsw`.** The oracle's operating point takes the
   sidewall tunnelling current as if `rsw` and `rs` were not there, while its
   small-signal conductance is behind `rsw`. With
   `d(is=1e-30 ns=1.2 rs=2e6 rsw=3e6 jtunsw=1e-9 ntun=10)`, `area = 2`,
   `pj = 3`, at -1 V it draws 140.3 nA, the value without any resistance;
   the same card without `rsw` draws 95.9 nA. Here the sidewall's current is
   behind `rsw` throughout.
6. **Transient with `rsw`.** The oracle's transient run does not follow the
   sidewall charge of its own `rsw` model, although its AC analysis does. On
   `tran_sidewall.rsw`'s card in a 1 kohm pulse circuit it gives -3.08 V at
   22 ns, where two plain oracle diodes wired as the same circuit give
   -3.62 V. The transient test holds the block to the two diodes.
7. **`rsw` without `ns`.** The oracle's answer then does not depend on the
   value of `rsw` but differs from that of the card without it: a second
   `gmin` in DC; with `rs`, a larger current
   (`d(is=1e-14 jsw=2e-14 rs=20)`, `area = 2`, `pj = 3`, 0.6 V: 719 uA,
   873 uA with any `rsw` added); and it can fail to converge. Here `rsw` has
   no effect there.
8. **`pj = 0` with `rsw` and `ns`.** The oracle needs gmin stepping to reach
   the operating point; here the sidewall is absent and adds no node.

## Oracle tests

| Decks | What they hold |
|---|---|
| `dc_forward`, `dc_sidewall` | Forward, reverse, knees, `rs`, area, `m`, sidewall |
| `dc_recombination` | `isr`, `nr`, knees, both levels, -40, 27 and 125 C, `kf`, `af` |
| `dc_tunnelling` | `jtun`, `jtunsw`, `ntun`, `xtitun`, `keg`, both levels and temperatures |
| `dc_sidewall_resistance`, `dc_rsw_without_ns` | `rsw` alone and with `rs`, both levels, breakdown, `rsw = 0` |
| `tran_switching`, `tran_sidewall` | Switching with recombination, tunnelling and `rsw` |
| `pdk_sg13g2_recombination`, `pdk_gf180mcu_tunnelling` | SG13G2 `diodevdd_mod` (`isr`), gf180mcu `diode_nd2ps_03v3` (`jtun`) |
| `dc_breakdown`, `level3_breakdown` | Breakdown at both levels |
| `dc_temp_cold`, `_nominal`, `_hot` | -40, 27 and 125 C, `tnom`, `tlev`, `temp`, `dtemp` |
| `cv_cold`, `_nominal`, `_hot` | Depletion and diffusion capacitance, `tlevc` |
| `eg_tlev2_cold`, `_hot` | `eg` at `tlev = 2`: current (`isr` and `jtun` included) and capacitance |
| `level3` | Drawn geometry and overlap capacitance |
| `tran_rectifier`, `_ringdown`, `_clamp` | Transient, trapezoidal and Gear-2 |
| `pdk_sky130`, `pdk_gf180mcu`, `pdk_sg13g2` | One pinned card of each PDK |

The static decks compare each source's operating-point current, and its AC
current at each frequency, which holds `G + j omega C`. The committed
tolerances are in the module comment of
[`diode_oracle.rs`](../capsaicin/tests/diode_oracle.rs): relative `1e-6`
with an absolute floor of `1e-18` A for static samples (a floor at the
round-off of the series resistance for lanes with `rs`), and per-deck
transient tolerances. `tran_switching` has a 4 mV floor: its differences sit
on the switching edges and fall with the time step, to under 0.6 mV at
`tmax = 2.5 ps`.

```sh
cargo test -p capsaicin --test diode_oracle --test diode
# Compare the committed files with a live oracle:
CAPSAICIN_NGSPICE=tools/oracle/ngspice \
  cargo test -p capsaicin --test diode_oracle -- --ignored
# The pinned PDK cards (skipped when the variables are unset):
cargo run -p capsaicin-corpus -- fetch
eval "$(cargo run -q -p capsaicin-corpus -- env)"
CAPSAICIN_DIODE_REQUIRE_PDK=1 cargo test -p capsaicin --test diode_oracle
# Regenerate the oracle's files:
capsaicin/tests/diode_decks/update_expected.sh
```
