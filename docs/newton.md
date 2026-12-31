# The DC operating point: Newton iteration with device limiting, gmin and source stepping

**Status: solves.** `capsaicin::newton` finds the DC operating point of a
circuit whose nonlinear instances are device blocks, and its results are
held to the oracle. The diode, bipolar and
[BSIM4](#the-bsim4-block) models implement blocks. The linear systems are solved by the crate's dense LU
until the sparse solver lands (#15); `LinearSolver` is what the iteration
needs, so that solver plugs in through an adapter. Everything below was
written and measured on 2026-12-16 against the pinned oracle, ngspice-47.
The [transient analysis](transient.md#circuits-with-device-blocks) runs
the same iteration at every time point over the same placement (#541),
and takes its initial point from this page's `OperatingPoint` with the
independent sources evaluated at time zero.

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
| Device current | the tangent's prediction at the candidate is within tolerance of the previous current, and the device's actual current there is within tolerance of that prediction | `reltol` | `abstol`, plus the current's rounding (below) |

The relative tolerance is taken of the larger of the two magnitudes. The
iteration also refuses to call an iterate converged when a limiter changed
a voltage in that iteration: the expansion point was then not the solution.

The current of row `i` is a function of voltages held in `f64`, so it
cannot be resolved below what their rounding moves it by. Both halves of
the device-current test add `|sum_j g_ij dv_j|` to `abstol`, summed with
signs over the voltages whose update `dv_j` is at most `4 eps |v_j|`, `eps`
the machine epsilon: one unit each for the voltage, its difference from
the accepted point, the product and the update. A voltage that moved
further, or not at all, adds nothing, and opposite conductances on
voltages that move together cancel. The allowance is negligible until a
conductance is very large. A node with a time constant `tau` under a
step `h` has the companion conductance of order `tau/h`: 1e9 S for
0.1 s and 0.2 ns, where one rounding of 0.07 V moves the current by about
1e-8 A, above `abstol` = 1e-12 A. A shorter step raises the conductance,
so without the allowance the controller cuts the step without ever
passing ([#589](https://github.com/2AMLogic/capsaicin/issues/589)).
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
- it is given the conductance it places across its own nonlinear branches.
  Blocks that opt into `gmin_only_while_stepping` receive zero at or below
  the circuit's `gmin` and the requested conductance above it.

The ngspice diode carries `v_d * GMIN` in its current (manual, eq. 7.1).
Compiled Verilog-A branches have no such circuit shunt. Generated blocks
opt into `gmin_only_while_stepping` to match that behavior in the solved
circuit while still accepting a raised gmin during stepping.

`Block::limiters` declares the limits on the block's voltages; each
instance carries its own limiter parameters, so one block holds a binned
family. A limiter rewrites its positive terminal, so it must be listed
before any limiter that reads that terminal; the other order could undo the
first limit, and registering such a block is refused with
`SetupError::LimiterOrder`. Junction limiters that share their positive
terminal, listed one after the other, are the exception: they are limited
together (below), which is what the bulk-drain and bulk-source junctions
of a four-terminal FET need.

## The BSIM4 block

`capsaicin::bsim4::MosfetBlock` puts the
[batched evaluator](bsim4.md#the-block-evaluator) in this iteration
(#123). Its terminals are the drain, gate, source and bulk ports and the
two nodes between the drain and source resistances and the channel. A lane
with no resistance at a side shorts that node to its port, and
`MosfetBlock::connections` names the nodes. The substrate network of
`rbodymod` stays inside the evaluator. One evaluation writes straight into
the loop's buffers and allocates nothing
(`capsaicin/tests/newton_no_alloc.rs`).

The currents are the channel, impact-ionisation, gate-induced leakage and
junction currents, which sum to zero over the terminals, and the gate
carries none. The raised gmin of a stepping solve is placed across the two
bulk junctions. The conductances are those at the intrinsic bias. With a
substrate network they approximate the derivatives at the ports: that
affects the path of the iteration, and the convergence test still evaluates
the actual currents.

The limiters are the FET limiter on `v_gs`, about the threshold at zero
bias, and on `v_ds`, then junction limiters on the two bulk junctions.
`Limiter::PolarJunction` is the junction limiter with a sign per instance:
both junctions rewrite the bulk on either polarity and are limited
together, and on a p-channel card the *highest* request wins. One block
holds both polarities.

**Charges.** `evaluate_charge` writes the intrinsic charges of chapter 7,
the overlap and fringing charges and the two junction depletion charges of
[`bsim4.md`](bsim4.md#circuits-against-the-oracle), with their derivatives,
at the intrinsic bias. A lane with `capmod` other than 2 or a gate
resistance network reports NaN charges, so an AC or transient analysis of a
circuit that holds it fails.

**Against the oracle** (`capsaicin/tests/newton_bsim4_oracle.rs`, decks and
expected files under `capsaicin/tests/newton_bsim4_decks/`). The test reads
each circuit from its deck. The cards are written in the decks, `version =
4.5`; the device quantities on the PDK cards are held apart, by
[`bsim4.md`](bsim4.md#the-block-evaluator). The tolerance and the
tenth-of-tolerance margin are those of the [decks below](#how-it-is-checked),
at the default solver tolerances and at tighter ones.

| Deck | What it shows | Path from zero, default tolerances |
|---|---|---|
| `amplifiers` | resistive loads, a diode-connected FET, a source follower, both polarities | direct |
| `inverter_chain` | three CMOS inverters in their gain region | direct |
| `stacks_and_pass` | a NAND stack; pass FETs with the drain below the source | direct |
| `series_resistance` | internal nodes from `rsh` squares, one side or both, and from `rdsmod = 1` | direct |
| `junctions` | forward-biased bulk junctions of both polarities | gmin stepping |
| `substrate_and_leakage` | impact ionisation into a resistive bulk, gate-induced drain leakage, `rbodymod = 1` | direct |

On `junctions` the direct iteration runs into a cycle of period two. When
the drain junction of the n-channel FET turns from reverse to forward bias,
its limit restarts from zero and, as the lowest request, pulls the bulk
back below where the source junction's limit had brought it. Gmin stepping
reaches the oracle's point.

```sh
cargo test -p capsaicin --test newton_bsim4_oracle
CAPSAICIN_NGSPICE=tools/oracle/ngspice cargo test -p capsaicin --test newton_bsim4_oracle -- --ignored
```

## Device limiting

The solution vector is the Newton iterate. The *expansion point*, the
voltage a device is linearised at, need not be it. Limiting bounds the
expansion point; the iterate is never changed, so a converged operating
point is the solution of the circuit's equations exactly as without
limiting. Limiting a junction above a critical voltage is SPICE's (Nagel,
SPICE2, UCB/ERL M520, 1975). The forms below are derived here; both are
in `capsaicin::newton::limiting`.

### A junction that breaks down

`Limiter::Breakdown` is the junction limiter below in forward bias. Within
ten breakdown thermal voltages of `-BV` and beyond it, it applies the same
limit to the reversed voltage `-(v + BV)`, measured from the breakdown
voltage ([`diode.md`](diode.md)).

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
`iterate` runs one solve at a given gmin and source scale.

**The transient iteration.** The transient analysis
([`transient.md`](transient.md#circuits-with-device-blocks),
`src/transient/blocks.rs`) places the same blocks over the circuit:
`Placed` is the placement of both paths, with the connection checks of
`OperatingPoint::block`, and the limiters and the current check above are
the same functions. What differs is what the system holds, the companion
models of the step and, for a block with a charge, the companion of its
charge history, and the limits: ten rounds at a trial point, the oracle's
`itl4`, no stepping aids, and a point the iteration does not solve is a
step the controller rejects and retries shorter, from the histories of
the last accepted point. A block the iteration can never solve at a
point ends the run with `NonConvergence`, as fifteen failed attempts here
do.

The solution is the operating point of the circuit as it is only when an
iteration converged at the options' gmin with unscaled sources, which
`is_converged` reports: before a solve, after a failed one, and after a
step of either path it is not. The AC analysis evaluates the blocks once
more at such a solution for the small-signal model it stamps, and refuses
any other ([`architecture.md`](architecture.md#ac-analysis)).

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

**In a transient** (`capsaicin/tests/transient_nonlinear.rs`). The initial
point of a circuit with blocks is this page's `OperatingPoint` over the
same blocks, to 1e-12; a block in no block or one that does not fit is
refused with this page's `SetupError`; and a block the iteration can
never solve past a point is the typed `NonConvergence` after fifteen
rejected trials. The step and its histories are
[`transient.md`](transient.md#circuits-with-device-blocks).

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

- **No BSIM4 charges.** The [BSIM4 block](#the-bsim4-block) solves DC
  operating points only; the first PDK circuits are #124.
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
- **No initial condition from the deck.** Every path starts from zero or
  from the solution `with_initial_guess` supplies; `.nodeset` and `.ic`
  belong to the parser and the expander.
- **Dense solve.** `DenseLu` is `O(n^3)` per iteration and refuses a
  column only when its pivot is exactly zero; the sparse solver (#15)
  brings the pivot thresholds and the batched entry points.
