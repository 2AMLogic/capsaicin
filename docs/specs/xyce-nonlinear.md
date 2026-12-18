# Xyce's nonlinear (Newton) solver: behavioural specification

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437 (2026-12-07)
Licence:   GPL-3.0
Read on:   2026-12-16
Scope:     The Newton iteration used for DC operating points, DC sweeps and transient time points: step damping and line search, trust-region selection, convergence and failure tests with their norms, weights and defaults, interplay with device voltage limiting, Jacobian refresh; continuation strategies only as far as they invoke the Newton solve.
```

This document describes what Xyce does, in our own words and mathematics. It
is organised by behaviour, not by how Xyce's code is laid out. Option names in
`.OPTIONS` lines are user interface and are named as such; nothing else here
is an identifier from the source.

## 1. The system being solved

Xyce writes the circuit as a differential-algebraic system

$$ \frac{d}{dt} q(x) + f(x) - b(t) = 0 $$

over the unknown vector $x$ (node voltages plus branch currents of voltage
sources, inductors and similar). For a DC solve the charge term drops out and
the nonlinear residual is

$$ F(x) = f(x) - b . $$

For a transient time point the time integrator replaces $dq/dt$ by its
discretisation, so $F$ gains the integration terms; the Newton solver itself
is the same machinery. Rows of $F$ are current imbalances (KCL rows, amperes)
or branch equations (volts for a voltage source row), so $F$ is **not**
dimensionally uniform. Xyce does not scale it.

One Newton iteration solves

$$ J(x_k)\,\Delta x_k = -F(x_k), \qquad x_{k+1} = x_k + \lambda_k \Delta x_k , $$

with $J = \partial F/\partial x$ and step length $\lambda_k \in (0,1]$
($\lambda_k = 1$ by default, see section 3).

## 2. Which solver runs where

Xyce has two Newton implementations that share the same physics and nearly
the same convergence semantics:

- **the library-based solver** (built on Sandia's NOX/LOCA nonlinear and
  continuation libraries, which the Users' Guide names). It is selected by the
  `NOX` option and is **always used for DC operating points and DC sweeps**,
  whatever `NOX` says on `.OPTIONS NONLIN` (a command-line switch that turns the
  library solver off still leaves it on for the DC solve). All continuation
  methods require it.
- **the native damped-Newton solver**, which is the **default for transient**
  (`.OPTIONS NONLIN-TRAN NOX=0` is the default; `NOX=1` there switches
  transient to the library solver). It supports full-step, step-halving and a
  backtracking line search, but no continuation.

The transient nonlinear solver is constructed fresh when the run moves from
the operating point into transient; the factorisation object of the linear
solver is carried across.

Three separate option sets exist: `.OPTIONS NONLIN` (DC operating point and
DC sweep), `.OPTIONS NONLIN-TRAN` (transient) and `.OPTIONS NONLIN-HB`
(harmonic balance). Each starts from its own defaults (section 7).
`.OPTIONS TIMEINT RESETTRANNLS` (default 1) controls whether transient
switches to its own, lighter set; with it off, transient reuses the DC set.

## 3. Step damping, line search, trust region

### 3.1 Default: undamped full Newton

The default for every analysis is the full Newton step, $\lambda = 1$, with
no line search (`SEARCHMETHOD=0`). Xyce relies on **device voltage limiting**
(section 5) rather than on step damping for global robustness. The source
records the developers' view that limiting does not tolerate extra residual
evaluations at points other than the iterate sequence it expects, which is a
practical reason the default avoids line searches: each trial point of a line
search re-runs the device limiters against their stored history.

### 3.2 Line-search options (`SEARCHMETHOD`)

| Value | Library solver (DC; transient if `NOX=1`) | Native solver (transient default) |
|---|---|---|
| 0 | full step | full step |
| 1 | "interval halving": backtracking by the library's rule | step halving (below) |
| 2 | polynomial line search, quadratic interpolation | backtracking (below) |
| 3 | polynomial line search, cubic interpolation | full step (no such method in the native solver) |
| 4 | Moré–Thuente line search | full step (no such method in the native solver) |

`MAXSEARCHSTEP` (default 2) bounds the number of trial step lengths after the
first. For the library line searches, `RECOVERYSTEPTYPE` (default 0) says what
step to take when the search fails to find an acceptable point: 0 takes the
last step length the search computed, 1 takes the constant `RECOVERYSTEP`
(default 1.0). The library's own internal constants (sufficient-decrease
parameter, contraction bounds, minimum step) are not set by Xyce and are not
in this source tree; I did not determine them.

**Native step halving** (the native solver's interpretation of
`SEARCHMETHOD=1`). Let $\|F\|_2$ at the current iterate be $r_0$.

1. Take $\lambda = 1$, form the trial point, evaluate the residual and its
   2-norm $r$.
2. While $r \ge r_0$: halve $\lambda$; if $\lambda$ falls below machine
   epsilon, reset $\lambda = 1$ and stop searching; otherwise form the trial
   point, evaluate, and stop once $r < r_0$ or the number of halvings reaches
   `MAXSEARCHSTEP`.
3. The last trial point is accepted whether or not it reduced the norm.

**Native backtracking** (a Dennis–Schnabel style rule with interpolated
contraction; the native solver's reading of `SEARCHMETHOD=2`, so the same
number means different searches in the two solvers). With $\rho = r/r_0$, sufficient decrease
parameter $t = 10^{-4}$ and $\eta = 1$ (or $1 - $ the inexact-Newton forcing
term when forcing is on):

- accept when $\rho \le 1 - t\eta$;
- otherwise compute $\delta = \rho^2 - 1 + 2\eta$; the contraction factor is
  $\theta = 0.5$ if $\delta \le 0$, else $\theta = \eta/\delta$ clamped to
  $[0.1, 0.5]$; multiply both $\lambda$ and $\eta$ by $\theta$;
- stop if $\lambda$ drops below $\epsilon_{mach}^{0.33}$ (pinned there) or the
  trial count reaches `MAXSEARCHSTEP`.

### 3.3 Search direction and trust region (`NLSTRATEGY`)

| Value | Meaning |
|---|---|
| 0 (default) | Newton direction with the line search above |
| 1 | steepest descent on $\tfrac12\|F\|_2^2$ (direction $-J^T F$) |
| 2 | trust-region (dogleg-type, from the library) |
| 3, 4, 5, 6 | modified Newton, BFGS-type quasi-Newton, Broyden, tensor: accepted by the parser, commented out of the documentation as experimental |
| 7, 8 | rejected with a warning (no longer supported) |

Trust-region tunables (`TRMINRADIUS`, `TRMAXRADIUS`, `TRMINIMPROVEMENTRATIO`,
`TRCONTRACTIONRATIO`, `TRCONTRACTIONFACTOR`, `TREXPANSIONRATIO`,
`TREXPANSIONFACTOR`, `TRRECOVERYSTEP`) are passed straight through to the
library; Xyce supplies no defaults of its own and does not document them.

### 3.4 Inexact Newton (iterative linear solvers only)

`IN_FORCING` (default 0) turns on an Eisenstat–Walker style forcing term for
iterative linear solvers. Native solver: $\eta_0 = 0.1$; thereafter
$\eta = \left(\big|\,\|F_k\| - \|r_{lin}\|\,\big| / \|F_{k-1}\|\right)^2$,
safeguarded by $\eta \ge \eta_{prev}^{(1+\sqrt5)/2}$ when that power exceeds
0.1, then clamped to $[10^{-12}, 0.1]$. `AZ_TOL` (default $10^{-12}$) is the
floor. Irrelevant to a direct solver.

## 4. Convergence and failure tests

### 4.1 The two norms

**Weighted update norm** (the primary test). For each unknown $i$, a weight

$$ w_i = \text{RELTOL}\cdot\max\big(|x_i|,\,|\hat x_i|\big) + \text{ABSTOL}, $$

where $x$ is the current iterate and $\hat x$ is the solution stored as the
last accepted point (for transient, the solution at the previous time point;
for a DC operating point I could not establish from the source exactly what
that vector holds at that moment; it is most likely the starting guess). Then

$$ \|\Delta x\|_{w} = \max_i \frac{|x_{k+1,i} - x_{k,i}|}{w_i} \Big/ \lambda_k . $$

Dividing by the step length undoes any damping, so a heavily damped step
cannot fake convergence: what is measured is the full Newton correction.

- **One `ABSTOL` serves every unknown**, voltage or current. There is no
  separate voltage tolerance (no `VNTOL` analogue) in the nonlinear test.
- **When the weights are refreshed:** for DC, at every iteration (from the
  new iterate); for transient, **once at the start of the time point's
  solve**, from the predictor and the previous time point, then frozen.
- The native solver, on its very first call with an all-zero solution,
  uses the constant weight $\text{RELTOL}+\text{ABSTOL}$.
- At iteration 0 (before any step) the update norm is defined as 1, so no
  solve converges without taking at least one step.

**Residual max-norm** (the safety check): $\|F(x_{k+1})\|_\infty$, unweighted,
over every row. The option table describes `RHSTOL` as an unweighted
**2-norm** tolerance, but in both solvers the comparison against `RHSTOL` is
made with the **infinity norm**. The 2-norm of $F$ is used only for the
rate-of-convergence quantities below and by the line searches.

**Rates.** $\gamma_k = \|F_k\|_2 / \|F_{k-1}\|_2$ (per-iteration residual
reduction) and $\gamma^{rel}_k = \|F_k\|_2 / \|F_0\|_2$ (reduction since the
start of the solve).

### 4.2 The ordered tests, evaluated after each iteration

The first test that fires decides the outcome. "Continue" means take another
Newton step.

1. **Linear solve failed** → failure. If the linear solver found NaN or
   infinite entries in the matrix or right-hand side, the failure is
   classified as a non-finite failure rather than a linear-solver failure.
   A numerically singular matrix makes the direct solver return a zero
   update and report failure; Newton does not retry with a perturbed matrix.
2. **Residual not finite** → failure (non-finite).
3. **A device reports itself unconverged** (on by default via
   `ENFORCEDEVICECONV=1`) → continue, or **failure (too many iterations)** if
   the iteration count has reached `MAXSTEP`. A device is unconverged when,
   during the most recent residual evaluation (the one at the new iterate),
   any of its limiters changed a voltage, or it overrode its voltages for
   junction initialisation (section 5). Only nonlinear devices are polled.
4. **Residual already tiny** (transient only in the library solver; any mode
   in the native solver): $\|F\|_2 < \epsilon_{mach}$ → converged.
5. **Normal convergence** (from iteration 1 on):
   $\|\Delta x\|_w < \text{DELTAXTOL}$ **and**
   $\|F\|_\infty < \text{RHSTOL}$ → converged. (The native solver uses $\le$
   for both comparisons; the library solver uses strict $<$.)
6. **Near convergence at the iteration limit** (transient only): if the
   count has reached `MAXSTEP` and $\gamma_k \le 1$ and
   $\gamma^{rel}_k \le 0.9$ → "near converged"; otherwise → failure (too many
   iterations). Whether "near converged" counts as success is set by
   `.OPTIONS TIMEINT NLNEARCONV`, **default 0, so it is a failure** (the
   table text calls it on by default, but the default value is 0).
7. **Tiny update** ($\|\Delta x\|_w < \text{SMALLUPDATETOL}$, default
   $10^{-6}$, before the iteration limit):
   - transient: return "small update", which by default
     (`.OPTIONS TIMEINT NLSMALLUPDATE=1`) **counts as success**, handing the
     acceptance decision to the time integrator's error control **even though
     the residual check of test 5 was not met**;
   - DC: neither success nor failure; continue iterating (this only skips
     tests 8–9 for that iteration).
8. **Iteration limit** (DC; transient caught by 6): count $\ge$ `MAXSTEP` →
   failure (too many iterations).
9. **Divergence guard:** $\gamma_k > \tfrac12 \cdot$ (largest double) →
   failure (update too big). In practice this fires only on overflow.
10. **Stagnation** (transient only): an iteration is "stalled" when
    $|\gamma_k - 1| \le 10^{-3}$. After **5 consecutive** stalled iterations:
    if $\gamma^{rel} \le 0.9$ (library) / $< 0.9$ (native) and the smallest
    stalled rate is $\le 1$ → "near converged" (failure by default, as in 6);
    otherwise → failure (stalled). A non-stalled iteration resets the count.

Observable consequences:

- A DC solve needs **at least one step**, **no limiter activity at the final
  iterate**, a full-Newton correction inside the weighted tolerance and a
  residual max below `RHSTOL`. It fails only on linear/NaN failure or the
  iteration cap; there is no early "stalled" exit in DC.
- A transient time point can be accepted by the nonlinear solver with a large
  residual if the update has become tiny (test 7), and can be rejected early
  by stagnation (test 10), after which the time integrator cuts the step.

### 4.3 Masking

An undocumented option `USEMASKING` (default off) excludes unknowns that a
device has marked as not to be error-controlled: their weight is set to an
enormous number, removing them from both the update norm and the residual
norms.

## 5. Interplay with device voltage limiting

Limiting is a device-level behaviour enabled globally by
`.OPTIONS DEVICE VOLTLIM` (default 1). Its contract with the Newton solve:

1. **Where limiting happens.** At each residual/Jacobian evaluation a device
   reads its controlling voltages from the iterate $x$ and may replace them
   by limited values $\tilde v$, judged against the limited value it stored at
   the previous evaluation of the same solve (junction limiting about a
   critical voltage, FET limiting about threshold and zero, as in SPICE).
   The device's currents and conductances are evaluated at $\tilde v$.
2. **The iterate is not altered.** The solution vector keeps the unlimited
   $x$; limiting only moves the expansion point.
3. **The residual is made consistent with the iterate.** When limiting is on,
   every device adds a correction so that the residual the solver sees is
   the device's linearisation at $\tilde v$, extrapolated to the actual
   iterate:

   $$ F_{\text{dev}}(x) \approx I(\tilde v) + G(\tilde v)\,(v - \tilde v), $$

   where $v$ is the unlimited terminal voltage and $G$ the device conductance.
   (For transient the corresponding charge term carries the analogous
   capacitive correction through the integration formula.) Consequently the
   Newton update $J\Delta x = -F$ is exactly the update of a SPICE companion
   model expanded at $\tilde v$, and the residual max-norm in test 5 measures
   the KCL error of that linearisation at $x$, not of the raw device at $x$.
   When limiting was inactive, $\tilde v = v$ and the correction vanishes.
4. **Limiter activity blocks convergence** (test 3). Any limiter that moved a
   voltage at the final evaluation makes the device unconverged; at the
   iteration cap this is a failure, not a pass.
5. **First iteration of a DC solve.** On the very first Newton iteration of
   the first DC solve of a run (time step 0, first continuation step, no
   earlier completed solve; also when a DC sweep resets its sources), and
   only with limiting on, junction devices **initialise their voltages**
   instead of using $x$: a diode junction is set to its critical voltage, or
   to 0 V if the instance is marked `OFF`, or to its `IC=` value if given.
   This counts as limiter activity, so it also blocks convergence for that
   iteration. Source stepping turns this initialisation off.
6. **Limiting history at the start of a solve.** For a plain DC solve, on
   iteration 0 the reference voltage for limiting is the voltage itself (so
   nothing is limited beyond the initialisation above). Under continuation,
   and in transient, the reference is the stored value from the last accepted
   solve or time point.

## 6. Jacobian refresh and reuse

- **The Jacobian is reassembled and numerically refactored at every Newton
  iteration**, at the current iterate (with limiting applied). The default
  path has no Jacobian reuse, no chord/modified-Newton step and no device
  bypass. (Modified Newton exists only as the experimental `NLSTRATEGY=3`.)
- The sparse direct solver keeps its symbolic analysis between solves; by
  default it **recomputes the pivot order at each numeric factorisation**.
  `.OPTIONS LINSOL KLU_REPIVOT=0` asks it to reuse the previous pivot order
  instead (not in the option table I read; an implementation option).
- After a linear solve the solution is checked for NaN; a NaN solution is a
  linear-solver failure (test 1).

## 7. Options and defaults

All of these are `.OPTIONS NONLIN`, `.OPTIONS NONLIN-TRAN` or
`.OPTIONS NONLIN-HB` keywords.

| Option | DC op / DC sweep | Transient | HB | Meaning |
|---|---|---|---|---|
| `NOX` | 1 (forced on for DC) | 0 | inherits | library vs native solver |
| `NLSTRATEGY` | 0 | 0 | 0 | direction / globalisation (3.3) |
| `SEARCHMETHOD` | 0 | 0 | 0 | line search (3.2) |
| `MAXSEARCHSTEP` | 2 | 2 | 2 | line-search trials |
| `RECOVERYSTEPTYPE` | 0 | 0 | 0 | line-search failure step |
| `RECOVERYSTEP` | 1.0 | 1.0 | 1.0 | constant recovery step |
| `ABSTOL` | $10^{-12}$ | $10^{-6}$ | $10^{-9}$ | absolute weight, every unknown |
| `RELTOL` | $10^{-3}$ | $10^{-2}$ | $10^{-3}$ | relative weight |
| `DELTAXTOL` | 1.0 | 0.33 | 1.0 | weighted update tolerance |
| `RHSTOL` | $10^{-6}$ | $10^{-2}$ | $10^{-4}$ | residual (max-norm in practice) |
| `SMALLUPDATETOL` | $10^{-6}$ | $10^{-6}$ | $10^{-6}$ | "tiny update" threshold |
| `MAXSTEP` | 200 | 20 | 200 | Newton iteration cap |
| `ENFORCEDEVICECONV` | 1 | 1 | 1 | honour device unconverged flags |
| `IN_FORCING` | 0 | 0 | 0 | inexact Newton |
| `AZ_TOL` | $10^{-12}$ | $10^{-12}$ | $10^{-12}$ | forcing-term floor |
| `CONTINUATION` | 0 (automatic fallback, section 8) | 0 | 0 | homotopy method |

Related `.OPTIONS TIMEINT` keywords: `NLNEARCONV` (default 0: near
convergence is failure), `NLSMALLUPDATE` (default 1: tiny update is success),
`RESETTRANNLS` (default 1), and `NLMIN`/`NLMAX` (defaults 3/8) which use the
Newton iteration count to steer the step size when `ERROPTION=1`.
`.OPTIONS DEVICE VOLTLIM` (default 1) enables limiting.

The Reference Guide recommends using the same `RELTOL`/`ABSTOL` in
`TIMEINT` and `NONLIN-TRAN`, describes `DELTAXTOL` as the primary test
(1.0 would match the integrator's accuracy; 0.33 is chosen for robustness;
0.1 may reduce time-step-too-small failures), and likens transient `MAXSTEP`
to SPICE's `ITL4`.

Ranges: Xyce does not validate the tolerances; any value is taken.
An unrecognised keyword is a warning on the library path and a fatal error on
the native path. On the library path an unknown `NLSTRATEGY` or
`SEARCHMETHOD` value is a warning and the previous setting stays; on the
native path an out-of-range value silently falls back to Newton / full step.
The native solver always uses the Newton direction: it stores `NLSTRATEGY`
but does not act on the non-Newton values.

## 8. The Newton solve inside the DC strategy (brief)

When no `CONTINUATION` is given, a DC operating point and **each point of a
DC sweep** run:

1. a plain Newton solve (DC defaults above) from the starting vector;
2. on failure: the starting vector is restored, the devices are put back into
   their first-solve state (so junction initialisation happens again), and
   gmin stepping runs;
3. on failure: the starting vector is restored again and source stepping
   runs; if that also fails with the source scale below one, the scale is set
   back to one and the residual re-evaluated so outputs reflect the real
   circuit.

Inside every continuation step the **same DC convergence tests** of section 4
decide whether the inner Newton solve converged, from a predictor that is the
previous continuation solution (constant predictor). The automatic gmin and
source-stepping runs give the continuation library a budget of 20 nonlinear
iterations per step for its step-size control; whether that also caps the
inner solve, or the `MAXSTEP` test does, is decided inside the external
library and I could not confirm it from this tree. A user-specified
`CONTINUATION` replaces the fallback chain entirely: only that method runs.
Pseudo-transient (`CONTINUATION=9`/`pseudo`) runs its pseudo-time solve, then
always finishes with a plain Newton solve under the DC tests, whose outcome is
the result. The continuation strategies themselves are another spec.

## 9. Edge cases and failure behaviour, collected

- Zero-step convergence is impossible: iteration 0 never passes.
- An all-zero DC problem (e.g. no sources) converges at iteration 1 when the
  residual and update vanish; in transient a residual 2-norm below machine
  epsilon passes outright.
- NaN or Inf anywhere in the residual or Jacobian is a hard failure of that
  solve, distinguished from a singular matrix only in its classification.
- A singular Jacobian is an immediate failure of the Newton solve (no
  regularisation inside Newton); in DC it triggers the gmin/source fallback.
- With limiting on, a solve that hits `MAXSTEP` while a limiter is still
  active fails even if the update and residual tests would pass.
- In transient, the solver's verdicts are graded rather than binary:
  normal convergence, tiny residual and tiny update pass; near convergence,
  stagnation, the iteration cap, divergence, linear failure and NaN fail
  (near convergence passes only with `NLNEARCONV=1`; tiny update fails only
  with `NLSMALLUPDATE=0`).

## Considerations for capsaicin

Xyce is studied here as a source of ideas, not as a target. capsaicin does not aim to reproduce Xyce: its reference and differential-test oracle stays ngspice, its goal stays a faster engine, and an idea below is adopted only where capsaicin's own measurements (the profile and benchmarks) justify it. Where a test against Xyce is mentioned, it is an optional experiment for judging whether an idea is worth having, never a parity requirement. Behaviour described in this spec is not a compatibility contract.

Ranked by how much each would improve capsaicin's `docs/newton.md` design
(SPICE-style per-unknown `reltol`/`vntol`/`abstol` update test, device-current
check, limiter-blocks-convergence rule, `itl1`=100, full steps, gmin then
source stepping).

1. **A residual check at the candidate, independent of the update test.**
   capsaicin checks per-device currents against the tangent prediction; Xyce
   adds a global KCL residual max-norm ($\|F\|_\infty <$ `RHSTOL`) on the
   limiting-corrected residual. It catches unknowns whose update is small but
   whose equation is not satisfied (a node held only by a tiny conductance, a
   branch current that is a difference of large ones), and it covers linear
   and behavioural elements, not just blocks. Cheap: the residual is formed
   anyway. Caveat: the rows mix amperes and volts, so a single unweighted
   threshold is crude; capsaicin could weight it per row. Differential test:
   decks where the update converges long before KCL does (a 1 TΩ node fed by
   a diode; the `cubic_flat_tangent` case), comparing node voltages and
   source currents with Xyce at `RHSTOL` $10^{-6}$ and at $10^{-12}$.
2. **Undoing the step length in the update norm before any damping is
   added.** If capsaicin ever adds a line search or a step limit, the update
   test must divide by $\lambda$, as Xyce does, or damping will fake
   convergence. Zero cost now; a correctness trap later. Test: the cubic
   period-two cycle with a damped solver must not report convergence.
3. **The limiting-consistent residual** (section 5.3), so that the residual
   check in item 1 measures the companion model at the true iterate. capsaicin
   already expands at $\tilde v$ and stamps $g(v-\tilde v)$; it needs the same
   form when it computes a residual norm, otherwise a limited iteration looks
   wildly unconverged. Test: diode at 30 V through 10 Ω (capsaicin's existing
   deck) with per-iteration residual traces against Xyce's verbose output.
4. **Transient verdict grading** (tiny update, near convergence, stagnation
   after 5 iterations with $|\gamma-1|\le10^{-3}$, iteration cap 20 with
   frozen weights). Not needed for DC, but it is what makes transient step
   control react quickly: a stalled solve is abandoned after a few iterations
   so the integrator can cut the step. capsaicin should decide deliberately
   whether a tiny-update stall with an unmet residual may pass (Xyce: yes by
   default; ngspice: no). Test: a stiff ring oscillator or a sharp PWL edge
   into a diode clamp; compare accepted time points, rejected-step counts and
   total Newton iterations against Xyce with `NLSMALLUPDATE` 0 and 1.
5. **Junction initialisation on the first DC iteration** (critical voltage;
   0 V for `OFF`; `IC=`). capsaicin starts from zero with no initialisation;
   Xyce, like SPICE, seeds junctions, which usually saves iterations on
   forward-biased circuits and changes which solution a multistable circuit
   finds. Test: iteration counts and the selected state of the symmetric latch
   and a diode string against both Xyce and ngspice, with and without `OFF`.
6. **Per-analysis tolerance sets.** Xyce's DC tolerances are tight
   (`ABSTOL` $10^{-12}$ on every unknown, 200 iterations) and its transient
   ones loose (`RELTOL` $10^{-2}$, `DELTAXTOL` 0.33, 20 iterations). capsaicin
   follows ngspice's single set. Note when differential-testing: Xyce's DC
   voltage tolerance is effectively $10^{-12}$ V absolute, far tighter than
   ngspice's `vntol` $10^{-6}$ V, so agreement with Xyce at nodes near 0 V
   needs capsaicin's tight-tolerance run, not its default.

Not worth adopting: the library line searches and trust region (off by
default, and the source itself notes limiting does not sit well with extra
residual evaluations); the native halving line search (accepts a non-reducing
point anyway); the divergence guard (fires only on overflow, which capsaicin
already reports as a non-finite current).

**General differential-test notes.** Run Xyce as an external program only.
Compare results, not iteration paths: Xyce's paths differ (different
starting voltages, fallback order and tolerances). For iteration-count
comparisons, pin both simulators to the same tolerances (`.OPTIONS NONLIN
RELTOL= ABSTOL= RHSTOL=` in Xyce) and disable fallback (`CONTINUATION=0`
makes Xyce run only plain Newton).
