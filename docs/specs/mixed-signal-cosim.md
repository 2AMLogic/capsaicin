# Mixed-signal co-simulation: the contract between capsaicin and iapyx

```
Source:    ngspice-47 user manual, https://ngspice.sourceforge.io/docs.html, sections 1.1.5,
           8.1, 8.3.1 to 8.3.3, 8.4.25, 8.6, 8.7, 10.3 and 24.7.2.7; and the
           pinned oracle (tools/oracle/ngspice) run on the probe decks of section 6.3
Revision:  ngspice-47-manual.pdf, SHA-256 6be9ad36be99dc3234dc44464cce6a38ba2e98266539dda5bae3212752e036ca;
           the oracle that tools/oracle/ngspice.lock pins (ngspice 47)
Licence:   CC-BY-SA-4.0 (the manual). The simulator's source was not opened
Read on:   2026-12-21
Scope:     The time and event contract between an analog transient solver (capsaicin) and an
           event-driven digital simulator (iapyx): ownership of time, breakpoints, threshold
           crossings, initialisation, simultaneous events, rejected steps and committed state;
           the bridge elements; the operations each engine exposes; where the code lives; the
           oracle; and the first differential benchmark
```

This document fixes how capsaicin and iapyx run one mixed-signal circuit in
lockstep, precisely enough for each side to be implemented without the other.
It is a design specification written under the spec route in
[`CONTRIBUTING.md`](../../CONTRIBUTING.md#the-spec-route-for-copyleft-sources):
the pull request that adds it changes no engine code, no test and no fixture.
No simulator source was opened for it. The oracle's behaviour was taken from
its manual and from running the pinned binary on small decks written for the
purpose; the sibling repositories' documents and the bridge crate's driver
were read under the permissive rule, for design ideas and with nothing
copied. Provenance is in [`docs/sources.md`](../sources.md).

Statements are of three kinds, and the text says which:

- **The contract** (must, should, may) is what the two engines and the
  bridge crate will be held to. It is normative.
- **Documented** is what the ngspice-47 manual says the oracle does, with its
  section.
- **Observed** is what the pinned oracle did on 2026-12-21 on the decks of
  section 6.3.

Notation: $t$ is analog time in seconds, a real number. A *tick* is an
integer count of femtoseconds from zero. $\tau$ or a subscript names a tick;
$t_n$ is the analog engine's last accepted time and $h$ a step.

## 1. What exists, and what is proposed

| Piece | State on 2026-12-21 |
|---|---|
| capsaicin at `65f377d` | The MNA assembly with a fixed pattern and the Newton iteration for the operating point exist. Transient analysis does not ([#12](https://github.com/2AMLogic/capsaicin/issues/12), phase 2). Its breakpoints, restarts and rejections are designed in [`xyce-transient.md`](xyce-transient.md) sections 6 and 7, and per-variant time in [`../sweeps.md`](../sweeps.md) section 6. Nothing can host the analog side of this contract yet. |
| iapyx at `b845aa6` | The four-state value layer with strengths, the preprocessor, the parser and the elaborator exist. The kernel does not ([iapyx #17](https://github.com/2AMLogic/iapyx/issues/17), phase 2); its architecture note ([iapyx #18](https://github.com/2AMLogic/iapyx/issues/18)) is open. The order of events at one time step is fixed by iapyx's `docs/specs/scheduling.md`. |
| cosim-bridge at `30917cb` | A public sibling crate, MIT, created 2026-12-19 for exactly this boundary. Its `connect` module holds a four-value logic type and a logic-to-electrical driver with linear ramps and breakpoint requests. The scheduler is in progress and not on its main branch ([#7](https://github.com/2AMLogic/cosim-bridge/issues/7)); the receiver, the bidirectional net, the manifest and the trace recorder, and the analytical tests are open issues there ([#6](https://github.com/2AMLogic/cosim-bridge/issues/6), [#8](https://github.com/2AMLogic/cosim-bridge/issues/8), [#3](https://github.com/2AMLogic/cosim-bridge/issues/3), [#9](https://github.com/2AMLogic/cosim-bridge/issues/9)). |

So every interface below is proposed. Of its homes only cosim-bridge has
started, and of that crate only the driver is on a main branch. Section 8
says in what order they land.

## 2. Decisions

| | Decision | Section |
|---|---|---|
| D1 | The coupling lives in cosim-bridge, a thin third crate. Each engine implements one side of two small sets of operations; neither engine depends on the other. | 5.4 |
| D2 | The analog integration is the master clock. The digital engine never runs past the analog engine's committed time. | 4.1 |
| D3 | Scheduled times at the boundary are integer femtoseconds. Digital events lie on the design's precision grid. | 3 |
| D4 | A digital event's time is an analog breakpoint: the analog lands on it exactly. | 4.3 |
| D5 | A continuous crossing cuts the analog step within the crossing tolerance. A watch that changes sides across a breakpoint reports a jump at the breakpoint time. Delivery follows the grid and causal order in section 3. | 4.4 |
| D6 | The digital engine is advanced only at committed analog times, so it never rolls back. An analog rejection is the analog engine's own and never crosses the boundary. | 4.7 |
| D7 | All bridge inputs due at a tick are applied as a group before the design's own events. A benchmark avoids sampling ties. | 4.6 |
| D8 | Initialisation is a bounded fixed-point iteration between the operating point and the digital time-zero settle. | 4.5 |
| D9 | The oracle is the pinned ngspice: its built-in bridges, and for Verilog its co-simulation model hosting Icarus Verilog. Its analog-to-digital crossing is quantised to its analog time points, which sets the fixture's time tolerance. | 6 |
| D10 | The first benchmark is a 4-bit successive-approximation loop: final code exact, event timestamps within tolerance, analog waveforms by `capsaicin-diff`. | 7 |
| D11 | No epic is reordered. Two follow-on issues are blocked items inside phases that already exist. | 8 |

## 3. Time

**D3.** A tick is one femtosecond ($10^{-15}\,\mathrm{s}$), the finest
precision Verilog has. The analog engine keeps time as a real number of
seconds and reports a solved crossing time in seconds. Digital events have
integer tick timestamps on the grid of the design's declared precision
`P`, expressed as a positive integer number of femtoseconds.

- A tick $\tau$ becomes an analog time as $\tau \times 10^{-15}$, computed as
  one multiplication. The analog engine lands on that time by clipping its
  step. It uses the same conversion for each comparison to a grid point.
- A continuous crossing or breakpoint jump is due at the first unprocessed
  grid tick whose converted time is at or after the crossing time. An
  off-grid crossing waits less than $P$ femtoseconds. At a grid tick $\tau$, a
  source or device breakpoint processed on arrival is due at $\tau$. A
  jump caused by driver updates from that tick's digital settle is due
  at $\tau+P$ (4.4).
- Receiver timer durations are whole multiples of $P$ and are measured
  from the tick that starts the timer. Driver ramp durations are whole
  femtoseconds and their ends may lie between digital grid points.
- Reject a run if consecutive femtosecond ticks through its stop time
  cannot be distinguished in the analog time representation.

The manifest's stop time $T_{stop}$ is on the digital grid. Process all
work due there before stopping. When the digital design finishes earlier,
the run ends after its time step completes.

## 4. The coupling model

### 4.1 Who owns time (D2)

A *coordinator* in cosim-bridge drives both engines. The **synchronized
time** $T_c$ is the last tick at which the analog solution, the digital
state and all boundary updates have been committed. The analog engine can
commit intermediate points ahead of $T_c$ while the digital engine waits
for its next tick.

- The analog engine integrates under its own step control, as it does
  without a digital side.
- The digital engine is advanced only to a committed analog time, and never
  past it. Nothing on the digital side moves analog time.
- The digital engine is not woken at analog time points. It runs when its
  own schedule reaches an event, or when the analog side produces one.

### 4.2 The loop

1. The coordinator owns the receiver timers. Register their earliest
   pending deadline in the digital kernel's wakeup slot, or clear the slot
   when there is no deadline. Choose the earliest of the kernel's
   `next event time` (including the wakeup), the first queued
   crossing's delivery tick and $T_{stop}$. That tick supplies the analog
   advance limit (5.2). For an idle design with a receiver deadline at
   20 ps, the kernel returns 20 ps.
2. Advance the analog engine to the limit or to an earlier watched
   crossing. At a breakpoint, finish the incoming continuous interval,
   then process any jump from the analog circuit at that time (4.4).
   Both phases run even when the breakpoint equals the limit.
3. For each returned watch, record its new region and queue the change for
   the delivery tick in section 3. Combine watches from one receiver at
   the same phase into one region record. Update the watch set from the
   reported values. If the return marks a pending right limit, call
   `advance to` with the landing time as its limit and process that report.
   If the completed landing is short of the limit selected in step 1,
   return to that step with the queued delivery.
4. Once the analog engine has committed at the selected tick, process all
   crossing records and timers due there (4.6). Queue the resulting input
   batch, then advance the digital engine once through that tick.
5. Read the settled digital outputs and apply any changed driver stamps
   from that same tick (4.3). This tick becomes $T_c$. Continue from step 1
   unless the run has ended.

### 4.3 Digital events to the analog (D4)

Every digital event time is an analog breakpoint. The analog engine lands
on it by clipping the step, so the analog values the digital side sees are
solved points, and the analog restarts after it by the transient analysis's
own restart rules ([`xyce-transient.md`](xyce-transient.md), section 6.3:
order returns to 1 and the history is reset).

A digital output that changes at a tick $\tau$ is given to its driver, which
must:

- stamp its new ramp from $\tau$: the source voltage and conductance move
  linearly from their values at $\tau$ to the target over the rise or fall
  duration (5.1);
- request breakpoints at $\tau$ and at the ramp's end, so the start and the
  end of the ramp are solved points and the derivative discontinuities there
  never fall inside a step;
- on an interrupted ramp, start the new one from the stamp at $\tau$ and
  leave the old end breakpoint in place; a stale breakpoint only costs a
  point.

With a zero duration the target applies at $\tau^+$ after the settle.
Before taking a positive step, the analog engine determines the right-hand
values under the new stamps (4.4).

### 4.4 Analog to digital: crossings (D5)

A receiver does not see analog time points. The coordinator registers a
**watch** with the analog engine for each threshold the receiver is waiting
for: a watched quantity $q$ (a node voltage, or the difference of two node
voltages), a threshold $V$ and a target side, including which side owns
equality (5.1). The watch tests the residual $r=q-V$, evaluating a
supply-tracking threshold at each solved time.

**Continuous crossings.** The trial interval starts with the outgoing
solution at $t_n$ and ends with the incoming solution if its endpoint is
a breakpoint. Bracketing assumes at most
one side change per watch in the trial interval. Pulses that leave and
return to the same side between solved points require smaller steps.

1. After a trial endpoint passes convergence and the local-error test,
   check all armed watches against their sides at $t_n$. If any reaches
   its target side, start a bracket $[a,b]=[t_n,t_{n+1}]$. At $a$ every
   watch is still on its starting side. At $b$ at least one is on its
   target side.
2. For each watch on its target side at $b$, linearly interpolate its
   residual between $a$ and $b$. Take the earliest resulting estimate.
   If it is at $a$ because a watch has $r(a)=0$ and its starting side owns
   equality, try one slope-based probe per search. Probe $a+\delta$,
   where $s=\lvert r(b)\rvert/(b-a)$ and
   $\delta=\min((b-a)/2,\varepsilon_t,\varepsilon_v(a)/(2s))$. If several
   watches qualify, use the earliest such probe. If the probe rounds to
   an endpoint, use the midpoint. For other estimates, use the midpoint
   if the estimate is at an endpoint or, after the first estimate, lies
   outside the middle half of the bracket.
3. Restore the accepted state at $t_n$ and solve to the chosen time
   without publishing the trial. Test all watches on this one solution. If
   any reaches its target side, replace $b$ and its watch set with this
   solved time and set. Otherwise replace $a$. If a trial fails convergence
   or error control, discard the bracket and use the analog controller's
   normal smaller-step retry (4.7).
4. Check the bounds on the original bracket and after each refinement.
   Commit $t_c=b$ only if $b-a\le\varepsilon_t$ and every watch on its target
   side at $b$ has $\lvert r(b)\rvert\le\varepsilon_v$. Return that entire
   watch set with the solved landing. Use the saved solution and history
   for $b$ even if the last refinement solved to $a$. Start the next
   advance with the updated watch set at $b$. A cut leaves the controller's
   remembered step proposal intact.
5. If eight estimates cannot meet both bounds, or the bracket has no
   representable interior time, discard the trial. Restore $t_n$ and
   restart ordinary integration with a step at most half the step that
   opened the bracket. That step may commit before the crossing. Allow
   at most eight such crossing retries from one accepted point, subject
   to the analog step floor and time representation. If a smaller step
   is unavailable or the retries are exhausted, fail with a crossing
   refinement diagnosis recording $t_n$, the final bracket, both bounds,
   and the watch IDs and endpoint residuals. A discarded trial publishes
   no crossing.

$\varepsilon_t$ is the manifest's positive crossing-time bound (default
1 ps). Each watch's voltage bound at a solved time $t$ defaults to
$\varepsilon_v(t)=\mathrm{reltol}\,\lvert V(t)\rvert+\mathrm{vntol}$ and
may be tightened to a positive value.
The solved landing is within $\varepsilon_t$ of a crossing bracketed by the
solved trajectory. For an immediate receiver, the additional delivery
uncertainty is bounded by one precision interval $P$ (section 3). A
declared receiver delay is added separately.

For example, on a normalized step with $q(t)=2t-t^2$ and a 0.5 V upper
threshold, the first estimate is 0.5. Its residual is 0.25 V, so a tighter
voltage bound requires another solve. The new bracket is $[0,0.5]$ and
contains the crossing near 0.293.

For a rising comparator with threshold 0 V, let $r(t)=0.01(t-5)$ V with
$t$ in ps, on $[0,10]$ ps. The first estimate solves at exactly 5 ps.
Equality stays on the low side, so the new bracket is $[5,10]$ ps.
With $\varepsilon_t=1$ ps and $\varepsilon_v=1\,\mathrm{\mu V}$, the
probe solves at 5.00005 ps. Its positive residual is
$0.5\,\mathrm{\mu V}$ and the bracket is 0.00005 ps wide. The solver
commits the probe with the upward watch reached.

**Jumps at breakpoints.** At a source or device breakpoint $b$, including
the end of a scheduled driver ramp, land using the incoming source values
and slopes. If a continuous watch fires on that landing, return it first
with the right limit marked pending so the coordinator can re-arm from
the incoming region. At the same $b$, apply all coincident analog changes
together using the outgoing source values **and slopes**, with the
existing digital drives. Preserve continuous storage state (capacitor
voltages and inductor currents) and solve for consistent right-hand
algebraic values and derivatives. If there is no finite consistent right
limit, report an analog failure at $b$.

Compare the armed watches on these two solutions, using the threshold
on each side for a supply-tracking watch. Return every watch that
reaches its target side in one jump report with its ID and both pairs
$(q,V)$. The two sides establish a crossing at exactly $b$ even if both
residuals exceed $\varepsilon_v$ in magnitude. Consume the report once,
re-arm from the outgoing region and restart from the right-hand state.
A breakpoint with no side change produces no jump record. The public
analog sample at $b$ remains the incoming value. A clock at $b$ samples
the input batch including the jump if the receiver is immediate (4.6).

For example, connect a $1\,\mu\mathrm{H}$ inductor from `out` to ground
and a current source `PWL(0 0 10n 0 11n 1m 12n 1m)` from ground to
`out`. At 10 ns the slope goes from zero to
$1\,\mathrm{mA/ns}$, so $v(\mathrm{out})=L\,di/dt$ jumps from 0 V to
1 V at the same current. With a 0.5 V comparator, zero receiver delay
and 1 ps precision, the 10 ns clock samples `1`. At 11 ns the slope
returns to zero, the jump report gives 1 V then 0 V, and a clock there
samples `0`. O12 in 6.3 gives the delayed oracle trace.

**Jumps after a digital settle.** Apply the resulting driver changes
together, starting from the state after any analog breakpoint at $\tau$.
Use the same right-limit solve and watch comparison before taking a
positive step. Return any jump at the unchanged committed time $\tau$,
even when the advance limit is later. It is due at $\tau+P$ because the
digital engine has already settled $\tau$. At startup, use the settled
initial state (4.5) as the incoming state for the first transient segment.
A jump on entering that segment is due at the first tick after zero.

For example, with 1 ps precision a digital event at 10 ps changes a driver
from 0 V to 1 V with zero rise time. A receiver with threshold 0.5 V and
zero delay watches the resistive node, which has no capacitance. At 10 ps
the published node value is 0 V and the digital settle sees the receiver
at `0`. The right-hand solve gives 1 V and reports the upward jump at
10 ps. The analog engine commits 11 ps before the receiver delivers `1`
in the 11 ps input batch. A design event at 11 ps samples `1`.

### 4.5 Initialisation (D8)

The two sides must start from one consistent state at tick zero. The order
is fixed and iterated:

1. The digital engine settles tick zero on its own, with every bridge input
   at its declared power-on value, or `x` where none is declared. Its
   initial values, `initial` blocks and time-zero non-blocking updates run
   as they would without an analog side.
2. Each driver takes the settled value of its port as its stamp at
   $t = 0$, without a ramp. A port that is `z` at tick zero gives the
   driver's off stamp.
3. The analog engine computes the operating point with those stamps, or
   takes the initial conditions the deck gives it.
4. Each receiver evaluates its watched quantity at the operating point.
   Apply its region rule immediately for initialisation, using `x` as the
   previous value if the point is inside the band. Compare against the
   inputs that the digital engine already sees, then queue any changes
   together at tick zero and settle the batch.
5. If that changed any driver's port, repeat steps 2–4. Restamp every
   driver from the newly settled values before the next operating-point
   solve. Later zero-time settles run work triggered by the new inputs,
   preserving the state from earlier zero-time settles.

Once the iteration converges, arm the watches from the final solved
regions and start any applicable grace timers. Allow at most 32
operating-point solves by default. If the last permitted solve still
changes a driver, fail with an initialisation convergence diagnosis. The
oracle also refuses the oscillating loop of observation O4.

### 4.6 Simultaneous events and delta cycles (D7)

Several things can fall on one tick $\tau$: a design event, a receiver
timer, one or more crossings due at $\tau$, a ramp end, or the stop time.

- **Within the digital engine** nothing changes. `advance to` $\tau$ runs the
  time step's regions in the standard's order until the queue at $\tau$ is
  empty, so zero-delay feedback inside the digital partition is resolved by
  the digital engine alone, in delta cycles the analog side never sees.
- **Between the sides**, the analog commits at $\tau$ first. Process all
  crossing records due there in crossing-time order. At a shared time,
  process the incoming continuous crossings first, then the analog jump,
  keeping each phase's records together. Then process the receiver timers
  due there, including timers started during this processing with zero duration.
  A crossing invalidates a timer whose condition no longer holds. Resolve
  grace expiry, glitch confirmation and output delay in that order (5.1).
  Queue the final changed value of each input as one batch. The digital
  engine applies the batch before any design event at $\tau$, then
  settles once. The settled outputs determine the stamps from $\tau$.
- **Coincident inputs.** If two watches reach their target sides on the
  same accepted landing at a clock edge, both records come from that
  landing. A third receiver with a timer due at the edge is processed
  before the clock as well. The clock sees all three resulting inputs.
- **Feedback through the bridge.** During initialisation, new inputs may
  trigger another tick-zero settle within the limit in 4.5. During
  transient execution each tick settles once. A driver jump produced
  by that settle can first affect digital inputs at the next grid tick.
- **Benchmark rule.** The order above is for determinism, not for physics: a
  transition that coincides with the edge that samples it is a setup
  violation in silicon. A benchmark must not place a bridge transition
  within its time tolerance of an edge that samples it, and the oracle's own
  order at one timestamp is neither documented nor probed (6.5).

In these two runs the digital precision is 1 ps, the clock event is at
2 ps and the receiver has zero delay.

| Solved crossing | Analog commits | At the 2 ps clock event |
|---|---|---|
| 1.4 ps | At 1.4 ps, then at 2 ps | The input is applied before the clock samples it. The responding ramp starts at 2 ps. |
| 1.6 ps | At 1.6 ps, then at 2 ps | The input is applied before the clock samples it. The responding ramp starts at 2 ps. |

### 4.7 Rejected steps, cuts and committed state (D6)

The question is whether the digital side can be advanced by an analog step
that is later rejected. Under this contract it cannot, by construction:

- **Ownership.** The analog engine owns every trial state and every
  rejection. It restores its own solution and history to $t_n$ and retries,
  as it does without a digital side. The digital engine owns nothing to
  restore, because it holds no trial state: it is advanced only by step 4 of
  the loop, after the analog has committed.
- **What is committed.** The analog engine publishes accepted landings and
  their complete crossing sets, including both kinds of jump report in
  4.4. The queue can hold such a crossing while the digital state and
  port values still reflect $T_c$. `read` returns committed values only.
- **What may be retracted.** Nothing. A crossing that is found in a trial
  step causes a cut before anything is delivered. A driver's ramp is a
  function of time with fixed parameters, so an analog retry after
  $T_c$ evaluates the same ramp at earlier times and needs no correction.
- **Bound of a rollback.** An analog rollback stops at the last accepted
  point $t_n$, at or after $T_c$. A rejection cannot retract a queued
  crossing or undo a digital reaction.
- **After a cut**, the remaining interval $[t_c, t_{n+1}]$ is integrated
  afresh from the landing point, under the restart rules.

This is also how the oracle treats a model that cannot discard a time step:
it advances such a model only in a call made just before an analog step is
accepted, and the model may schedule a breakpoint in that call so that the
step does not proceed (documented, section 24.7.2.7). The cut is this
contract's form of that breakpoint.

### 4.8 Limits and failures

| Condition | Outcome |
|---|---|
| Initialisation still changes a driver after the last allowed operating-point solve | failure: initialisation convergence limit at tick zero |
| The continuous crossing search exhausts its retries or cannot take a smaller step | failure: crossing refinement, with bracket and residuals (4.4) |
| The analog engine's own failure (step too small, too many rejections) | the run fails with that diagnosis and $T_c$ |
| The digital design finishes (`$finish`) | the run ends at that tick after its time step completes, as the standard says |
| A driver receives `x` under the fault policy | failure: unknown logic value, naming the port and the tick |
| A port update names a processed digital tick outside initialisation, a wakeup names a processed tick, or `advance to` goes backwards | rejected as a usage error |

The boundary convergence test for iapyx #647 runs during initialisation
in Stage E. Connect the kernel to a mock analog operating-point solve
that echoes a driver's bit to a receiver, with a digital inverter from
that input back to the driver. Seed a known power-on bit and check that
the repeated input batches keep changing the driver until the configured
solve limit produces the tick-zero diagnosis. Within a single runtime
settle, the digital kernel handles its own delta cycles (4.6).

### 4.9 A worked example: a relaxation oscillator

The loop is a receiver watching an RC node, a digital inverter, and a driver
driving the RC: the receiver and the inverter each delay by 1 ns, the driver
ramps between 0 V and 1 V in 1 ns, the receiver switches at 0.6 V rising and
0.4 V falling (hysteresis), $R = 1\,\mathrm{k\Omega}$ and
$C = 1\,\mathrm{nF}$, so the time constant is $1\,\mathrm{\mu s}$, started
from zero initial conditions.

The oracle ran this loop (deck P1 in 6.3, observed):

| Event | Oracle |
|---|---|
| Node passes 0.6 V, by linear interpolation of the oracle's own points | 916.29 ns |
| First analog point at or above 0.6 V | 919.8 ns, at 0.6014 V |
| Receiver output rises | 920.8 ns |
| Inverter output falls | 921.8 ns |
| Driver ramp | starts at the analog point 921.8 ns; 0.5 V at 922.3 ns; no point at its end |
| Next analog points | 923.3 ns, 925.3 ns, 929.3 ns, 939.3 ns |
| Consecutive transitions of the receiver output | 920.8 ns (rising), 1335.3 ns (falling), 1749.8 ns (rising): a period of 829.0 ns |

Apply the contract's time ordering to P1's ideal driver and RC circuit.
With the capacitor initially at 0 V and the driver initialised at 1 V
(4.5), the first crossing is at $-1000\ln(0.4)$ ns, about 916.29 ns.
Ignoring refinement and grid errors, the receiver output rises at 917.29 ns
and the inverter output falls at 918.29 ns. The ramp runs from 918.29 ns
to 919.29 ns, with both ends solved points.

For the steady-state period, take the rising 0.6 V crossing as time zero
and neglect the crossing refinement and grid-quantisation errors. During
the 2 ns receiver and inverter delay the node continues charging toward
1 V. At the start of the falling ramp it reaches
$1 - 0.4\exp(-2/1000) = 0.6007992$ V. Solving the RC equation with the
source falling linearly from 1 V to 0 V in the next 1 ns gives a node
voltage of $1000 + (0.6007992005 - 1001)\exp(-1/1000)$ volts, or
0.6006984 V, at the ramp's end. The remaining discharge to
0.4 V takes $1000\ln(0.6006984/0.4)$ ns. The half-cycle therefore takes
409.6284 ns (the 2 ns delay, the 1 ns ramp and the discharge). By symmetry
the period is 819.2568 ns.

To check this estimate, repeat P1 with `.tran 5n 3u 0 10p uic` and
`.tran 5n 3u 0 2p uic`. After running each deck, use `eprint d1` to
read the receiver transitions. The pinned oracle's first rising-to-rising
periods were 819.273 ns and 819.258 ns respectively (O5). The original P1
period exceeds the analytical period by about 9.74 ns. The coarse run detects
thresholds at its own analog points, overshooting them, and need not
solve a point at the end of the driver ramp. The excess shrinks as the
maximum analog step decreases. A period comparison needs an oracle step
bound and a tolerance that accounts for its time discretisation as well
as the contract's crossing and grid errors (6.4).

## 5. Bridge elements and the engine boundary

### 5.1 Bridge elements

**Driver** (logic to electrical). One per digital output port bit that
drives an analog node. It stamps a Thévenin source between the node and the
reference: a source voltage, a conductance and a parallel load capacitance.
In the terms of [`../mna.md`](../mna.md) it is the `R` stamp with $g = 1/r$
and the `I` stamp of a current source of $g\,v$ from the reference node to
the pin, with $v$ and $g$ functions of time.

| Parameter | Meaning |
|---|---|
| `v_low`, `v_high` | Source voltage for `0` and for `1` |
| `r_out_low`, `r_out_high` | Strictly positive finite output resistance for `0` and for `1` |
| `r_off` | Resistance for `z`, at least $10^{9}\,\Omega$ |
| `c_load` | Pin capacitance to the reference |
| `t_rise`, `t_fall` | Duration of the linear ramp into `1` and into `0` |
| `x_policy` | `mid_rail`, `hold_previous` or `fault` |

The driver that exists in cosim-bridge at `30917cb` has exactly these, keeps
its ramp linear in both voltage and conductance, requests its two
breakpoints, and restarts an interrupted ramp from the stamp at the
interrupting tick. This contract adds one rule: its stamp at tick zero is
the target of the digital value settled at tick zero (4.5), not a fixed
off state.

**Receiver** (electrical to logic). One per digital input port bit that an
analog quantity drives.

| Parameter | Meaning |
|---|---|
| `q` | The watched quantity: a node voltage, or a difference of two node voltages |
| `v_il`, `v_ih` | Lower and upper threshold, $v_{il} \le v_{ih}$; fixed voltages, or a fraction $\alpha$ of a supply span, $V(v_{ss}) + \alpha\,(V(v_{dd}) - V(v_{ss}))$ |
| `t_x_grace` | Absent: inside the band the output keeps its value (hysteresis). A duration: the output becomes `x` after that long inside the band. Zero: `x` at once |
| `t_glitch` | Inertial filter: a candidate change must persist this long before it is emitted |
| `delay` | An added delay on every emitted change, in ticks |

With $v_{il}<v_{ih}$, the low region is $q\le v_{il}$ and requests `0`.
The high region is $q\ge v_{ih}$ and requests `1`. Inside the band the
receiver holds its previous value, initially `x`. If `t_x_grace` is
configured, it requests `x` at the deadline while still inside the band.

With $v_{il}=v_{ih}=V$, the comparator requests `0` for $q\le V$ and `1` for
$q>V$. At equality, including at initialisation, the receiver requests
`0` and arms the upward watch. That watch fires when a solved point moves
strictly above $V$. From above, the downward watch fires on a solved point
at or below $V$, and arms the upward watch again. For a receiver with a
band, equality belongs to the low or high region at its respective
boundary. Arm a watch towards the opposite side of each distinct
boundary from the solved region. Re-arm after each reported phase at a
landing, using the outgoing region for a jump, even while delivery waits.

The coordinator tracks receiver deadlines and schedules the earliest as a
kernel wakeup (4.2). On entry to the band, start the grace timer if configured.
On exit, cancel it. A candidate change must stay valid through its
`t_glitch` deadline to emit. A superseding candidate cancels a pending
confirmation. Each emitted change schedules its input update after
`delay`. Crossing records for a receiver use its actual region sequence
through the tick when updating timer conditions. Deliver the final input
value in the pre-settle batch (4.6).

**Bidirectional net** (open-drain, tri-state). A driver and a receiver on
one analog node. The digital side sees two ports: a drive output and a sense
input. Because they are distinct, the bridge never feeds a port its own
driven value, and electrical resolution is left to the analog solution: the
receiver watches the node. That is how a tri-state net is written in
Verilog, so no new rule is needed.

**Four-state mapping.**

| Digital | Driver stamps | From the analog side |
|---|---|---|
| `0` | $v_{low}$ through $r_{out\_low}$, after a fall ramp | low region, including equality on a comparator |
| `1` | $v_{high}$ through $r_{out\_high}$, after a rise ramp | high region, strictly above threshold on a comparator |
| `x` | `mid_rail`: the arithmetic midpoints of the two voltages and the two conductances; `hold_previous`: the target stands; `fault`: the run fails | value strictly inside the band, at once or once `t_x_grace` has elapsed; the start of the run |
| `z` | $v_{low}$ through $r_{off}$ | never produced by a receiver |

Strength is not carried across in this version: a port is read as its
resolved state. The oracle's digital nodes carry state and strength
separately (documented, section 8.6.1), which a later version may use to
choose between a strong and a resistive output resistance.

### 5.2 The operations each engine exposes

These are the whole interface. Each is synchronous, in-process, and carries
no engine state across the boundary. The names are this contract's; the
crate decides their spelling.

**Digital side (iapyx).**

| Operation | Given | Returns | Contract |
|---|---|---|---|
| current time | | tick | Every event at or before it has run through all regions of its time step |
| next event time | | tick, or none | The earliest pending design event or coordinator wakeup after the current tick |
| schedule a wakeup | future grid tick, or none | | Set or replace the coordinator's single wakeup slot, or clear it with none. Consuming the wakeup during an advance clears the slot. The wakeup runs no design code on its own. |
| advance to | tick $\tau$, with initialisation mode for tick-zero settles | running, or finished | Run every event through $\tau$ in the standard's region order. Return at $\tau$ or at an earlier tick if the design finishes. The first tick-zero settle runs the initial design events. Further initialisation settles run only the work triggered by newly staged inputs. |
| read port | port | `0`, `1`, `x` or `z` | The settled value at the current time, after strength resolution |
| write ports (queue input batch) | tick $\tau$, changed ports and values | | Stage the entire batch for application before any design event at $\tau$. At initialisation, the batch may supply power-on inputs before the first tick-zero settle or new inputs before a later one (4.5). |

**Analog side (capsaicin).**

| Operation | Given | Returns | Contract |
|---|---|---|---|
| solve initial state | current static driver stamps and deck initial conditions | committed point at time zero, or failure | Recompute the operating point or apply the deck's prescribed initial conditions (4.5). Start transient integration from the final initial point. |
| add breakpoint | time $t$ | | The integration lands on $t$ by clipping the step and restarts after it |
| watch | quantity, threshold, target side and ownership of equality | watch id | Detect a transition from the starting side as defined in 4.4 and 5.1 |
| withdraw watch | watch id | | |
| advance to | time $t_{max}$ | committed time, complete watch set for this phase and whether the right limit is pending, or failure | Stop at the first crossing or at $t_{max}$, including crossings exactly at the limit. Report continuous hits (IDs and solved values), an analog breakpoint jump or a post-settle jump (IDs and both sides for either jump). If the right limit is pending, a same-time call after re-arming completes it and clears the flag before the digital settle (4.2, 4.4). Each phase is consumed once. |
| read | quantity | value | At the committed time only. At a breakpoint this is the incoming value. The jump report carries the outgoing value. |
| drive | driver, ramp from the committed time to an end time, with its two stamps | | Replaces what the driver stamps from the committed time and adds start and end breakpoints (4.3). At initialisation applies a static stamp before the operating-point solve (4.5). |
| notifications | step accepted, step rejected, restart, cut | | Synchronous calls to the coordinator, which may add breakpoints and withdraw watches in them but may not read quantities or drive. Each carries time, step size and order; a rejection also its cause. The run record counts them |

**What the coordinator guarantees.** It calls `advance to` on the digital
engine only after the analog engine has committed at that tick. It stages
the complete batch before the runtime settle, maintains the watch set and
pending receiver deadlines, and records the counts of accepted steps,
rejections, cuts, breakpoints and initialisation solves.

The operations are the same behind a process boundary. This version is
in-process; a later adapter that runs the digital side as another process
implements the digital table unchanged, which is the glued mode the manual
describes (section 1.1.5) and the oracle offers through its pipe-based
model (section 10.3.4).

### 5.3 The manifest

A mixed-signal job is described once, apart from both partitions:

| Field | Content |
|---|---|
| timescale | The digital precision, and the unit the analog deck's times are written in |
| stop time | $T_{stop}$ on the digital grid |
| supplies | Name, positive and negative analog node, and nominal span, for each supply a receiver's thresholds refer to |
| ports | Digital port and bit slice; direction: to analog, to digital, or both; the analog node or node pair; the driver or receiver parameters; a declared power-on value, if any |
| limits | Optional initialisation solve limit and positive crossing-time bound |

Before either engine starts, validate threshold order, nonnegative
durations, positive finite on-state resistances, the off-state resistance
minimum in 5.1, grid alignment for receiver durations and stop time, one
driver per analog node unless the port is bidirectional, and matching
widths. cosim-bridge's issue #3 specifies the file.

### 5.4 Where the code lives, and the pinned reference (D1)

| Piece | Home |
|---|---|
| Bridge elements, coordinator, the two operation sets, manifest, trace recorder | cosim-bridge |
| The analog operations, over capsaicin's transient analysis | a module of `capsaicin`, its default home by [`../architecture.md`](../architecture.md) |
| The digital operations, in iapyx's kernel | a module of `iapyx`, by iapyx's architecture note |
| The differential fixture, the oracle decks and their tooling | capsaicin, with its oracle, its corpus and `capsaicin-diff` |
| Netlist, waveform and results code that both need | whichever engine builds it first; the other takes it by pinned reference, as iapyx's architecture already rules |

A third crate, rather than a module of either engine, because neither engine
may depend on the other and the boundary holds no engine state. cosim-bridge
was created for it and has started on it, so none is designed twice.

**Pinned reference.** Both engines admit a dependency only from crates.io
([`../licence-gate.md`](../licence-gate.md); iapyx's `CONTRIBUTING.md` says
the same), and neither takes a git dependency today. So the arrangement is:

1. When the scheduler and the connect modules have landed, cosim-bridge is
   released to crates.io. Until then no engine adds the dependency.
2. Each engine takes the released version as an ordinary dependency. The
   pin is its entry in `Cargo.lock`: exact version and checksum. Nothing is
   vendored and nothing is copied.
3. An adapter is written against the operation tables of 5.2, which this
   document fixes, and lands when the release exists.

A git dependency pinned by commit would serve until a release exists, but it
needs the source rule of both licence gates changed first. That is a
maintainer's decision, recorded here as open (8.3).

No `REUSE.md` exists in capsaicin, iapyx or cosim-bridge. The file the issue
names is the convention of the canary design repositories, where it records
the source repository, the commit taken and a lock file a CI check verifies;
for a crate, `Cargo.lock` is that record.

## 6. The oracle (D9)

The oracle is the pinned simulator ([`../tools/oracle/README.md`](../../tools/oracle/README.md)),
run as a black box: its mixed-mode path for behaviour, the same fixture run
through it for the differential test.

### 6.1 Version and build

- ngspice 47, the release `tools/oracle/ngspice.lock` pins through the pdks
  commit `b48ea905a4907fc66611b4d087aa85b7dd883ae0`: source tarball SHA-256
  `894e649651f1838a14095e5a5439e7d3aa63e87ede14d283173fda4fcdef675f`,
  configured with `--enable-osdi --with-x=no --with-readline=no
  --disable-openmp --disable-debug`.
- The configure line names no XSPICE flag, and the `-v` banner names none;
  the build has XSPICE all the same (observed): the install contains the
  code-model libraries (`analog`, `digital`, `xtradev`, `xtraevt`, `table`,
  `spice2poly`, `tlines`), the start-up file, and the co-simulation pieces
  `ivlng.so`, `ivlng.vpi`, the scripts `vlnggen` and `ghnggen`, and the
  interface header `cosim.h`.
- The oracle wrapper adds `-n`, which suppresses the user and local
  `.spiceinit` files. The installed system startup file
  `share/ngspice/scripts/spinit` is still read and loads the XSPICE code-model
  libraries. Preserve that file and the installed libraries when packaging
  or running the mixed-mode oracle. If `SPICE_SCRIPTS` is set, it must name
  a directory containing the installed startup file (O14). An `A` device
  runs with no deck-level `codemodel` line (O1). A fixture deck must omit
  such lines because adding one in O2 produced a segmentation fault,
  status 139, on both runs. The cause remains open.
- The Icarus route needs an Icarus Verilog built with its shared engine
  library enabled (documented, section 10.3.2). The host's Icarus 13.0 has
  no such library, and neither does the build iapyx's oracle tool makes,
  which configures with a prefix only. A throwaway build of the release
  iapyx pins (`v13_0`, tarball SHA-256
  `c897bbfa9848688982c6d5c30529fc29d68df0b9ff22ffa73bad89db73a7ce49`) with
  `--enable-libvvp` works: the oracle hosted a Verilog inverter through it
  (observed, O9).

### 6.2 Features, as documented

| Feature | Manual | What it does |
|---|---|---|
| Native mixed mode | 1.1.5 | Analog and event-driven simulation in one executable |
| Digital node values | 8.6.1 | State (0, 1, unknown) times strength (strong, resistive, high-impedance, undetermined): twelve values |
| Digital-to-analog bridge `dac_bridge` | 8.3.1 | `0`, `1` and unknown to three voltages; a linear ramp at constant slope over `t_rise` or `t_fall` (1 ns); a load capacitance (1 pF). One output with several inputs is a multi-bit converter |
| Analog-to-digital bridge `adc_bridge` | 8.3.2 | At or below `in_low` (0.1 V) `0`; at or above `in_high` (0.9 V) `1`; between, unknown. With `in_low` above `in_high` a Schmitt trigger with no unknown. Delays `rise_delay` and `fall_delay` (1 ns, at least 1 ps). Differential inputs allowed |
| Bidirectional bridge `bidi_bridge` | 8.3.3 | Direction by a digital input or a parameter |
| Automatic bridging | 8.7 | An analog and a digital node of one name are bridged without a device: thresholds 1.65 V, levels 0 and 3.3 V. A fixture must use explicit bridges and never these defaults |
| Co-simulation model `d_cosim` | 8.4.25 | Hosts a model in a shared library inside the simulator's process, for models that cannot discard a time step. Output delay `delay` (1 ns, at least 1 ps). One instance per circuit is advised |
| Advancing an irreversible model | 24.7.2.7 | Such a model is advanced in a call made just before an analog step is accepted, and may schedule a breakpoint in it so that the step does not proceed |
| HDL routes | 10.3 | Verilator 4.210 or later through a glue script; Icarus Verilog 13 or later through `simulation="ivlng"`, needing the engine library, the shim and a VPI module; GHDL; Yosys mapping to digital primitives; separate processes through pipes. One simulation per process with a hosted model. The timescale is to be set in the Verilog source |

### 6.3 Observations

The probes use `tools/oracle/ngspice -b`.

| | Deck | Result |
|---|---|---|
| O1 | An analog code model (a gain of 2), no `codemodel` line | Runs; `v(out)` is 2.0 V |
| O2 | O1 plus a `codemodel` line | Segmentation fault, status 139, both runs, no output |
| O3 | P1 with `in_low=0.4 in_high=0.6`, the plain band | The receiver's output becomes unknown at 515.8 ns, when the node passes 0.4 V, and stays unknown: the driver's mid-rail level is inside the band |
| O4 | The O3 deck without `uic`, so with its operating point computed | Fails after the alternating analog and digital operating-point solves exhaust their iteration budget |
| O5 | P1 as written, from initial conditions, then with maximum steps of 10 ps and 2 ps (4.9) | Periods of 829.0 ns, 819.273 ns and 819.258 ns from the first two rising receiver edges. The original run reported zero timestep backups. |
| O6 | P2, points every 40 ns: 480 ns, 520 ns | Output `1` at 520 ns plus the 1 ps delay |
| O7 | P3, points every 40 ns: 460 ns, 500 ns, 540 ns | Output `1` at 500 ns plus the 1 ps delay |
| O8 | P1, analog points at the first switch | A point at the ramp's start; the ramp's end is not a point |
| O9 | P4, a Verilog inverter hosted by the oracle | Output `1` at 1.0 ns (the model's delay); `0` at 1507 ns after the input rose at 1506 ns; statistics: 1 timestep backup, no effect on the outputs |
| O10 | P4 with an absolute path containing capital letters in `lib_args` | The path reached the shim lower-cased and the engine library was not found; with a lower-case working directory and the module's full lower-case path it loaded |
| O11 | The SAR analog partition at 1.8 V and 3.3 V, with the DAC sequence replayed as ramps (7.4) | Four comparator transitions through 100 ns at each supply, including a rise after the last clock edge |
| O12 | The inductor and current source in 4.4 with an `adc_bridge` on `out`, both thresholds 0.5 V and both delays 1 ps. `.options method=gear maxord=1` and `.tran 1p 12n 0 1p`, repeated with both 1 ps step arguments set to 5 ps | In both runs `out` was 0 V at 10 ns and about 1 V at the next point. At 11 ns it was about 1 V and fell to about 0 V at the next point. `eprint` reported the rising edge at about 10.001 ns with either step limit. |
| O13 | First 1.8 V DAC edge in the analog replay of 7.4, with its 100 ps ramp starting at 10 ns and then at 10.001 ns. Maximum step 0.1 ps | At 10.100 ns the two `b3` voltages were 0.446129 V and 0.439511 V. At each ramp's own end both were 0.446129 V. |
| O14 | P1 with `.print tran v(n1)`, with `SPICE_SCRIPTS` naming an empty directory, then with a symlink to the installed `spinit` in that directory | The empty directory makes the ADC model unavailable (exit 1). The symlink restores the run (exit 0), with the installed code-model libraries in place. |

P1, the loop of 4.9:

```
Aadc [n1] [d1] adc1
.model adc1 adc_bridge(in_low=0.6 in_high=0.4 rise_delay=1n fall_delay=1n)
Ainv d1 d2 inv1
.model inv1 d_inverter(rise_delay=1n fall_delay=1n)
Adac [d2] [n2] dac1
.model dac1 dac_bridge(out_low=0 out_high=1 out_undef=0.5 t_rise=1n t_fall=1n)
R1 n2 n1 1k
C1 n1 0 1n
.tran 5n 3u uic
```

P2 and P3, a ramp of 1 V per microsecond into a threshold at 0.5 V, which it
reaches at 500 ns; `.tran 100n 2u uic` gives P2 and `.tran 200n 2u uic` P3:

```
I1 0 n1 dc=1m
C1 n1 0 1n
Aadc [n1] [d1] adc1
.model adc1 adc_bridge(in_low=0.2 in_high=0.5 rise_delay=1p fall_delay=1p)
```

P4, a ramp through a comparator at 1.0 V, a hosted Verilog inverter, and a
driver; `sim_args` names the file Icarus compiled, found from the working
directory; `lib_args` names the engine library (on the loader's path), the
VPI module by its full path, and a log:

```
V1 in 0 pwl(0 0 1u 0 2u 2)
Aadc [in] [d1] adc1
.model adc1 adc_bridge(in_low=1.0 in_high=1.0)
Aivl [d1] [d2] null dmod
.model dmod d_cosim simulation="<install>/lib/ngspice/ivlng.so" sim_args=["inv"]
+ lib_args=["libvvp.so", "<install>/lib/ngspice/ivlng.vpi", "vvp.log"]
Adac [d2] [out] dac1
.model dac1 dac_bridge(out_low=0 out_high=1 out_undef=0.5)
R1 out 0 1k
.tran 10n 2u
```

### 6.4 Where the oracle differs from the contract

These decide the fixture's tolerances.

- **Crossings are quantised.** The oracle's receiver changes its output at
  the first analog point at which the input has passed the threshold, plus
  its delay (O6, O7). It neither interpolates the crossing nor cuts the step
  to it. The error is up to one analog step, and the analog step is the
  oracle's own choice: 40 ns in O6. A comparison includes that step bound
  and the contract's refinement and digital precision bounds (4.4).
- **Delays have a floor.** The bridge delays and the hosted model's delay are
  at least 1 ps. The contract has no floor.
- **No `z` on the analog side, no glitch filter, no grace timer.** The
  unknown band is immediate (O3), hysteresis is a separate mode, and the
  driver's unknown level is a fixed voltage.
- **The driver is an ideal source.** It has no output resistance; a fixture
  puts the resistance in the analog partition, where both sides have it.
- **Loops without an operating point fail.** O4. A benchmark must have a
  consistent operating point, or start both sides from initial conditions.

### 6.5 To confirm

1. The Verilator and the Yosys routes of the pinned oracle: documented, not
   tried here.
2. The order of the oracle's events at one timestamp: not documented, not
   probed. A fixture avoids coincidences instead of relying on it.
3. That the oracle's hosted model stays causal under many timestep backups:
   one backup was observed (O9) with no visible effect.
4. How a libvvp Icarus is provided in CI: no pinned tool provides one.
5. Why O2 crashes.

## 7. The first benchmark (D10)

A successive-approximation loop: a comparator and a register that drive a
capacitive digital-to-analog converter. It is closed, so a timing error
anywhere in the loop reaches the result.

### 7.1 Circuit

- Supply span $V_{ref} = 1.8\,\mathrm{V}$, the sky130 core supply. gf180mcu's
  3.3 V is the second variant, with $V_{in}$ scaled in proportion so the
  answer is the same code.
- The elements are ideal and sit at the PDK's supply levels: no PDK device
  is in the loop. A comparator and switches made of transistors are a later
  benchmark, once devices take part in the transient analysis.
- The converter is a capacitive divider with an isolated top plate `x`:
  bottom plates `b0` to `b3` at 1, 2, 4 and 8 pF, a dummy 1 pF from `x` to
  ground, and 1 TΩ from `x` to ground so the node has a direct-current path.
  Once the bottom plates settle, $V_x \approx V_{ref}\,\mathit{code}/16$
  over the 100 ns window. The top plate leaks on a much longer time scale.
- Each bottom plate has a driver: $v_{low} = 0$, $v_{high} = V_{ref}$,
  $r_{out} = 100\,\Omega$, rise and fall 100 ps, and `c_load = 0` on every
  pin. The largest individual $RC$ product is
  $100\,\Omega \times 8\,\mathrm{pF} = 0.8\,\mathrm{ns}$.
- The comparator is a receiver on $q = V(in) - V(x)$ with equal thresholds
  at 0 V: its output is `1` while $V_{in} > V_x$ and `0` otherwise. Its
  glitch time and propagation delay are both zero.
- The input is $V_{in} = 0.5\,\mathrm{V}$, so $16\,V_{in}/V_{ref} = 4.44$ and
  the answer is code 4.

### 7.2 Digital partition

A register `dac[3:0]`, a flag `done`, inputs `clk`, `start` and `comp`. The
clock has a 20 ns period and its first rising edge at 10 ns. The `start`
input is high from tick zero. Use 1 fs digital precision and a stop time
of 100 ns, including all work due at that tick. The design holds `done`
and the result through the stop time. At each rising edge:

| Before the edge | At the edge |
|---|---|
| idle | `dac` takes the trial of bit 3: `1000` |
| trial of bit $i$ applied | `comp` is sampled: `1` keeps bit $i$, `0` clears it; the trial of bit $i-1$ is applied |
| trial of bit 0 applied | `comp` is sampled, `done` takes `1` |

The register breaks the loop at direct current, so there is a consistent
operating point (4.5): code 0, $V_x = 0$, `comp` is `1`.

### 7.3 What the oracle runs

Two decks over the same analog partition, each with explicit bridges:

- **Hosted Verilog.** The comparator is the analog-to-digital bridge with
  differential input, equal thresholds and 1 ps delays; the plates are
  driven by the digital-to-analog bridge with 100 ps ramps; the register is
  the same Verilog as iapyx runs, compiled by a libvvp Icarus and hosted by
  the co-simulation model with `delay=1p`.
- **Digital primitives.** The same bridges, and the register built from the
  oracle's own flip-flops and gates. It needs no second tool, so it is the
  deck CI runs if a libvvp Icarus is not provided (6.5).

### 7.4 Example timeline

The 1.8 V trace separates the sample taken at a clock edge from the analog
response to the new DAC code. The approximate crossing column is from
O11, the pinned ngspice analog replay. Each source ramps linearly at the
listed edge over 100 ps. The replay uses the network in 7.1, the operating
point as its initial state, an explicit differential `adc_bridge` with
zero thresholds and 1 ps delays, `.options reltol=1e-6 vntol=1e-8`, and
`.tran 10p 100n 0 10p`.

| Time | Comparator sampled | DAC after edge | $V_x$ settles near | Subsequent crossing and transition |
|---|---|---|---|---|
| 0 | | `0000` | 0 V | Initial value `1` |
| 10 ns | | `1000` | 0.9 V | 10.159 ns, `1` to `0` |
| 30 ns | `0` | `0100` | 0.45 V | 31.436 ns, `0` to `1` |
| 50 ns | `1` | `0110` | 0.675 V | 50.029 ns, `1` to `0` |
| 70 ns | `0` | `0101` | 0.5625 V | Holds `0` |
| 90 ns | `0` | `0100`, `done` becomes `1` | 0.45 V | 90.034 ns, `0` to `1` |
| 100 ns | | `0100`, `done` is `1` | 0.45 V | Holds `1` |

The 90 ns edge samples `0` while the plate is still at 0.5625 V. The plate
then drops toward 0.45 V and crosses below the 0.5 V input. The replay's
`eprint` timestamps are approximately 10.161, 31.444, 50.032 and 90.036 ns.
The decision margin is smallest at 50 ns (50 mV). The shortest interval
from a crossing to a sampling edge is about 18.56 ns, before the 50 ns
edge. Scaling the supply and the input together preserves the codes and
crossing directions for the 3.3 V variant.

### 7.5 What exposes a timing error

| Error | Seen in |
|---|---|
| A bridge input late by nearly a period: the next edge samples the stale comparator value | the per-edge samples, then the final code |
| A driver update late by nearly a period: the comparator is read before the converter settles | the per-edge samples, then the final code |
| A crossing quantised to analog points, with steps of tens of nanoseconds | the comparator's timestamps; with a larger step, the samples |
| A same-tick order other than 4.6 | nothing in this benchmark, by design; a scheduler unit test covers the order |
| A wrong ramp shape or a missing breakpoint at a ramp end | the waveforms of `x` and the plates under `capsaicin-diff` |

The digital partition is also checked alone: it runs in iapyx and in Icarus
with the comparator sequence replayed from the oracle's event log, and the
two event logs must agree exactly. That separates a digital defect from a
coupling defect before the loop is closed.

### 7.6 The fixture

One directory under `corpus/`, per benchmark:

| File | Content |
|---|---|
| `analog.sp` | The analog partition as capsaicin reads it, with the bridge instances |
| `sar4.v` | The digital partition, one source for iapyx and for the oracle |
| `manifest.toml` | The boundary of 5.3 |
| `oracle/` | The two oracle decks of 7.3, relative lower-case paths only (O10) |
| `expected/` | The coupled oracle's `eprint` event log, ramp starts, analog raw file and statistics, the waveform replay raw file, and the output of `tools/oracle/ngspice --version` with the identity of the Icarus build |
| `analytical.json` | The crossing times and settled values from the closed-form response, with the derivation beside them |
| `tolerances.toml` | The tolerances below |

Tolerances are derived, and each records what it is derived from:

- **Digital state.** The final `dac` and `done`, and the comparator value
  sampled at every edge: exact, four-state.
- **Event timestamps.** Use the four threshold crossings in order. Compute
  the reference on the coupled plate network with the specified piecewise
  linear sources, including the 1 TΩ leakage. Check capsaicin's comparator
  transition against that crossing within $\varepsilon_t+P$ (1 ps + 1 fs
  here). For the oracle comparison add 10 ps for the fourth `.tran`
  argument, 1 ps for the receiver delay, and the bound on the clock-to-ramp
  delay from the chosen oracle digital path. Record that delay bound from
  the deck's component delays. Check the start of each changed driver's
  source ramp against the clock edge that commands it. Capsaicin must
  start at that tick (4.3). The oracle must meet its path's delay bound.
- **Analog waveforms.** A permitted 1 ps shift can change a plate voltage
  by 6.6 mV during a ramp (O13). After the ramp-start checks pass, replay
  the oracle's DAC transitions on the 7.1 analog network, starting each
  changed bit's ramp at its corresponding capsaicin clock edge. Use the
  fixture's levels, durations and resistances and run the full sequence
  from the initial state. Compare the coupled capsaicin run's `x` and four
  plate voltages with this oracle replay by `capsaicin-diff` on the union
  of sample times. Start with relative tolerance $10^{-3}$ and absolute
  tolerance $10^{-4}\,\mathrm{V}$. The follow-on measures and commits the
  final bounds.
- **Counts.** Exactly four comparator transitions after initialisation
  through 100 ns, in the directions in 7.4. The initial `1` in the event
  log is the initial state. The post-`done` rise is the fourth transition.

**Pass** is all four holding. **Fail** names the first one broken, with the
expected and the observed values. Three negative controls must fail, each in
the row of 7.5 that names it: every bridge input delayed by one period; every
driver update delayed by one period; the bridge inputs quantised to analog
points 50 ns apart.

The reproducing command is recorded with the fixture:
`tools/oracle/ngspice -b oracle/<deck>` from the fixture directory, with the
environment a libvvp Icarus needs, from a pinned tool script that the
follow-on adds. The deck, the tolerances and the expected outputs are
committed together, as every differential test in this repository is.

## 8. Sequencing and follow-on work (D11)

No epic moves. The work is two blocked items inside phases that exist, plus
the benchmark that needs both.

| Stage | Where | Prerequisite |
|---|---|---|
| A. Transient analysis with breakpoints | capsaicin, [#12](https://github.com/2AMLogic/capsaicin/issues/12) phase 2, an item already in the epic's body | phase 1 of that epic |
| B. Intermediate representation, event queue, execution engine | iapyx, [#17](https://github.com/2AMLogic/iapyx/issues/17) phase 2, items already in the epic's body | phase 1 of that epic, the front end |
| C. Scheduler, receiver, bidirectional net, analytical tests, manifest and trace recorder; a release | cosim-bridge, its issues #7, #6, #8, #9, #3 | nothing outside that repository |
| D. The analog operations | capsaicin, [#12](https://github.com/2AMLogic/capsaicin/issues/12) phase 2, a new item: [#316](https://github.com/2AMLogic/capsaicin/issues/316) | A and C |
| E. The digital operations | iapyx, [#17](https://github.com/2AMLogic/iapyx/issues/17) phase 2, a new item: [iapyx #647](https://github.com/2AMLogic/iapyx/issues/647) | B and C |
| F. The fixture and the benchmark | capsaicin, inside #316 as its acceptance test | D and E. The hosted-Verilog oracle deck also needs a libvvp Icarus. Use the digital-primitives deck as the gate when libvvp is unavailable (6.5, 7.3). |

The two new items, #316 and iapyx #647, link each other and this
specification, and name their prerequisites.

- In capsaicin the filed epics keep their order: BSIM4
  ([#16](https://github.com/2AMLogic/capsaicin/issues/16)), sweeps
  ([#20](https://github.com/2AMLogic/capsaicin/issues/20)) and Verilog-A
  ([#24](https://github.com/2AMLogic/capsaicin/issues/24)) come first. D
  starts after A and does not delay them.
- In iapyx, E is a kernel capability. The VPI surface
  ([#21](https://github.com/2AMLogic/iapyx/issues/21)) is the other way a
  host program attaches to the kernel, and should be built on the same
  hooks, so that there is one mechanism and not two. E does not delay #21 or
  gate-level work
  ([#25](https://github.com/2AMLogic/iapyx/issues/25)).
- Stages D and E are independent of each other once C has landed: both are
  written against 5.2.

### 8.1 Out of scope

- Sweeps: a mixed-signal job in a corner or Monte Carlo sweep, where each
  variant has its own time steps ([`../sweeps.md`](../sweeps.md), section 6).
  This contract is one variant. A sweep needs a digital engine per variant
  and a decision on what is shared, and is a later design.
- The VPI route, and any route across a process boundary.
- Strength across the boundary, supply-tracking driver levels, real-number
  nodes, and multi-bit converter helpers.
- Any performance claim. None is made here.

### 8.2 What a review should check

- That 4.4, 4.6 and 4.7 together leave no path by which the digital engine
  observes a trial value or needs to roll back.
- That every oracle fact marked observed is one of 6.3, and every fact
  marked documented names its manual section.
- That no epic's order changes in section 8.

### 8.3 Open questions

1. **The dependency source (5.4).** Wait for a crates.io release of
   cosim-bridge, or let both engines take a git dependency pinned by commit
   and change the two licence gates. Recommended: the release; it keeps
   both gates as they are.
2. **The scheduler's alignment.** cosim-bridge's #7 is in progress and was
   written before this contract. Three points are to be reconciled there:
   that the crossing search is the analog engine's (4.4), that the coordinator
   tracks receiver deadlines and schedules a kernel wakeup (4.2), and that
   only initialisation repeats a settle at the same tick (4.5, 4.6).
3. **A libvvp Icarus in CI (6.5).** A pinned tool script in capsaicin, or a
   flag added to iapyx's oracle tool and taken by reference. Recommended:
   iapyx's tool, since it already builds that release.
4. **Verilog-AMS.** Its connect modules are the published standard for these
   bridges. They were not consulted; whether to align names and defaults
   with them is for the follow-on to decide after reading the standard.
