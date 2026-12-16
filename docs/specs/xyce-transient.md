# Xyce transient integration: behavioural specification

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437 (2026-12-07)
Licence:   GPL (see the Xyce row in ../sources.md for the version)
Read on:   2026-12-16
Scope:     Transient analysis time integration: DAE form, methods and orders, LTE estimate and norm, step and order control, rejection, breakpoints, start-up, output interpolation, options and defaults
```

This document describes what the reference simulator does during a `.TRAN`
analysis, in prose and mathematics. It is organised by behaviour. Where the
reference's documentation and its observed implementation disagree, both are
stated and the disagreement is flagged. Where the reading left something
unresolved, that is said explicitly.

Notation: $t_n$ is the last accepted time point, $h$ the step being attempted
($t_{n+1} = t_n + h$), $h_1 = t_n - t_{n-1}$ the last accepted step and
$h_2 = t_{n-1} - t_{n-2}$ the one before it. $x$ is the full solution vector
(node voltages and every branch-current unknown), $N$ its length.

---

## 1. The equation being integrated

The circuit is held as a differential-algebraic system in charge form:

$$\frac{d}{dt}\,q(x) + f(x) - b(t) = 0$$

- $q(x)$: the vector of charges and fluxes each device contributes to each
  equation row (capacitor charge, inductor flux in a branch row, device
  terminal charges).
- $f(x)$: the static (resistive) contributions, including device currents.
- $b(t)$: the independent excitations (sources).

Every device supplies, at the trial solution, $q$, $f$, $b$ and the two
Jacobians $\partial q/\partial x$ and $\partial f/\partial x$. The integration
method never sees a "companion model" per element; it combines these vectors
and matrices into one residual and one Jacobian for Newton. The same device
contributions therefore serve DC (where the $q$ term is dropped), transient
under any method, and the switch between methods at a breakpoint.

When device voltage limiting moved the expansion point during Newton, the
devices also return the products $(\partial q/\partial x)\,\Delta v_{lim}$ and
$(\partial f/\partial x)\,\Delta v_{lim}$; these are added to the residual with
the same coefficients the method applies to $\partial q/\partial x$ and
$\partial f/\partial x$ (section 2), so the linearisation stays consistent with
the limited point.

## 2. Integration methods and their discrete equations

Two user-selectable families exist, each running at order 1 or 2 only.

| Netlist setting | Family | Orders used |
|---|---|---|
| `METHOD=TRAP` (or `TRAPEZOIDAL`, or `7`), the default | Variable-order trapezoid | 1 (backward Euler) and 2 (trapezoid) |
| `METHOD=GEAR` (or `8`) | Variable-order BDF ("Gear") | 1 (backward Euler) and 2 (BDF2) |

Higher orders are not available: the maximum order is clamped to 2 and the
minimum to at least 1; if the requested minimum exceeds the maximum, the
minimum is lowered to the maximum.

Combinations the documentation tabulates:

| Wanted | Setting |
|---|---|
| Backward Euler only | `METHOD=TRAP MAXORD=1` |
| BE/trapezoid mixed (default) | `METHOD=TRAP` |
| Trapezoid as much as possible | `METHOD=TRAP MINORD=2` |
| BE/BDF2 mixed | `METHOD=GEAR` |
| BDF2 as much as possible | `METHOD=GEAR MINORD=2` |

Even with `MINORD=2`, the first steps after the start and after every
breakpoint are taken at order 1 (section 6.3).

### 2.1 Order 1 (both families): backward Euler

Residual at the trial $x_{n+1}$:

$$r = \frac{q(x_{n+1}) - q_n}{h} + f(x_{n+1}) - b(t_{n+1})$$

Jacobian:

$$J = \frac{1}{h}\frac{\partial q}{\partial x} + \frac{\partial f}{\partial x}$$

### 2.2 Order 2, trapezoid family

$$r = \frac{q(x_{n+1}) - q_n}{h} + \tfrac12\big[f(x_{n+1}) - b(t_{n+1})\big] + \tfrac12\big[f_n - b_n\big]$$

$$J = \frac{1}{h}\frac{\partial q}{\partial x} + \tfrac12\frac{\partial f}{\partial x}$$

The term $f_n - b_n$ is the static part evaluated at the converged solution of
the step that ended at $t_n$. It is recorded when a step is accepted, but only
if the order chosen for the next step is 2 (it is not needed otherwise). The
residual is scaled so that its $q$ term has coefficient $1/h$ (not $2/h$); the
scaling matters when comparing residual norms or Newton tolerances with
another simulator.

### 2.3 Order 2, BDF family (variable-step BDF2)

With step ratio $\omega = h/h_1$:

$$r = \frac{\alpha_0\, q(x_{n+1}) + \alpha_1\, q_n + \alpha_2\, q_{n-1}}{h} + f(x_{n+1}) - b(t_{n+1})$$

$$\alpha_0 = \frac{1+2\omega}{1+\omega},\qquad \alpha_1 = -(1+\omega),\qquad \alpha_2 = \frac{\omega^2}{1+\omega}$$

(at constant step: $3/2,\,-2,\,1/2$).

$$J = \frac{\alpha_0}{h}\frac{\partial q}{\partial x} + \frac{\partial f}{\partial x}$$

### 2.4 Derived time derivatives reported to the user

Device "lead" currents (the current a user prints through a capacitor-like
element) and device-internal state derivatives are reconstructed from the
stored charge with the same method the step used:

- order 1: $\dot q_{n+1} = (q_{n+1} - q_n)/h$
- trapezoid order 2: $\dot q_{n+1} = \frac{2}{h}(q_{n+1} - q_n) - \dot q_n$

The trapezoid form propagates any error in $\dot q_n$ with alternating sign,
so printed capacitor currents can show the characteristic point-to-point
ringing even when node voltages look smooth. The documentation warns of this
ringing and recommends Gear or tighter tolerances.

## 3. Predictor

Before each Newton solve a predicted solution $x^{(0)}_{n+1}$ is formed; it is
both the Newton starting point and the reference for the error estimate.

**Trapezoid family.** The predictor works on backward differences
$\Delta_n = x_n - x_{n-1}$, $\Delta_{n-1} = x_{n-1} - x_{n-2}$:

- order 1: linear extrapolation, $x^{(0)} = x_n + \frac{h}{h_1}\Delta_n$
- order 2: a variable-step second-order Adams-Bashforth form using the two
  difference slopes,
  $x^{(0)} = x_n + \left(r + \tfrac{r^2}{2}\right)\Delta_n - \frac{h^2}{2 h_1 h_2}\Delta_{n-1}$,
  with $r = h/h_1$ (constant step: $x_n + \tfrac32\Delta_n - \tfrac12\Delta_{n-1}$).

Only the solution is extrapolated; the predicted charge used for bookkeeping
is simply $q_n$.

**BDF family.** The predictor is the Lagrange polynomial of degree $k$
(the current order) through the last $k+1$ accepted points, evaluated at
$t_{n+1}$: linear through $(t_{n-1},x_{n-1}),(t_n,x_n)$ at order 1, quadratic
through three points at order 2. Both $x$ and $q$ are extrapolated this way.

**Right after a restart** (the start of transient or a breakpoint) the history
is reset so that the predictor is constant: $x^{(0)} = x_n$.

The predictor coefficients are recomputed on every attempt, including retries
after a rejection, from the step actually being attempted; a rejection rolls
the step-history bookkeeping back by one so the retry uses the same past.

## 4. Local truncation error estimate

### 4.1 The estimate

After Newton converges, the correction $d = x_{n+1} - x^{(0)}_{n+1}$ (corrector
minus predictor) is formed, and the scaled estimate

$$E = c_k \cdot \lVert d \rVert_w$$

is compared with 1. The step's error test passes when $E \le 1$.

The constant $c_k$ depends on family and order:

| Family, order | $c_k$ |
|---|---|
| either, order 1 | $\dfrac{h}{h + h_1}$ |
| trapezoid, order 2 | $\dfrac{1}{3}\cdot\dfrac{h}{h + h_1}$ |
| BDF, order 2 | $\dfrac{h}{h + h_1 + h_2}$ |

At constant step these are $1/2$, $1/6$ and $1/3$. Only the solution
correction enters the accept test; a weighted norm of the charge correction is
also computed but does not decide acceptance.

### 4.2 The weighted norm

$$\lVert d \rVert_w = \sqrt{\frac1N\sum_{i=1}^{N}\left(\frac{d_i}{w_i}\right)^2}$$

with $N$ the full number of unknowns, and per-unknown weights

$$w_i = \mathrm{RELTOL}\cdot \mathrm{ref}_i + \mathrm{ABSTOL}.$$

The weights are refreshed once per attempted step, at the predictor, from the
solution at $t_n$ (the start of the step, not the trial point). The reference
$\mathrm{ref}_i$ is selected by `NEWLTE`:

| `NEWLTE` | $\mathrm{ref}_i$ |
|---|---|
| 0 | $\lvert x_{n,i}\rvert$, the unknown's own magnitude now (strictest, rarely used) |
| 1 (default) | $\max_j \lvert x_{n,j}\rvert$, the largest magnitude of any unknown now, the same for all $i$ |
| 2 | the largest magnitude any unknown has had at any earlier step start (a running maximum, never decreasing), the same for all $i$ (loosest) |
| 3 | the running maximum of $\lvert x_{\cdot,i}\rvert$ over past step starts, per unknown |

Any other value of `NEWLTE` is a user error.

Consequences worth noting:

- Branch-current unknowns are in the norm by default, with the same weights
  as voltages. Under `NEWLTE=1` a current unknown of a few milliamps in a
  circuit with volt-scale nodes is weighted by roughly $\mathrm{RELTOL}\cdot
  V_{max} + \mathrm{ABSTOL}$, i.e. it is loosely controlled.
- `MASKIVARS=1` excludes current unknowns. Devices may also mask their own
  internal unknowns. A masked unknown gets an effectively infinite weight, so
  it contributes zero, but it **still counts in $N$**, which lowers the RMS of
  the remaining unknowns. A circuit with many masked unknowns is therefore
  controlled more loosely than the same circuit without them.
- The time-integration `RELTOL` and `ABSTOL` are set under
  `.OPTIONS TIMEINT` and are separate from the nonlinear solver's tolerances
  under `.OPTIONS NONLIN-TRAN`; the documentation recommends setting both
  pairs equal.

### 4.3 When the error test is applied

| Situation | Error test applied? |
|---|---|
| The very first transient step (from the operating point or the UIC state) | No: Newton success alone accepts it |
| The first step after any later breakpoint, `NEWBPSTEPPING=1` (default) | Yes |
| The first step after any later breakpoint, `NEWBPSTEPPING=0` | No |
| `TESTFIRSTSTEP=1` | Always, including the very first step |
| Newton failed | Not computed; the step is rejected |
| The attempted step is below a user `DTMIN` | No: Newton success alone accepts it |
| `ERROPTION=1` | The estimate is computed but ignored (section 8) |

## 5. Step-size and order selection after an accepted step

All ratios below are new step over the step just taken.

### 5.1 Candidate ratio

$$\rho = \left(\frac{0.5}{E + 10^{-4}}\right)^{1/(k+1)}$$

where $k$ is the order used (the target error is half the tolerance; the
$10^{-4}$ guards against division by zero).

### 5.2 Order raise (both families)

Order changes only upward on success and only from 1 to 2:

1. If at least two steps have been accepted since the last restart, the
   maximum order is 2 and the step just taken was order 1, the order is
   tentatively raised to 2 and $\rho$ is recomputed with exponent $1/3$ using
   the same $E$.
2. If that recomputed $\rho \le 1.05$, the order falls back to the minimum
   order (1 by default, 2 under `MINORD=2`).

Once at order 2, the order stays there through successful steps; it drops only
on a rejection (section 7) or a restart (section 6). There is no
success-path test that lowers the order.

### 5.3 Step update with a dead band

| $\rho$ | New step |
|---|---|
| $\rho \ge 2$ | $2h$ (growth is capped at doubling per step) |
| $1 < \rho < 2$ | $h$ (unchanged: a dead band that avoids constant small changes) |
| $\rho \le 1$ | $\max(0.25,\min(0.9,\rho))\cdot h$ |

The result is then clamped to $[h_{min}, h_{max}]$ (section 9) and, if it would
step past the next stop time (the next breakpoint, pause point or final time),
cut to land exactly on it. When such a cut happens, the uncut proposal is
remembered for use after the breakpoint (section 6.2).

If the remaining distance to the stop time is already below $h_{min}$, the
step is left unchanged rather than set to a near-zero value.

## 6. Start of transient and breakpoint restarts

### 6.1 Initial state

- Without `UIC`/`NOOP` on the `.TRAN` line, a dedicated operating point is
  computed first (sources at their $t=0$ values, which may differ from their
  DC values). `.IC` and `.NODESET` values participate in this calculation.
- With `UIC` or `NOOP` (synonyms), Xyce skips the operating point. Unspecified
  unknowns start at zero. The `.IC` statement sets node voltages. A device's
  `IC=` parameter sets the quantity defined for that device. For example, on
  Xyce 7.10.0, `L1 n 0 1m IC=1` in parallel with `R1 n 0 1` under
  `.TRAN 1u 1m UIC` gave $I(L1)=1$ A at $t=0$.
- The history is made constant at the initial state.

### 6.2 Step size at a restart

A restart happens at $t=0$ and at every breakpoint reached. Let
$T_{stop}$ be the next stop time after the current time $t$.

- **At the analysis start:**
  $h_0 = \min\big(\mathrm{TSTEP},\ \mathrm{RESTARTSTEPSCALE}\cdot(T_{stop} - t)\big)$,
  with `RESTARTSTEPSCALE` = 0.005, i.e. 1/200 of the time to the first
  breakpoint, then clamped to $[h_{min}, h_{max}]$. The documentation states
  the same rule (smallest of the initial-step argument, the step ceiling and
  1/200 of the time to the next breakpoint). The method also has a
  rate-based candidate $\sqrt2 / (2\,\lVert\Delta q\rVert)$ using a weighted norm
  of the last charge change; in the default flow that change is zero at the
  start, so the candidate is inactive. Whether it becomes active in repeated
  runs (for example `.STEP`) was not resolved.
- **At a later breakpoint, trapezoid family:**
  $h = \min\big(h_{last},\ 0.1\cdot\min(h_{saved},\ T_{stop} - t)\big)$, where
  $h_{last}$ is the step that landed on the breakpoint and $h_{saved}$ the uncut
  proposal remembered in section 5.3. Then clamped to $[h_{min}, h_{max}]$.
- **At a later breakpoint, BDF family:** the same without the
  $\min(h_{last},\cdot)$, i.e. $h = 0.1\cdot\min(h_{saved},\ T_{stop} - t)$.
- `TSTEP` (the first `.TRAN` argument) only enters at the analysis start. A
  non-positive `TSTEP` is replaced by $10^{-10}$ s.

### 6.3 What a restart resets

- Order returns to 1 regardless of `MINORD`.
- The count of steps since restart returns to 0, so order 2 is not attempted
  until two steps have been accepted.
- The history is reset so the next predictor is constant (section 3); the
  trapezoid family's stored $f_n - b_n$ is not used until order 2 is reached.
- Under `MINTIMESTEPSBP` (section 9), a new per-segment step ceiling is set.

### 6.4 Breakpoints

**Sources of breakpoints:**

- the analysis start, and the output start time `TSTART` if it lies strictly
  inside $(0, \mathrm{TSTOP})$;
- the final time `TSTOP`, always the last breakpoint;
- user times: `.OPTIONS TIMEINT BREAKPOINTS=t1,t2,...` (added to, not
  replacing, the internal ones);
- output times: `.OPTIONS OUTPUT OUTPUTTIMEPOINTS=...` makes each listed time a
  breakpoint, so those outputs are computed points, not interpolated;
- devices. They are asked for their breakpoints after every accepted step.
  A `PULSE` source reports its delay, rise end, width end and fall end for the
  current period, and when periodic also the corners of the next period and
  the start of the period after that. A non-repeating `PWL` source reports all
  its corner times once (shifted by its delay); a repeating one reports the
  corners of its current repetition. Devices whose parameters depend on
  expressions can report discontinuities of those parameters. A device option
  exists to turn PWL breakpoints off.

**Bookkeeping:**

- Breakpoints are kept sorted and unique. Two times are equal when they differ
  by at most a tolerance $\tau = 2 h_{min}$, where $h_{min}$ is the floor of
  section 9 at the time of the update (relative to time: about
  $4\times10^{-14}\,t$). Breakpoints before the last accepted time are
  discarded; device breakpoints beyond `TSTOP` are ignored.
- The stop time for a step is the first breakpoint strictly later than the
  current time (beyond tolerance). If the stop time found right after a
  restart coincides with the old one within tolerance, the next one is taken
  instead, which protects against re-hitting the same point by round-off.
- A step is clipped to land exactly on the stop time (section 5.3), and a
  rejected-step retry is clipped the same way.
- After an accepted step, if the time is within $\tau$ of the stop time and not
  within $\tau$ of `TSTOP`, the next step is a restart (section 6.2).

**Behaviour the user sees:** source edges always appear as computed time
points; the step after a restart is sized by the rule of section 6.2 and
regrows at most by doubling; a periodic `PULSE` produces at least two restarts
per period. The step that lands on a corner can itself be much shorter than
its predecessor, because it is clipped to the stop time, so the sizes of the
steps either side of a corner are not a reliable signature of a restart.

`BPENABLE=0` (a debugging option) disables breakpoints, leaving only the pause
and final times as stop times.

## 7. Step rejection and retry

A step is rejected when Newton fails or, where it is applied, when $E > 1$.
The solution and history are restored to $t_n$ and the step is retried at the
same $t_n$ with a smaller step. Counting rejections in a row at one time point
as $m$ (reset by any acceptance):

| Cause | New step | Order |
|---|---|---|
| Newton failed (any $m$) | $h/8$ | minimum order |
| Error test failed, $m = 1$, trapezoid | $\max(0.25,\min(0.9,\rho))\,h$ with $\rho$ from section 5.1 using the minimum order's exponent | minimum order |
| Error test failed, $m = 1$, BDF | the same clamp, but using the current order's exponent | unchanged |
| Error test failed, $m \ge 2$ | $0.25\,h$ | minimum order |

The new step is then clamped to $[h_{min}, h_{max}]$ and to the stop time.

**Failure exits:**

- **Step too small.** If after a rejection the step is at or below the floor
  $h_{min}$ (section 9), the analysis stops with a "time step too small"
  failure. Because the floor is proportional to the current time, it is zero
  at $t=0$, and this exit cannot trigger there.
- **Too many failures.** The fifteenth rejection in a row at one time point is
  a fatal error, whatever the step size. This applies in the LTE mode only.
- `MINTIMESTEPRECOVERY=n` (deprecated): instead of stopping at the floor, up to
  $n$ times, retake the step size that had the smallest estimate among the
  rejected attempts and accept it if Newton converges at all.
- `PASSNLSTALL=1` (dangerous, off by default): when a step fails with a
  stalled Newton or an over-large update and the step is below $4 h_{min}$,
  accept it anyway with a warning.

**Soft Newton outcomes.** Newton's own result codes decide what counts as a
Newton failure. `NLSMALLUPDATE` (default on) treats a stall with tiny updates
as converged and leaves the decision to the error test; `NLNEARCONV` (default
off, although the option table's prose calls it on) does the same for
"nearly converged". `MAXSTEP` (`.OPTIONS NONLIN-TRAN`, default 20 Newton
iterations per step) and `DELTAXTOL` (default 0.33, the threshold for the
nonlinear solver's weighted update norm) govern the per-step Newton solve.
That norm takes its relative and absolute tolerances from
`.OPTIONS NONLIN-TRAN` (`RELTOL`, `ABSTOL`), not from the time-integration
tolerances of section 4.2; setting the two pairs differently changes Newton's
stopping test independently of the error test. See the nonlinear solver
documentation.

## 8. The non-LTE strategy (`ERROPTION=1`)

An alternative step control driven by Newton iteration counts, intended to be
paired with an explicit step ceiling:

- Acceptance: Newton success alone. With `TIMESTEPSREVERSAL=1`, a step whose
  Newton used more than `NLMAX` iterations is also rejected.
- After an accepted step with $n$ Newton iterations: step $\times 2$ if
  $n \le \mathrm{NLMIN}$ (the comparison includes equality, although the
  documentation says "below"), step $\times 1/8$ if $n > \mathrm{NLMAX}$,
  unchanged otherwise. Defaults `NLMIN`=3, `NLMAX`=8; `NLMIN > NLMAX` is a user
  error.
- After a rejection: step $\times 1/8$; there is no fifteen-failure limit.
- Order goes to 2 after two accepted steps since restart (if allowed) and
  stays there; the documentation describes this as trapezoid almost
  everywhere, BE only at breakpoints.
- Setting `ERROPTION=1` switches on the per-segment ceiling of section 9 even
  if `MINTIMESTEPSBP` is not given, so there are at least 10 steps between
  breakpoints by default.

## 9. Step bounds

**Floor.** $h_{min} = 10 \cdot \varepsilon \cdot t$ with
$\varepsilon = 2\times10^{-15}$, i.e. $h_{min} = 2\times10^{-14}\,t$, recomputed
after each accepted step from the time at the start of that step. It is zero
at $t = 0$. A user `DTMIN` does not raise this floor; it only disables the
error test for steps smaller than it (section 4.3).

**Ceiling.** Recomputed at the start and after every accepted step, as the
minimum of:

1. If `DTMAX` (fourth `.TRAN` argument) or `DELMAX` is given:
   $\min(\mathrm{DTMAX}, \mathrm{DELMAX})$ (an absent one counts as
   $10^{99}$). Otherwise $0.1\cdot(\mathrm{TSTOP} - t_0)$ with $t_0 = 0$.
2. The value of a time-dependent ceiling expression on the `.TRAN` line,
   `{schedule(t0, dt0, t1, dt1, ...)}`: ceiling $dt_i$ while
   $t_i \le t < t_{i+1}$; a zero or negative $dt_i$ means no ceiling. Only the
   ceiling argument may be time-dependent; a second time-dependent argument is
   a user error.
3. The per-segment ceiling $(T_{stop} - t_{restart})/\mathrm{MINTIMESTEPSBP}$,
   set at each restart, if `MINTIMESTEPSBP` was given or `ERROPTION=1`.
4. The smallest ceiling any device requests (on by default; `USEDEVICEMAX=0`
   turns this off). A `PULSE` source requests $0.1\cdot\mathrm{TD}$ while
   still inside its delay and $0.1\cdot\mathrm{PER}$ afterwards; a request of
   zero or less is ignored. Delay and transmission-line devices also request
   ceilings.
5. `DTMAX` again, if given (so a user `DTMAX` always wins over anything
   larger).

A non-positive final ceiling is a fatal internal error.

**Documentation disagreements on the ceiling (flagged):**

- The `.TRAN` reference says the default ceiling is
  $(\mathrm{TSTOP} - \mathrm{TSTART})/10$. In the implementation the
  subtracted time is the analysis start (zero), not the output start `TSTART`.
- The same page says the default ceiling is adjusted automatically to give at
  least ten steps between breakpoints. In the implementation that ceiling
  exists only when `MINTIMESTEPSBP` is set explicitly (its default value 10
  then applies) or under `ERROPTION=1`. With default options there is no
  per-segment ceiling.

## 10. Time loop, end condition and the meaning of the `.TRAN` arguments

`.TRAN TSTEP TSTOP [TSTART [DTMAX]] [NOOP|UIC] [{schedule(...)}]`

- `TSTEP`: an upper bound on the very first step (section 6.2). Section 11
  describes how Xyce selects output times.
- `TSTOP`: the end. `TSTOP` must be positive and greater than `TSTART`, and
  `TSTART` must not be negative, or the analysis is rejected.
- `TSTART`: output suppression before it; simulation always starts at 0.
- `DTMAX`: the step ceiling (section 9).
- All four may be parameter expressions; they are re-evaluated per `.STEP`
  iteration.

Per accepted step, in order: device breakpoints and the device ceiling are
gathered, the floor is updated, the stop time is updated, the next step and
order are chosen (section 5), the solution history is rotated, outputs are
written (section 11).

The loop ends when $\lvert t - \mathrm{TSTOP}\rvert < 10^{-10}\,\mathrm{TSTOP}$
(relative to the span from zero).

## 11. Output and interpolation

**Default:** one output row per accepted step at or after `TSTART`, at the
computed time (no interpolation). The first row after `TSTART` is at `TSTART`
exactly, because `TSTART` is a breakpoint, and it is never interpolated.

**`.OPTIONS OUTPUT INITIAL_INTERVAL=dt [t1 dt1 [t2 dt2 ...]]`:** output on a
regular grid (with the interval changing to $dt_i$ at $t_i$). After each
accepted step, every grid time passed during that step gets a row whose values
are **linearly interpolated** between the two ends of the step:

$$x(t_{out}) = x_{n+1} + \frac{t_{out} - t_{n+1}}{h}\,(x_{n+1} - x_n), \qquad t_n < t_{out} \le t_{n+1}$$

The interpolation is linear regardless of the order used, and applies to the
solution, device states, stored quantities and lead currents. A grid time
within $4\times10^{-15}$ s (absolute) of the step end takes the computed value.
`TSTOP` is always emitted. Interpolation is turned off (computed values are
used) when `INTERPOUTPUT=0`, or when the last attempted step divided by the
order is at most $10\,h_{min}$.

**`OUTPUTTIMEPOINTS=t1,t2,...`.** Each listed time is a breakpoint and gets a
computed value. The Reference Guide at the pinned revision describes output
as limited to the list. Xyce 7.10.0 also emitted the final time on the RC
deck below. With `.TRAN 1n 10n`, `.OPTIONS OUTPUT OUTPUTTIMEPOINTS=2n,6n`
and `.PRINT TRAN FORMAT=CSV V(out)`, both `TRAP` and `GEAR` wrote three rows
at 2, 6 and 10 ns.

An output time counts as reached when the current time is within
$4\times10^{-15}$ s of it or past it.

## 12. Options summary

All under `.OPTIONS TIMEINT` unless stated.

| Option | Meaning | Default | Range / notes |
|---|---|---|---|
| `METHOD` | `TRAP`/`7` or `GEAR`/`8` | `TRAP` | other strings are a user error |
| `RELTOL` | relative LTE tolerance | 1e-3 | an internal option table lists 1e-2; the effective default is 1e-3, as documented |
| `ABSTOL` | absolute LTE tolerance | 1e-6 | applies to voltages and currents alike |
| `NEWLTE` | LTE reference value (section 4.2) | 1 | 0 to 3; else user error |
| `MASKIVARS` | drop current unknowns from the LTE norm | 0 | they still count in $N$ |
| `MAXORD` | highest order | 2 | clamped to [1, 2] |
| `MINORD` | lowest order kept after the order has risen | 1 | lowered to `MAXORD` if larger |
| `ERROPTION` | 0: LTE control; 1: Newton-count control | 0 | section 8 |
| `NLMIN`, `NLMAX` | iteration band for `ERROPTION=1` | 3, 8 | `NLMIN` > `NLMAX` is a user error |
| `DELMAX` | step ceiling | 1e99 | combined with `DTMAX` by minimum |
| `TIMESTEPSREVERSAL` | reject on too many iterations under `ERROPTION=1` | 0 | |
| `MINTIMESTEPSBP` | minimum steps per breakpoint segment | 10 | active only when given or under `ERROPTION=1` |
| `RESTARTSTEPSCALE` | first step as a fraction of time to the first breakpoint | 0.005 | |
| `NEWBPSTEPPING` | apply the error test to the first step after a non-initial breakpoint | on | an internal option table lists 0; the effective default is on, as documented |
| `TESTFIRSTSTEP` | apply the error test to every first step | 0 | |
| `BREAKPOINTS` | extra breakpoint times | none | comma list |
| `DTMIN` | below this step, accept on Newton success alone | 0 (unset) | does not change the floor |
| `USEDEVICEMAX` | honour device step ceilings | 1 | |
| `INTERPOUTPUT` | interpolate interval output | 1 | |
| `MINTIMESTEPRECOVERY` | retries of the best rejected step before failing | 0 | deprecated |
| `PASSNLSTALL` | accept stalled steps near the floor | off | |
| `NLNEARCONV` | treat near-convergence as Newton success | 0 | |
| `NLSMALLUPDATE` | treat tiny-update stall as Newton success | 1 | |
| `RESETTRANNLS` | reset Newton settings for transient analysis | 1 in the pinned Reference Guide | Xyce 7.10.0 rejected `.OPTIONS TIMEINT RESETTRANNLS=1` during parsing. Acceptance at the pinned revision is unverified. |
| `BPENABLE` | breakpoints on | 1 | debugging |
| `CONSTSTEP` | fixed step (debug builds) | 0 | failures then end the run |
| `EXITTIME`, `EXITSTEP` | stop early (debugging) | unset | |
| `.OPTIONS OUTPUT INITIAL_INTERVAL`, `OUTPUTTIMEPOINTS` | output grid | unset | section 11 |
| `.OPTIONS NONLIN-TRAN MAXSTEP`, `DELTAXTOL`, `RHSTOL` | per-step Newton | 20, 0.33, 1e-2 | from the documentation |

Fixed internal constants (not user-settable): target fraction 0.5 and guard
$10^{-4}$ in the step ratio; growth cap 2 with the dead band $(1, 2)$;
reduction clamp $[0.25, 0.9]$; order-raise threshold 1.05; Newton-failure cut
1/8; fifteen-rejection limit; floor factor $2\times10^{-14}$ per second of
simulated time; breakpoint tolerance twice the floor; end tolerance
$10^{-10}$ of the span; restart fraction 0.1 of the saved step.

## 13. Edge cases and things left unresolved

- At $t=0$ the floor is zero, so a circuit that cannot take its first step
  fails only through the fifteen-rejection limit.
- The fifteen-rejection limit counts Newton failures and error-test failures
  together.
- Breakpoints closer together than about $4\times10^{-14}\,t$ merge.
- `MINORD=2` still begins every segment with order-1 steps; the trapezoid
  family does not run "trapezoid only" across breakpoints.
- The order never drops on success, so a stiff segment that reached order 2
  remains at order 2 until a rejection or breakpoint.
- Unresolved: whether the rate-based first-step candidate (section 6.2) ever
  becomes active in practice, for example on a second `.STEP` pass.
- Unresolved: the exact behaviour of `MAXORD=0` or negative values given via
  `.OPTIONS` (the clamps suggest they become 1, but the path was not traced
  completely).
- Unresolved: the behaviour of a `PULSE` source with zero period for its step
  ceiling after the delay (a zero request is ignored, which suggests no
  ceiling).

---

## Considerations for capsaicin

Xyce is studied here as a source of ideas, not as a target. capsaicin does not aim to reproduce Xyce: its reference and differential-test oracle stays ngspice, its goal stays a faster engine, and an idea below is adopted only where capsaicin's own measurements (the profile and benchmarks) justify it. Where a test against Xyce is mentioned, it is an optional experiment for judging whether an idea is worth having, never a parity requirement. Behaviour described in this spec is not a compatibility contract.

capsaicin today has the MNA assembly and the DC Newton iteration; its
transient analysis is unbuilt (#12). `mna.md` leaves the companion
coefficients and history terms to the transient analysis, and `sweeps.md`
section 6 has already decided that every variant carries its own time, step,
integrator history, error estimate and breakpoints, with rejection described
there as "halve the step". Ranked by how much each would improve on what the
docs describe:

1. **Charge-form DAE with a method-agnostic residual and Jacobian (sections 1
   and 2).** If device blocks return $q$, $f$, $b$ and both Jacobians, the
   integrator reduces to two scalars per lane ($\alpha_0/h$ on
   $\partial q/\partial x$, $1$ or $1/2$ on $\partial f/\partial x$) plus a
   history vector, applied in one linear combination on the fixed pattern.
   That fits the struct-of-arrays blocks and `refactor_batch` exactly, keeps
   charge conservation (important for MOS capacitances), makes BE, trapezoid
   and BDF2 interchangeable at breakpoints, and removes per-element companion
   code. It also fixes how limiting corrections enter the residual. Highest
   value because every later transient issue builds on it.
2. **The predictor-corrector LTE in a weighted RMS over the solution vector
   (sections 3 and 4).** One scalar per lane, computed from the corrector
   minus predictor and a weight vector; no per-device truncation-error code.
   Cheap in a batch and deterministic per variant, which `sweeps.md` requires.
   The `NEWLTE` reference choice and the "masked unknowns still count in $N$"
   detail are what a differential test against Xyce will expose, so they
   should be decided explicitly (and documented) rather than inherited by
   accident. Note that the oracle, ngspice, uses a different, charge-based
   truncation estimate, so step sequences will differ from ngspice whatever
   is chosen; waveform agreement within tolerance is the gate.
3. **The step and order controller (sections 5 and 7).** The growth cap of 2,
   the dead band $(1, 2)$ and the clamp $[0.25, 0.9]$ reduce matrix-value churn
   and rejected steps; the BE start with promotion to order 2 after two steps
   damps start-up ringing. The rejection policy (error-scaled on the first
   failure, 1/4 after, 1/8 on Newton failure, fifteen-failure limit) is more
   robust than the plain halving `sweeps.md` currently states; that sentence
   should be revisited when #12 is designed.
4. **Breakpoint handling (section 6.4) and restart sizing (6.2).** Exact
   landing on source corners, restart at order 1 with a step tied to the
   pre-breakpoint proposal, and a time-relative merge tolerance. Per-variant
   breakpoints are already decided in `sweeps.md`; this gives the rules.
   Source waveform evaluation should report corner times, and `PULSE` should
   cap the step, because both change step sequences visibly.
5. **Output semantics (sections 10 and 11).** Both Xyce and ngspice 47 write
   adaptive time points by default. Xyce uses `TSTEP` as a first-step bound
   and has a separate `INITIAL_INTERVAL` for regular output. In ngspice,
   `.OPTIONS INTERP` selects interpolated output spaced by `TSTEP`.
   Check capsaicin's output times for the chosen ngspice mode. For adaptive
   runs, compare waveforms with `capsaicin-diff`, which interpolates onto the
   union of the sample times within the shared time range. An optional
   Xyce-compatible interval mode could use the linear interpolation in
   section 11.

**Differential tests that would check these behaviours** (deck shape, then
what to compare; the Xyce runs are optional cross-checks, ngspice remains the
gate):

- *RC driven by a `PULSE`:* every corner time appears as an output point in
  both simulators (the sizes of the steps either side of a corner are not
  asserted, since the landing step is clipped and the restart step follows
  section 6.2); with Xyce, the first step equals
  $\min(\mathrm{TSTEP}, (t_{first\ corner})/200)$.
- *Undamped LC ring-down over many periods* under trapezoid, under BDF2, and
  under BE only (`MAXORD=1`): amplitude decay per period (none for
  trapezoid, measurable for BDF2, strong for BE) and phase drift.
- *Tolerance scaling:* the same smooth deck (an RC ladder driven by `SIN`)
  at `RELTOL` 1e-2, 1e-3, 1e-4: the accepted-step count should scale
  roughly as $\mathrm{RELTOL}^{-1/3}$ at order 2, and the waveform error
  against a tight-tolerance reference should fall with it.
- *Capacitor current under trapezoid after a step input:* the printed current
  shows alternating-sign ringing in both simulators; compare its envelope.
- *Breakpoint stress:* a `PWL` with corners closer than the merge tolerance,
  and a `PULSE` with rise time much smaller than the period; check that the
  run completes and that corners are honoured.
- *Failure path:* a deck with an ideal discontinuity and no breakpoint (for
  example a behavioural step) at a tight `RELTOL`; compare where each
  simulator reports a time-step-too-small failure, and that capsaicin fails
  with a clear status instead of looping.
- *Output grid.* Use `V1 in 0 SIN(0 1 20meg)`, `R1 in out 1k` and
  `C1 out 0 1p`. With the pinned ngspice 47, use `run` followed by
  `write out.raw time v(out)` in a control block to capture the output.

  - Default output with `.TRAN 1n 10n` gave 59 adaptive points. With
    `.TRAN 1n 10n 2n` the first saved time was 2.016 ns. Check increasing
    timestamps in the output window and compare the voltage on the common
    time base. The exact number of adaptive steps is specific to this run.
  - With `.OPTIONS INTERP`, the first deck gave 11 points from 0 through
    10 ns. The deck with `TSTART=2n` gave eight, from 3 through 10 ns.
    Check each timestamp against its expected multiple of 1 ns, allowing
    for floating-point roundoff.
  - As an Xyce cross-check, `.OPTIONS OUTPUT INITIAL_INTERVAL=1n` on the
    deck with `TSTART=2n` gave nine rows on Xyce 7.10.0, from 2 through
    10 ns. The first row is the computed breakpoint value (section 11).

- *Masked and current unknowns:* a deck with many voltage-source branch
  currents, run with Xyce at `MASKIVARS=0` and `1`, to measure how much the
  norm choice changes the step count, before capsaicin fixes its own norm.
