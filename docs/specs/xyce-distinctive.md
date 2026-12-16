# Xyce features beyond capsaicin's roadmap: behavioural specification

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437 (2026-12-07)
Licence:   as recorded in the Xyce row of docs/sources.md
Read on:   2026-12-16
Scope:     Survey of Xyce capabilities outside capsaicin epics #3-#24; behaviour of harmonic balance, small-signal noise, measurement and spectral post-processing, and behavioural sources
```

This document was written under the spec route of capsaicin's
`CONTRIBUTING.md`. It records what Xyce does, in prose and mathematics. It
holds no code, no identifiers from Xyce's source, and no quoted text beyond a
few words. Netlist keywords and documented `.OPTIONS` names are user interface
and are named as such. Where the source or the documents were unclear, or
where they disagree, this is said.

Sessions covering DC continuation, the Newton solver, transient integration,
linear solver strategy, and sweeps/sampling/sensitivity are separate. This
document does not repeat them.

## 0. Survey: what Xyce has that capsaicin's epics do not cover

capsaicin's epics (#3 foundation and oracle, #8 profile and differential
harness, #12 linear core with DC/AC/transient, #16 batched BSIM4, #20 sweep
engine, #24 compiled Verilog-A) cover a DC/AC/transient engine for corners and
Monte Carlo. Xyce has the following on top of that. The first four are
specified in sections 1 to 4. The rest are summarised in section 5.

| Capability | What it is | Specified here |
|---|---|---|
| Harmonic balance (`.HB`) | Periodic and quasi-periodic steady state in the frequency domain, driven by one or more tones | Section 1 |
| Small-signal noise (`.NOISE`) | Output and input-referred noise spectral density over frequency by the adjoint method, plus integrated totals and per-device contributions | Section 2 |
| Measurement and spectral post-processing (`.MEASURE`, `.FFT`, `.FOUR`, `.MEASURE FFT`) | Scalar metrics reduced from a run: crossings, delays, extrema, averages, errors, duty cycle, spectra, THD/SNR/ENOB | Section 3 |
| Behavioural sources (`B`, and `E`/`F`/`G`/`H` with expressions) | Voltage or current sources defined by an expression in node voltages, branch currents, time and tables | Section 4 |
| S/Y/Z-parameter extraction (`.LIN` with port devices) | Multi-port linear transfer parameters over an AC sweep, written as Touchstone | Section 5.1 |
| Multi-time PDE (`.MPDE`) and warped MPDE | Two time scales, fast axis discretised, slow axis integrated | Section 5.2 |
| Oscillator harmonic balance | Autonomous HB with the frequency as an unknown | Section 1.9 (undocumented in the guides) |
| Distributed-memory parallelism | Device distribution and matrix partitioning across MPI ranks | Section 5.3 |
| Digital behavioural gates | Gates and flip-flops with an analogue drive and load interface | Section 5.4 |
| Mixed-signal coupling interface | A library interface through which an external digital or system simulator steps the analogue engine | Section 5.5 |
| Model-order reduction | Projection-based reduced linear models of port networks | Section 5.6 (source only, undocumented in the guides) |
| Two-level Newton for power-node parasitics | Splitting a circuit into an inner and an outer Newton problem | Section 5.7 |
| Re-measure | Running the measurement stage again on a saved output file, without simulating | Section 3.8 |
| Device-level TCAD (1-D/2-D drift-diffusion), neuron and IBIS models | Special-purpose device families | Out of scope, listed only |
| Polynomial chaos, embedded sampling, `.STEP`, `.SAMPLING`, `.SENS` | Uncertainty and sensitivity | Covered by another session |

---

## 1. Harmonic balance

### 1.1 Problem solved

The circuit is the usual charge-oriented DAE in the unknown vector
$x(t) \in \mathbb{R}^n$ (node voltages and branch currents):

$$\frac{d}{dt} q(x(t)) + f(x(t)) + b(t) = 0 .$$

Harmonic balance looks for a steady state in which every unknown is a
truncated Fourier series over a finite set of frequencies
$\{\omega_k = 2\pi \nu_k\}$, with $\nu_0 = 0$ and the set closed under
negation:

$$x(t) = \sum_k X_k e^{j \omega_k t}, \qquad X_{-k} = \overline{X_k}.$$

Substituting and projecting onto each frequency gives one complex equation
block per frequency and per unknown:

$$R_k(X) = j\omega_k\, Q_k(X) + F_k(X) + B_k = 0,$$

where $Q_k$ and $F_k$ are the Fourier coefficients of $q(x(t))$ and $f(x(t))$
and $B_k$ those of the sources. The nonlinear functions are evaluated in time:
the coefficients are transformed to $S$ time samples $x(t_s)$, each device is
evaluated at each sample as in a transient load, and the sampled $q$ and $f$
are transformed back. With $S$ samples there are exactly $S$ real degrees of
freedom per unknown ($S = 2P + 1$ for $P$ positive frequencies), so the
time-to-frequency map is square and invertible.

The unknowns are stored in real-equivalent form: per circuit unknown, the DC
real part, the DC imaginary part (zero), then the real and imaginary parts of
each frequency. The solve is Newton's method on this real system of size
$n \cdot S$.

### 1.2 The frequency set

The netlist gives the fundamental tones: `.HB f1 [f2 ...]`. One tone or more is
allowed, with no fixed limit. `.OPTIONS HBINT NUMFREQ=N1[,N2,...]` gives the
number of positive harmonics per tone; it must have one entry per tone (a
mismatch is a user error). If `NUMFREQ` is given once with several tones, the
same count applies to each. Default `NUMFREQ` is 10.

**One tone.** The set is $\nu = k f_1$ for $k = -N_1 \dots N_1$, so
$S = 2N_1 + 1$ (21 by default).

**Several tones.** Each candidate frequency is an integer combination
$\nu = \sum_i k_i f_i$ with an index vector $(k_1, \dots, k_M)$. The vectors
that are kept depend on the truncation, `.OPTIONS HBINT SELECTHARMS`:

- **Box.** Every vector with $|k_i| \le N_i$ for each tone.
- **Diamond.** Every vector with $\sum_i |k_i| \le K$, where $K$ is the
  intermodulation order, `INTMODMAX`.
- **Hybrid.** The diamond set of order $K$, plus the pure harmonics of each
  single tone beyond $K$ up to that tone's own $N_i$, that is
  $k_i f_i$ for $K < k_i \le N_i$ with every other index zero.

`INTMODMAX` defaults to the largest $N_i$. With that default the hybrid set is
the plain diamond, because no tone has harmonics beyond $K$.

After the vectors are chosen, each one's frequency is computed and its
absolute value taken. The values are sorted and exact duplicates removed
(exact floating-point equality, so coincident mixing products that differ
only by rounding are not merged). Zero is removed and put back as the single
DC term, and the positive set is mirrored to negative frequencies. $S$ is then
$2 \times (\text{distinct positive frequencies}) + 1$. A user who gives
commensurate tones can therefore get fewer frequencies than the index count
suggests.

The Reference Guide gives the `SELECTHARMS` default as hybrid. The source
starts from box, and when the user does not set it, chooses hybrid for the
default transform method and box for the alternative described below. The
observable default is hybrid.

### 1.3 Time samples and the transform

**One tone.** The period is $T = 1/f_1$. The samples are uniform,
$t_s = sT/S$ for $s = 0 \dots S-1$, and the transform is an FFT of length $S$.

**Several tones, default method (almost-periodic transform).** The quasi-periodic
signal has no common period, so the samples cannot be uniform over one period.
Xyce does the following:

1. $T$ is the reciprocal of the smallest positive frequency in the set.
2. It draws $5S$ candidate times uniformly at random in $[0, T]$.
3. For each candidate it builds the column of basis values
   $[1, \cos \omega_1 t, \sin \omega_1 t, \dots, \cos \omega_P t, \sin \omega_P t]$.
4. It picks $S$ of the candidates greedily, by a Gram-Schmidt process with
   column pivoting. At each step it keeps the remaining column with the
   largest norm and removes that column's direction from every remaining
   column. This aims at a well-conditioned square transform.
5. The chosen times are sorted. The inverse transform is the $S \times S$
   matrix of basis values at those times. The forward transform is its
   explicit inverse.

The random draw is made on one process and broadcast. I did not establish
whether the generator is seeded deterministically. Treat the multi-tone sample
times as possibly different from run to run; results agree only to solver
tolerance.

**Several tones, artificial-frequency-mapping method.** This is chosen with
`.OPTIONS HBINT METHOD=AFM`, an option the source reads but the options table
does not document. Each tone is mapped to an artificial integer frequency
$\lambda_i$ so that the kept index vectors map one-to-one onto a contiguous
harmonic grid of one artificial tone. A single uniform FFT then works.

- With box truncation: $\lambda_1 = 1$ and
  $\lambda_i = \lambda_{i-1}(2N_{i-1} + 1)$.
- With diamond truncation, for $M$ tones and order $K$:
  $\lambda_i = K(M-1) - M + i + 1$ for $i = 1 \dots M$. For two tones this is
  $\lambda_1 = K$ and $\lambda_2 = K + 1$.
- Hybrid truncation is rejected for this method.

Physical frequencies are kept for $j\omega_k$ and for output. Only the
sampling uses the artificial grid. In the source, the uniform-grid path for
several tones is taken only when the method is AFM and the transient-assisted
initial guess is off. With the transient guess on, the random-sample path is
used even when AFM is requested. This looks deliberate but is not explained.

### 1.4 Initial guess

`.OPTIONS HBINT TAHB` chooses how the starting point is found (default 1):

- **`TAHB=1`, transient-assisted.**
  1. Xyce runs an ordinary transient over one period of the first tone,
     $[0, 1/f_1]$, with the integration order capped at 1 (backward Euler)
     and the user's `.OPTIONS TIMEINT` otherwise in force.
  2. If the run took fewer accepted steps than $1.2\,S$ and the relative
     error tolerance is still at least $10^{-6}$, it divides the relative
     tolerance by ten and runs again. It repeats this until the run takes
     enough steps or the tolerance falls below $10^{-6}$.
  3. If `STARTUPPERIODS=p` is given ($p > 0$), it first runs a transient over
     $p$ periods of the first tone to let start-up transients decay, then runs
     one more period and stores that period's solutions. The stored period
     therefore starts at $p/f_1$.
  4. Each required sample time is offset by $p/f_1$. For several tones, the
     sample time is first reduced modulo the first tone's period. Each sample
     is then interpolated linearly between the two stored transient points
     that bracket it. The solution, the device state and the charges are all
     interpolated this way.
  5. The interpolated samples are transformed to the frequency domain. That
     is the starting $X$.

  For several tones, the guess comes from a transient driven at the first
  tone's period, with every source present. The guide therefore advises
  listing the most nonlinear tone first.
- **`TAHB=2`.** The DC operating point is the starting guess: the DC
  coefficient is set and every harmonic is zero.
- **`TAHB=0`.** The guide says no transient is run. I could not tell from the
  source what the starting point is in that case (devices are told to load in
  DC mode). Treat it as unspecified.

`SAVEICDATA=1` writes the interpolated initial-condition samples to a file. The
`.PRINT HB_IC` and `.PRINT HB_STARTUP` variants select what goes in the
initial-guess and start-up files.

### 1.5 Newton iteration for HB

HB has its own nonlinear-solver parameter set, `.OPTIONS NONLIN-HB`. Its
defaults differ from transient and DC:

| Option | HB default |
|---|---|
| `ABSTOL` | 1e-9 |
| `RELTOL` | 1e-3 |
| `DELTAXTOL` | 1.0 |
| `RHSTOL` | 1e-4 |
| `MAXSTEP` | 200 |
| step strategy | full Newton step, no line-search damping |

These come from the source; the guide only says the defaults differ.
`.OPTIONS HBINT VOLTLIM` (default 1) turns device voltage limiting on or off
for the HB phase. During the transient that builds the guess,
`.OPTIONS DEVICE VOLTLIM` governs instead.

The Jacobian has the structure

$$J = \Gamma\, \mathrm{diag}_s\!\big(G(t_s)\big)\, \Gamma^{-1} + \Omega\, \Gamma\, \mathrm{diag}_s\!\big(C(t_s)\big)\, \Gamma^{-1},$$

with $G = \partial f/\partial x$ and $C = \partial q/\partial x$ at each sample,
$\Gamma$ the forward transform and $\Omega$ the block-diagonal $j\omega_k$.
Linear devices are loaded once and handled directly in the frequency domain.
Devices defined in the frequency domain, such as the N-port defined by a
Touchstone file in section 5.1, also go straight in. Only the nonlinear devices
are sampled in time.

### 1.6 Linear solve for HB

`.OPTIONS LINSOL-HB` (defaults below are from the options table):

| Option | Meaning | Default |
|---|---|---|
| `TYPE` | `AztecOO` or `Belos` (preconditioned GMRES, matrix-free), or `Direct` (assembled dense complex solve) | AztecOO |
| `PREC_TYPE` | `block_jacobi` or `none` | block_jacobi |
| `BLOCK_JACOBI_CORRECTED` | one-step correction to the block preconditioner | 0 |
| `DIRECT_SOLVER` | LAPACK | LAPACK |
| `AZ_KSPACE` | Krylov restart length | 50 |
| `AZ_MAX_ITER` | iteration cap | 200 |
| `AZ_TOL` | relative residual tolerance | 1e-9 |

**Matrix-free product.** For a direction $V$ in the frequency domain, the
product $JV$ is formed as follows:

1. Transform $V$ to the time samples.
2. Multiply sample $s$ by the stored $G(t_s)$ and $C(t_s)$.
3. Transform both results back.
4. Scale the charge part of each frequency block by $j\omega_k$.
5. Add the linear and frequency-domain device contributions.

**Block-Jacobi preconditioner.** The averaged matrices are

$$\bar G = \sum_s w_s G(t_s), \qquad \bar C = \sum_s w_s C(t_s),$$

with weights $w_s = (t_{s+1} - t_s)/T$, the fraction of the period each sample
covers (the last interval closes at $T$). The linear part is added. For each
frequency $k$ the block $\bar G + j\omega_k \bar C$ is formed in
real-equivalent form,

$$\begin{bmatrix} \bar G & -\omega_k \bar C \\ \omega_k \bar C & \bar G \end{bmatrix},$$

and factored. One sparse factorization is made per frequency, and all of them
share the sparsity pattern of $[\bar G\ \bar C;\ \bar C\ \bar G]$. Applying the
preconditioner means solving each frequency block on its own. The preconditioner
is exact for a linear circuit. It degrades as the circuit's operating point
moves further over the period.

With the correction enabled, the preconditioner also uses the deviations
$C(t_s) - \bar C$ and $G(t_s) - \bar G$ for one correction step. I did not read
this path in enough detail to specify it.

The guide recommends the direct solver only when the iterative one fails,
because the assembled system is dense across frequencies.

### 1.7 Output

- `.PRINT HB` (or `HB_FD` and `HB_TD`) writes two tables:
  - **Frequency domain.** The real and imaginary part of each requested
    quantity at each HB frequency, with a frequency column.
  - **Time domain.** The inverse transform evaluated on a uniform grid over
    $[0, T]$.
- `.OPTIONS HBINT NUMTPTS` sets the time-domain point count. The default is
  $S$. An even value is rounded up to the next odd number. The time-domain
  output can be finer than the solution's sample set because it is a
  re-evaluation of the Fourier series.
- With `.OP`, the DC operating point is reported too.
- `.MEASURE` has no HB mode; an `HB` measure is a parse error.
- `.STEP` is supported. Each step reruns the whole HB solve, including the
  initial-guess transient.

### 1.8 Limits and edge cases

- Behavioural and controlled sources whose expression contains `TIME` do not
  work in HB. Purely dependent ones do; see section 4.
- The guide's main advice is to raise `NUMFREQ` until the answer stops
  changing. Too few harmonics is the commonest failure, and too many costs
  memory roughly linearly in $S$.
- A `NUMFREQ` list whose length differs from the tone count is an error.
- An `HBINT` option that is not recognised is a warning, not an error.

### 1.9 Autonomous (oscillator) harmonic balance

This mode is present in the source and absent from both guides. It is turned on
by `.OPTIONS HBINT HBOSC=1` with `REFNODE=<node>`.

- One extra real unknown, a frequency scale $\alpha$, is appended. Every
  $\omega_k$ in the residual and the Jacobian becomes $\alpha\omega_k$, and
  device fast-time evaluation uses time divided by $\alpha$.
- One extra equation fixes the phase: the imaginary part of the fundamental
  coefficient at the reference node is zero.
- A reference node that cannot be found gives a warning.
- The transient used for the guess is run in a special no-op mode.

What the reported frequency means, and how the user supplies an initial
frequency estimate other than the `.HB` tone, I could not determine. Treat this
as experimental.

---

## 2. Small-signal noise analysis

### 2.1 Netlist interface

```
.NOISE V(out[,ref]) <src> LIN|OCT|DEC <points> <fstart> <fstop>
.NOISE V(out[,ref]) <src> DATA=<table>
```

- `V(out,ref)` is the output, the voltage difference of the two nodes; `ref`
  defaults to ground.
- `<src>` is an independent V or I source; input-referred noise is referred
  to it. It must carry an `AC` magnitude, and optionally a phase in degrees
  (default 0).
- The sweep is as for `.AC`. `DATA=` takes rows from a `.DATA` table. The rows
  can also set the AC magnitude and phase of sources and the values of linear
  device parameters, but not nonlinear device parameters, because those would
  change the operating point that the noise run linearises about.
- Both end frequencies must be positive, the end not below the start, and
  the point count at least 1.

### 2.2 Algorithm, per frequency

The DC operating point is solved once and the circuit linearised:
$A(\omega) = G + j\omega C$. At each frequency $f$:

1. **AC gain.** Solve $A x = b$ with the AC sources at their netlist
   magnitudes and phases. The gain is $H = x_{out} - x_{ref}$. Note that $H$
   includes the input source's AC magnitude, which is why the guide advises a
   magnitude of 1 at phase 0.
2. **Adjoint solve.** Solve $A^{T} y = e_{out} - e_{ref}$, where $e$ is a unit
   vector. This is the plain transpose, not the conjugate transpose. $y$ then
   gives the transfer from a unit current injected anywhere to the output.
3. **Per-source output noise.** Each device reports its noise sources. A noise
   source $s$ is a current-noise generator between two nodes $(a_s, b_s)$ with
   one-sided power spectral density $S_s(f)$ in A²/Hz, evaluated at the
   operating point (thermal, shot and flicker forms come from each device
   model). Its output contribution is
   $$N_s(f) = |y_{a_s} - y_{b_s}|^2\, S_s(f) \quad [\mathrm{V^2/Hz}].$$
4. **Totals.**
   $$\mathrm{ONOISE}(f) = \sum_s N_s(f), \qquad \mathrm{INOISE}(f) = \mathrm{ONOISE}(f) / \max(|H|^2, 10^{-20}).$$
   Both are power spectral densities, in V²/Hz, or A²/Hz when the input is
   a current source.

The adjoint solve gives every source's transfer with one extra solve per
frequency, whatever the number of noise sources. It can reuse the LU
factorization of $A$ by solving with the transpose.

### 2.3 Integrated noise

When the frequencies rise strictly (always for LIN/OCT/DEC; with `DATA=` the
check is made, and if it fails the totals are skipped with a warning), Xyce
integrates each noise source over each interval
$[f_{k-1}, f_k]$ separately, then sums. Within an interval the density is
taken to follow a power law $N(f) = a f^{e}$ through the two endpoint values:

- $e = (\ln N_k - \ln N_{k-1}) / (\ln f_k - \ln f_{k-1})$. Each logarithm is
  floored by evaluating it at no less than $10^{-38}$.
- If $|e| < 10^{-10}$, the integral is $N_k\,(f_k - f_{k-1})$.
- Otherwise $a = \exp(\ln N_k - e \ln f_k)$:
  - if $|e+1| < 10^{-10}$, the integral is $a\,(\ln f_k - \ln f_{k-1})$;
  - else it is $a\,(f_k^{e+1} - f_{k-1}^{e+1}) / (e+1)$.

The input-referred total uses the same rule applied to $N_s/|H|^2$. One quirk:
the gain used for both endpoints of an interval is the gain at the upper
frequency $f_k$, not each endpoint's own gain. For a flat gain this is
harmless. Where $|H|$ changes quickly between points, it differs from
integrating INOISE pointwise.

The totals (V² or A², an integrated power, not an RMS value) are written to the
log as total output and total input noise. Under `.STEP`, the stepped parameter
values come first.

### 2.4 Output

- `.PRINT NOISE` takes `INOISE` and `ONOISE` (spectral densities), any AC
  quantity (node voltages are the AC solution, with the full complex-operator
  set: real, imaginary, magnitude, phase, dB), and the DC value of a stepped
  source.
- `DNO(dev)` and `DNI(dev)` give a device's total output and input-referred
  contribution. `DNO(dev,src)` and `DNI(dev,src)` give one named noise source
  of that device; for a MOSFET the names include `rd`, `rs`, `id` and `fn`. A
  command-line option lists the valid device/source names for a netlist.
- Not every device model supplies noise sources; the Reference Guide has a
  per-device table.

### 2.5 Difference to check against the oracle

ngspice reports its noise spectra as an amplitude density (V/√Hz) and has its
own conventions for the totals. Xyce prints power densities (V²/Hz). I have not
checked this against ngspice's source, and should not have. capsaicin should
measure the oracle's units directly before it picks a convention.

---

## 3. Measurement and spectral post-processing

### 3.1 General model

A `.MEASURE` (or `.MEAS`) statement reduces one run to one scalar, or for the
continuous variants a list of scalars. Measures are evaluated online, at every
accepted point of the analysis, as the run proceeds. The points are accepted
transient time steps, DC sweep points, or AC/noise frequencies. Measures do not
use an interpolated, uniformly resampled output.

The modes are `TRAN`, `DC`, `AC` and `NOISE`, plus the `_CONT` variants and
`FFT`. An `HB` mode does not exist. Each mode has an independent variable:

| Mode | Independent variable |
|---|---|
| `TRAN` | time |
| `DC` | the first sweep variable of the `.DC` line; with `.DC DATA=`, the row index |
| `AC`, `NOISE` | frequency |

The measured `<variable>` can be any printable quantity, or an expression in
braces. In AC and NOISE mode a plain `V(a)` measures the real part, `VR(a)`. If
two measures share a result name, the last one wins and the earlier ones are
dropped with a warning.

### 3.2 Measurement window

A point takes part only if it lies inside the window:

- `TD`, `FROM` and `TO` give lower and upper bounds. If both a `FROM`/`TO`
  window and `TD` are given, the window is their intersection.
- The bounds are tested with a relative tolerance `MINVAL`:
  - a point is outside if $t < \mathrm{TD}(1-\mathrm{MINVAL})$ or
    $t < \mathrm{FROM}(1-\mathrm{MINVAL})$;
  - a point is outside if $t > \mathrm{TO}(1+\mathrm{MINVAL})$.
  - The frequency window uses the same rule.
- Points are not interpolated at the window edges. Integrals and averages run
  from the first accepted point inside the window to the last one.
- `TD` applies to TRAN only.
- Within the window, `RISE`/`FALL`/`CROSS` counting and the `WHEN`/`TRIG`/`TARG`
  conditions are applied.
- An empty window, for example `TO < FROM`, makes the measure fail.

`MINVAL` defaults to $10^{-12}$. It serves three purposes:

- the equality tolerance in `WHEN`/`AT` tests;
- the threshold margin in `DUTY`, `FREQ`, `ON_TIME` and `OFF_TIME`;
- the floor of the denominator in `ERR1`/`ERR2`.

Qualifier values (`FROM`, `TO`, `TD`, `AT`, `RISE`/`FALL`/`CROSS`, `ON`, `OFF`,
`DEFAULT_VAL`, `VAL`) may be expressions, but they must reduce to constants when
the measure is built: no solution variables, no global parameters, no other
measures.

### 3.3 Reductions over the window

In each formula, the $t_i$ are the accepted points in the window and the $v_i$
the measured values. Integrals use the trapezoidal rule over consecutive pairs
of accepted points.

| Type | Definition |
|---|---|
| `MAX`, `MIN` | Extreme $v_i$. `OUTPUT=TIME` (TRAN), `SV` (DC) or `FREQ` (AC/NOISE) reports the location instead of the value. |
| `PP` | $\max v_i - \min v_i$ |
| `INTEG` (`INTEGRAL`) | $\sum \tfrac12 (t_i - t_{i-1})(v_i + v_{i-1})$ |
| `AVG` | $\big[\sum \tfrac12 \lvert t_i - t_{i-1}\rvert (v_i + v_{i-1})\big] / \sum \lvert t_i - t_{i-1}\rvert$. With `MIN_THRESH`/`MAX_THRESH`, an interval counts, in both numerator and denominator, only when the current value lies inside the thresholds. |
| `RMS` | $\sqrt{\sum \tfrac12 (t_i - t_{i-1})(v_i^2 + v_{i-1}^2) \,/\, \sum (t_i - t_{i-1})}$, the trapezoid of the square, not the square of a trapezoid |
| `EQN` | The expression's value at the last point in the window. It may refer to other measures' results, which is how derived metrics such as a pulse width are composed. |
| `ERR1` (`ERR`) | $\sqrt{\tfrac1N \sum \big((M_i - C_i)/\max(\mathrm{MINVAL}, \lvert M_i\rvert)\big)^2}$ |
| `ERR2` | $\tfrac1N \sum \lvert (M_i - C_i)/\max(\mathrm{MINVAL}, \lvert M_i\rvert) \rvert$ |
| `ERROR` | L1, L2 (default) or infinity norm between the measured waveform and a column of a reference file (`FILE=`, `INDEPVARCOL=`, `DEPVARCOL=`, 0-based columns). TRAN/AC/NOISE interpolate the simulation onto the file's abscissae, so the norm is windowed to the file's range. DC compares point by point without interpolation. |

`ERR1` and `ERR2` skip points with $|M_i| < \mathrm{YMIN}$ (default $10^{-15}$;
`IGNOR` and `IGNORE` are synonyms) or $|M_i| > \mathrm{YMAX}$ (default
$10^{15}$).

### 3.4 Event measures: WHEN, FIND, DERIV, TRIG/TARG

**Crossing.** The condition `<a> = <b>` holds between two consecutive accepted
points when $a - b$ changes sign. Both $a$ and $b$ may vary. The crossing
instant is where the two straight lines through $(t_{i-1}, a_{i-1})$–$(t_i, a_i)$
and $(t_{i-1}, b_{i-1})$–$(t_i, b_i)$ intersect:

$$t^* = \frac{d - c}{\alpha - \beta},$$

where $a$ follows the line $\alpha t + c$ and $b$ follows the line $\beta t + d$.
If the two lines coincide, $t^* = t_i$.

A point where $|a - b| \le \mathrm{MINVAL}$ also satisfies the condition, at
$t_i$. One consequence: `WHEN TIME=<end>` can fail if the run stops a hair
before `<end>`.

| Measure | Result |
|---|---|
| `WHEN` | $t^*$ (or the sweep value or frequency) |
| `FIND <v> WHEN ...` | $v$ interpolated linearly to $t^*$ on the segment $[t_{i-1}, t_i]$; if the point itself met the condition within `MINVAL`, $v_i$ itself |
| `FIND <v> AT=<t>` | $v$ at the given abscissa. `FROM`/`TO` take precedence over `AT`. |
| `DERIV` (`DERIVATIVE`) | The derivative of $v$ at `AT=` or at the `WHEN` instant, estimated from the bracketing accepted points |
| `TRIG ... TARG ...` | $t_{\mathrm{targ}} - t_{\mathrm{trig}}$. Each clause is a crossing condition with its own `RISE`/`FALL`/`CROSS` and `TD`, or `AT=`. `FRAC_MAX=x` (TRAN only, a Xyce extension) sets the level to $x$ times the waveform's running maximum, so a 10–90% rise time needs no known amplitude. `VAL=` is accepted for HSPICE compatibility. |

**RISE, FALL and CROSS counting.** There are two modes.

- **Level-crossing**, used by WHEN, FIND-WHEN, DERIV-WHEN and TRIG/TARG with a
  level, and by MAX/MIN/PP when `RFC_LEVEL` is given. With level $L$:
  - a rise is counted when $v_{i} - L \ge 0$ and $v_{i-1} - L < 0$;
  - a fall is counted when $v_i - L \le 0$ and $v_{i-1} - L > 0$;
  - each rise or fall is also a cross.

  A value exactly at the level counts as reached from the side it came from.
  A sample landing exactly on $L$ on the way down after an exact hit on the
  way up does not count as a fall. The Reference Guide has a worked example.
- **Absolute**, the default for MAX/MIN/PP without `RFC_LEVEL`. A rise starts
  whenever the waveform starts increasing after not rising, and a fall
  whenever it starts decreasing after not falling. Crosses are still counted
  against zero. The first rise begins at the first step.

`RISE=n` selects the $n$-th event, and `LAST` the last one. For WHEN-type
measures the default is `CROSS=0`: the first qualifying crossing, with
differences from HSPICE when the condition already holds at $t = 0$. For
MAX/MIN/PP, the `RISE`/`FALL`/`CROSS` qualifier limits the window to that
rise or fall interval. The standard output reports each interval's start and
end.

**Continuous variants (`TRAN_CONT`, `DC_CONT`, `AC_CONT`, `NOISE_CONT`).** These
cover DERIV, FIND, WHEN and TRIG/TARG. They report every occurrence instead of
one. With `.OPTIONS MEASURE USE_CONT_FILES=1` (default), each continuous measure
goes to its own file.

### 3.5 Duty-cycle family (TRAN only, Xyce extensions)

`ON` and `OFF` levels default to 0. `MINVAL` widens the thresholds (the
exact margin per type is in the table).

| Type | Result |
|---|---|
| `DUTY` | Fraction of the window during which the signal is on: above `ON` − `MINVAL`, and not since fallen below `OFF` − `MINVAL` |
| `FREQ` | Cycle count divided by elapsed time. A cycle is an on/off traversal with thresholds `ON` − `MINVAL` and `OFF` + `MINVAL`. |
| `ON_TIME`, `OFF_TIME` | Total time above `ON` − `MINVAL` (below `OFF` + `MINVAL`), divided by the number of cycles |

The guide's threshold wording for DUTY (`OFF` − `MINVAL`) and FREQ
(`OFF` + `MINVAL`) is inconsistent. I did not resolve which sign the source
applies to each.

### 3.6 Failure, defaults and output files

A measure fails when its condition never occurs, its window is empty, or its
`AT` lies outside the run.

- **Standard output and log.** A failed measure always shows as `FAILED`, with
  a one-line reason and the window. A successful one shows its value, where it
  occurred, and the window.
- **Result file, failed.** The default is `FAILED`
  (`.OPTIONS MEASURE MEASFAIL=1`). With `MEASFAIL=0` the file gets the default
  value instead. That value comes from the measure's `DEFAULT_VAL=` or, for
  all measures, `.OPTIONS MEASURE DEFAULT_VAL`.
- **The documented default value disagrees.** The per-measure prose says 0.
  The options table, and the guide's own example output, give −1. Treat −1 as
  the observable default for `MEASFAIL=0`.
- **Precision.** 6 digits after the decimal point. The measure's
  `PRECISION=` sets it per measure, and `.OPTIONS MEASURE MEASDGT` overrides
  every measure.
- **Where it goes.** `PRINT=ALL` (default) writes the file and stdout;
  `STDOUT` writes stdout only; `NONE` writes nothing.
  `.OPTIONS MEASURE MEASPRINT` sets the same for all measures, and
  `MEASOUT=0` suppresses the file.
- **File names.** The file is `<netlist>.mt<k>` for TRAN, `.ms<k>` for DC and
  `.ma<k>` for AC/NOISE, where $k$ is the `.STEP` iteration counting from 0.
  Each line is `NAME = value`.
- **Per-step values.** A measure name can appear on a `.PRINT` line, which
  prints its value so far at every step.
- `.OPTIONS MEASURE USE_LTTM=1` restores an older TRIG/TARG behaviour, kept for
  backward compatibility.

### 3.7 Spectral post-processing

**`.FFT <ov> [NP=] [WINDOW=] [FORMAT=] [START=|FROM=] [STOP=|TO=] [FREQ=] [FMIN=] [FMAX=]`**
(TRAN only; one output per line, any number of lines)

- **Point count.** `NP` defaults to 1024 and must be a power of two. Another
  value is rounded to the nearer power of two in the linear sense between the
  neighbouring powers, with a warning. The minimum is 4; values of 0 or below,
  and 1 to 3, become 4.
- **Interval.** `START` and `STOP` default to the transient start and end.
- **Sample times.** The samples are uniform and exclude `STOP`:
  $t_i = \mathrm{START} + i\,(\mathrm{STOP} - \mathrm{START})/\mathrm{NP}$ for
  $i = 0 \dots \mathrm{NP}-1$, a periodic sampling of the window.
- **Getting the samples.** With `.OPTIONS FFT FFT_ACCURATE=1` (default), the
  transient is given a breakpoint at every sample time, so the integrator
  lands on each sample exactly. Values are taken when a step lands within the
  breakpoint equality tolerance. Otherwise, and always under re-measure, the
  stored waveform is interpolated to the sample times by Akima interpolation.
  `FFT_ACCURATE` is forced to 0 when `.OPTIONS OUTPUT INITIAL_INTERVAL` is
  used.
- **Window.** The window $w(i)$ is applied before the transform, with
  $L = \mathrm{NP} - 1$ (symmetric windows, `FFT_MODE=0`, default) or
  $L = \mathrm{NP}$ (periodic, `FFT_MODE=1`). The windows are:
  - `RECT`: 1
  - `BART`: $2i/L$ for $i < L/2$, else $2 - 2i/L$
  - `HANN`: $\sin^2(\pi i/L)$
  - `HAMM`: $0.54 - 0.46\cos(2\pi i/L)$
  - `BLACKMAN`: $0.42 - 0.5\cos(2\pi i/L) + 0.08\cos(4\pi i/L)$
  - `BLACK` (three-term Blackman-Harris, −67 dB):
    $0.42323 - 0.49755\cos(2\pi i/L) + 0.07922\cos(4\pi i/L)$
  - `HARRIS` (four-term, −92 dB):
    $0.35875 - 0.48829\cos + 0.14128\cos(2\cdot) - 0.01168\cos(3\cdot)$
  - `NUTTALL`:
    $0.3635819 - 0.4891775\cos + 0.1365995\cos(2\cdot) - 0.0106411\cos(3\cdot)$
  - `BARTLETTHANN`:
    $0.62 - 0.48|i/L - 0.5| + 0.38\cos(2\pi(i/L - 0.5))$
  - `COSINE2`: $0.5 - 0.5\cos(2\pi i/L)$
  - `COSINE4`: $0.375 - 0.5\cos(2\pi i/L) + 0.125\cos(4\pi i/L)$
  - `HALFCYCLESINE`, `HALFCYCLESINE3`, `HALFCYCLESINE6`: $\sin^{p}(\pi i/L)$
    with $p = 1, 3, 6$

  `TRIANGULAR` is deliberately not a synonym for `BART`. `ALFA` is accepted
  and ignored: there is no Gaussian or Kaiser window.
- **Coefficients.** With $D_k$ the DFT of the windowed samples, the one-sided
  coefficients are $X_0 = D_0/\mathrm{NP}$ and $X_k = 2D_k/\mathrm{NP}$ for
  $1 \le k \le \mathrm{NP}/2$. Under `FFT_MODE=1` the Nyquist bin
  $k = \mathrm{NP}/2$ is not doubled.
- **Reported values.**
  - Bin $k$ is at frequency $k/(\mathrm{STOP} - \mathrm{START})$.
  - Magnitude is $|X_k|$.
  - Phase is in degrees; it is reported as 0 when the magnitude is below a
    noise floor whose value I did not establish.
  - `FORMAT=NORM` (default when `FFT_MODE=0`) divides magnitudes by the
    largest magnitude, DC included. `UNORM` (default when `FFT_MODE=1`)
    reports raw magnitudes.
- **File.** The results go to `<netlist>.fft<k>` per step.
- **Metrics.** `.OPTIONS FFT FFTOUT=1` also prints, per `.FFT`, ENOB, SFDR,
  SNR, SNDR and THD, and a list of the 30 largest harmonics. `.MEASURE FFT`
  measures the same quantities by name. Bin indices:
  - fundamental bin: $f_0 = \mathrm{round}(\mathrm{FREQ}/(\mathrm{STOP} - \mathrm{START}))$
    if `FREQ` is given, else 1;
  - upper bin: $f_2 = \mathrm{round}(\mathrm{FMAX}/(\cdot))$ if given, else
    $\mathrm{NP}/2$, raised to $f_0$ if below it;
  - lower bin: $f_1 = \mathrm{round}(\mathrm{FMIN}/(\cdot))$ if given, else
    $f_0$ (or 1 if $f_2 < f_0$).

  The metrics:
  - **SNDR** $= 20\log_{10}\big(|X_{f_0}| / \sqrt{\sum_{1 \le i \le \mathrm{NP}/2,\ i \ne f_0} |X_i|^2}\big)$
  - **ENOB** $= (\mathrm{SNDR} - 1.76)/6.02$
  - **SNR**: as SNDR, but summing only bins that are not multiples of $f_0$,
    or that lie above $f_2$. In the default case there are no such bins.
  - **THD** $= 20\log_{10}\big(\sqrt{\sum_{2f_0 \le i \le f_2,\ f_0 \mid i} |X_i|^2} / |X_{f_0}|\big)$, in dB
  - **SFDR** $= 20\log_{10}\big(|X_{f_0}| / \max_{f_1 \le i \le f_2,\ i \ne f_0} |X_i|\big)$

  The `.MEASURE FFT` forms accept `BINSIZ`, `NBHARM`, `MINFREQ` and `MAXFREQ`
  qualifiers. I did not study how they interact with the line's own
  `FMIN`/`FMAX`.

**`.FOUR <freq> <ov> [ov ...]`** (TRAN only)

- **Window.** The last period of the run, $[T_{end} - 1/f, T_{end}]$. If the
  period is longer than the run, it is a user error.
- **Resampling.** The accepted points in that period are resampled onto 200
  uniform points by cubic-spline interpolation.
- **Coefficients.** For harmonics $h = 1 \dots 9$, Xyce forms
  $s_h = \tfrac{2}{200}\sum v_i \sin(2\pi h i/200)$ and
  $c_h = \tfrac{2}{200}\sum v_i \cos(2\pi h i/200)$. The DC term is the mean.
  - Magnitude: $\sqrt{s_h^2 + c_h^2}$.
  - Phase: $\mathrm{atan2}(c_h, s_h)$ in degrees, a sine-referenced phase.
  - Normalised magnitude and phase are relative to harmonic 1.
- **THD.** $100\sqrt{\sum_{h=2}^{9} (|X_h|/|X_1|)^2}$, in percent.
- **File.** The results go to `<netlist>.four<k>`.

**`.MEASURE TRAN ... FOUR <v> AT=<f> [NUMFREQ=10] [GRIDSIZE=200]`.** The same
computation inside a measure, with the harmonic count and interpolation grid
configurable, and honouring `FROM`/`TO`/`TD`. A failed `FOUR` measure is
reported as `FAILED` whatever the `MEASFAIL` and `DEFAULT_VAL` settings.

### 3.8 Re-measure

The `-remeasure <file>` command-line option reruns the measurement and FFT stage
on a previously written output file (`.prn`, `.csv` or `.csd`) without
simulating.

- Works for TRAN and DC, not AC.
- Only quantities that appeared on their own on the `.PRINT` line can be
  measured: node voltages, lead currents and branch currents. A quantity that
  appeared only inside an expression cannot. Power values are not interpreted.
- FFT runs with `FFT_ACCURATE=0`.
- A `.OP` line placed before the analysis breaks it.

---

## 4. Behavioural sources

### 4.1 Netlist interface

```
B<name> <n+> <n-> V={expr} [SMOOTHBSRC=0|1] [RCCONST=1e-9]
B<name> <n+> <n-> I={expr} [M=1]
```

The expression may use the following, beyond what a parameter expression
allows:

- node voltages `V(a)` and `V(a,b)`, including subcircuit-internal nodes
  written `X1:5`;
- currents through voltage sources, and through other devices that carry a
  branch current (`I(Vx)`, `I(X1:V4)`, `I(Em)`);
- `TIME`, `TEMP`, `VT`, `FREQ` and `GMIN`, and the constants `PI` and `EXP`;
- user functions from `.FUNC`, and parameters from `.PARAM` and
  `.GLOBAL_PARAM`;
- random operators such as `AGAUSS`;
- `ddt()` (time derivative), conditionals (`IF`) and tables (section 4.4).

Name scope: a node or source named in the expression must be in the same
subcircuit as the B device, or in a subcircuit it instantiates.

The PSpice-style controlled sources (`E`, `F`, `G` and `H` with `VALUE=` or
`TABLE`) are converted internally to equivalent B sources and behave
identically.

### 4.2 How the source enters the system

Positive current flows from `n+` through the source to `n-`.

- **Current form, `I=`.** The value $m \cdot e(x, t)$ is added to the KCL
  residual of `n+` and subtracted from that of `n-`, where $m$ is the
  multiplier `M`. The Jacobian receives $\pm m\, \partial e/\partial x_j$ for
  every unknown $x_j$ the expression depends on. `M` applies to the current
  form only.
- **Voltage form, `V=`, default.** One branch-current unknown $i_b$ is added.
  The KCL rows of `n+` and `n-` receive $\pm i_b$, and the branch row is
  $v_{+} - v_{-} - e(x, t) = 0$, with Jacobian $+1, -1$ on the node columns and
  $-\partial e/\partial x_j$ on each dependency.
- **Voltage form with `SMOOTHBSRC=1`** (instance parameter, or
  `.OPTIONS DEVICE SMOOTHBSRC=1` for all). No branch unknown is added. The
  source becomes a Norton-style equivalent between `n+` and `n-`:
  - the expression in series with a fixed 1 mΩ resistance, contributing a
    current $(v_{+} - v_{-} - e)/10^{-3}$;
  - in parallel with a fixed 1 MΩ shunt, $(v_{+} - v_{-})/10^{6}$;
  - and a capacitance $\mathrm{RCCONST}/10^{-3}$ farads, so that the series
    resistance and this capacitance have time constant `RCCONST`
    (default $10^{-9}$ s, also settable through `.OPTIONS DEVICE`).

  The result is a first-order low-pass on the output. A step in the expression
  (for example an `IF` on a node voltage) becomes an exponential edge that the
  integrator can follow, instead of an infinite slope that drives the time step
  to its floor. It applies only to the voltage form. The output is no longer
  exactly $e$. It is loaded by the 1 mΩ source resistance and the 1 MΩ shunt.

Derivatives are exact derivatives of the expression. The expression is held as
a tree and differentiated by the chain rule (forward mode) with respect to each
solution variable it references; no finite differences are used. `ddt(arg)`
inside an expression turns each `arg` into a state quantity, which the time
integrator differentiates like a charge. Its derivative with respect to the
unknowns then carries the integrator's leading coefficient.

### 4.3 Breakpoints and discontinuities

- **Time-only discontinuities.** A step in time, or a table in time, can be
  found in advance. Xyce places a time-integration breakpoint there.
- **`TABLE` and `FASTTABLE`.** `TABLE` adds a breakpoint at every abscissa of a
  table whose independent variable is time. `FASTTABLE` adds breakpoints only
  at the first and last abscissa; that is the only difference between them.
- **Interpolators.** The smooth interpolators (section 4.4) add breakpoints
  only at the table ends.
- **Solution-dependent steps** cannot be predicted. The guide's remedies are
  to rewrite the expression smoothly or to use `SMOOTHBSRC`.

### 4.4 Tables and interpolators inside expressions

Tables can be written in three ways:

- `TABLE {x} = (x1,y1) (x2,y2) ...`
- `TABLE(x, x1, y1, x2, y2, ...)`
- `TABLE("file")` (synonym `TABLEFILE`): one whitespace-separated pair per
  line; commas are not accepted. It becomes a table in `TIME`.

The independent variable may be any expression, including node voltages.

How the table is evaluated:

- If all entries are constants, they are sorted by abscissa, so out-of-order
  entries are accepted.
- Between abscissae the interpolation is linear.
- Outside the range the value is clamped to the first or last ordinate; there
  is no extrapolation.
- The slope used in the Jacobian for linear tables comes from a separate
  derivative table. I did not establish its value at the knots themselves.

Other interpolators take the same arguments: `SPLINE` (= `AKIMA`), `CUBIC`,
`WODICKA`, and `BLI` (barycentric Lagrange). Each is a smooth interpolant with
breakpoints only at the ends.

Sparsification: `TABLE("file", N[, true])` and `SPLINE("file", N)` reduce a
file table to $N$ points, placed by gradient so that more points land where
the data is steep. The optional third argument measures the gradient on a log
scale. An internal spline is used for the reduction even when the final
interpolation is linear. This is available only for file tables.

### 4.5 Analysis support and caveats

- DC and transient are fully supported.
- In AC and HB, a purely dependent source is linearised, or sampled, like any
  device. A source whose expression contains `TIME` does not work in AC or HB.
  Expressions that depend on frequency are not supported in the source value.
- Unconverged Newton iterates reach the expression. Functions with restricted
  domains (`sqrt`, fractional powers, `log`) must be guarded by the user.
  Otherwise NaNs appear, usually as time-step-too-small failures rather than a
  crash. The guide warns specifically that a second B source with a floating
  output node does not make a safe guard.
- The reported power is $I \cdot (V_{+} - V_{-})$, positive when dissipated.

---

## 5. Other capabilities, briefly

### 5.1 S/Y/Z-parameter extraction and N-port data devices

- **Extraction.** `.LIN [SPARCALC=1] [LINTYPE=S|Y|Z] [FORMAT=TOUCHSTONE2|TOUCHSTONE] [DATAFORMAT=RI|MA|DB] [FILE=] [WIDTH=] [PRECISION=]`
  works with a `.AC` sweep and port devices
  `P<n> a b PORT=<k> [Z0=50]`. Ports must be numbered 1 to N with no gaps.
  After the operating point, each frequency yields the N-port parameters
  referenced to each port's Z0, written as Touchstone 1 or 2 (default
  Touchstone 2, S, RI, angles in degrees).
- **In measures.** The parameter operators (`S(i,j)`, `SR`, and so on) can be
  printed and measured in AC mode. A plain `S(1,1)` measures the real part.
- **The method.** I did not read the extraction algorithm. Presumably it is $N$
  AC solves per frequency sharing one factorization, followed by the standard
  conversion $S = (Z - Z_0)(Z + Z_0)^{-1}$ in normalised form, but this is
  assumed, not read.
- **N-port device.** The `YLIN` device reads a Touchstone file and acts as a
  frequency-domain N-port, in HB only. It accepts a non-standard extension with
  per-port short-circuit current columns, for coupling with field solvers.

### 5.2 Multi-time PDE (`.MPDE`)

- **Method.** For circuits with a fast periodic drive and slow envelope
  dynamics, the fast time axis is discretised over one fast period, and the
  slow axis is integrated with the usual transient integrator. The model is in
  effect N2 coupled copies of the circuit.
- **Options.** `.OPTIONS MPDE`:
  - `N2` (fast points, default 20), or `AUTON2` with `AUTON2MAX` (choose the
    fast mesh from one transient period);
  - `OSCSRC`, the sources that vary on the fast scale;
  - `T2`, an explicit fast period;
  - `IC`: sawtooth initial condition, or a fast-axis transient with the slow
    sources off;
  - `STARTUPPERIODS`;
  - `DIFF` (backward or central differences on the fast axis) and
    `DIFFORDER`;
  - `WAMPDE` with `OSCOUT`, `PHASE` and `PHASECOEFF`, for warped MPDE in
    oscillators.
- **Status.** The MPDE chapter is excluded from the current User's Guide build
  (it is commented out of the guide's master file). The `IC` numbering also
  disagrees between the User's Guide text (1 and 2) and the Reference Guide
  table (0 and 1). It reads as a legacy feature.

### 5.3 Distributed-memory parallelism

- **Design.** Xyce is MPI-parallel. Device evaluation and the linear system
  are distributed separately.
- **Device distribution** (`.OPTIONS DIST STRATEGY`):
  - 0: equal counts in parse order;
  - 1: the same distribution, but every rank parses its own part of a flat
    netlist;
  - 2: device-balanced, each device type split evenly across ranks, which
    suits post-layout netlists dominated by parasitics.
- **Matrix side.** Options include singleton filtering, AMD ordering,
  hypergraph or graph partitioning of the Jacobian at start-up, and a global
  block-triangular-form partition that is useful with additive-Schwarz
  preconditioning in circuits with unidirectional flow, such as memories. The
  guide's rule of thumb:
  - serial below about $10^3$ unknowns;
  - parallel load with a serial direct solve up to about $10^4$;
  - fully parallel with iterative solvers above that.
- Linear solver strategy belongs to another session.

### 5.4 Digital behavioural gates

- **Devices.** `Y<type>` (and `U` devices) cover INV/NOT, BUF, AND, NAND, OR,
  NOR, XOR, NXOR, DFF, JKFF, TFF, DLTCH and ADD. Their `.MODEL ... DIG` card
  gives an analogue interface.
- **Inputs.** Each input is read against thresholds and loaded by a
  resistance and capacitance to a reference.
- **Outputs.** Each output switches between low- and high-state
  resistance/voltage pairs over a switching time, after a propagation delay,
  with load capacitances.
- **Use.** This is enough for logic around analogue blocks without transistor
  netlists.

### 5.5 Mixed-signal coupling interface

Xyce can be linked as a library. An external simulator (a digital simulator,
Simulink, or Python and Matlab through bindings) then does the following:

- advances the analogue engine to a requested time;
- sets the values of designated coupled sources;
- reads node and device values back.

The release notes describe it and point to separate application notes that are
not in this tree. I did not read it beyond the notes.

### 5.6 Model-order reduction

The source holds a reduced-order-model analysis on port devices, with these
options: method (default PRIMA, a Krylov projection), size or automatic size
with a maximum, expansion frequency, and sparsification of the reduced model.
Its output is the reduced matrices and a comparison sweep. It does not appear
in the current guides beyond a one-line capability mention, so its interface
should be treated as unstable.

### 5.7 Two-level Newton for power-node parasitics

A chapter of the User's Guide (power node parasitics) describes splitting a
circuit into an outer problem and inner sub-problems, solved by nested Newton
iterations, with restart support. It targets large parasitic power networks. I
did not read it in detail.

---

## Considerations for capsaicin

Xyce is studied here as a source of ideas, not as a target. capsaicin does not aim to reproduce Xyce: its reference and differential-test oracle stays ngspice, its goal stays a faster engine, and an idea below is adopted only where capsaicin's own measurements (the profile and benchmarks) justify it. Where a test against Xyce is mentioned, it is an optional experiment for judging whether an idea is worth having, never a parity requirement. Behaviour described in this spec is not a compatibility contract.

Ranked by value to a fast, batched engine whose first job is corners and Monte
Carlo on PDK circuits, set against cost. Each candidate is said to deserve, or
not deserve, an epic of its own. ngspice remains the oracle, so each item notes
whether the oracle can check it.

### 1. Measurement and spectral post-processing: new epic, first priority

- **Why.**
  - A sweep of a thousand variants is only useful when each variant becomes a
    few numbers: delay, rise time, gain-bandwidth, power, THD. Today capsaicin
    would hand back full waveforms per variant, which costs memory and output
    bandwidth that the batched design is meant to save.
  - Online reductions over accepted points, as in section 3.1, map directly
    onto per-variant accumulators. They are evaluated in the same pass as the
    solve, need $O(1)$ state per measure per variant, and never store the
    waveform.
  - It also gives the differential harness a sharper check than waveform
    tolerance: compare scalar metrics against ngspice's `.meas` on the same
    decks.
- **Cost.** Low to moderate.
  - A measure parser.
  - About 20 reductions with the crossing and window rules of sections 3.2 to
    3.5, and the failure and default semantics.
  - FFT/FOUR (section 3.7) need only a real FFT and a window table.
  - The `FFT_ACCURATE` mode needs a hook for forcing breakpoints in the
    transient engine (#12); interpolated sampling needs none.
  - Roughly two to three weeks.
- **Caution.** Match ngspice's `.meas` syntax and its edge behaviour where the
  oracle exercises it. Use the definitions here (trapezoidal AVG/RMS,
  two-line intersection for WHEN, the FFT scalings and metric formulas) where
  ngspice is silent or lacks the feature (FRAC_MAX, DUTY, ERR1/ERR2, SNDR,
  ENOB). Fix one default-value convention and document it; Xyce's own
  documents disagree (section 3.6).

### 2. Small-signal noise: new epic, or a phase of #12 once AC lands

- **Why.**
  - Noise is a sign-off analysis for every analogue block on sky130 and
    gf180mcu, and its result moves with corners and mismatch, so it belongs in
    a batched sweep.
  - The adjoint formulation (section 2.2) costs one transposed solve per
    frequency per variant. It reuses the AC factorization, so `solve_batch`
    with a transpose flag gives it almost free across variants.
  - ngspice has `.noise`, so it is differentially testable.
- **Cost.** Moderate. Most of the cost is not the analysis but the per-device
  noise sources:
  - BSIM4's thermal noise models (`tnoimod`) and flicker noise models
    (`fnoimod`), and the junction shot noise, which epic #16 would have to
    extend;
  - resistor thermal noise;
  - Verilog-A noise contributions under #24.
  - The analysis itself, with integration (section 2.3) and per-device
    contributions, is perhaps a week. The device noise is two to four weeks.
- **Caution.** Measure the oracle's output units and total convention first
  (section 2.5). Copy Xyce's choice of gain for input-referred integration
  (section 2.3) only if ngspice agrees.

### 3. Behavioural sources: fold into #12 or a small epic, needed for coverage

- **Why.**
  - PDK libraries and user decks use B sources and `VALUE=` controlled sources
    for macro-models, ideal blocks, test benches and some model wrappers. A
    deck that uses one cannot run at all without it.
  - Issue #126 (merging the two expression evaluators) is the natural
    foundation. The evaluator needs exact derivatives with respect to
    solution variables, which a tree with forward-mode differentiation gives,
    as in section 4.2.
- **Batching.** B sources in a sweep evaluate the same expression across
  variants, so a compiled or vectorised expression evaluator over the batch
  dimension fits the struct-of-arrays design.
- **Cost.** Moderate.
  - Derivative-capable expressions with node, current and time inputs.
  - The two stamps (current form and branch form).
  - `ddt()` as an integrator state.
  - Time-table breakpoints.
  - Optionally the smoothing form, which is cheap.
  - About two weeks on top of #126.
  - The oracle supports B sources, but its smoothing and table edge rules may
    differ; test the clamping and breakpoint behaviour.

### 4. Harmonic balance: worth an epic later, highest ceiling, highest cost

- **Why.** For RF and mixed-signal blocks (mixers, PLL components,
  switched-capacitor circuits), steady-state results by transient need many
  periods. HB gives the spectrum directly.
- **Structural fit.** HB suits capsaicin unusually well. The block-Jacobi
  preconditioner (section 1.6) is one sparse matrix per frequency, all with
  the same pattern. That is exactly what `refactor_batch` and `solve_batch`
  are built for, with frequency as the batch axis, or frequency times variant
  for an HB corner sweep. The time-sampled device evaluation is a batch over
  samples, which is the device-block batch axis again.
- **Cost.** High: four to six weeks for single-tone, more for multi-tone.
  - complex real-equivalent block systems;
  - a matrix-free GMRES;
  - the transforms;
  - truncation and almost-periodic sampling for several tones;
  - the transient-assisted initial guess, which depends on #12's transient;
  - output.
- **Validation.** ngspice has no HB, so the oracle cannot check it. Validation
  would be against long transients reduced with `.FOUR` (section 3.7), or
  against Xyce run as an external program, which the licence boundary allows.
- **Order of work.** Do single-tone HB first, with uniform sampling and an FFT.
  Defer multi-tone, AFM and oscillator HB.

### 5. S-parameter extraction: small add-on to AC, not an epic

Port devices and multi-right-hand-side AC solves sharing one factorization
batch naturally. Touchstone output is simple. A few days once AC exists.
Useful for the SG13G2 RF devices under #24.

### Not recommended now

- **MPDE.** Legacy in Xyce itself; superseded by HB for most uses.
- **MPI distribution.** capsaicin's parallel axis is the batch of variants on
  one node, not one huge circuit across nodes. Xyce's device-balanced
  distribution (section 5.3) is, in effect, capsaicin's per-model block
  grouping already.
- **Digital gates and the mixed-signal interface.** Useful, but outside the PDK
  corner/Monte Carlo mission; revisit if users bring mixed-signal decks.
- **Model-order reduction.** Undocumented upstream; niche.
- **Two-level Newton.** Targets parasitic-heavy power grids, which are not in
  capsaicin's corpus.

### Uncertainties carried into this ranking

- Whether Xyce's multi-tone HB sample times are reproducible run to run
  (section 1.3).
- What `TAHB=0` starts from (section 1.4).
- The corrected block-Jacobi preconditioner (section 1.6).
- The FFT phase noise floor (section 3.7).
- The DUTY/FREQ threshold signs (section 3.5).
- The linear table's slope at its knots (section 4.4).
- The S-parameter extraction method (section 5.1), which is assumed rather
  than read.
