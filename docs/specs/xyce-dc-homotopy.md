# Xyce: DC operating-point continuation (homotopy) behaviour

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437 (2026-12-07)
Licence:   GPL-3.0
Read on:   2026-12-16
Scope:     How Xyce reaches a DC operating point when plain Newton fails: the automatic fallback chain, each continuation method, step control, termination, options and defaults.
```

This file describes behaviour only. Option names in `.OPTIONS NONLIN`,
`.OPTIONS LOCA` and `.OPTIONS DEVICE` are user interface and are named; nothing
else from the source is. Where the behaviour depends on the third-party
continuation library Xyce links (Sandia's LOCA, part of Trilinos, which is not
in the Xyce tree), that is said, and the description comes from the library's
documented behaviour and from an unbuilt copy of an equivalent step-size rule
that sits in the Xyce tree. Those passages are marked **[library]**.

## 1. The problem and notation

The DC problem is $F(x) = 0$, with $x$ the vector of node voltages, branch
currents and device-internal unknowns, and $J = \partial F/\partial x$. Every
continuation method below embeds the problem in a family $F(x, \lambda) = 0$
that is easy to solve at a start value $\lambda_0$ and equals the original
problem at an end value $\lambda_1$, and walks $\lambda$ from one to the other,
solving each intermediate problem by Newton from the previous solution.

## 2. The convergence test every solve uses

Each Newton solve inside every method below (the plain attempt and each
continuation corrector) is judged by the same DC test. An iterate is converged
when all of the following hold:

- every device reports itself converged (option `ENFORCEDEVICECONV`, on by
  default);
- the weighted max-norm of the last update is below `DELTAXTOL` (default 1.0),
  where each unknown's weight is
  $w_i = \text{RELTOL}\cdot\max(|x_i|, |x_i^{\text{prev}}|) + \text{ABSTOL}$,
  with `RELTOL` = 1e-3 and `ABSTOL` = 1e-12 applied uniformly to voltages and
  currents alike, recomputed every iteration in DC; if a damping line search is
  active the measured update is divided by the step length taken, so damping
  cannot fake convergence;
- the infinity norm of the residual is below `RHSTOL` (default 1e-6, in the
  residual's own units, i.e. amperes on KCL rows).

The first iteration is never accepted (its weighted update is treated as 1).
A non-finite residual, or a linear-solver failure, fails the solve at once. A
weighted update below `SMALLUPDATETOL` (1e-6) neither passes nor fails in DC.
The solve fails after `MAXSTEP` iterations (default 200 for DC; 20 for
transient). The default DC direction is the full Newton step
(`NLSTRATEGY` = 0, `SEARCHMETHOD` = 0, no line search). Note that the residual
criterion is an absolute 1 µA on every KCL row, looser than SPICE-style
`abstol` on device currents; the update criterion carries most of the accuracy.

## 3. The automatic strategy and its order

When the user has *not* set `.OPTIONS NONLIN CONTINUATION`, every DC operating
point (a `.OP`, the operating point before a transient or AC analysis, and each
point of a `.DC` sweep) is computed by this chain:

1. **Save the starting vector.** The initial guess (zero, or what `.NODESET` /
   `.IC` processing produced) is copied before anything else happens.
2. **Plain Newton** from that guess, with device junction initialisation on its
   first iteration (devices place their junctions at a built-in starting
   voltage, as SPICE does on the first DC iteration). On success the chain
   stops.
3. **Node-conductance (gmin) stepping**, section 4. Before it starts, the
   unknown vector is reset to the *saved starting vector*, not to the failed
   Newton's last iterate; residual, update and history storage are zeroed; and
   the solver is marked as not having completed a first solve, so devices again
   perform junction initialisation on its first iteration. On success the chain
   stops.
4. **Simultaneous source stepping**, section 5, again from the saved starting
   vector with history zeroed. It does not start from anything gmin stepping
   reached.
5. If source stepping also fails, the source scale is forced back to 1 and the
   residual is re-evaluated, so that whatever is reported, and whatever analysis
   follows, sees the circuit's real source values. Any source scaling the
   continuation applied is undone.

There is no further fallback: pseudo-transient, sequential source stepping,
the MOSFET homotopy and user-parameter continuation are never tried
automatically. On failure, a transient analysis stops (it does not start from
an unconverged point). In a `.DC` sweep the failing sweep point is recorded as
failed and the sweep carries on to the next point; failed points are listed in
the run statistics.

When the user *does* set `CONTINUATION`, exactly that method runs; if it fails
the operating point fails, with no fallback to any other method. The setting
applies to every DC solve in the run.

**Observable trace.** With `.OPTIONS DIAGNOSTIC` enabled, the diagnostic file
records each stage as an event: operating point started, failed, gmin stepping
started and then succeeded or failed (a failure reports the smallest
conductance reached, as $10^{p}$ for the continuation parameter $p$ of section
4 at the point of failure, *without* the end-offset subtraction), and source
stepping started, succeeded or failed (a failure reports the source scale
reached). For a parameter sweep such as `GMIN` or `NATURAL`, `.PRINT HOMOTOPY`
writes the continuation parameter values and requested signals at accepted
steps (default file `<circuit>.HOMOTOPY.prn`). In Xyce 7.10.0, a one-point
`.DC` run on a 1 V source and two equal resistors gave 0.5 V at the midpoint
with both `GMIN` and `PSEUDO`. Only `GMIN` produced the requested homotopy file.

## 4. Gmin stepping (node-to-ground conductance homotopy)

### 4.1 The embedding

This is *not* the device-level `GMIN` (the minimum conductance a device model
puts across its own junctions; default 1e-12 S, `.OPTIONS DEVICE GMIN`). It is
an artificial conductance $g$ from each circuit node to ground, added by the
solver outside any device:

$$F_g(x) = F(x) + g\,P x, \qquad J_g = J + g\,P,$$

where $P$ is the diagonal selector of the chosen unknowns. Because the term is
$g\,x_i$ (not $g(x_i - x_i^0)$), each conductance pulls its node towards
0 V. Which unknowns get it is set by `.OPTIONS LOCA VOLTAGELIST`:

- default (`VOLTAGELIST` unset, or `NODES`): the circuit's named nodes, one
  conductance per netlist node;
- `VOLTAGELIST=DOFS`: every voltage-typed unknown, which also includes nodes
  internal to devices (e.g. a transistor's internal drain behind its series
  resistance). Branch-current unknowns are never included.

### 4.2 The schedule

The continuation parameter $p$ is a base-ten exponent, and the conductance is

$$g(p) = 10^{p} - 10^{p_{\min}} + g_{\text{res}},$$

with $p$ walked downward from $p_0 = 4$ to $p_{\min} = -4$ and $g_{\text{res}}$
the residual conductance (default 0; section 4.4). So the first problem carries
$g \approx 10^4$ S on every selected node, giving even a floating node a
DC path to ground. Ideal voltage sources still impose their voltages. At
$p = p_{\min}$ the two powers of ten cancel, leaving $g = g_{\text{res}}$.
**With the default of zero, the last step solves the original circuit.**
There is no separate clean-up solve after the homotopy. Over most of the
walk, equal steps in $p$ change $g$ by roughly the same factor. The offset
brings the conductance smoothly to zero over the last decade or so (at
$p = -3$, $g = 9\times10^{-4}$ S; at $p = -3.9$, $g \approx 2.6\times10^{-5}$ S).

Fixed settings for the automatic and the explicit (`CONTINUATION=GMIN` or `3`)
cases; these overwrite anything set on `.OPTIONS LOCA` (only `VOLTAGELIST` and
`RESIDUALCONDUCTANCE` are honoured):

| Setting | Value |
|---|---|
| Method | natural-parameter continuation (section 6) |
| Predictor | constant (start each step from the previous solution) |
| Step control | adaptive (section 6.2) |
| Start / end of $p$ | 4 → −4 |
| Initial step in $p$ | −2 (two decades) |
| Minimum step | 1e-6 (in $p$) |
| Maximum step | 1e12 (i.e. unbounded) |
| Aggressiveness | 0.01 |
| Maximum continuation steps | 400, counting failed attempts |
| Iteration normaliser for step growth | 20 |

With aggressiveness 0.01 a successful step grows the next by at most 1 %, so in
practice the nominal walk is about five points, $p \approx 4, 2, 0, -2, -4$
(tiny growth makes the interior points slightly further), and only failures
refine it: each failed corrector halves the step and retries from the last
accepted point. The run fails when the step would fall below 1e-6 decades or
400 attempts are spent.

### 4.3 Junction initialisation

On the very first Newton iteration of gmin stepping's first continuation step,
devices perform junction initialisation (because the strategy reset the
first-solve marker, section 3). On later steps they do not.

### 4.4 Residual conductance

`.OPTIONS LOCA RESIDUALCONDUCTANCE=<g>` (default 0) leaves a final conductance
$g_{\text{res}}$ on every selected node at the end of the walk, so gmin stepping
declares success on a circuit that still carries those conductances. Setting a
positive value produces a warning that the result is not a true operating point
of the netlist; the documentation reserves it for getting a transient started
from an ill-posed DC problem (a node with no DC path). With the default, a
circuit whose Jacobian is singular without the artificial conductances (a
floating node) still fails at the final step.

### 4.5 Gmin stepping with `.IC`

When `.IC` values are present in a DC-type solve, gmin stepping uses a combined
modification: the same node conductances, plus, for each node with an `.IC`
value (and not tied to an independent source), its KCL row is replaced by the
constraint fixing that node at its value (residual zero on that row, Jacobian
row reduced to the identity). The node-conductance schedule is the same.

## 5. Source stepping

### 5.1 Simultaneous (default fallback; `CONTINUATION=SOURCESTEP` or `34`)

Every independent voltage and current source's DC value is multiplied by a
common scale $s$, walked from 0 to 1:

$$F_s(x) = F_{\text{devices}}(x) - s\,b_{\text{src}} .$$

At $s = 0$ every source is off. The value scaled is the one the operating point
uses: the DC value for AC and DC analyses; for transient, the source's value at
time zero; a source with only a transient specification uses its initial
transient value. Fixed settings:

| Setting | Value |
|---|---|
| Method / predictor / step control | natural / constant / adaptive |
| Range of $s$ | 0 → 1 (lower bound −1) |
| Initial step | 0.2 |
| Minimum step | 1e-4 |
| Maximum step | 0.2 |
| Aggressiveness | 1.0 |
| Maximum continuation steps | 400 |
| Iteration normaliser | 20 |

The maximum step equals the initial step, so the fastest possible walk is
$s = 0, 0.2, 0.4, 0.6, 0.8, 1$; failures halve the step down to 1e-4 and growth
recovers it (with aggressiveness 1 a step converging in one iteration grows by
up to about 90 %, capped at 0.2). **Device junction initialisation is disabled
for the whole of source stepping**: with sources at zero the all-zero vector is
already a good start, and a junction kick would fight it. It is re-enabled
afterwards.

The user can obtain the same homotopy through generic continuation with the
documented reserved parameter `VSRCSCALE` (which, despite the name, also scales
current sources).

### 5.2 Sequential (`CONTINUATION=SOURCESTEP2` or `35`; never automatic)

Sources are brought up one at a time, each by its own 0→1 continuation, with
already-ramped sources held at full value and not-yet-ramped ones held at zero.

1. Collect the independent sources whose DC value is non-zero. If there are
   none, the method fails at once. If there are more than 20, it does the
   simultaneous method instead.
2. Order them: all voltage sources first, then all current sources. (A source
   counts as a voltage source by the leading letter of its instance name.)
   Voltage sources are ordered by increasing *adjacency*, defined as the sum,
   over the source's terminal nodes, of the number of devices on each node (so
   a source on lightly loaded nodes comes first). Among voltage sources of equal
   adjacency the order is reverse-alphabetical by name (an artefact of how the
   list is built; not documented). Current sources keep alphabetical order.
3. For each source in turn, with $a$ its adjacency and
   $\sigma = \sqrt{a}$ if $a > 2$ else 1, run a continuation of that source's
   scale from 0 to 1 with constant predictor and adaptive control and:
   - voltage source: initial step $0.2/\sigma$, minimum step $10^{-4}/\sigma$;
   - current source: initial step 1e-3, minimum step 1e-5 (current sources are
     ramped more cautiously);
   - both: maximum step 0.2, aggressiveness $1/\sigma$, 400 steps, normaliser
     20.
   Each run starts from the previous run's final solution. Any run failing
   fails the method.
4. Junction initialisation is disabled throughout, as in 5.1.

## 6. Generic continuation machinery

### 6.1 Natural-parameter continuation (`CONTINUATION=NATURAL` or `1`)

The user names one or more continuation parameters with `.OPTIONS LOCA
CONPARAM=` (any instance or model parameter addressable as `.STEP` would
address it, or a reserved artificial parameter such as `VSRCSCALE`,
`MOSFET:GAINSCALE`, `MOSFET:NLTERMSCALE`). With several, they are given as
comma-separated vectors and `INITIALVALUE`, `MINVALUE`, `MAXVALUE`,
`INITIALSTEPSIZE`, `MINSTEPSIZE`, `MAXSTEPSIZE`, `AGGRESSIVENESS` must all have
exactly one entry per parameter, else the run stops with an error; with no
`CONPARAM` at all it also stops. Parameters are swept **in sequence**. Each
active parameter starts at its `INITIALVALUE`. Its endpoint is `MAXVALUE` for
a positive `INITIALSTEPSIZE` and `MINVALUE` for a negative one. Each subsequent
sweep uses the previous solution as its initial guess, with all earlier
parameters set to their `MAXVALUE` and all later ones at their `INITIALVALUE`.
For example, in Xyce 7.10.0 a descending `V1` sweep from 0 with bounds −1 and
+1 ended at −1. When the `V2` sweep began, `V1` was set to +1.

One of the reserved parameter names selects the node-conductance
embedding of section 4 so that a user can run gmin stepping with their own
range and step settings; in that case $p_{\min}$ in the conductance formula is
the user's `MINVALUE`.

At each step the corrector is the Newton solve of section 2 at fixed parameter.
Junction initialisation happens only on the first iteration of the first step
of the first parameter.

### 6.2 Step control **[library]**

`STEPCONTROL=CONSTANT` (0) keeps the step fixed except after failures;
`ADAPTIVE` (1) applies, after each accepted step,

$$\Delta_{k+1} = \Delta_k\left(1 + a\left(\frac{N_{\max} - N_k}{N_{\max}}\right)^2\right),$$

with $a$ = `AGGRESSIVENESS` in $[0, 1]$, $N_k$ the Newton iterations the
corrector took, and $N_{\max}$ = `MAXNLITERS` (the "iteration normaliser" in
the tables above). Then $|\Delta|$ is clipped to `MAXSTEPSIZE`. After a failed
corrector the step is halved and the step retried from the last accepted point
(the failed attempt counts towards `MAXSTEPS`). If $|\Delta|$ would drop below
`MINSTEPSIZE` the continuation fails. The final step is shortened so the
parameter lands exactly on its end value, and the continuation succeeds when a
converged solution is obtained there. Two details are not settled by the
material read: whether $N_k > N_{\max}$ is clamped (the formula as written would
grow the step again for a slow step taking more than $2N_{\max}$ iterations),
and whether `MAXNLITERS` also caps the corrector's iterations or only
normalises the growth law. The user documentation says it takes precedence
over `.OPTIONS NONLIN MAXSTEP`; the in-tree code passes the ordinary DC
convergence test (with its `MAXSTEP`) to the corrector, so the cap that
actually binds is unclear without the library.

### 6.3 Predictors and arc length

`PREDICTOR` chooses the start of each corrector: constant (previous solution),
tangent (previous solution plus the step times $dx/d\lambda$ from
$J\,dx/d\lambda = -\partial F/\partial\lambda$), secant (extrapolate through
the last two solutions) or random. `STEPPER=ARCLENGTH` (1) replaces
natural-parameter continuation by pseudo-arc-length continuation, which treats
$\lambda$ as an unknown and steps along the solution curve, so it can follow a
curve around a turning point (a fold, where $\lambda$ must decrease for a
while, as in a Schmitt trigger's transfer curve or a polynomial with three
roots). It needs $\partial F/\partial\lambda$, which Xyce obtains analytically
from the devices' parameter sensitivities rather than by finite differences;
for natural continuation that derivative is skipped.

**Documentation and code disagree on the numeric predictor codes.** The
Reference Guide table lists 0 tangent, 1 secant, 2 random, 3 constant, and the
arc-length example says secant is required. The option parser maps 1 to
tangent, 2 to secant, 3 to random and every other number, including 0, to
constant; keyword values (`TANGENT`, `SECANT`, `RANDOM`, `CONSTANT`, first three
letters suffice) agree with their names. With no `PREDICTOR` given the default
is tangent (the automatic gmin and source stepping set constant themselves).
A port should accept the keywords and treat the numeric codes as ambiguous.

### 6.4 Documented `.OPTIONS LOCA` defaults

| Option | Meaning | Documented default |
|---|---|---|
| `STEPPER` | 0 natural, 1 arc length | natural |
| `PREDICTOR` | see 6.3 | tangent |
| `STEPCONTROL` | 0 constant, 1 adaptive | constant |
| `CONPARAM` | parameter(s) to continue in | (required for `CONTINUATION=1`) |
| `INITIALVALUE`, `MINVALUE`, `MAXVALUE` | parameter range | 0, −1e20, 1e20 |
| `MAXSTEPS` | continuation steps, failures included | 20 |
| `MAXNLITERS` | see 6.2 | 20 |
| `INITIALSTEPSIZE` | first step | 1.0 |
| `MINSTEPSIZE`, `MAXSTEPSIZE` | step bounds | documented as 1e20 and 1e-4, which is evidently transposed; the library's own defaults are not in the tree |
| `AGGRESSIVENESS` | growth law $a$, 0 to 1 | 0.0 |
| `RESIDUALCONDUCTANCE` | section 4.4 | 0.0 |
| `VOLTAGELIST` | `NODES` or `DOFS`, section 4.1 | nodes (undocumented option) |
| `VOLTAGESCALEFACTOR` | section 7 | 1.0 |

## 7. Pseudo-transient continuation (`CONTINUATION=PSEUDO` or `9`; never automatic)

A single nonlinear iteration in which each Newton step is damped by a
pseudo-time step $\delta_k$:

$$\left(J(x_k) + \tfrac{1}{\delta_k} D\right)\Delta x_k = -F(x_k), \qquad x_{k+1} = x_k + \Delta x_k,$$

with $D$ the identity on every unknown (voltages *and* currents), or, if
`VOLTAGESCALEFACTOR` $\ne 1$, the identity with voltage-typed entries
multiplied by that factor. Only the Jacobian is modified; the residual is the
true one, so any fixed point is a true solution. It is the classical
"switched evolution relaxation" rule for the pseudo-time step:

- $\delta_0$ = `INITIALSTEPSIZE` (default 1e-3 if unset);
- thereafter $\delta_k = c\,\delta_{k-1}\,\lVert F(x_{k-1})\rVert_2 / \lVert F(x_k)\rVert_2$,
  clipped to [`MINSTEPSIZE`, `MAXSTEPSIZE`] (defaults 1e-12 and 1e4 if unset),
  where $c = 1$ normally;
- if an iterate's residual is not finite, the iterate is discarded (back to the
  previous one), $c$ is halved for the next step size, and the method fails
  only if $\delta$ is already at its minimum; after any finite iterate $c$
  returns to 1.

The pseudo-transient phase stops when $\delta_k$ has reached `MAXSTEPSIZE` *and*
$\lVert F\rVert_2 < 10^{-8}$, or when `MAXSTEPS` iterations (default 200 if
unset) are spent, or on a non-finite value. **Its outcome is ignored**: an
ordinary Newton solve (section 2) always follows from wherever it stopped, and
that solve's result is the method's result. The documentation describes the
method as cheaper than MOSFET continuation in matrix solves and suggests it for
difficult non-MOSFET circuits.

## 8. MOSFET homotopy (`CONTINUATION=MOS` or `2`; never automatic)

A two-pass device homotopy after Roychowdhury and Melville, implemented inside
the MOSFET models (levels 1 to 3 and 6, BSIM3, BSIM3-SOI and BSIM4 in the code
read). Each MOSFET evaluates its currents not at its actual control voltages
but at modified ones:

$$\tilde v_{gs} = \alpha\,v_{gs} + (1 - \alpha)\,V_c, \qquad \tilde v_{ds} = v_{ds}\,\bigl(\beta(1 - m) + m\bigr),$$

where $\alpha$ is the gain parameter, $\beta$ the nonlinearity parameter,
$V_c$ = `.OPTIONS DEVICE VGSTCONST` (default 4.5 V) and $m$ =
`VDSSCALEMIN` (default 0.3; a non-positive value is treated as 0.3). For a
level-1 device in reverse mode the gate-drain voltage is modified instead of
gate-source. At $\alpha = 0$ every transistor sees the same fixed gate drive
regardless of its gate voltage (all strongly on with the default, all off if
$V_c = 0$), which removes the feedback that makes multiple solutions; at
$\beta = 0$ the drain-source voltage is compressed to 30 %. The unmodified
voltages are restored before the linearisation's companion terms are formed, so
the circuit is not driven towards the modified values.

1. Pass one: $\beta = 0$ held, $\alpha$ walked 0 → 1.
2. Pass two: $\alpha = 1$ held, $\beta$ walked 0 → 1, from pass one's
   solution.

Each pass: natural continuation, initial step 0.2, minimum 1e-4, maximum 1.0,
aggressiveness 1.0, lower bound −1, after which any `.OPTIONS LOCA` values the
user gave are re-applied on top (so the user can override them); predictor and
step control are the `.OPTIONS LOCA` defaults unless given. Either pass failing
fails the method. The same thing can be written by hand as two-parameter
natural continuation over `MOSFET:GAINSCALE,MOSFET:NLTERMSCALE`.

## 9. Interaction with `.NODESET` and `.IC`

- With `.NODESET` and plain Newton: a first solve is done with each nodeset node
  clamped to its value (its KCL row replaced by the fixing constraint), then the
  clamp is released and the circuit is solved again from that point.
- With `.NODESET` and any continuation (including the automatic fallbacks): the
  same clamped pre-solve is done first, and the continuation starts from its
  result.
- With `.IC` in a DC-type solve: the nodes are clamped for the whole solve; with
  gmin stepping the combined form of section 4.5 is used.

## 10. Edge cases and failure behaviour, collected

- A circuit already converged at the starting vector: plain Newton still runs
  its iterations until the update test passes (the first iteration is never
  accepted).
- Each fallback restarts from the *same* saved initial vector; nothing learned
  by a failed method is reused by the next.
- By default the final gmin step removes the shunts. A floating node then
  loses its DC path again. A positive `RESIDUALCONDUCTANCE` keeps that path
  in the final circuit.
- Source stepping with no non-zero source: the simultaneous method walks a
  parameter that changes nothing (every step is the same problem); the
  sequential method fails immediately.
- An explicitly requested method never falls back.
- In a `.DC` sweep every point runs the full chain independently if its plain
  Newton (started from the previous point's solution) fails; a failed point is
  skipped, not fatal.
- After a failed source stepping the sources are restored to full value before
  anything is reported.
- `MAXSTEPS` counts failed attempts as well as accepted steps, so a hard circuit
  can exhaust 400 attempts without the step reaching its minimum.

## 11. Things the material read leaves unclear

- The exact natural-continuation and adaptive-step code is in the external
  library, not read; section 6.2 rests on its documented rule and an in-tree
  copy of that rule that is not compiled.
- Whether the step-growth formula clamps $N_k > N_{\max}$, and which iteration
  cap binds inside a continuation corrector (section 6.2).
- The documented `MINSTEPSIZE`/`MAXSTEPSIZE` defaults look transposed, and the
  numeric `PREDICTOR` codes disagree between documentation and parser.
- Whether the gmin-failure diagnostic value is the last accepted or the last
  attempted parameter.

## Considerations for capsaicin

Xyce is studied here as a source of ideas, not as a target. capsaicin does not aim to reproduce Xyce: its reference and differential-test oracle stays ngspice, its goal stays a faster engine, and an idea below is adopted only where capsaicin's own measurements (the profile and benchmarks) justify it. Where a test against Xyce is mentioned, it is an optional experiment for judging whether an idea is worth having, never a parity requirement. Behaviour described in this spec is not a compatibility contract.

Measured against `docs/newton.md` (origin/main), which has device-gmin
stepping (1e-2 → 1e-12 S by decades, square-root refinement on failure) and
uniform source stepping (`1/srcsteps`, halving on failure), tried in the order
plain, gmin, source, each from the initial guess. Ranked by expected benefit:

1. **A node-to-ground conductance homotopy that ends at exactly zero.**
   capsaicin varies only the gmin the device blocks carry, and says itself that
   a node no device conducts at (a gate) gets nothing from it. Xyce's
   shunt to ground, initially near 1e4 S per selected node, can fix an
   undetermined node voltage, for example on a node connected only to
   capacitors. Two equal ideal voltage sources in parallel still have an
   undetermined branch-current split at any shunt value. On a divider fed by
   two such 1 V sources, Xyce 7.10.0 reported a singular matrix on the first
   `GMIN` solve. With the default residual conductance, the offset
   $10^p - 10^{p_{\min}}$ removes the shunts at the final step, which solves
   the original circuit directly. Node shunts can be used alongside device gmin.
   *Differential test:* run Xyce with `.OPTIONS NONLIN CONTINUATION=GMIN` and
   `.PRINT HOMOTOPY` on capsaicin's latch and diode decks and on an inverter
   chain whose internal nodes connect only to MOSFET gates and drains; compare
   the final operating point to tolerance, and compare which nodes reach their
   final values in which order. Also a floating-capacitor node: Xyce should
   fail by default and succeed (with a warning) under
   `RESIDUALCONDUCTANCE=1e-12`; capsaicin should report the singular unknown in
   the first case.
2. **Iteration-count-driven step adaptation shared by both aids.** capsaicin's
   schedules only shrink on failure. The growth law of section 6.2 lets a hard
   circuit take small steps where it must and large ones elsewhere, with a
   clear termination (minimum step, attempt budget counting failures). It also
   gives one knob (`aggressiveness`) to tune per aid: near-constant for gmin
   stepping (0.01), aggressive for source stepping (1.0, capped at 0.2).
   *Differential test:* with `.PRINT HOMOTOPY`, record Xyce's accepted
   source-scale sequence on the 30 V / 10 Ω diode and the cubic-cycle deck;
   capsaicin should reach the same operating point, and its step count should
   be of the same order.
3. **Junction-initialisation discipline per aid.** Re-arm device junction
   initialisation at the start of gmin stepping (whose first problem is nearly
   linear, so a sensible starting junction voltage helps), and disable it for
   the whole of source stepping (where zero is the exact solution at $s=0$).
   capsaicin's blocks do not yet have a junction-initialisation hook; when the
   BSIM4 blocks (#120 to #122) arrive this is the rule to adopt.
   *Differential test:* a diode string driven hard, solved by Xyce with
   `CONTINUATION=SOURCESTEP` versus the default chain; iteration counts in the
   Xyce log differ, the operating points must not.
4. **Pseudo-transient continuation as an optional fourth aid.** Cheap (one
   damped Newton sequence, no nested solves), a true-residual method so it
   cannot converge to a wrong point, and it is what capsaicin's future
   transient machinery would make natural. Xyce does not use it automatically;
   capsaicin could expose it behind an option and later consider appending it
   after source stepping. *Differential test:* `CONTINUATION=PSEUDO` on the
   latch and cubic decks; the follow-up Newton solve must land on the same
   point capsaicin's aid lands on.
5. **Sequential source stepping** with the adjacency ordering, as an opt-in
   alternative for circuits where ramping every source together fails.
   Lower priority: it is never automatic in Xyce, and its ordering heuristic is
   empirical. *Differential test:* two-supply circuits (a level shifter) under
   `CONTINUATION=SOURCESTEP2`.
6. **Arc-length continuation for multi-valued circuits.** Needed only for
   deliberately tracing folds (Schmitt triggers, the documentation's cubic
   example); it requires parameter sensitivities $\partial F/\partial\lambda$
   from the blocks. Valuable later for `.DC` sweeps through hysteresis, not for
   #123. *Differential test:* the cubic behavioural-source deck in the Users'
   Guide arc-length section, comparing the traced curve point by point.
7. **MOSFET gain/nonlinearity homotopy.** Device-specific and intrusive (each
   model must honour two global scale factors); worth it only if large CMOS
   operating points prove hard once real models land.

Two smaller observations. Xyce's automatic chain, like capsaicin's, restarts
each aid from the original guess; neither reuses a failed aid's partial
progress, so capsaicin matches it there. And ngspice, capsaicin's oracle,
reports only the result of its own different gmin schedule; a cross-check
of *paths* needs Xyce's `.PRINT HOMOTOPY` output, while ngspice remains the
check on the final operating point.
