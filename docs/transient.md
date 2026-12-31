# Transient analysis

`capsaicin::transient` integrates one [MNA assembly](mna.md).
`TransientAnalysis::new` takes a linear assembly, a `Tran` card,
independent source waveforms and initial conditions, and
[`with_blocks`](#circuits-with-device-blocks) a circuit whose nonlinear
instances are device blocks. `step` lends the initial point and then one
point per accepted step. `run` collects the remaining points as
`TranResult`, including the accepted and rejected counts for the run.
A caller can name an impending time with `cut_at`. It survives intervening
steps and retries and leaves the integration order unchanged unless the
time is also a source corner.

A circuit without blocks solves its linear system once per step; the
sections up to "The device path" describe that path, which is unchanged
from the linear analysis of #435. The same companion equations give the
device path of a block that carries a charge
([below](#the-device-path)): `ChargeHistory` turns the block's charge at
the points of a prescribed voltage waveform into its terminal current,
from the history of the accepted points. The circuit with blocks runs
the same controller with each trial point solved by the Newton iteration
of [`newton.md`](newton.md) over the placed blocks
([below](#circuits-with-device-blocks)).

The method, history, step proposal and pending cut belong to one run
([sweeps, §6](sweeps.md#6-diverging-time-steps)). The sparse solver
analyses the pattern once. The matrix, right-hand side, factor workspace,
predictor, trial solution and histories are reused. The streaming step
allocates nothing after the first step. A failed refactorization or an
unacceptable pivot chooses the pivots again in the same storage. The
in-house solver reserves room for a different fill at its first
factorization: the symbolic row-merge bound of George and Ng, which no
pivot sequence exceeds, so no change of pivots allocates. Its pages stay
untouched until fill reaches them. A block whose bound is past $2^{28}$
entries, or cannot be reserved, gets four times its first fill and
allocates if a new one outgrows that.
Another `SparseLu` may allocate here.
Collecting output in `run` grows the output vectors separately.

## Initial state

Without `uic`, solve the linear operating point with capacitors open,
inductors shorted and each source at its time-zero waveform value or,
in the absence of a waveform, its DC value. For `.ic`, clamp each
constrained node to its value through $10^{-7}$ ohm in the initial solve
only, then solve again with the clamps at the voltages reached. This also
works when a charged capacitor has no DC path to ground. Release the
clamps before the first time step.

The circuit's equations, controlled sources included, decide what a clamp
can move. A node that sources fix keeps its voltage, so a contradicting
`.ic` value is ignored, as ngspice 47 does for a source to ground.
Constraints that a branch ties to one another share the forcing as equal
very large conductances would, so their order does not matter.

With `uic`, skip the solve. Initialize the unknowns to zero, then apply
`.ic` node voltages and `ic=` inductor currents. A capacitor starts with
the difference of its two node voltages unless its own `ic=` specifies
a voltage. That voltage initializes the capacitor history directly.
The initial vector can therefore be inconsistent with the sources or
the capacitor voltages. The first positive-time solution enforces the
circuit equations. The pinned oracle starts its `uic` plot at positive
time, so the differential comparison begins there.

## Companion equations

The circuit formulation follows Nagel, *SPICE2*, UCB/ERL M520 (1975),
and the [stamp table](mna.md). The charge equations and variable-step
coefficients follow [the integration spec, §2](specs/xyce-transient.md).
For backward differentiation see also Gear, *Numerical Initial Value
Problems in Ordinary Differential Equations* (1971). These references
are recorded in the [sources register](sources.md).

Let $h$ be the trial step, $h_1,h_2$ the last two accepted steps, newest
first, and $r=h/h_1$. Write $q$ for charge or flux and $d$ for its time
derivative. Every method uses

$$d_{n+1}=a_0 q_{n+1}+a_1 q_n+a_2 q_{n-1}-\kappa d_n.$$

| Method | $h a_0$ | $h a_1$ | $h a_2$ | $\kappa$ |
|---|---:|---:|---:|---:|
| Backward Euler | 1 | −1 | 0 | 0 |
| Trapezoidal | 2 | −2 | 0 | 1 |
| Gear-2 (BDF2) | $(1+2r)/(1+r)$ | $-(1+r)$ | $r^2/(1+r)$ | 0 |

Euler uses the last difference. The trapezoidal rule equates that
difference to the average of the two endpoint derivatives. Differentiating
the quadratic through the new point and its two predecessors at the new
time gives the Gear row. At equal steps it reduces to $(3/2,-2,1/2)$.

- For a capacitor, $q=Cv$ and $d=i$. Stamp $a_0 C$ in parallel with
  $a_1 C v_n+a_2 C v_{n-1}-\kappa i_n$ flowing from positive to negative.
- For an inductor, $q=Li$ and $d=v$. Stamp $-a_0 L$ on the branch
  diagonal and $a_1 L i_n+a_2 L i_{n-1}-\kappa v_n$ on the right.
- For a pair, add $M i_{\rm other}$ to each flux, $M=k\sqrt{L_1L_2}$.
  This adds $-a_0 M$ in both cross positions and the corresponding
  $a_1,a_2$ terms in both histories. The voltage term already accounts
  for the full flux derivative once per branch.

When the circuit has capacitors, the step solve uses node voltage
increments from the last accepted voltages. Move the static matrix terms
for those voltages to the right-hand side, then stamp the capacitor
companions in increment form. Since $a_0+a_1+a_2=0$, the capacitor current is

$$i_{n+1}=a_0 C (v_{n+1}-v_n)-a_2 C (v_n-v_{n-1})-\kappa i_n.$$

Keep the solved voltage changes for the capacitor currents and Gear-2
history before adding back the old node voltages. The first step under `uic` solves for
absolute voltages, since initial node voltages and capacitor voltages can
be inconsistent. The increment form avoids subtracting large terms proportional to
the absolute capacitor voltage. It also lets the solver use the ordinary
error weight for each branch current when capacitor currents cancel.

## The device path

`capsaicin::transient::ChargeHistory` gives the terminal current of one
block that carries a charge over a prescribed voltage waveform, without a
circuit around it: the device end of a nonlinear transient analysis, whose
circuit end is [below](#circuits-with-device-blocks). The block is a
[`Block`](https://docs.rs/capsaicin/latest/capsaicin/newton/trait.Block.html)
whose `evaluate_charge` writes the charge into each terminal and the
capacitances `dQ_i/dV_j`, beside the resistive current and conductance of
`evaluate`, as the blocks of
[`verilog-a.md`](verilog-a.md#the-charge) generated from `ddt` do.

The method, the history and the step proposal belong to one run in the
linear analysis; here the method and the history belong to one
`ChargeHistory`, one per block and run, and the caller proposes every step:
a prescribed waveform is a sequence of `(time, voltage)` pairs.

- **The rule.** A `Rule` is backward Euler, the trapezoidal rule or Gear-2,
  the rows of "Companion equations" above, whose coefficients this path
  shares with the linear analysis. For the charge `q` of a terminal and its
  derivative `d = dq/dt`, a step `h` after the accepted step `h1` gives
  `d = a0 q + a1 q_n + a2 q_(n-1) - kappa d_n` from the charge `q` at the
  trial point and the history; the terminal's current is its resistive
  current plus `d`, and its conductance `dI/dV` its resistive conductance
  plus `a0 dQ/dV`. The sum is evaluated on charge differences,
  `a0 (q - q_n) - a2 (q_n - q_(n-1)) - kappa d_n`, so a constant charge
  gives exactly zero. Backward Euler reads only the last charge,
  trapezoidal also reads the last derivative, and Gear-2 reads the last
  two charges. A non-finite value outside that history has no effect.
- **The initial history.** The first point the history is given, at time
  zero or wherever the run starts, is an operating point: `ddt` is zero
  there whatever the charge is (LRM 4.5.3), so the path writes no `d` and
  adds no `a0 dQ/dV`; accepting it stores the charge at the initial
  voltage with a zero derivative.
- **The order.** As in the linear analysis, two backward Euler steps are
  taken before order two: from the initial point, and again after
  `restart`, which the caller invokes at a breakpoint, where the
  derivative of the charge jumps. Backward Euler stays at order one.
- **What advances the history.** Only an accepted trial.
  `ChargeHistory::linearize(&self, block, time, v, gmin, &mut trial)` reads
  the history through a shared reference and writes a `Trial`: the
  linearised device (the resistive part with the companion added), the
  charge and `d` of every terminal. `Trial::linearized` and `Trial::charges`
  return shared references so the outputs stay together for acceptance.
  However many trials a time point
  takes, the iterations of a Newton loop or a rejected step of another
  length, they see the same history; `accept(&trial)` makes the trial the
  last accepted point and moves the one before it to the older slot. A
  trial must be at a finite time past the accepted one, and a block, a
  trial or a voltage vector of another shape is refused. `accept` requires
  a trial produced by a successful linearization from the current
  accepted snapshot. A cloned history shares the snapshot until it
  accepts a point or restarts. A failed linearization invalidates the
  scratch trial.
- **Non-finite values.** A charge that is not finite makes `d` and the
  current of its lane not finite, as a capacitance that is not finite
  makes the conductance; `Trial::is_finite` reports the lane, and the
  lanes beside it are not touched.

The path allocates nothing per point: the caller lends one `Trial`, and
the history holds the last two accepted points of every lane. Every lane
is integrated alone, so instances of different capacitances and voltage
histories in one block equal the same instances evaluated alone, to the
bit. `capsaicin-verilog-a-devices/tests/transient.rs` holds the generated
capacitor to these rules, with the orders of the three rules on polynomial
charges, and `tests/transient_oracle.rs` compares its current under a
piecewise-linear drive with the pinned oracle
([`verilog-a.md`](verilog-a.md#against-the-oracle)).

## Error estimate and step control

Use the Lagrange predictor of [the integration spec, §3](specs/xyce-transient.md)
for both methods. Extrapolate the last $p+1$ accepted solutions with a
polynomial of degree $p$, the current order. Its value $P$ at the trial
time is the sum of each old value $x_j$ times
$\prod_{k\ne j}(t_{n+1}-t_k)/(t_j-t_k)$ over those points.

We derive the scale of the correction here. With exact history, the
leading predictor error is $-B h^{p+1} x^{(p+1)}$, by the interpolation
remainder. The leading local error in the integrated solution is
$+A h^{p+1} x^{(p+1)}$. The constants are

| Method | $A$ | $B$ |
|---|---:|---:|
| Backward Euler | $1/2$ | $(h+h_1)/(2h)$ |
| Trapezoidal | $1/12$ | $(h+h_1)(h+h_1+h_2)/(6h^2)$ |
| Gear-2 | $(1+r)^2/(6r(1+2r))$ | same as trapezoidal |

For $B$, multiply the distances to the predictor points and divide by
$(p+1)!\,h^{p+1}$. For $A$, the endpoint rectangle and trapezoid
quadrature errors give $h^2 x''/2$ and $h^3 x'''/12$. The derivative of
the Gear interpolation remainder at the new endpoint is
$h(h+h_1)x'''/6$. Dividing by $a_0$ gives the third row. Thus the
corrector error is estimated by $A/(A+B)$ times the correction. At equal
steps these factors are $1/3$, $1/13$ and $2/11$. They differ from the
controller constants in the spec.

Use the per-unknown weighted RMS norm of §4.2 of the spec, with separate
absolute floors for voltages and currents. For $N$ unknowns,

$$ E = \frac{A}{A+B}\sqrt{\frac1N\sum_i
  \left(\frac{x_{n+1,i}-P_i}{a_i^{\rm abs}+\mathrm{reltol}\,|x_{n,i}|}\right)^2} . $$

The defaults are `reltol = 1e-3`, `vntol = 1e-6` V and `abstol = 1e-12` A,
the ngspice manual's circuit tolerances. The largest scaled correction
identifies the worst unknown. This is a local estimate. Phase and
growth-rate errors can accumulate over many steps.

A source corner can step a voltage-source branch current. The point
solved at the corner holds the value before that step. Use the analytical
one-sided slopes of every independent voltage and current source. The
left slope is zero at initialization and after a solved value jump,
where the circuit has no capacitive current from the preceding slope.
Solve the short-step jump system with the source slope changes times its
step length and with zero stored state. This gives the change in the
capacitor currents and in the independent and controlled voltage-source
currents that balance them. At a finite step length the response also
holds currents in proportion to that length, such as the current of a
resistor across a source. Solve the same drive a second time on the
system of half the length, and subtract the first response from the
second: the proportional part cancels. In the predictor's history, add
this change to the current solved at the corner. The published point retains its
solved value, and the error norm checks every unknown on subsequent
predicted steps, including voltage-source currents.

With trapezoidal integration, the current of a capacitor directly across a
source can alternate from step to step. The error estimate then cuts the
step until a rejection falls back to order one, which damps it. Such a run
takes more steps than the waveform needs.

1. Start at zero and restart at each source corner. Take two backward
   Euler steps before using order two. The first step has no predictor:
   solve it again as two half steps and take $E$ from twice the
   difference of the two results, over the capacitor voltages, inductor
   currents, block terminal charges and additional device states (BJT
   excess phase), weighted by the larger of each
   state’s old and new magnitudes. The whole step is the one kept. Other unknowns are left out
   because a jump forced by an inconsistent initial state does not shrink
   with the step. A step too short to halve is accepted unchecked. The
   second step has a linear predictor. When a source jumps just after a
   corner, the second step has no predictor either and is checked like
   the first, so that no prediction spans the jump.
2. Use `tmax` if given, otherwise $\min(tstep,(tstop-tstart)/50)$,
   following the ngspice manual's `.tran` rule. Return every accepted
   point from zero. `tstart` only affects this ceiling. The first trial
   uses 1% of the smaller of `tstep` and the distance to the first stop,
   capped at the ceiling. After a corner, use the smaller of 10% of the
   uncut proposal and 1% of the next gap, but not below $10^{-9}$ of the
   ceiling or one representable time increment. The next corner still
   cuts the step, so adjacent corners are both reached.
3. Since local error scales as $h^{p+1}$, propose the step ratio
   $0.9 E^{-1/(p+1)}$. The 0.9 leaves a margin for a changing derivative.
   For $E\le1$, accept, rotate the history and limit growth to `max_growth`
   (default 2, range 1 to 2). Zero or unavailable error allows that maximum.
4. For larger or non-finite error, discard the trial, clamp the ratio
   to $[0.25,0.9]$ (0.25 for non-finite error), and retry with backward
   Euler from the same committed state. Try the floor of $10\epsilon t_n$
   before reporting `StepTooSmall`. Fifteen consecutive rejections give
   `TooManyRejections`. Both errors identify the time and worst unknown.

The bounds and restart fractions are policy choices here, informed by
the [integration spec, §§5–7](specs/xyce-transient.md). Each attempt
takes the earliest of its proposed endpoint, the next source corner, a
caller cut and `tstop`. On a cut the endpoint is assigned the stop time
directly and the method uses the resulting interval. A proposal that ends
within four machine epsilons of the stop lands on it: left just short of a
corner, the time would pass the corner by as a rounding and the next step
would cross it.

A source can jump exactly at the time a step lands on, as a `PULSE` does
at a period boundary that cuts it short. That step integrates the source
values from before the jump. The point after the jump is then the limit of
a step of no length, without advancing time: each capacitor is a voltage
source of its voltage and each inductor a current source of its current.
Loops of capacitors and voltage sources divide charge, and cutsets of
inductors and current sources divide flux. The point is published only
once this solve succeeds, and the history restarts.
A `PULSE` time within four machine
epsilons (relative) of a period boundary is that boundary.

## Circuits with device blocks

`TransientAnalysis::with_blocks` takes the circuit with its blocks, each
as the block and the indices of the instances it evaluates, and runs the
controller above on it. A circuit with a nonlinear instance and no block
is refused with `TranError::Nonlinear`; a block that does not fit its
instances, or an instance in no block, with the `SetupError` of the
operating point ([`newton.md`](newton.md)), as `TranError::OperatingPoint`.

**Startup.** Without `uic`, the initial point is the nonlinear operating
point with each source at its waveform value at time zero, or its DC
value when it has no waveform. The Newton solver uses those values on
every path, scaling them during source stepping. It uses the dense
`LinearSolver` described in [`newton.md`](newton.md).

In a circuit with generated blocks, removing the branch shunts can leave
the DC Jacobian singular. Transient startup can then solve with backward
Euler companions referenced to zero bias, which supplies the charge
balance of a floating capacitor node. It increases the companion interval
until the voltages and branch currents also satisfy the static equations
within the analysis tolerances. The fallback uses the time-zero source
values. Its companions determine the initial state without advancing time.
A Verilog-A time integral still obeys its operating-point equation during
this solve. Integration starts from that solution on the first time step.
The floating capacitive divider in `tests/gmin_oracle.rs` checks startup
and the ensuing waveform against ngspice.

The [divider and integral deck](../capsaicin-verilog-a-devices/tests/idt_decks/reset_floating_start.sp)
checks the midpoint and integral output from zero through 160 µs against
ngspice-47. Changing its input to `vin in 0 1` exposes a difference in the
time-zero sample. The model sets the integral to 0.5 V at this bias. With
the output load, this gives 0.4999995 V, the value capsaicin reports.
After transient operating-point recovery, ngspice reports 0.25999974 V at
zero and 0.5000155 V at 16 ns. That second sample follows from the
model's 0.5 V initial value and its 1000 V/s integrand. Both outputs agree
within 1 µV at every positive time recorded by ngspice through 160 µs.

Each block's charge history starts at the resulting voltages with zero
charge derivative. Generated block branches carry zero circuit `gmin`
at the initial point and throughout integration. With `uic`,
the unknowns are the `.ic` node voltages and the `ic=` inductor currents
over zero, each block's charge is the charge of those voltages, and the
first point is solved as a linear `uic` start is. A block whose current or
charge is not a number at the initial solution fails the construction with
`TranError::NonConvergence` at time zero, naming the instance. `.ic` nodes on a
circuit with blocks need `uic`: forcing a node of a nonlinear circuit is
an operating point with clamps, which this path does not take.

**The solve of a trial point.** The linear part is stamped with the
companion models of the step as above, and the circuit is solved for the
Newton update `J dx = b - J x` from absolute voltages: the iterate starts
at the predictor, or at the last accepted point where a step has none,
and the block's limiters and the current check of
[`newton.md`](newton.md), with its allowance for the rounding of a large
companion, decide when it has settled. A block row with a charge also
allows `64 eps a0 sum_j |dQ_i/dV_j| max(|V_j|, V_min)` for the rounding of its
charge terms, with the capacitances of terminals tied to one node summed
first; its resistive terms add nothing there. `V_min` is
`Block::charge_voltage_scale`: 1 V for a MOSFET, which holds charge at zero
terminal voltage, and zero for other blocks. For those other blocks the sum
is also at most `|Q_i|`, the charge evaluated: distinct nodes at one
potential can give a charge of exactly zero, which has no rounding to
allow. A constant offset has no capacitance and so changes nothing. The
allowance of such a block is also at most `a0 |Q_i - Q_i,accepted|`: the
rounding shows in that difference, so a stored charge that has not moved
allows nothing however short the step. A MOSFET forms its charges from
internal voltages and keeps the first bound.
The residual `b - J x`
is formed with each capacitor, inductor, coupling and block term as a
difference from the iterate, so a large companion of a very short step
does not round a static current away. The accepted capacitor current is
the same difference-form current used in the residual, including on the
last pass of a jump. This keeps the small current of a slow ramp on a
large DC bias in the trapezoidal history. A block that carries
a charge is linearised through its `ChargeHistory`, which adds the
companion of the step to its resistive current and `a0 dQ/dV` to its
conductance; the history is read, never written, by a trial. The system
has the circuit's own pattern, factored by the sparse solver the linear
path uses, in the same storage. The iteration stops after ten rounds, the
oracle's `itl4`, and a point that is not solved by then, whose Jacobian
is singular or whose device is not a number, is a trial the controller
rejects. Fifteen such trials in a row, or one at the floor of the time,
end the run with `TranError::NonConvergence`, naming the time and the
instance or the unknown in assembly order. A failure in either half of
the first-step check follows the same rejection path as a whole-step
failure. The block's limiter makes a forward junction solvable where the
oracle's does, and a block without one, as an ideal Shockley diode far
into conduction is, needs the step cut until the iteration's walk down
by a thermal voltage a round reaches the solution in ten.

**Accepted history.** Each Newton trial reads the history of its starting
point. The first-step check saves the whole endpoint trial before solving
either half. The second half reads a staged copy of the midpoint history.
If the check passes, the controller commits the whole endpoint's voltage,
charge and derivative together. The passes across a source jump also use
staged histories. A failed pass leaves the accepted solution and histories
available for a retry. The staging buffers are allocated once per run.

**Error control.** With a predictor, the controller weighs the correction
of every unknown, including each block node, and separately the first-order
error of the [excess-phase states](bjt.md#excess-phase). When that estimate
fails, some unknowns can get an additional allowance, in two cases. First,
the instances of a block with `Block::capacitance_may_jump` (true for a
MOSFET) whose capacitance moves by more than 1e-6 of itself over the step
may draw a current that steps: the source and block currents that respond to
one of them are allowed its response, and at a detected crossing the node
voltages that respond too. Other instances add nothing to it. Second, an
unknown that has alternated over the last three steps, as the trapezoidal
rule carries a step on, is allowed the response of every such instance. For
the response, a current for each terminal charge of each instance, summed
over the terminal voltages, is injected at the terminal's node: in the first
case `|change of dQ_i/dV_j over the step| |change of (V_j - V_i)| / h`, the
size of the step that a capacitance change puts in the current, and in the
second `|dQ_i/dV_j| (vntol + reltol |V_j - V_i|) / h`. Voltages are taken
relative to the fed terminal, so a common-mode movement adds nothing
beyond `vntol`. The step's Jacobian is factored once and solved for each
current on its own; the magnitudes of the responses are added, so neither
opposite terminal currents nor the opposite drives of two instances cancel
in an observer of their difference. A charge current that enters a device
leaves it again, so each current is also solved returning through another of
its terminals: an unknown that none of those move, as an ammeter in a return
that a gate source closes locally, is allowed nothing by that instance.
Series and controlled sources
therefore follow the current they carry or copy. A charge that stays linear,
and the charges of smooth blocks such as a diode, keep the usual weights.
An instance whose capacitance moves on an otherwise smooth step still earns
the first allowance, which shrinks in proportion to the step.

`Block::capacitance_crossing` checks the accepted and trial voltages of a
failing step for a corner. In BSIM4 this includes the drain/source exchange and the
[junction capacitance step](bsim4.md#the-source-and-drain-junction-capacitances-ngspice-47-2026-12-29).
The controller shortens a failing step across a corner to at most the
step ceiling times the square root of `reltol`, subject to time resolution,
and restarts there. The current on the crossing step spans both sides.
For prediction, twice the first half-step current less the whole-step
current on the new side estimates the right-hand limit. The ammeter,
MOSFET-gate and stepped-capacitance tests in `tests/transient_nonlinear.rs`
cover these cases.

At startup and after a restart the controller compares a
backward Euler step with two half steps. The norm
includes the built-in capacitor voltages and inductor currents, the
terminal charges that enter the circuit equations and the
[excess-phase states](bjt.md#excess-phase). For a block charge
`Q_i`, the absolute tolerance in coulombs is the larger of
`vntol * max_j |dQ_i/dV_j|` at the whole endpoint and `h * abstol` over
the step. A terminal with constant charge and zero
differential capacitance contributes no state to the norm. The magnitude
the relative term weighs is `sum_j (dQ_i/dV_j) V_j` at the accepted and the
whole-step voltages, not the charge: it is the charge of a linear
capacitor, and a constant added to a block's charge does not change it.
On a retry,
the linear and block companions both use backward Euler.

The iteration converges within the card's tolerances, so right after a corner,
where the correction the estimate weighs is of `vntol`, the estimate
carries the iteration's own error as well: the step sequence of a block
that stands for a linear capacitor agrees with the linear circuit's to
that extent, and the solutions at the times the two share agree within
the card's tolerance.

At a discontinuity the step integrates up to the jump with the old
source values. Newton then uses the new values at the same timestamp.
The initial backward Euler duration gives the smallest nonzero capacitance
a conductance of at least 1e6 S and the smallest nonzero inductance an
impedance of at least 1e6 ohms. Larger elements cannot lengthen it.
With neither, the initial duration is `1e-10 * max_step`. The duration
enters the linear and block companions directly, even below the spacing
of representable timestamps.

Each refinement divides the duration by 16 and solves again from the
same pre-jump history. A voltage source can redistribute charge around a
capacitor loop, but the charge supplied through a finite resistance tends
to zero. For `Q = k V |V|` at zero bias, the initial differential
capacitance vanishes and the voltage change scales as the square root of
the duration. The controller checks the change in every node voltage
between successive solves against `vntol`. If the check fails after
16 refinements it reports `NonConvergence`. Otherwise one last solve
starts from the redistributed state to obtain the currents without the
impulse and the history for the restart.

For the restart prediction of voltage-source currents, the circuit with
blocks uses the Jacobian at the corner. Two linear solves use the change
in source slopes times their respective durations, `h` and `h/2`. Twice
the shorter response minus the longer one cancels the resistive current
proportional to duration. Adding the result to the published currents
gives the predictor its right-hand history.

The generated devices take this path as any block does:
`capsaicin-verilog-a-devices/tests/transient_circuit.rs` runs the
generated diode as the clamp and the generated capacitor as the
capacitor of a lowpass.

## Independent sources

The waveform definitions follow the independent-source section of the
ngspice user manual. The tests measure omitted parameters against the
pinned ngspice 47. All times are seconds.

| Waveform | Value and defaults | Breakpoints |
|---|---|---|
| `PULSE` | Linear rise, high plateau and linear fall from the specified delay. Delay defaults to zero, both edges to `tstep` and width and period to `tstop`. The end of the first period belongs to it, each later boundary starts a period. | Start and end of each edge in each period, and each period boundary |
| `SIN` | Offset plus $A e^{-\theta u}\sin(2\pi f u+\phi)$ with $u=\max(0,t-td)$ and phase supplied in degrees. Frequency defaults to $1/tstop$, delay, damping and phase to zero. | Delay |
| `PWL` | Interpolate successive time/value pairs, whose times do not decrease, linearly and hold the end values outside the list. One pair is a constant. A repeated time is a step, with the earlier value at that time. | Every listed time |
| `EXP` | Add the level change times $1-e^{-u/\tau_1}$ after the rise delay, then subtract the same form with $\tau_2$ after the fall delay. Each $u$ is time since its own delay. The rise delay and both time constants default to `tstep`, the fall delay to the rise delay plus `tstep`. | Both delays |

## Oracle checks

Run `capsaicin/tests/transient_decks/update_expected.sh` to regenerate the
committed plots with [the pinned oracle](../tools/oracle/README.md).
Run `cargo test -p capsaicin --test transient_analysis --test transient_oracle`
to repeat the analytic and differential checks. Both methods are checked
against the same reference waveform. `capsaicin-diff` interpolates on the
union of the two grids over their common interval. At each sample the
bound is `atol + rtol * abs(reference)`, in volts or amperes.
`CAPSAICIN_TRAN_PRINT_DEVIATION=1` prints the worst sample of each
signal of the decks with blocks.

| Deck | `atol` / `rtol` | Reason |
|---|---|---|
| `rc-step-tran` | 5e-6 / 1e-4, current 1e-9 / 1e-4 | Interpolation across the 1 ns ramp differs by up to 4.3 µV on the output. The 10 kΩ resistor scales this to 0.43 nA. |
| `rc-ladder-40-tran` | 5e-7 / 1e-4 | Keep the input, every tenth node and the drive current. After the first 100 points retain every tenth point and the last. The largest interpolation difference is below 0.4 µV at node 10 and 0.23 µA at the source. |
| `rlc-ringdown-tran` | 3e-6 / 1e-3, current 1e-7 / 1e-3 | Phase drift near repeated zero crossings needs absolute bounds. Gear-2 differs by up to 2.3 µV and 69 nA. |
| `opamp-macro-tran` | 1e-9 / 0.2, currents 5e-9 / 0.2, input 1e-6 / 1e-3 | Original step ceiling, first 150 µs. The coarse steps give up to 16% output difference on start-up. The current floor covers interpolation near zero. |
| `opamp-refined` | 2e-7 / 0.003, currents 1e-10 / 0.003 | Full 3 ms at a shared 100 ns ceiling. Allow for sub-microvolt start-up and accumulated growth error. Keep the first 100 points, every fifth thereafter and the last. |
| `rc-uic-tran` | 1e-9 / 1e-6 | The two initial capacitor voltages and inductor current evolve from given values. The first oracle sample is at 10 ps. The relative term covers sub-ppm differences there. |
| `rc-ic-tran` | 1e-11 / 1e-7 | Forcing a node for the operating point alone leaves less than 40 nV and 4 pA difference on release. |
| `wave-pulse` and `wave-pwl` | 1e-12 / 1e-10 | Linear segments with exact corners differ only by round-off. |
| `wave-sin` | 2e-6 / 1e-3 | A 50 ps ceiling resolves the 10 MHz sinusoid. Linear interpolation needs an absolute floor near its zeros. |
| `wave-exp` | 1e-5 / 1e-2 | A separate PWL source marks the delays for the oracle. On the 20 ps grid the curved 1 ns exponential still has interpolation error. |
| `coupled-inductors-tran` | 5e-9 / 0.02 | A quadratic start on the 1 ns edge has very small third derivative. Limit growth to 1.25 to keep the linear interpolation error below 2%. In the first picoseconds the oracle's unchecked backward Euler start is about twice the analytic value, and interpolating its grid differs from ours by up to 3.4 nV and 0.17 nA. |
| `balanced-capacitor-currents` | 1e-10 / 0 | Check the ammeter on a sinusoidal RC load through 100 ns while two driven capacitors supply equal and opposite currents. The reference uses a 1 ps ceiling and retains every twentieth point after the first 100, plus the last. |
| `narrow-pulse-tran` | 1e-5 / 0.01 | A 100 ns pulse under a 1 µs ceiling charges the output to about 10.9 mV. Disabling breakpoints misses the pulse entirely and fails the same comparison. |

The decks with device blocks are under `capsaicin/tests/transient_nonlinear_decks`,
regenerated the same way and compared by
`CAPSAICIN_TRAN_PRINT_DEVIATION=1 cargo test -p capsaicin --test transient_nonlinear_oracle -- --nocapture`. Each circuit
is built here from the blocks in `tests/common` and placed with
`with_blocks`. All three carry `reltol=1e-6 vntol=1e-9 abstol=1e-15` and
their `Tran` here the same: at the defaults the integration error of
either simulator at a diode's turn-on is several times the difference of
the two interpolated grids, at these it is below it, so the tolerances
bound interpolation alone. The largest differences over both methods:

| Deck | `atol` / `rtol` | Reason |
|---|---|---|
| `rectifier-rc-load` | 1e-4 / 1e-3, current 1e-8 / 0.2 | The sine sampled off the grid differs by up to 99 µV on the input. The output and the source current, which rise six decades at each turn-on, differ by up to 0.89 mV and 0.142 mA where the diode conducts; the current's relative term covers its peaks, and the absolute floor its zeros. |
| `diode-clamp-pulse` | 5e-4 / 1e-3, current 1e-6 / 1e-3 | The 1 µs edges move the input by 10 V. The output differs by up to 0.751 mV and the source current by 0.751 µA at the output's zero crossings. |
| `nonlinear-charge-bias` | 1e-6 / 1e-3, current 1e-8 / 1e-3, charge 1e-15 / 1e-3 | The 10 µs edges: the output differs by up to 0.132 mV, the charge by 0.85 pC and the source current by 13.2 nA. Although the source is specified as 0 V DC, the initial solution follows the 2 V waveform and stores 5.9 nC at 1.98 V. |

The oracle expands a behavioural capacitor into an internal inductor
whose current is the charge and a node whose voltage is its current; the
block's charge at the accepted voltages is compared with that current as
`q(out)`, and the node is left out.

The coupled-inductor and narrow-pulse decks use `reltol=1e-6 chgtol=1e-18`
to resolve fast edges in the reference. The sine-capacitor startup test
compares the trapezoidal current at 3 ns with both the closed form and
ngspice, using an absolute tolerance of 0.1 µA. Its reference ends at
3 ns with a 1 ps ceiling. The balanced and startup references use
`reltol=1e-7 chgtol=1e-18`. A separate source test evaluates
all four functions directly at each oracle time to within 1e-12, removing
interpolation error from that check.

The op-amp deck has **positive feedback**. `G1 0 n2 n1 0` injects current
into `n2` for positive `n1`, and the buffer and feedback resistor feed
the rise back to `n1`. The oracle itself ends at $1.75\times10^{72}$ V
with the original 5 µs ceiling and $5.57\times10^{71}$ V with the
100 ns ceiling. This is why the full-duration check uses the finer
ceiling on both sides. The corpus circuit is unchanged.
