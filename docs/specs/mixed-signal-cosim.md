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
| D3 | Every time that crosses the boundary is an integer number of femtoseconds. | 3 |
| D4 | A digital event's time is an analog breakpoint: the analog lands on it exactly. | 4.3 |
| D5 | An analog-to-digital crossing cuts the analog step at the crossing time, found by interpolation. The digital event is at that time. | 4.4 |
| D6 | The digital engine is advanced only at committed analog times, so it never rolls back. An analog rejection is the analog engine's own and never crosses the boundary. | 4.7 |
| D7 | At a shared tick, bridge inputs run before the design's own events. A benchmark never depends on it. | 4.6 |
| D8 | Initialisation is a bounded fixed-point iteration between the operating point and the digital time-zero settle. | 4.5 |
| D9 | The oracle is the pinned ngspice: its built-in bridges, and for Verilog its co-simulation model hosting Icarus Verilog. Its analog-to-digital crossing is quantised to its analog time points, which sets the fixture's time tolerance. | 6 |
| D10 | The first benchmark is a 4-bit successive-approximation loop: final code exact, event timestamps within tolerance, analog waveforms by `capsaicin-diff`. | 7 |
| D11 | No epic is reordered. Two follow-on issues are blocked items inside phases that already exist. | 8 |

## 3. Time

**D3.** A tick is one femtosecond ($10^{-15}\,\mathrm{s}$), the finest
precision Verilog has. The analog engine keeps time as a real number of
seconds; the digital engine keeps it in the units of its design's precision.
Across the boundary both are ticks.

- A tick $\tau$ becomes an analog time as $\tau \times 10^{-15}$, computed as
  one multiplication. The analog engine must land on it by clipping its step,
  never by rounding the difference.
- An analog time $t$ becomes a tick as the nearest integer to
  $t \times 10^{15}$, an exact half going to the later tick. The result is
  never earlier than the last tick the digital engine has run, and never
  later than the tick of the step's end.
- When the digital design's precision is coarser than one femtosecond, the
  tick is then rounded to the nearest multiple of the precision in
  femtoseconds, the same way. A design must declare its timescale.
- The double format holds a femtosecond exactly up to about nine seconds of
  simulated time, so no rounding of the analog time is needed inside a run.

The run ends at a stop time $T_{stop}$ given in the manifest. When the
digital design finishes earlier, the run ends where the design finished.

## 4. The coupling model

### 4.1 Who owns time (D2)

A *coordinator* in cosim-bridge drives both engines. Between them it keeps
the **committed time** $T_c$: the latest time at which the analog solution,
the digital state and the values on every boundary port agree with each
other.

- The analog engine integrates under its own step control, as it does
  without a digital side.
- The digital engine is advanced only to a committed analog time, and never
  past it. Nothing on the digital side moves analog time.
- The digital engine is not woken at analog time points. It runs when its
  own schedule reaches an event, or when the analog side produces one.

### 4.2 The loop

One pass of the coordinator, from committed time $T_c$:

1. Let $\tau_d$ be the digital engine's next event time, or none.
   Let $t_{max}$ be the lesser of $\tau_d$ as an analog time and $T_{stop}$;
   with no digital event it is $T_{stop}$.
2. The analog engine advances towards $t_{max}$ (section 5.2) and stops at
   the earliest of: a watched crossing (4.4), $t_{max}$, $T_{stop}$, or its
   own failure. It commits its state where it stops.
3. At a crossing, the receiver that owns the watched threshold takes it
   (4.4 and 5.1); any other receiver change is deferred to the next pass.
4. Every receiver output that changed becomes a digital input update at the
   stop tick. The digital engine advances to that tick, running its events
   through all regions of the time step.
5. Every digital output port that changed is read and given to its driver
   (4.3), which stamps from this time on.
6. Both engines are now at one time. It is the new $T_c$, unless the pass
   left a second crossing, a timer expiry or a wakeup still due at that
   tick: then a **boundary round** repeats steps 3 to 5 there (4.6).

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

With a zero duration the target applies from the first point after $\tau$.
The solution at $\tau$ stays the left limit: the analog engine must not
re-solve at $\tau^{+}$.

### 4.4 Analog to digital: crossings (D5)

A receiver does not see analog time points. The coordinator registers a
**watch** with the analog engine for each threshold the receiver is waiting
for: a watched quantity $q$ (a node voltage, or the difference of two node
voltages), a threshold $V$ and a side. When an accepted trial step
$[t_n, t_{n+1}]$ reaches or passes $V$ from the other side, the step is
**cut**: a crossing is declared inside it and the analog lands on the
crossing time $t_c$.

- *When.* The check runs on a trial step that has converged at its end,
  before the local-error test: a step about to be cut is not worth testing
  for error, and the shortened step takes the test instead.

- *Upper crossing:* $q(t_n) < V \le q(t_{n+1})$. *Lower crossing:*
  $q(t_n) > V \ge q(t_{n+1})$. The sides follow the receiver's boundary rule
  (5.1): a value exactly at the lower threshold counts as below, exactly at
  the upper threshold as above.
- *Estimate.* The first estimate is linear interpolation between the two
  ends: $t^{(1)} = t_n + h\,(V - q(t_n)) / (q(t_{n+1}) - q(t_n))$.
- *Cut.* The cut inserts a breakpoint at $t^{(k)}$ and makes the engine
  retake the step from $t_n$ to that stop time, under the step-control rules
  of a rejected-step retry ([`xyce-transient.md`](xyce-transient.md),
  section 7). The landing point $t^{(k)}$ is solved, never interpolated.
- *Refine.* Let $v^{(k)} = q(t^{(k)})$. The search stops when
  $\lvert v^{(k)} - V \rvert \le \varepsilon_v$ or $v^{(k)}$ is on the far
  side. Otherwise $t^{(k+1)}$ is the secant estimate through the two most
  recent points on opposite sides. At most eight estimates are made; at the
  cap the crossing is declared at the last landing and the residual is
  written to the run record.
- *Crossing-time tolerance.* $\varepsilon_v$ defaults to the analog
  engine's own voltage convergence tolerance at the threshold,
  $\mathrm{reltol}\,\lvert V\rvert + \mathrm{vntol}$: a crossing located
  more exactly than the solution is not meaningful. The time uncertainty
  that follows is $\varepsilon_t = \varepsilon_v / \lvert\dot q\rvert$, plus
  one tick of rounding. A receiver may set $\varepsilon_v$ tighter; never
  looser than the default.
- *Several watches.* The earliest crossing wins; equal times are broken by
  watch index. The other watches stay armed and are examined again from the
  landing point.
- *Not a failure.* A cut is not a rejection: it does not count towards any
  failure limit and does not shrink the step the controller remembers.

The crossing becomes a digital input update at the tick of $t_c$, and the
receiver decides what value it carries (5.1): a hysteresis receiver changes
state at once; one with an unknown band or a glitch filter may defer.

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
   Outputs that change are delivered as input updates at tick zero, and the
   digital engine settles tick zero again.
5. If that changed any driver's port, go to 3.

The iteration is bounded by the round limit of 4.6. At the limit there is no
consistent initial state, and the run fails with that diagnosis. A loop of
combinational logic through the analog has none: the oracle refuses the same
loop (observation O4).

### 4.6 Simultaneous events and delta cycles (D7)

Several things can fall on one tick $\tau$: a digital event of the design, a
coordinator wakeup (5.1), one or more crossings that round to $\tau$, a ramp
end, the stop time.

- **Within the digital engine** nothing changes. `advance to` $\tau$ runs the
  time step's regions in the standard's order until the queue at $\tau$ is
  empty, so zero-delay feedback inside the digital partition is resolved by
  the digital engine alone, in delta cycles the analog side never sees.
- **Between the sides**, the order at $\tau$ is: the analog lands on $\tau$
  and commits; crossing and receiver outputs are delivered as input updates
  at $\tau$; the digital engine runs $\tau$, with those updates ahead of the
  design's own events at $\tau$; the drivers stamp from $\tau$. The analog
  side wins a tie because its value at $\tau$ exists at $\tau$.
- **Boundary rounds.** A pass can end with the analog still committed at a
  tick it was already at: a second crossing that rounds to the same tick, a
  receiver timer that expires there, or a wakeup due there. Steps 3 to 5
  then repeat at that tick. At most 32 boundary rounds run at one tick;
  beyond that the run fails with a convergence-limit diagnosis that names
  the tick, and never hangs.
- **A crossing at the landing time.** A step that ends exactly on $\tau$ and
  whose end value reaches a threshold declares the crossing at $\tau$, after
  a linear estimate strictly inside the step would have cut earlier.
- **Benchmark rule.** The order above is for determinism, not for physics: a
  transition that coincides with the edge that samples it is a setup
  violation in silicon. A benchmark must not place a bridge transition
  within its time tolerance of an edge that samples it, and the oracle's own
  order at one timestamp is neither documented nor probed (6.5).

### 4.7 Rejected steps, cuts and committed state (D6)

The question is whether the digital side can be advanced by an analog step
that is later rejected. Under this contract it cannot, by construction:

- **Ownership.** The analog engine owns every trial state and every
  rejection. It restores its own solution and history to $t_n$ and retries,
  as it does without a digital side. The digital engine owns nothing to
  restore, because it holds no trial state: it is advanced only by step 4 of
  the loop, after the analog has committed.
- **What is committed.** The analog state at $T_c$, the digital state at the
  tick of $T_c$, and the port values both sides read there. Trial values are
  never visible across the boundary: `read` returns committed values only.
- **What may be retracted.** Nothing. A crossing that is found in a trial
  step causes a cut before anything is delivered. A driver's ramp is a
  function of time with fixed parameters, so an analog retry after
  $T_c$ evaluates the same ramp at earlier times and needs no correction.
- **Bound of a rollback.** An analog rollback never goes behind $T_c$, and
  the digital engine's time never exceeds $T_c$. So a rejection after the
  digital side has reacted at $T_c$ costs analog work only.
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
| More than 32 boundary rounds at one tick, including at initialisation | failure: convergence limit, naming the tick |
| The analog engine's own failure (step too small, too many rejections) | the run fails with that diagnosis and $T_c$ |
| The digital design finishes (`$finish`) | the run ends at that tick after its time step completes, as the standard says |
| A driver receives `x` under the fault policy | failure: unknown logic value, naming the port and the tick |
| A `schedule`, `write` or `advance to` names a time before the engine's current time | rejected as a usage error, never silently ignored |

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
| Like edges of the receiver output | 920.8 ns, 1335.3 ns, 1749.8 ns: a period of 829.0 ns |

Under the contract the same loop gives, to first order: the analog lands on
the crossing at about 917.1 ns; the receiver's output rises at 918.1 ns; the
inverter's output falls at 919.1 ns; the ramp runs from 919.1 ns to 920.1 ns,
both ends solved points. Each half cycle is $405.5\,\mathrm{ns}$ of RC, the
2 ns of delay and about 0.5 ns for the ramp, so the period is about 815.9 ns.

The 13 ns between the two periods is the oracle's, not the contract's: its
receiver reacts at its next analog point, 2.5 to 3.5 ns after each crossing,
so its waveform overshoots each threshold by about 1 to 1.5 mV before the
driver answers, and each millivolt of overshoot costs 1.7 to 2.5 ns. A
comparison of periods between the two therefore needs a tolerance that
covers the oracle's largest analog step, or an oracle run whose largest step
is bounded (6.4).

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
| `r_out_low`, `r_out_high` | Output resistance for `0` and for `1` |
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

The output rule, on the solved values only:

- at or below $v_{il}$: `0`; at or above $v_{ih}$: `1`;
- strictly inside the band: with `t_x_grace` absent, the previous value;
  with a duration, the previous value until it elapses, then `x`; with zero,
  `x` at once;
- with $v_{il} = v_{ih}$ there is no band and the receiver is a comparator;
- before the first excursion out of the band the output is `x`.

A timer of the receiver (`t_x_grace`, `t_glitch`, `delay`) is a coordinator
wakeup scheduled on the digital engine, so the analog lands on its deadline
and no crossing or timer is ever missed between analog points. A receiver
whose timers can change its output must always have a wakeup outstanding.

**Bidirectional net** (open-drain, tri-state). A driver and a receiver on
one analog node. The digital side sees two ports: a drive output and a sense
input. Because they are distinct, the bridge never feeds a port its own
driven value, and electrical resolution is left to the analog solution: the
receiver watches the node. That is how a tri-state net is written in
Verilog, so no new rule is needed.

**Four-state mapping.**

| Digital | Driver stamps | From the analog side |
|---|---|---|
| `0` | $v_{low}$ through $r_{out\_low}$, after a fall ramp | value at or below $v_{il}$ |
| `1` | $v_{high}$ through $r_{out\_high}$, after a rise ramp | value at or above $v_{ih}$ |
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
| next event time | | tick, or none | The earliest time after the current one with a pending event: the design's own, or a wakeup |
| schedule wakeup | tick, wakeup | | A coordinator-owned event, not before the current time; the engine runs it like any other and the coordinator's callback runs then |
| advance to | tick $\tau$ | running, or finished | Runs every event with time at or before $\tau$, each time step through its regions in the standard's order; returns with the current time at $\tau$; if the design finished, stops there and says so |
| read port | port | `0`, `1`, `x` or `z` | The settled value at the current time, after strength resolution |
| write port | port, value, tick $\tau$ | | An input update at $\tau$, not before the current time; of the events at $\tau$, input updates run first |

**Analog side (capsaicin).**

| Operation | Given | Returns | Contract |
|---|---|---|---|
| add breakpoint | time $t$ | | The integration lands on $t$ by clipping the step and restarts after it |
| watch | quantity, threshold, side | watch id | From the committed time on, a step that reaches or passes the threshold from the other side is cut at the crossing (4.4) |
| withdraw watch | watch id | | |
| advance to | time $t_{max}$ | stopped at $t_{max}$; or at a crossing, with the watch id, the time and the solved value; or finished; or failed | Integrates under its own step control, never beyond $t_{max}$, and commits its state where it stops |
| read | quantity | value | At the committed time only |
| drive | driver, ramp from the committed time to an end time, with its two stamps | | Replaces what the driver stamps from the committed time; adds breakpoints at the start and the end (4.3) |
| notifications | step accepted, step rejected, restart, cut | | Synchronous calls to the coordinator, which may add breakpoints and withdraw watches in them but may not read quantities or drive. Each carries time, step size and order; a rejection also its cause. The run record counts them |

**What the coordinator guarantees.** It calls `advance to` on the digital
engine only for a tick at or before the analog engine's committed time; it
writes a port only at the current tick or later; it keeps exactly one watch
per threshold a receiver waits for; it keeps a wakeup outstanding whenever a
receiver timer is pending; and it writes a run record with the counts of
accepted steps, rejections, cuts, breakpoints and boundary rounds.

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
| stop time | $T_{stop}$ |
| supplies | Name, positive and negative analog node, and nominal span, for each supply a receiver's thresholds refer to |
| ports | Digital port and bit slice; direction: to analog, to digital, or both; the analog node or node pair; the driver or receiver parameters; a declared power-on value, if any |
| limits | The round limit, if not the default |

It is validated before either engine starts: thresholds in order, durations
and resistances not negative, one driver per analog node unless the port is
bidirectional, matching widths. cosim-bridge's issue #3 specifies the file.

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
- The oracle wrapper adds `-n`, so the start-up file that would load the
  code models is never read. It is not needed: an `A` device runs with no
  `codemodel` line at all (observed, O1). A fixture deck must carry none: a
  deck that adds one exited with a segmentation fault, status 139, on both
  runs (O2), and the cause was not investigated.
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

Each deck was run once through `tools/oracle/ngspice -b` unless said.

| | Deck | Result |
|---|---|---|
| O1 | An analog code model (a gain of 2), no `codemodel` line | Runs; `v(out)` is 2.0 V |
| O2 | O1 plus a `codemodel` line | Segmentation fault, status 139, both runs, no output |
| O3 | P1 with `in_low=0.4 in_high=0.6`, the plain band | The receiver's output becomes unknown at 515.8 ns, when the node passes 0.4 V, and stays unknown: the driver's mid-rail level is inside the band |
| O4 | The O3 deck without `uic`, so with its operating point computed | Fails: "Too many analog/event-driven solution alternations", "iteration limit reached" |
| O5 | P1 as written, from initial conditions | The table in 4.9; statistics: 0 timestep backups |
| O6 | P2, points every 40 ns: 480 ns, 520 ns | Output `1` at 520 ns plus the 1 ps delay |
| O7 | P3, points every 40 ns: 460 ns, 500 ns, 540 ns | Output `1` at 500 ns plus the 1 ps delay |
| O8 | P1, analog points at the first switch | A point at the ramp's start; the ramp's end is not a point |
| O9 | P4, a Verilog inverter hosted by the oracle | Output `1` at 1.0 ns (the model's delay); `0` at 1507 ns after the input rose at 1506 ns; statistics: 1 timestep backup, no effect on the outputs |
| O10 | P4 with an absolute path containing capital letters in `lib_args` | The path reached the shim lower-cased and the engine library was not found; with a lower-case working directory and the module's full lower-case path it loaded |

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
  oracle's own choice: 40 ns in O6. The contract lands on the crossing, so
  the two agree on a timestamp only to within the oracle's largest step.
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
  With the bottom plates settled, $V_x = V_{ref}\,\mathit{code}/16$.
- Each bottom plate has a driver: $v_{low} = 0$, $v_{high} = V_{ref}$,
  $r_{out} = 100\,\Omega$, rise and fall 100 ps. The largest time constant is
  $100\,\Omega \times 4\,\mathrm{pF} = 0.4\,\mathrm{ns}$.
- The comparator is a receiver on $q = V(in) - V(x)$ with equal thresholds
  at 0 V: its output is `1` while $V_{in} > V_x$. It has no delay.
- The input is $V_{in} = 0.5\,\mathrm{V}$, so $16\,V_{in}/V_{ref} = 4.44$ and
  the answer is code 4.

### 7.2 Digital partition

A register `dac[3:0]`, a flag `done`, inputs `clk`, `start` and `comp`. The
clock has a 20 ns period and its first rising edge at 10 ns; `start` is high
from tick zero. At each rising edge:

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

Crossing times are first-order: the response to a 100 ps ramp, about a step
delayed by 50 ps.

| Time | Digital | $V_x$ settles to | Comparator |
|---|---|---|---|
| 0 | `dac` 0000, `comp` 1 | 0 V | 1 |
| 10 ns | `dac` takes `1000` | 0.9 V | 1 to 0 at about 10.4 ns |
| 30 ns | samples 0: bit 3 cleared; takes `0100` | 0.45 V | 0 to 1 at about 30.7 ns |
| 50 ns | samples 1: bit 2 kept; takes `0110` | 0.675 V | 1 to 0 at about 50.1 ns |
| 70 ns | samples 0: bit 1 cleared; takes `0101` | 0.5625 V | 0 |
| 90 ns | samples 0: bit 0 cleared; `dac` is `0100`, `done` takes 1 | 0.45 V | 0 |

Result `0100`. The smallest decision margin is 50 mV, at 50 ns, against
analog settling to one part in $10^{20}$; the comparator's shortest quiet
time before an edge is 19 ns.

### 7.5 What exposes a timing error

| Error | Seen in |
|---|---|
| A bridge input late by nearly a period (19 ns here): the next edge samples the stale comparator value | the per-edge samples, then the final code |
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
| `expected/` | The oracle's event log from `eprint`, its analog nodes as a raw file, its statistics block, and the output of `tools/oracle/ngspice --version` with the identity of the Icarus build |
| `analytical.json` | The crossing times and settled values from the closed-form response, with the derivation beside them |
| `tolerances.toml` | The tolerances below |

Tolerances are derived, and each records what it is derived from:

- **Digital state.** The final `dac` and `done`, and the comparator value
  sampled at every edge: exact, four-state.
- **Event timestamps.** Each comparator transition against the analytical
  time, within the crossing-time tolerance of 4.4 plus one tick; and against
  the oracle's, within the oracle's largest analog step plus its 1 ps delay.
  The oracle deck bounds its largest step with the fourth `.tran` argument,
  to 10 ps, so the second tolerance is 11 ps plus the first.
- **Analog waveforms.** `x` and the four plates by `capsaicin-diff` on the
  union of sample times: a relative tolerance of $10^{-3}$ and an absolute
  $10^{-4}\,\mathrm{V}$ to start, tightened or justified by the follow-on's
  measurements and then committed.
- **Counts.** The number of comparator transitions: exact.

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
| F. The fixture and the benchmark | capsaicin, inside #316 as its acceptance test | D, E and a libvvp Icarus (6.5) |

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
   that the crossing search is the analog engine's (4.4), that receiver
   timers are digital wakeups (5.1), and the order at a shared tick (4.6).
3. **A libvvp Icarus in CI (6.5).** A pinned tool script in capsaicin, or a
   flag added to iapyx's oracle tool and taken by reference. Recommended:
   iapyx's tool, since it already builds that release.
4. **Verilog-AMS.** Its connect modules are the published standard for these
   bridges. They were not consulted; whether to align names and defaults
   with them is for the follow-on to decide after reading the standard.
