# The DC operating point: Newton iteration with device limiting, gmin and source stepping

The DC driver runs linear decks with the in-house sparse LU. The same
Newton iteration solves circuits with nonlinear instances supplied by
device blocks. The tests for those blocks use small models that can be
checked by hand. Production BSIM4 blocks are part of epic #16.

## Linear DC decks

`capsaicin::dc::run(&deck)` returns one `DcResult` per `.op` or `.dc` in
statement order. For example, this deck produces `v(out)` at 0 V, 0.5 V
and 1 V as the input moves from 0 V to 2 V.

```spice
Divider
V1 in 0 5
R1 in out 1k
R2 out 0 1k
.dc V1 0 2 1
.save v(out)
.end
```

An operating point has one row. For a sweep, `sweeps` holds the grid of
each independent voltage or current source. The first source steps fastest.
The `vectors` array starts with `v(v-sweep)` or `i(i-sweep)` for the inner
source, repeated at each outer point. That name is reserved within the
sweep: a node called `v-sweep` is not saved as a second column, and naming
only it gives `DcError::NoData`, as in ngspice-47. `signal("v(out)")` looks
up one column. Without [a save card](netlist-subset.md#saved-vectors), or with
`.save all`, the result includes every non-ground node voltage and every
branch current (V, L, E and H). Positive current flows from the positive
terminal through the element to the negative terminal. Cards combine as a
set. A node named `probe#branch` has the raw vector name `i(probe)`.
If a node and a branch share a raw name, an explicit save selects the
node voltage. Unknown names drop
out. Selecting no existing unknown gives `DcError::NoData`; this
includes a default or `.save all` selection whose last circuit vector
is removed by the reserved scale name. A current sweep of a source
connected from ground to ground has no circuit unknowns and can return
the scale alone. A subcircuit device is named, for example,
`v.x1.vbias` in the sweep and branch results. Two devices that expand
to the same SPICE name are refused before assembly.

The grid starts at the written start and adds the signed step repeatedly.
Bare numeric bounds and steps use the same
[card-value conversion](netlist-subset.md#lexical-rules) as bare source biases,
with decimal places, exponent and suffix combined before scaling.
The endpoint admits an absolute rounding margin of `1000 * f64::EPSILON`.
The signed overshoot is compared directly with the margin. For example,
`.dc I1 0 1p 0.3p` includes 1.2 pA, and `.dc V1 512 513 0.2` ends at the
fifth point (about 512.8 V), matching ngspice-47. Zero, wrong-sign and
non-advancing steps, non-finite bounds, repeated or unknown sources and
more than 10 million points across both dimensions give
`DcError::InvalidSweep`. The oracle writes no rows for a wrong-sign step.

A written DC value, including zero, takes precedence over a waveform.
Otherwise the bias is the first level of PULSE or EXP, the first PWL
value, or the SIN offset plus amplitude times the sine of its phase.
A source with neither specification has zero bias. A waveform already
in progress at time zero requires an explicit DC value. Capacitor and
inductor `ic` values affect transient initialization only. The driver
refuses other R/L/C keywords, `.ic`, `.nodeset`, `.temp`, other analyses
and options beyond `reltol`, `vntol`, `abstol` and `itl1` by name.

Each analysis restores the deck biases and starts at zero. Within an
analysis, `OperatingPoint::iterate` keeps the last solution across points,
including inner restarts. The `SparseSolver` adapter analyses the pattern
once per deck and reuses the numeric factors when only the right-hand
side changes. For changed matrix entries it refactors and selects fresh
pivots if necessary. A failed pivot is mapped back to the circuit ordering.

`DcError::Singular` names a voltage or branch current. Round-off can
leave a tiny pivot in a singular matrix, as on a floating part of a
circuit. The driver checks the rank once per deck before solving. It uses
the exact values of the parsed coefficients and takes resistor reciprocals
in the arithmetic of the check. Full rank modulo a prime proves full
rank over the rationals. When the modular matrix loses rank, a second
elimination with arbitrary-precision rationals determines whether the
circuit is singular. The sparse numerical solver still handles the
floating-point conditioning of the solve.
The pinned oracle can return a solution after fallbacks for a floating part
or a node reached only through a capacitor. We deliberately reject both.
Two unequal ideal voltage sources in parallel fail in both simulators.

Regenerate the committed ASCII raw files with
`capsaicin/tests/dc_decks/update_expected.sh` using the pinned
`tools/oracle/ngspice` (ngspice-47). Run
`cargo test -p capsaicin --test dc_oracle` for the corpus divider and
the small decks beside the script. Each row must agree within
`1e-14 + 1e-10 * |reference|` V or A, in order and with equal point counts.
`capsaicin-diff` also compares the operating points and single sweeps.
The nested sweep uses the row check alone because its scale restarts.
Its bias resistor makes the outer value observable at every row.
Reversing the sign of `i(vin)` must fail the comparison.

## The iteration

The circuit is an assembled MNA system ([`mna.md`](mna.md)) whose nonlinear
instances each belong to one *block*. One iteration:

1. Gathers every block's terminal voltages from the solution vector, into
   the block's `[terminal][instance]` layout.
2. Limits them against the previous expansion point (below), which gives
   the new expansion point.
3. Calls each block once at its expansion point. The block returns the
   current into every terminal and the conductances `g_ij = dI_i / dV_j`.
4. Stamps the linear circuit and the linearised devices. A device draws
   `I_i + sum_j g_ij (v_j - v~_j)` at terminal `i`, where `v~` is the
   expansion point, so its stamp is `A[n_i][n_j] += g_ij` on every pair of
   its terminals and `b[n_i] += sum_j g_ij v~_j - I_i` on each.
5. Solves `J dx = b - J x` for the update, and adds it to the solution.

The iteration stops when the update meets the oracle's criterion
(ngspice-47 manual, section 1.4), with its defaults (section 11.1.2):

| Quantity | Converged when | Relative | Absolute |
|---|---|---|---|
| Node voltage | the update is within the tolerance | `reltol` = 1e-3 | `vntol` = 1e-6 V |
| Branch current | the same | `reltol` | `abstol` = 1e-12 A |
| Device current | the tangent's prediction at the candidate is within tolerance of the previous current, and the device's actual current there is within tolerance of that prediction | `reltol` | `abstol` |

The relative tolerance is taken of the larger of the two magnitudes. The
iteration also refuses to call an iterate converged when a limiter changed
a voltage in that iteration: the expansion point was then not the solution.
One solve takes at most `itl1` = 100 iterations. A solve allocates nothing
(`capsaicin/tests/newton_no_alloc.rs`).

## Device blocks

A block is every instance of one nonlinear device model, evaluated in one
call: the struct-of-arrays form the epic builds the model in. The loop
makes the block four promises, which is what lets any thread call any
block with any corner ([`sweeps.md`](sweeps.md), section 9.2):

- its instances' voltages arrive contiguous, in the `[terminal][instance]`
  layout, and its currents and conductances leave the same way;
- each linearisation evaluates the block once, after limiting. A final
  evaluation checks the currents at the candidate. If the check fails,
  that evaluation supplies the next linearisation;
- it never writes the matrix and keeps no state outside its arguments;
- it is given the circuit's `gmin`, the conductance it places across its
  own nonlinear branches.

The last promise is the oracle's model equation. The ngspice diode carries
`v_d * GMIN` in its current (manual, eq. 7.1), and a block that reproduces
the oracle's device puts gmin where that device does. This is also what
gmin stepping varies.

`Block::limiters` declares the limits on the block's voltages; each
instance carries its own limiter parameters, so one block holds a binned
family. A limiter rewrites its positive terminal, so it must be listed
before any limiter that reads that terminal; the other order could undo the
first limit, and registering such a block is refused with
`SetupError::LimiterOrder`. Junction limiters that share their positive
terminal, listed one after the other, are the exception: they are limited
together (below), which is what the bulk-drain and bulk-source junctions
of a four-terminal FET need.

## Device limiting

The solution vector is the Newton iterate. The *expansion point*, the
voltage a device is linearised at, need not be it. Limiting bounds the
expansion point; the iterate is never changed, so a converged operating
point is the solution of the circuit's equations exactly as without
limiting. Limiting a junction above a critical voltage is SPICE's (Nagel,
SPICE2, UCB/ERL M520, 1975). The forms below are derived here; both are
in `capsaicin::newton::limiting`.

### A junction

A junction of thermal voltage `v_t` and saturation current `I_s` has the
critical voltage

```text
v_crit = v_t ln(v_t / (sqrt(2) I_s))
```

(0.730 V for `I_s` = 1e-14 A at 27 °C, where the exponential carries
`v_t / sqrt(2)`). A proposed junction voltage `v_new` against the previous
expansion point `v_old` is expanded at as:

- `v_new`, when it is falling, when it is at or below `v_crit`, or when it
  rises by at most `2 v_t`;
- otherwise `v_ref + v_t ln(1 + (v_new - v_ref) / v_t)`, with
  `v_ref = max(v_old, 0)`.

A falling voltage is safe: the exponential carries less current there.
For a rising one the tangent at `v_ref` predicts the current
`I_s exp(v_ref / v_t) (1 + (v_new - v_ref) / v_t)` at `v_new`; the
logarithm is where the exponential itself carries that current. The device
is therefore expanded where its true current agrees with what the linearised
circuit asked for. From 0 V with a proposed 5 V the expansion point is
`v_t ln(201)`, 0.137 V at 27 °C, not 5 V; a 30 V proposal would overflow
the exponential, `exp(1160)`, and the logarithm turns it into 0.18 V.

**Several junctions on one terminal.** The bulk-drain and bulk-source
junctions of a four-terminal FET share the bulk, as the two junctions of
a BJT share the base. They cannot be limited in turn: the first would set
the shared terminal, and the second would move it past the first's limit.
Listed one after the other, they are limited together instead. Each asks
for the shared terminal at its own limit, `v_n + t` for the junction to
terminal `n`, and the lowest request is the expansion point. A junction
limiter only ever lowers its terminal, so the shared terminal then sits at
or below every request: a junction that asked for more then sits below
its own limit, by about the distance from its terminal to the one that
asked for less, where it carries less current still. Neither request
depends on the other, so the order of the two does not matter. A FET
lists its control voltages before its junctions: the drain-source limiter
rewrites the drain that a bulk-drain junction reads.

### A FET control voltage

The gate-source voltage is limited about the threshold voltage, the
drain-source voltage about zero. With the overdrive
`u = |v_old - v_ref|`, the voltage may move by `2 u + 2 V` when both
voltages are on the same side of the reference and by `u + 2 V` when the
step crosses it: a device that crosses its threshold changes fastest and
takes the smaller step, and one far into a region is not held back. Unlike
a junction, a FET voltage is limited in both directions.

## gmin stepping

The devices' gmin starts ten decades above its final value (`gminsteps` =
10: 1e-2 S down to 1e-12 S) and is divided by ten at each step, each solve
starting from the solution before. At a large gmin every device carries a
conductance that dwarfs its own, the circuit is nearly linear, and the
first solve converges from zero; the solution is then carried down to the
circuit as it is. A failed step is retried from the last converged solution
with the square root of the factor, until the factor is within 0.1 % of
one. The schedule scales the final conductance one decade at a time to
obtain its start. Gmin stepping reports an error if that start cannot be
represented as a finite, nonnegative conductance.

## Source stepping

Every independent source is scaled by a factor that starts at zero and
rises by `1 / srcsteps` (`srcsteps` = 10) a step up to one. At zero the
circuit has the trivial solution, and each step starts from the one
before. A failed step halves the raise and is retried from the last
converged solution, down to 1e-6 of the full scale.

## The order of attempts

`OperatingPoint::solve` tries the circuit as it is from the initial guess,
then gmin stepping, then source stepping, each from the initial guess, and
reports the path that converged and the linear solves attempted on that
path, including failed steps and retries. When none
does, it reports every solve that failed and why: the iteration limit, a
singular Jacobian (naming the unknown), or a current that is not finite
(naming the instance). This is the order the oracle documents (manual,
section 11.3.5). The two stepping aids are also callable on their own, and
`iterate` runs one solve at a given gmin and source scale, which is what
the transient analysis will call at every time point.

## How it is checked

**Hand-solved circuits** (`capsaicin/tests/newton_hand_solved.rs`). Every
operating point was worked out before the code ran:

| Circuit | Closed form | What it shows |
|---|---|---|
| A cubic resistor from 5 V through 1 kOhm | Cardano: the root of `v^3 + 20 v - 50 = 0` | the direct iteration, 4 iterations at the default tolerance |
| A diode from 5 V through 1 kOhm | bisection on its one equation | junction limiting; unlimited, the direct iteration walks down from 5 V by less than one thermal voltage a step and runs out of iterations |
| The same diode from 30 V through 10 Ohm | bisection | unlimited, the direct iteration overflows (`NonFinite`, naming the instance); source stepping also rescues it |
| Three diode branches of one block; two diodes in series | bisection on each equation | a block of several lanes with a parameter per instance; a node two instances share |
| A square-law FET at 3 V and at 4.5 V gate | the quadratic formula | saturation and the linear region; the limiter bounds every step |
| A square-law FET with its bulk junctions, the bulk fed through 1 kOhm | the channel's 2 mA; the bulk junction's bisection, lifted 1.4e-11 V by the reverse drain junction's 2.3 pA over the source junction's 167 mS | junctions on one terminal are limited together: from zero the drain asks for the bulk at 2.13 V and the source at 0.136 V, and the lower request wins, the same in either listing order; unlimited, the direct iteration runs out of iterations |
| Two such FETs in one block, junctions of 1e-14 A and of 1e-13 A | the same, per instance | a limit per junction per instance |
| A resistor of `i = v^3 - 2 v` with 2 A into it | Cardano: the root of `v^3 - 2 v + 2 = 0` | a Newton cycle of period two that gmin stepping cannot break and source stepping can |
| A latch of two behavioural inverters | by symmetry, both nodes at 0.9 V | gmin stepping and source stepping each find the metastable point the direct iteration cycles around |
| The same latch from a guess near a stable state | that node at the supply, the other at the ground | `with_initial_guess` selects the state |
| A diode fed through a resistor and an inductor, a capacitor across it, and a controlled source beside it | each linear element's DC stamp by hand | every linear element beside a block; a circuit with no block converges in two iterations |

**The oracle** (`capsaicin/tests/newton_oracle.rs`, decks under
`capsaicin/tests/newton_decks/`). Nine decks of the oracle's own devices,
junction diodes and behavioural sources, among them a square-law FET
whose channel is a behavioural source and whose bulk junctions are
diodes, are run through the pinned oracle by `update_expected.sh`, which
commits what it printed with 15 digits. Each circuit runs with the
default solver tolerances and again with tighter tolerances approaching
round-off. Both runs compare all
24 observables with the committed values, allowing at most a tenth of the
oracle's tolerance. In `cubic_flat_tangent` the initial tangent predicts
zero current at 0.5 µV. That voltage step is below `vntol`, but the device
draws 1 µA there. Checking the device current makes the solver continue
until the source supplies that current.

Run this from the repository root to regenerate and compare every fixture
byte for byte with the pinned oracle.

```sh
CAPSAICIN_NGSPICE=tools/oracle/ngspice cargo test -p capsaicin --test newton_oracle -- --ignored
```

**The cycle and the latch.** With its default aids, the pinned oracle
reports `DC solution failed` for the cubic cycle. Source stepping here
finds the root of its cubic. For the symmetric latch, both solvers find
0.9 V at each output. The pull-up current flows from supply to output
when the output voltage is below the supply.

```spice
* a Newton cycle: the oracle fails; source stepping here finds -1.769 V
i1 a 0 2
b1 a 0 i = V(a)^3 - 2*V(a)
.op
```

```spice
* a symmetric latch with a 0.9 V metastable point
vdd vdd 0 1.8
b1 vdd q i = 1e-3*(V(vdd)-V(q))*0.5*(1-tanh((V(qb)-0.9)/0.1))
b2 q 0 i = 1e-3*V(q)*0.5*(1+tanh((V(qb)-0.9)/0.1))
b3 vdd qb i = 1e-3*(V(vdd)-V(qb))*0.5*(1-tanh((V(q)-0.9)/0.1))
b4 qb 0 i = 1e-3*V(qb)*0.5*(1+tanh((V(q)-0.9)/0.1))
.op
```

## What is not covered, and where this differs from the oracle

- **No production device.** The blocks in the tests are small models
  written to be checked by hand. A BSIM4 block implements `Block` with the
  currents and conductances of #120 and the charges of #121, and lists FET
  limiters on `v_gs` and `v_ds` and then junction limiters on its bulk
  junctions, which are limited together; its first circuits are #124.
- **The oracle's own paths are not reproduced.** ngspice-47 steps a
  dynamic gmin and ramps its sources by its own schedule (manual, section
  11.3.5). A path shows in the operating point only through the convergence
  error above, so what is held to the oracle is the result.
- **gmin is the devices'.** No conductance is added from a node to the
  ground. A node that a device leaves without any conductance, a gate with
  no gate current, relies on the rest of the circuit for a DC path; a
  circuit that gives it none has a singular Jacobian, which is reported.
- **A branch current that is a small difference of large ones** carries
  their round-off. A tolerance below about `1e-15` A on such a current
  cannot be met, which is one reason the oracle's `abstol` is `1e-12` A.
- **Initial guesses.** The block API starts each path from zero or the
  solution supplied to `with_initial_guess`. The linear deck driver
  carries the solution between sweep points as described above.
- **Dense solve.** `OperatingPoint::new` retains `DenseLu` for small
  systems and tests. `OperatingPoint::with_solver` accepts either solver.
