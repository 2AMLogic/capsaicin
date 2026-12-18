# Xyce: parameter sweeps, sampling, polynomial chaos and sensitivities

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437 (2026-12-07)
Licence:   GPL-3.0
Read on:   2026-12-16
Scope:     Outer parametric sweeps (.STEP) and their state carry-over; random sampling (Monte Carlo, "LHS", embedded/simultaneous sampling); polynomial chaos (regression, projection, intrusive); direct and adjoint sensitivities for DC, transient and AC; statistics and reporting.
```

This is a behavioural specification written under capsaicin's spec route. It
describes what the reference simulator does, in prose and mathematics. Where
the reading left a point unresolved the text says so. Netlist commands and
option keywords a user types are named because they are interface; nothing
else of the original's naming or structure is reproduced.

Notation used throughout. The circuit is the differential-algebraic system

$$F(x, t, p) = \frac{d}{dt} q(x, p) + f(x, p) - b(t, p) = 0,$$

with $x$ the vector of $n$ unknowns, $q$ the charge/flux terms, $f$ the static
terms, $b$ the independent sources, $p$ a scalar parameter. $G = \partial f/\partial x$,
$C = \partial q/\partial x$. An objective $O(x, p)$ is a user expression. "Weighted
RMS norm" means $\sqrt{\tfrac{1}{m}\sum_i (v_i/w_i)^2}$ over all $m$ entries of a
vector with per-entry weights $w_i$.

---

## 1. Parametric sweeps (`.STEP`)

### 1.1 What a step sweep is

`.STEP` wraps the whole primary analysis (`.DC`, `.TRAN`, `.AC`, `.HB`, ...)
in an outer loop. At each point of the loop one or more parameters are set and
the primary analysis is run to completion, exactly as if it were a fresh run of
that analysis with those values. A `.STEP` alone is not an analysis; a primary
analysis line must also be present. The analysis line itself cannot be
parameterised by a stepped value (stop time, frequencies etc. are fixed for the
whole job).

What can be stepped: the circuit temperature (`TEMP`), a device instance
parameter (`R1:R`, `M1:L`), a model parameter (`MODELNAME:IS`), or a
globally-scoped user parameter (`.PARAM` at top level, or `.GLOBAL_PARAM`).
A bare device name for R, C, L, V, I steps that device's primary value
(resistance, capacitance, inductance, DC value). For sources the primary value
is the DC value only; transient waveform fields have no default target.
Parameters defined inside a subcircuit cannot be stepped. Every named target is
checked to exist before the loop starts; a missing one is a fatal error.

### 1.2 Sweep kinds and point generation

One parameter per `.STEP` line (unlike `.DC`, which accepts several on one line).

**Linear** (`LIN`, the default keyword, optional): start $a$, stop $z$, step $s$.
The point count is computed with a roundoff guard:

1. $k = \lfloor (z - a)/s \rfloor$.
2. If $|z - (a + (k+1)s)| < 2\varepsilon$ (machine epsilon, an absolute
   tolerance), increment $k$. This compensates for a division that undercounts
   by one, but because the tolerance is absolute it can also admit a point
   beyond the requested stop when the sweep values are tiny (see below).
3. Count $N = k + 1$.
4. If $N < 1$ (for example $z < a$ with $s > 0$), a warning is issued and the
   sweep has exactly one point, at $a$.

Point $j$ is $a + j\,s$ (computed directly, not by accumulation). Note the guard
is absolute, so it only helps for values of order one; for very large or very
small sweep values the last point can still be lost to roundoff, or an extra
point can appear past the stop. Observed with Xyce 7.10.0: `.STEP Vx 0 1.5e-18
1e-18` emits 0, 1e-18 and 2e-18. Here $k = 1$, and $|z - (a + 2s)| = 5\times
10^{-19} < 2\varepsilon$, so the guard increments $k$ and admits 2e-18, which
lies beyond the stop of 1.5e-18. A negative step
with $z < a$ sweeps downward normally.

**Decade** (`DEC`): start $a$, stop $z$, $n$ points per decade. $n$ must be an
integer $\ge 1$ (non-integer text or $n < 1$ is an error).
Multiplier $m = 10^{1/n}$; count $N = \lfloor |\log_{10} a - \log_{10} z| \cdot n + 1 \rfloor$;
point $j$ is $a\,m^j$. If $a > z + 2\varepsilon$, a warning is issued and one
point at $a$ is taken. There is no roundoff guard on the floor, so a range that
is an exact number of decades can lose its last point if the logarithms round
down (not observed, but nothing prevents it).

**Octave** (`OCT`): as decade with base 2: $m = 2^{1/n}$,
$N = \lfloor |\ln a - \ln z|/\ln 2 \cdot n + 1\rfloor$, same start>stop rule.

**List** (`LIST v1 v2 ...`): the values in the order written; $N$ = list length.

**Table** (`TABLE`, internal/experimental form) and **data** (`DATA=name`, with a
`.DATA name` block whose first row names the parameters and whose following rows
hold values): all named parameters change together, one row per point. All
columns must have the same number of values. A `DATA=` `.STEP` line must have
exactly that form (four tokens after parsing).

### 1.3 Nesting

Several `.STEP` lines form nested loops. **The first `.STEP` line in the netlist
is the innermost loop**; the last is the outermost. The total number of points
is the product of the counts (a data/table sweep counts as its row count). With
lines $1..L$ of counts $N_1..N_L$, define the stride $I_\ell = \prod_{k<\ell} N_k$
($I_1 = 1$). At global step index $i$ the value index of line $\ell$ is
$\lfloor i / I_\ell \rfloor \bmod N_\ell$.

A parameter is only re-applied to the circuit when its own index changes from
the previous global step (setting some parameters, notably temperature, is
expensive). When a line's index wraps back to 0 (it was non-zero before), the
step is flagged as a "sweep reset" for device initialisation purposes (§1.4).

A later `.STEP` line that the parser judges equivalent to an earlier one
replaces it rather than adding a loop; the exact equivalence test was not
established.

### 1.4 State carried between step points

This is the main behavioural point for a sweep engine.

- **Between `.STEP` points nothing numerical is carried.** At the start of
  every step point the solution vector that serves as the next initial guess,
  the device state vectors, auxiliary stored quantities, lead currents and any
  sensitivity vectors are set to zero. The time-step controller, output-time
  bookkeeping, history queues and breakpoint tables are reset, and the
  nonlinear solver is re-initialised. Each step point therefore starts its
  operating point from a zero guess, with device junction-voltage
  initialisation applied on the first Newton iteration, exactly as a standalone
  run would. There is no warm start from the previous step point.
- **Within a `.DC` sweep the previous point is the initial guess.** Consecutive
  points of a `.DC` sweep start Newton from the converged solution of the
  previous point (continuation). The exception is when an inner sweep variable
  wraps back to its first value in a multi-variable `.DC`: then the solution
  and state are zeroed and the initial solution is re-initialised, and junction
  initialisation is re-enabled for the first Newton iteration of that point.
- **AC** step points zero the AC source vectors and reset the step controller.

Failure behaviour: a failed `.DC` point is recorded, the sweep moves on to the
next point (which then uses whatever solution state the failed attempt left;
whether that is the last successful point's solution or the unconverged
iterate was not determined), and the analysis reports failure at the end if any
point failed. In a `.STEP` loop the returned status is that of the **last**
step point only; an earlier failed point does not by itself fail the job (as
read; it may still be reported in logs).

### 1.5 Output

All step points go to the one `.PRINT` file, concatenated; in the default
format the index column restarts at zero for each step point and the stepped
values are not added automatically. Other formats put each step in its own
zone/plot section. A companion results file (`.res` suffix, always columnar
text) has one row per step point listing the swept values, plus one column per
`.RESULT` expression evaluated at the end of that step point.

---

## 2. Random sampling (`.SAMPLING`)

### 2.1 Model

`.SAMPLING` is an outer loop like `.STEP`, but the parameter values of point
$k$ come from a pre-generated sample set rather than a grid. The primary
analysis can be any analysis. Each sample point is run sequentially and
independently, with the same per-point reset as `.STEP` (§1.4): every sample
starts from a zero initial guess. The netlist is parsed and set up once for the
whole run.

Specification of uncertain inputs, two mutually exclusive ways:

1. **Explicit lists** on the `.SAMPLING` line: `param=`, `type=` (`normal`,
   `uniform`; `.EMBEDDEDSAMPLING` and `.PCE` also accept `gamma`), and per type
   `means=`, `std_deviations=` (normal), `lower_bounds=`, `upper_bounds=`
   (uniform; optional truncation bounds for normal and gamma), `alpha=`, `beta=`
   (gamma). All lists are comma-separated and must have the parameter list's
   length (mismatch is fatal). A negative standard deviation, a non-positive
   alpha or beta, or a lower bound not strictly below the upper bound is fatal.
2. **Expression operators** (`useExpr=true`): every random operator occurrence
   in the circuit's expressions becomes one uncertain input and the explicit
   lists are ignored (§2.5).

Run options go on `.options SAMPLES`:

| Option | Meaning | Default (as implemented) |
|---|---|---|
| `NUMSAMPLES` | sample count | required (fatal if absent), unless projection PCE |
| `SAMPLE_TYPE` | `MC` or `LHS`; anything else warns and selects `MC` | `LHS` in the code (the Reference Guide table says `MC`; the Users' Guide says `LHS`) |
| `SEED` | generator seed | see §2.3 |
| `COVMATRIX` | covariance matrix, row-major, comma list | none |
| `OUTPUTS` | expressions whose statistics are wanted | none |
| `MEASURES` | names of `.MEASURE`s whose statistics are wanted | none |
| `OUTPUT_SAMPLE_STATS` | emit statistics | on |
| `STDOUTPUT` | send statistics to the console | off |
| `REGRESSION_PCE`, `PROJECTION_PCE`, `ORDER`, `SPARSE_GRID`, `RESAMPLE`, `OUTPUT_PCE_COEFFS` | polynomial chaos (§4) | off; `ORDER` 4 |

If neither outputs nor measures are given a warning is issued and the run
proceeds with no statistics. A measure name that does not exist warns.

### 2.2 Sample generation

All $N$ samples for all $d$ parameters are generated before the first
analysis, into a $d \times N$ table. The generator is a 32-bit Mersenne Twister
(MT19937) seeded with the run seed; uniforms are drawn on $[0, 1)$.

**Monte Carlo (`MC`)**, no covariance. Loop over samples (outer) then
parameters (inner); for each draw one uniform $u$ and map it:

- uniform on $[\ell, h]$: $\ell + |h - \ell|\,u$;
- normal $(\mu, \sigma)$: $\mu + \sigma\,\Phi^{-1}(u)$, where $\Phi^{-1}$ is an
  inverse standard-normal CDF by rational approximation; if truncation bounds
  were given and the value falls outside, redraw (rejection) until inside;
- gamma (shape $\alpha$, scale $\beta$, mean $\alpha\beta$): drawn from the
  standard library's gamma generator, with the same rejection for bounds;
- two-point ("limit", from the expression operator, §2.5) with nominal $c$ and
  variation $v$: $c + v$ if $2u - 1 > 0$, else $c - v$.

Because the loop is sample-major, sample $k$ uses the generator's draws
$k d .. k d + d - 1$ (plus any rejection redraws), so the first $N$ samples of a
run with more samples are the same as a run with $N$ samples, when there are no
rejections.

**"Latin hypercube" (`LHS`)**, no covariance. Loop over parameters (outer)
then samples (inner). For each draw: $u \in [0,1)$, an integer bin $b$ uniform
on $1..N$, probability $P = (b - u)/N$, then $P$ is mapped as above (normal by
$\Phi^{-1}(P)$, with rejection-redraw of both $u$ and $b$ for truncation).
Gamma is not supported under LHS (fatal).

*Important observation:* the bin is drawn independently for each sample, with
replacement; it is not a permutation of $1..N$. The resulting $P$ is uniform on
$(0, 1]$ and independent across samples, so this "LHS" has no stratification
and behaves statistically like plain Monte Carlo with a different draw order.
A test that expects LHS variance reduction will not see it. Edge case: $b = N$
with $u = 0$ gives $P = 1$, for which $\Phi^{-1}$ is infinite and the
implementation stops with an error (probability about $2^{-32}/N$ per draw).
The MC path has the symmetric hazard at $u = 0$ for normal variables.

**With a covariance matrix** $\Sigma$ ($d \times d$, row-major). All parameters
are treated as normal; the types, bounds and per-parameter standard deviations
are ignored, and the `means=` list supplies $\mu$.

1. Fill a $d \times N$ matrix $X$ of standard normals: MC uses the library's
   normal generator directly; LHS uses the binned scheme above with
   $\Phi^{-1}$.
2. Factor $\Sigma$ by singular value decomposition, $\Sigma = U S V^\top$, and
   form $L = U S^{1/2}$.
3. Samples $Y = L X + \mu \mathbf{1}^\top$.

Symmetry and positive-definiteness are not checked; an indefinite matrix gives
wrong samples silently. Covariance is not supported with projection PCE (the
run stops). With regression PCE the scaling back to standard variables uses only
the diagonal of $\Sigma$, which is wrong for correlated inputs (the reading
notes this as a known limitation).

**Projection PCE** replaces the random table by the quadrature points (§4.3);
no random numbers are drawn and `NUMSAMPLES` is ignored.

### 2.3 Seeds and reproducibility

Precedence: command-line `-randseed` beats the netlist `SEED`, which beats an
internally generated seed from the operating system's entropy source. The seed
in use is always printed. In a parallel run the internal seed is drawn on one
rank and broadcast. Reproducibility therefore requires an explicit seed. The
same seed is reused later for PCE resampling (§4.5).

### 2.4 Per-sample evaluation and aggregation

For each sample $k$: set every uncertain input to its value in column $k$, run
the analysis, then record

- for each `OUTPUTS` expression: its value evaluated on the **final** solution
  of that sample's analysis (the last time point of a transient, the last point
  of a DC sweep);
- for each `MEASURES` entry: that measure's value for this sample.

The value is recorded whether or not the sample's analysis succeeded (as read;
a failed sample contributes whatever value its last state gives).

At the end, for each output, over the $N$ recorded values $v_k$:

- mean $\bar v = \frac1N\sum v_k$;
- variance $s^2 = \frac1N\sum (v_k - \bar v)^2$ (population, two-pass);
- standard deviation $s$;
- skewness $\mu_3 / s^3$ and kurtosis $\mu_4 / s^4$, with $\mu_3, \mu_4$ the
  population central moments computed from raw power sums
  ($\mu_3 = \overline{v^3} - 3\bar v\,\overline{v^2} + 2\bar v^3$, and the
  analogous four-term formula). Kurtosis is the plain (non-excess) form: 3 for
  a normal;
- minimum and maximum.

Any non-finite statistic is replaced by 0. Note the raw-power-sum form of
skew and kurtosis loses precision when the mean is large relative to the
spread. Statistics are printed (console when `STDOUTPUT`), labelled with the
sample type. They are not written into the `.PRINT` file. The `.PRINT` file and
the `.res` file behave as for `.STEP`, one block per sample; the `.res` file
lists each sample's parameter values.

### 2.5 Random operators in expressions (`useExpr=true`)

Recognised operators and the distribution each becomes:

| Operator | Distribution |
|---|---|
| `AGAUSS(mu, a, n)` | normal, mean $\mu$, std $a/n$ ($n$ optional, default 1) |
| `GAUSS(mu, r, n)` | normal, mean $\mu$, std $r\mu/n$ |
| `AUNIF(mu, a)` | uniform on $[\mu - a, \mu + a]$ |
| `UNIF(mu, r)` | uniform on $[\mu(1-r), \mu(1+r)]$ |
| `RAND()` | uniform on $[0, 1]$ |
| `LIMIT(c, v)` (two-argument form only) | two-point: $c \pm v$ with equal probability |

The three-argument `LIMIT` is an ordinary clamp, not random. **Without a UQ
analysis in the netlist, every random operator evaluates to its mean** (the
nominal value); they only become random when a sampling/PCE analysis asks for
them with `useExpr=true`.

Each occurrence of an operator is a separate uncertain input; two operators in
one expression are two inputs. Inputs are collected from global parameters,
model parameters and instance parameters, deduplicated per owning entity,
pruned if no device depends on them, and sorted by the name of the owning
parameter (so the input order, and hence which generator draw feeds which
input, depends on names, not netlist order).

Local versus global variation follows a documented indirection rule: if a
device parameter refers to a `.PARAM` whose own expression contains the random
operator (one level of indirection), every device using it gets its own
independent draw (local). If there is a further level (a `.PARAM` that merely
refers to another `.PARAM` holding the operator), every user sees the same draw
(global). Internally, subcircuit parameters that depend on local random
operators are promoted to per-instance variable parameters to make this work.

---

## 3. Embedded (simultaneous) sampling (`.EMBEDDEDSAMPLING`)

### 3.1 Model

Same inputs and options as `.SAMPLING` (on `.options EMBEDDEDSAMPLES`,
`NUMSAMPLES` must be $> 0$), but the sample loop is moved **inside** the
solver: the $N$ copies of the circuit are solved as one stacked system. Only
`.DC` and `.TRAN` are supported, and `.MEASURE` statistics are not available.

### 3.2 The stacked system

- Unknowns: $N$ blocks of $n$, one per sample. State and stored auxiliary
  vectors likewise have $N$ blocks.
- Jacobian: block-diagonal, $N$ blocks each with the original sparsity
  pattern; there is no coupling between samples.
- Each residual/Jacobian load loops over the samples: set that sample's
  parameter values (re-applied on every load), copy its block of solution and
  state into the single-circuit workspace, evaluate all devices, and copy the
  resulting residual pieces, Jacobian block and updated state back into block
  $k$. Device-convergence flags are combined over all samples.
- Linear solve, by default in a serial build: a general sparse direct LU of the
  whole $Nn \times Nn$ block-diagonal matrix treated as one matrix. An optional
  specialised solver exists; with the undocumented option `PARAMSOUTERLOOP=false`
  the unknowns are reordered unknown-major/sample-minor so that every original
  nonzero becomes an $N \times N$ diagonal block, which a block solver can
  exploit. Neither is the default path.

### 3.3 Lockstep consequences

All samples share one Newton iteration and one time grid:

- Newton convergence and the local truncation error estimate use weighted RMS
  norms over all $Nn$ entries at once. The stopping decision, and therefore the
  iteration count, is shared by all samples. It is not equivalent to the
  slowest standalone sample converging: for two scalar samples with normalised
  updates 1.2 and 0 the combined RMS is about 0.85, which passes a threshold of
  1 while the first sample alone would fail. Equality with the slowest
  standalone solve may be claimed only where a separate per-sample check has
  been verified. A single sample's error enters the RMS
  diluted by roughly $1/\sqrt N$, so a time step can be accepted while one
  sample exceeds tolerance by up to about $\sqrt N$ times (inference from the
  norm definition; whether any additional max-norm test applies in this mode
  was not established).
- A failed Newton solve or rejected step for any sample rejects the step for
  all; the Newton iteration count of every step is shared (see the RMS caveat
  above), not the slowest standalone sample's.
- Breakpoints are the union over samples.

### 3.4 Output

Because all samples exist at every accepted point, statistics are computed at
**every output time (or DC) point**: the output expressions are evaluated per
sample block and the moments of §2.4 computed. `.PRINT ES` writes, per output
expression and per point: mean, mean $+\sigma$, mean $-\sigma$, mean $+2\sigma$,
mean $-2\sigma$, $\sigma$, variance (columns suffixed accordingly), and, with
PCE enabled, the same seven from the PCE mean and standard deviation. With
`OUTPUT_ALL_SAMPLES=true` every sample's value is also written. The file name
carries an `ES` tag.

---

## 4. Polynomial chaos

### 4.1 Common basis

For $d$ uncertain inputs and order $P$ (`ORDER`, default 4, must be $\ge 0$):

- each uniform input on $[\ell, h]$ is written $\tfrac{h+\ell}2 + \tfrac{h-\ell}2\xi$
  with $\xi$ on $[-1, 1]$ and gets Legendre polynomials;
- each normal input is written $\mu + \sigma\xi$ with $\xi$ standard normal and
  gets (probabilists') Hermite polynomials;
- any other distribution (gamma, two-point) is fatal for PCE.

The multivariate basis is the total-order set: all products
$\Psi_\alpha(\xi) = \prod_j \psi_{\alpha_j}(\xi_j)$ with $\sum_j \alpha_j \le P$.
Its size is $\binom{d+P}{P}$ (e.g. $d=1, P=5$: 6; $d=8, P=2$: 45). An output is
approximated $O(\xi) \approx \sum_i c_i \Psi_i(\xi)$, and

$$\mathrm{mean} = c_0, \qquad \mathrm{var} = \sum_{i \ge 1} c_i^2 \langle \Psi_i^2 \rangle .$$

### 4.2 Regression PCE (`REGRESSION_PCE=true`)

Uses the MC/LHS samples. Requires $N \ge$ basis size (fatal otherwise); the
documentation recommends at least twice the basis size. After all samples:

1. Map each sample back to standard variables $\xi$ (inverse of the maps above).
2. Build the $N \times K$ matrix $V_{ki} = \Psi_i(\xi^{(k)})$.
3. Solve $\min_c \|V c - v\|_2$ by a QR-based dense least-squares solve.

### 4.3 Projection PCE / NISP (`PROJECTION_PCE=true`)

The sample points are quadrature nodes, chosen before the run:

- full tensor Gauss rule: $P + 1$ points per dimension, $(P+1)^d$ in total
  (e.g. $d = 8$, $P = 2$: 6561);
- Smolyak sparse grid (`SPARSE_GRID=true`) on the total-order index set
  (e.g. $d = 8$, $P = 2$: 129 points). A small drop tolerance ($10^{-12}$) is
  used when building the sparse basis.

The circuit is run at each node $\xi_q$ with weight $w_q$, then
$c_i = \frac{1}{\langle\Psi_i^2\rangle}\sum_q w_q\, O(\xi_q)\, \Psi_i(\xi_q)$.

### 4.4 Where PCE applies

With `.SAMPLING`, coefficients are fitted once at the end, from each sample's
final output values (so PCE of a node voltage uses only its final value; the
documentation recommends measures there). With `.EMBEDDEDSAMPLING`, the fit is
repeated at every output point, giving PCE moments as functions of time.

### 4.5 Resampling the surrogate (`RESAMPLE=true`)

After fitting, 1000 points (fixed count) are drawn with the same sample type
and the same seed as the run, mapped to $\xi$, the polynomial evaluated at
each, and the §2.4 statistics reported. Because the seed is reused, the MC
resample's leading points repeat the original sample set.

### 4.6 Intrusive PCE (`.PCE`)

Experimental, `.DC` and `.TRAN` only; options on `.options PCES`. The
unknowns are the PCE coefficients of every circuit unknown: $K$ blocks of $n$
($K$ = basis size). Each residual/Jacobian load:

1. Evaluate the current coefficient vectors at every quadrature node to get
   per-node solutions (current and history).
2. Run the device evaluation at each node with that node's parameter values.
3. Project residual vectors onto the basis by quadrature.
4. For the Jacobian, project each matrix entry to coefficients $J_k$ and form
   the Galerkin block $(i, j)$ as $\sum_k J_k\, \frac{\langle\Psi_i\Psi_j\Psi_k\rangle}{\langle\Psi_i^2\rangle}$,
   a coupled $Kn \times Kn$ system solved as a whole.

Cost per Newton iteration: one device evaluation per quadrature node plus a
coupled solve of size $Kn$. Statistics per output point come from the
coefficients directly. Voltage limiting in this mode involves a separate
auxiliary solve whose details were not read.

---

## 5. Sensitivities (`.SENS`)

### 5.1 Interface

`.SENS objfunc={expr}[,{expr}...] param=p1[,p2...]` with
`.options SENSITIVITY DIRECT=0|1 ADJOINT=0|1 ...`. Objectives are arbitrary
expressions of solution variables and parameters. At least one objective and at
least one parameter are required (fatal otherwise); parameters are never
inferred. `sensdevicename=<name>` (experimental, independent V or I sources
only, one device) takes all of that device's parameters instead, and may not be
combined with `param=`. AC uses `objvars=<nodes>` and/or
`acobjfunc={expr}` instead of `objfunc`.

Options (documented defaults; some undocumented options also exist):

| Option | Meaning | Default |
|---|---|---|
| `DIRECT` | forward (direct) method | 0 |
| `ADJOINT` | adjoint method | 0 |
| `OUTPUTUNSCALED` / `OUTPUTSCALED` | raw $dO/dp$ / normalised $\frac{dO}{dp}\cdot\frac{p}{100}$ | on / off |
| `STDOUTPUT` | console table | off |
| `ADJOINTBEGINTIME`, `ADJOINTFINALTIME` | window of transient objective times | 0, effectively infinity |
| `ADJOINTTIMEPOINTS` | explicit transient objective times | none |
| `REUSEFACTORS` (undocumented) | reuse the last Newton LU for sensitivity solves | on |
| `SQRTETA` (undocumented) | finite-difference relative step $\eta$ | $\sqrt{\varepsilon_{mach}} \approx 1.49\times10^{-8}$ unless given |
| `DIFFERENCE` (undocumented) | `FORWARD` or `REVERSE`; `CENTRAL` is rejected | forward |
| `FORCEFD`, `FORCEDEVICEFD`, `FORCEANALYTIC` (undocumented) | force a derivative source; fatal if the forced source is unavailable | off |

The internal default when no `.options SENSITIVITY` line is present appears to
favour adjoint-only, unlike the documented table; this was not resolved.

The "normalised" value is the change in $O$ per one-percent change in $p$:
$\frac{dO}{dp}\cdot p/100$. Check: a divider $R_1 = R_2 = 10\,\Omega$ from 5 V with
$O = \tfrac12 (V_B - 3)^2$ gives $dO/dR_1 = +0.0625$, $dO/dR_2 = -0.0625$ and
normalised $\pm 6.25\times10^{-3}$, by both methods.

### 5.2 Parameter derivatives of the residual

Every method needs $\partial f/\partial p$, $\partial q/\partial p$,
$\partial b/\partial p$ at the converged point. Per parameter, in order of
preference:

1. analytic, from the device (hand-derived or automatic differentiation);
2. device-level numerical derivative, if the device offers one;
3. global finite difference: perturb $p$ by $\delta = \eta |p|$ (if
   $\delta < 10 \times$ the smallest normal double, use $\delta = \eta$), add
   $\delta$ (forward) or subtract it (reverse), reload $f, q, b$ at the
   unchanged $x$, difference against the saved originals, divide by $\delta$,
   and restore $p$ and the vectors.

When any parameter needs finite differences, the load that separates linear
from nonlinear contributions is disabled so that all contributions are
re-evaluated. The Jacobian is reloaded at the converged point before the
sensitivity solves.

### 5.3 DC / operating point: direct

From $F(x(p), p) = 0$:

$$G\,\frac{dx}{dp} = -\left(\frac{\partial f}{\partial p} - \frac{\partial b}{\partial p}\right), \qquad
\frac{dO}{dp} = \frac{\partial O}{\partial x}\cdot\frac{dx}{dp} + \frac{\partial O}{\partial p}.$$

One linear solve per parameter, all with the same matrix. By default the LU
factors of the final Newton iteration are reused, so each parameter costs one
forward/back substitution. (Those factors belong to the last Newton iterate,
not exactly the converged point; the difference is of the order of the last
Newton update. `REUSEFACTORS=0` refactors.) $\partial O/\partial x$ comes from
differentiating the objective expression. The right-hand side and Newton
vectors are saved before and restored after, so the sensitivity solves do not
disturb the analysis.

### 5.4 DC / operating point: adjoint

One transposed solve per objective:

$$G^\top \lambda = \left(\frac{\partial O}{\partial x}\right)^\top, \qquad
\frac{dO}{dp_j} = -\lambda \cdot \left(\frac{\partial f}{\partial p_j} - \frac{\partial b}{\partial p_j}\right)\ \text{for every } j .$$

Uses the same factors (transposed solve). Cost: objectives $\times$ one solve,
plus one dot product per parameter. As read, this path does not add the
objective's explicit $\partial O/\partial p$ term that the direct path adds; for
an objective that names the parameter directly the two methods could differ.
This was not confirmed by running.

### 5.5 Transient: direct (forward sensitivity)

Follows Hocevar's formulation. After each **accepted** step, with the
integrator written as $\dot q_{n+1} \approx (\alpha_0 q_{n+1} + \alpha_1 q_n + \alpha_2 q_{n-1})/h$
(variable-step BDF of order 1 or 2; $\alpha_2 = 0$ at order 1; an analogous
form is used for the trapezoidal one-step method), the sensitivity
$s = dx/dp$ satisfies

$$\left[\frac{\alpha_0}{h} C + G\right]_{n+1} s_{n+1} =
-\left[\frac{\alpha_0 q'_{n+1} + \alpha_1 q'_n + \alpha_2 q'_{n-1}}{h} + f'_{n+1} - b'_{n+1}\right]
- \frac{\alpha_1}{h}(C s)_n - \frac{\alpha_2}{h}(C s)_{n-1},$$

where $'$ is $\partial/\partial p$ and $(Cs)_n$ is the product stored from step
$n$. For backward Euler ($\alpha_0 = 1$, $\alpha_1 = -1$) this reduces to the
Users' Guide form. The matrix is the converged step's Jacobian, so its factors
are reused (one substitution per parameter per step). After the solve, $C s$ and
$G s$ are stored for the next steps, and $dO/dp$ is formed as in §5.3 at that
time point. Initial condition: $s_0$ is the operating-point direct sensitivity
(§5.3) at $t = 0$. The sensitivities ride on the forward time grid with **no
error control of their own**. Output is one row per output time point.

### 5.6 Transient: adjoint

A discrete adjoint of the integrator, run after the forward transient as a
separate backward pass. Only **one** objective is allowed (fatal otherwise).

The forward run stores the full history: time, step size, integration order,
solution and state at every step. Objective times:

- `ADJOINTTIMEPOINTS`: each requested time is mapped to the first stored step
  at or after it; the forward run inserts breakpoints at these times so a step
  lands on them. Requests beyond the end are dropped.
- else, if **both** `ADJOINTBEGINTIME` and `ADJOINTFINALTIME` are given, every
  stored step inside the window;
- else every stored step (the default, and expensive: each step is a separate
  objective).

For each objective step $m$, a backward recursion $n = m, m-1, \dots, 0$:

1. Restore the stored solution/state of step $n$, recompute the integrator
   coefficients of steps $n+1$ and $n+2$ from the stored step sizes and orders,
   reload the Jacobian $J_n = \frac{\alpha_0}{h} C + G$ at step $n$ (at $n = 0$ the
   DC Jacobian $G$), with voltage limiting disabled.
2. Right-hand side: $(\partial O/\partial x)^\top$ at step $m$ only (zero for
   $n < m$), plus the coupling from the later adjoint vectors through the
   transposed charge Jacobian of step $n$ weighted by the later steps'
   integrator coefficients, i.e. terms of the form
   $-\frac{\alpha_1^{(n+1)}}{h_{n+1}} C_n^\top \lambda_{n+1}$ and
   $-\frac{\alpha_2^{(n+2)}}{h_{n+2}} C_n^\top \lambda_{n+2}$.
3. Solve $J_n^\top \lambda_n = \text{rhs}$ with a fresh factorisation (factors
   are deliberately not reused here).
4. Accumulate $\frac{dO}{dp_j} \mathrel{+}= \lambda_n \cdot g_{j,n}$, where $g_{j,n}$
   is the step-$n$ parameter residual of §5.5 **without** the chain-rule
   $(Cs)$ terms (stored during the forward run, or recomputed for the two or
   three most recent steps in a lower-memory mode).

Cost: for $K$ objective times at steps $m_1..m_K$, $\sum_k (m_k + 1)$
factorisations and transposed solves. The guidance is to use one or a few time
points. Output goes to a separate `TRANADJOINT` print file (one row per
objective time), because the forward outputs are closed by then.

### 5.7 AC sensitivities

AC solves $J(\omega)\,X = B$ with $J = G + j\omega C$ about the operating point,
handled as a real $2n$ system with blocks $[G, \cdot\,; \cdot\,, G]$ on the
diagonal and $\omega C$ off the diagonal. Differentiating,

$$J X' = B' - J' X, \qquad J' = \frac{\partial J}{\partial p} + \frac{\partial J}{\partial x}\frac{dx_{op}}{dp}.$$

Precomputation, once after the operating point:

1. Operating-point direct sensitivities $dx_{op}/dp$ for all parameters
   (needed in full, so the direct method is used here regardless).
2. For each parameter: if the parameter changes only the AC excitation (for
   example the AC magnitude or phase of a source) and leaves the linearised
   matrix fixed, $J' = 0$ and only $B'$ is needed (analytic or
   device-numerical). A parameter on an independent source that also moves the
   operating point (for example the DC value of a source that biases a
   nonlinear device) is not in this class: $dx_{op}/dp \ne 0$ makes
   $\partial J/\partial x \cdot dx_{op}/dp$ nonzero. Observed with Xyce 7.10.0:
   `Vb in 0 DC 0.6 AC 1`, 1 k$\Omega$ from `in` to `x`, a diode from `x` to
   ground (`IS=1e-12 N=1`); at 1 Hz the direct derivative of the real part of
   $V(x)$ with respect to the DC value is $-1.00985$, and a central difference
   of separate AC runs at 0.5999 V and 0.6001 V gives $-1.01174$, whereas the
   shortcut would give zero. Else, if the device provides
   analytic matrix derivatives, use them. Else, finite differences: perturb
   $p$ by $\delta = \eta|p|$ **and** move the operating point to
   $x_{op} + \frac{dx_{op}}{dp}\delta$, reload $G$, $C$ and $B$, and form
   $(G_{pert} - G)/\delta$, $(C_{pert} - C)/\delta$, $(B_{pert} - B)/\delta$; this
   captures both terms of $J'$ at once. Restore everything.
3. Store $J'$ with the $C$ part not yet multiplied by $\omega$; at each
   frequency only the $\omega$ scaling is applied.

Per frequency: direct solves $J X' = B' - J' X$ per parameter with the AC
factors at that frequency; adjoint solves $J^\top \lambda = (\partial O/\partial X)^\top$
per objective. Each objective yields four objectives: real part, imaginary
part, magnitude and phase. With $X = x_r + j x_i$ and $|X| > 0$:
$d|X| = (x_r\,dx_r + x_i\,dx_i)/|X|$, $d\varphi = (-x_i\,dx_r + x_r\,dx_i)/|X|^2$,
converted to degrees when phase output is in degrees; both are set to 0 when
$|X| = 0$. The console table reports, per parameter, the $\delta$ used and
whether a finite difference was involved. Edge case: unlike the DC path, the AC
precomputation step has no floor for $p = 0$, so $\delta = 0$ appears possible
there (not confirmed). AC sensitivities with an AC sweep over model parameters
are not supported ($J'$ is computed once).

### 5.8 Output files

`.PRINT SENS` writes, per output point, each objective's value followed by one
column per (objective, parameter, method) pair, named like
`d{obj}/d{p}_dir` or `_adj`; a time column for transient, a frequency column
for AC (separate file tag for AC). There is no column selection on the print
line: all requested sensitivities are written. Transient adjoint uses
`.PRINT TRANADJOINT`.

---

## 6. Cost summary

| Method | Circuit solves | Linear algebra |
|---|---|---|
| `.STEP` / `.SAMPLING`, $N$ points | $N$ full analyses, each a cold start | per analysis as usual |
| `.DC` sweep | one per point, warm-started | as usual |
| Embedded sampling | one stacked analysis, lockstep | factor of an $Nn$ block-diagonal system each Newton iteration |
| Regression PCE | as sampling with $N \ge \binom{d+P}{P}$ | plus one $N\times K$ least squares per output (per time point if embedded) |
| Projection PCE | $(P+1)^d$ or sparse-grid count | plus one quadrature sum per coefficient |
| Intrusive PCE | one coupled analysis | $Kn$ coupled system; one device evaluation per node per iteration |
| DC direct | none extra | one substitution per parameter (reused LU) |
| DC adjoint | none extra | one transposed substitution per objective |
| Transient direct | none extra | one substitution per parameter per accepted step |
| Transient adjoint | none extra | $\sum_k (m_k+1)$ fresh factorisations and transposed solves |
| AC direct | one OP direct pass + up to one perturbed reload per parameter | one substitution per parameter per frequency |

---

## Considerations for capsaicin

Xyce is studied here as a source of ideas, not as a target. capsaicin does not aim to reproduce Xyce: its reference and differential-test oracle stays ngspice, its goal stays a faster engine, and an idea below is adopted only where capsaicin's own measurements (the profile and benchmarks) justify it. Where a test against Xyce is mentioned, it is an optional experiment for judging whether an idea is worth having, never a parity requirement. Behaviour described in this spec is not a compatibility contract.

capsaicin's `docs/sweeps.md` already settles a job model of independent
variants (each must equal its standalone run), per-variant time steps,
variant-per-lane batching and a deterministic queue; `docs/monte-carlo.md`
settles counter-based addressable sampling and distribution-level acceptance
tests. It has nothing yet on sensitivities, sweep-point warm starts, PCE, LHS,
correlated inputs or the definition of reported statistics. Ranked by value to
capsaicin:

1. **Operating-point sensitivities, direct and adjoint, reusing the converged
   factors (§5.2 to §5.4).** Cheapest high-value addition: one substitution per
   parameter (direct) or per objective (adjoint) on factors that already exist.
   It needs one new solver entry point, a transposed solve, in the solver
   interface named in `sweeps.md` §9.1, plus parameter derivatives
   $\partial f/\partial p$ from devices (with the $\eta|p|$ finite-difference
   fallback). It also enables a first-order statistical estimate
   $\sigma_O^2 \approx \nabla_p O^\top \Sigma\, \nabla_p O$ to cross-check Monte
   Carlo cheaply. Decide whether to refactor at the converged point rather than
   reuse the last iterate's factors (§5.3); for byte-reproducibility either is
   fine, but it changes the numbers by the size of the last Newton update.
   *Tests:* direct versus adjoint agree to round-off on every deck; both agree
   with a central finite difference of capsaicin's own operating point to about
   $10^{-6}$ relative; the divider example of §5.1 gives $\pm 0.0625$ and
   $\pm 6.25\times10^{-3}$; differential test against Xyce `.SENS` on a diode
   and a BSIM4 operating point (model parameters `IS`, `VTH0`), with the
   tolerance set by Xyce's finite-difference step ($\approx\sqrt{\varepsilon}$
   relative error).

2. **An explicit state-carry policy per unit kind (§1.4).** Xyce cold-starts
   every `.STEP`/sample point but warm-starts consecutive `.DC` points from the
   previous solution (ngspice does the same for `.dc`). `sweeps.md` §4.5 and
   §10 row 6 send `.dc` points into the queue as independent operating-point
   units, which implies cold starts. That costs Newton iterations and, on
   circuits with several stable states (latches, Schmitt triggers, hysteresis),
   can converge to a different branch than the oracle. Recommendation: keep
   variants cold-started (as required by standalone equivalence), but make the
   points of one variant's `.dc` sweep a sequential chain seeded from the
   previous point, with the zero-and-reinitialise rule when an inner sweep
   variable wraps. *Tests:* a Schmitt-trigger `.dc` up/down sweep matches
   ngspice's and Xyce's branch; the iteration count per point is reported and
   is lower than cold start; a `.STEP`-equivalent job is byte-identical to
   standalone runs.

3. **A written definition of the reported statistics (§2.4, §3.4).** Specify
   population versus sample variance (Xyce uses $1/N$), the kurtosis convention
   (Xyce: non-excess), two-pass or compensated computation of every moment (not
   raw power sums), handling of non-finite results and failed samples (Xyce
   includes a failed sample's last value silently; capsaicin should exclude it
   and report the count), mean $\pm\sigma$ and $\pm 2\sigma$ bands, and
   measure-based outputs. Per-time-point statistics are cheap in Xyce only
   because of lockstep; with capsaicin's per-variant grids they need a stated
   interpolation onto a common grid (`sweeps.md` §10 row 7) or should be limited
   to measures. *Tests:* statistics of a known sample list match closed-form
   values; results are identical for any thread count (reduction in sample
   order, as `monte-carlo.md` §3.5 requires); a 2-sample case distinguishes
   $1/N$ from $1/(N-1)$ when comparing to Xyce.

4. **Input distributions beyond independent normals and uniforms (§2.2).**
   Truncated normal (rejection, so the mean and spread shift), gamma, the
   two-point `LIMIT` operator, and correlated normals through a matrix square
   root of a covariance (Xyce: SVD, no definiteness check; capsaicin should use
   Cholesky and reject non-positive-definite input). A genuine Latin hypercube
   (a permutation of strata per parameter) is worth adding, but note Xyce's
   "LHS" is not stratified, so differential tests against Xyce must treat it as
   plain Monte Carlo. A true LHS conflicts with "sample $k$ depends only on
   seed and $k$" unless the permutation is itself counter-based (a keyed
   bijection on $0..N-1$), and it makes sample $k$ depend on $N$; that trade-off
   should be written down. *Tests:* the sample covariance of correlated draws
   matches the supplied $\Sigma$ (or normalise the sample covariance to a
   correlation and compare with the correlation implied by $\Sigma$; for
   diagonal entries 4 and 9 and off-diagonal 3 that is 0.5); truncated-normal moments match the analytic truncated
   moments; LHS marginal histograms have exactly one sample per stratum.

5. **Random-operator semantics (§2.5).** Xyce documents the same
   local/global indirection rule that `monte-carlo.md` §1 measured in ngspice,
   so capsaicin's deliberate "one value per named parameter" choice disagrees
   with both oracles for directly-random `.param`s; and Xyce returns the
   nominal value when no UQ analysis is present, whereas ngspice draws on every
   load. Both facts belong in `monte-carlo.md`'s oracle-difference list.
   *Tests:* a deck with `.param r = aunif(1k, 0.4k)` used on three resistors
   shows three independent draws in Xyce and ngspice and one shared draw in
   capsaicin; the same deck without a UQ command gives exactly the nominal in
   Xyce.

6. **Non-intrusive polynomial chaos as a surrogate over the existing job
   model (§4.2 to §4.5).** Quadrature nodes are deterministic variants, so
   projection PCE maps directly onto capsaicin's variant table; Smolyak sparse
   grids keep the count manageable (129 nodes for 8 inputs at order 2). Regression
   PCE reuses Monte Carlo variants. The payoff is cheap moments and cheap
   resampling for smooth figures of merit. *Tests:* the voltage across one
   uniform resistor driven by a fixed current is affine in the input, so its
   analytic mean and variance must be reproduced exactly by order-1 projection
   PCE. A voltage divider is not affine: with a 1 V source, upper resistance
   uniform on [1, 3] $\Omega$ and lower resistance 1 $\Omega$, the output
   $1/(1+R)$ has exact mean $\ln 2/2 \approx 0.346574$, while Xyce 7.10.0 with
   `PROJECTION_PCE=1 ORDER=1` returns 0.346154, as the two-point quadrature of
   §4.3 predicts, so a divider test needs an approximation tolerance; basis sizes equal $\binom{d+P}{P}$; PCE mean and
   standard deviation agree with 10,000-sample Monte Carlo under the
   `monte-carlo.md` §4 acceptance limits.

7. **Transient direct sensitivities (§5.5).** Moderate cost, one substitution
   per parameter per accepted step on existing factors, and compatible with
   per-variant time steps. Note that Xyce applies no error control to the
   sensitivity; capsaicin may want an optional inclusion of $s$ in the step
   error norm. *Tests:* RC decay with $V(0) = 1$ has
   $\partial V/\partial R = \frac{t}{R^2C}e^{-t/RC}$ and
   $\partial V/\partial C = \frac{t}{RC^2}e^{-t/RC}$; agreement with a
   finite difference of two capsaicin transients on fixed grids.

Lower priority or not recommended: transient adjoint (heavy, needs full
history storage and a refactorisation per backward step; worth it only for
many-parameter, few-time-point problems); AC sensitivities (useful, but they
need the operating-point machinery of item 1 first); embedded lockstep sampling
and intrusive PCE. Lockstep is policy A of `sweeps.md` §6.2, which capsaicin
rejected, and Xyce's version shows the cost concretely: the shared RMS error
norm lets an outlier sample be under-resolved, and results depend on which
samples share the job. A useful differential test of capsaicin's choice is to
run one outlier sample inside a Xyce embedded-sampling job and alone, and show
that capsaicin's variant result matches the standalone run while Xyce's
embedded result does not.
