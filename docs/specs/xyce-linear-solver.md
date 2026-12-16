# Xyce linear solver strategy

```
Source:    Xyce, https://github.com/Xyce/Xyce
Revision:  master at 69b987840a143cf20162421e5011db7a9580c437 (2026-12-07)
Licence:   as recorded in the Xyce row of docs/sources.md
Read on:   2026-12-16
Scope:     How Xyce chooses, configures, reuses and recovers its linear solvers (direct and iterative), orderings, preconditioners, scaling and singular-matrix handling, for DC, transient, AC and HB.
```

This is a behavioural description. It covers the choices Xyce makes about
the solver libraries it calls (KLU and other Amesos direct solvers, AztecOO
and Belos Krylov solvers, Ifpack preconditioners, Isorropia/Zoltan
partitioning). It does not describe what those libraries do internally.
The bundled Sparse 1.3 derivative (the `KSPARSE` solver type) is part of
Xyce's tree, so its pivoting and scaling policy is described.

Write the linear system as $A x = b$, with $n$ the global number of
unknowns. In a nonlinear Newton solve, $A$ is the Jacobian of the MNA
residual, $b$ is the negative residual, and $x$ is the Newton update. AC
linearizes around the converged DC operating point. Its matrix is the
real-equivalent form of $G + j\omega C$, and $b$ and $x$ contain the real
and imaginary parts of the excitation and response phasors, respectively
(§7.1).

---

## 1. Which solver runs

### 1.1 Selection rule

A linear solver object is created once for a linear problem and kept for
the whole run (§3.1). Its type is decided when it is created, in this order
of precedence, highest first:

1. The command-line flag `-linsolv <type>`.
2. `TYPE=<type>` on the relevant `.OPTIONS` line: `LINSOL` for DC and
   transient, `LINSOL-AC` for AC, `LINSOL-HB` for harmonic balance.
   `TYPE=DEFAULT` counts as not given.
3. A built-in default that depends on how Xyce was built and on $n$:
   - **$n = 1$**: a dedicated scalar solver is used whatever was requested
     (§1.3).
   - **Serial build**: KLU.
   - **Parallel (MPI) build**: KLU when $n < 10^4$, AztecOO (preconditioned
     GMRES) when $n \ge 10^4$. The threshold is a fixed constant and cannot
     be changed. The count is the global size of the system that is
     actually solved, so for AC, whose real-equivalent system has $2N$
     rows (§7.1), the switch happens at $N \ge 5000$ circuit unknowns.
   - **Matrix-free problems** (iterative HB): AztecOO in either build.

   The $n = 1$ rule is checked first. A user-requested type therefore
   cannot override it.

4. **Compatibility override.** If the problem is matrix-free and the
   requested type is not AztecOO or Belos, Xyce warns and uses AztecOO.

The types a user may name are `KLU`, `KSPARSE`, `SUPERLU`, `SUPERLUDIST`,
`PARDISO`, `CSS`, `AZTECOO`, `BELOS` and `SHYLU`, plus some undocumented
values (§1.2). Every name outside the special cases goes to the Amesos
direct-solver family. If the build does not include that library, the
run stops with a fatal error.

### 1.2 Undocumented solver types

These values are accepted but are not in the user documentation:

- `IR`: a direct solver with stale-factor reuse and iterative refinement
  (§3.4). Its inner direct solver is chosen with `IR_SOLVER_TYPE`
  (default KLU).
- `KLU2`, `BASKER`, `SHYLU_BASKER`: Amesos2 direct solvers. They are
  available only when the build includes them, and their lifecycle is the
  same as KLU's.
- `LAPACK`, `SCALAPACK`, `MUMPS`, `PARAKLETE`: further Amesos back-ends.

### 1.3 The scalar case

For a $1\times 1$ system, Xyce divides the right-hand side by the single
entry. An exactly zero entry counts as singular: the call reports failure
and the system is not solved. Requesting this solver for a larger matrix,
or for a row with no entry, is a user error.

### 1.4 Stated rationale (documentation)

The Users' Guide sizes the choice as follows. Sparse direct solvers are
efficient up to tens to hundreds of thousands of unknowns and almost never
fail to produce a solution. Iterative solvers pay off only above roughly
$10^4$ unknowns, need a good preconditioner, and are less robust. For a
parallel build run on one processor whose system is above the threshold
and fails to converge, the guide advises switching to KLU by hand. KLU and
`KSPARSE` gather the distributed system onto one MPI rank for the solve
and distribute the solution afterward. Serial SuperLU and Pardiso also
solve on one rank. The optional SuperLU DIST and CSS backends redistribute
the matrix for a solve across MPI ranks.
[Xyce Users’ Guide, chapter 13](https://github.com/Xyce/Xyce/blob/69b987840a143cf20162421e5011db7a9580c437/doc/Users_Guide/Xyce_UG_ch13.tex#L271-L318)

---

## 2. Transformations applied before the solve

A *transform* is a sequence of structural and value changes that maps the
assembled problem to the one the solver sees, and maps the solution back
afterwards. It is built once, from the options, the first time a solve
happens. After that, each solve only moves values forward through it and
moves the solution back.

### 2.1 Available stages, in the order they are applied

1. **Singleton filtering** (`TR_SINGLETON_FILTER`). A row with one nonzero
   fixes its unknown immediately. Substitute that value into the remaining
   equations before solving the reduced system. A column with one nonzero
   means its unknown appears in only one equation. Set that equation aside
   and recover the unknown from it after the other terms are known. In a
   parallel run with partitioning, this stage is followed straight away by
   a column remap and reindex, because the partitioner needs contiguous
   indices.
2. **Global AMD** (`TR_GLOBAL_AMD`). Parallel builds only: a fill-reducing
   symmetric ordering of the whole graph.
3. **Global BTF** (`TR_GLOBAL_BTF` = 1 or 2). Parallel builds with the
   partitioner only. The system is permuted to block triangular form, and
   its diagonal blocks are then distributed. Value 1 deals block rows out
   in a linear distribution. Value 2 runs a hypergraph partition over the
   blocks. Entries whose magnitude is below `TR_GLOBAL_BTF_DROPTOL` are
   ignored when the structure is found (default: machine epsilon,
   $\approx 2.2\times10^{-16}$). The guide says to turn off `TR_AMD` and
   `TR_PARTITION` and turn on the singleton filter with it.
4. **Partitioning** (`TR_PARTITION`, `TR_PARTITION_TYPE`). Parallel builds
   only: a load-balancing redistribution of rows, using hypergraph
   partitioning by default. `GRAPH` selects ParMETIS k-way partitioning;
   if ParMETIS is not built in, Xyce warns and uses hypergraph instead.
   The partition is computed once, statically, from the Jacobian's graph.
5. **Local AMD** (`TR_AMD`). An approximate-minimum-degree symmetric
   ordering of $A + A^T$, computed on each process's local graph only. The
   aim is less fill in the incomplete factorization of each subdomain.
6. **Local BTF** (`TR_BTF`). Undocumented: a block triangular permutation
   of the local graph.
7. **Scaling** (`TR_SCALE`, with `TR_SCALE_LEFT`, `TR_SCALE_RIGHT`,
   `TR_SCALE_EXP`, `TR_SCALE_ITER`). Undocumented and off by default: a
   left and/or right diagonal scaling whose type, exponent and iteration
   count are those of the underlying library. Xyce applies no scaling
   transform of its own by default.
8. **Final column remap** (`TR_SOLVERMAP`, default on) and **reindex**
   (`TR_REINDEX`, default on). These align the column map with the solver's
   requirements and renumber the global indices contiguously, respectively.
   Each runs only when enabled and at least one of stages 1–7 was applied.

If none of stages 1–7 runs, the assembled problem reaches the backend
with its original indices. The backend can still redistribute the system
for the solve (§1.4).

### 2.2 Defaults by solver class

| Stage | Direct solver, serial | Direct solver, parallel | Iterative solver, serial | Iterative solver, parallel |
|---|---|---|---|---|
| Singleton filter | off | off | **on** | **on** |
| Partition | off (impossible) | off | off (impossible) | **on** (hypergraph), if the partitioner is built |
| Local AMD | off | off | off | **on** |
| BTF, global AMD, global BTF, scaling | off | off | off | off |

For the Amesos, Amesos2 and IR direct solvers, AMD, partitioning and the
singleton filter default to off. Users can explicitly enable them. KLU
normally uses the library's own ordering, block-triangular decomposition
and scaling settings.

In MPI builds, the Amesos, Amesos2 and IR paths force `TR_REINDEX=1`.
For KLU through Amesos, this enables the final reindex in §2.1 only if
at least one of stages 1–7 runs. With those stages off, Amesos receives
the original indices. The `KSPARSE` path bypasses the transform sequence
and gathers the system through its own serial map (§3.5).

---

## 3. Direct solvers: symbolic reuse, refactorisation and pivoting

### 3.1 Lifetime of the solver and of its symbolic analysis

- The matrix graph is fixed. Every slot any device might write is
  allocated when the problem is set up, and values change but the
  structure does not.
- One solver object is made per linear problem. Xyce keeps it across
  analyses: the solver used for the DC operating point is handed to the
  transient nonlinear solver, not rebuilt. So the **symbolic factorization
  runs once per run**, on the first solve, and is never repeated. Xyce
  never asks for re-ordering after that, even when values change sharply
  (for example at a gmin or source step, or a breakpoint).
- If symbolic factorization fails on the first solve, the failure is
  passed back as a linear-solve failure and the step goes no further.

### 3.2 When direct solves refactor

Each solve request says whether to reuse the factors.

- **Newton solves request fresh factors from a direct backend.** On the
  ordinary LU path, each solve request factors the current Jacobian once
  and uses those factors for every right-hand side in that call. `TYPE=IR`
  can accept a solution computed with stale factors (§3.4). GMRES applies
  the Jacobian by matrix-vector multiplication. Any factors built for
  GMRES belong to its preconditioner (§4.3).
- **Separate solve requests can reuse factors** when they use the same
  matrix for another right-hand side. This includes adjoint sensitivity
  solves in DC and AC and direct AC sensitivity solves when reuse is
  enabled (§7.1). Conductance extraction factors for the first column of
  the port conductance matrix and reuses the factors for the others.
  Model-order-reduction operators reuse factors when applying $A^{-1}$
  or $A^{-T}$ repeatedly.
- **Transpose solves** use the same factors with the library's transpose
  mode. The mode is toggled only when it differs from the previous call.

### 3.3 Pivot reuse: `KLU_REPIVOT`

`KLU_REPIVOT` (default **1**) decides how each numeric factorization of
KLU (and of the inner KLU of `IR`) is done:

- **1 (default): full re-pivot every time.** Every numeric factorization
  chooses its pivots afresh. The fill-reducing ordering from the single
  symbolic analysis is kept, but the partial-pivoting row choices are
  recomputed for each new set of values. Xyce chooses robustness over
  speed here by default.
- **0: refactor with the previous pivot sequence.** The pivot order from
  the last full factorization is reused, which is cheaper. What the
  library does when a reused pivot becomes unacceptable is library
  behaviour and is not specified here. Xyce adds no check of its own on
  this path. It sets the flag only in serial builds; in parallel builds
  the flag has no effect on KLU.

In serial builds Xyce also tells the Amesos layer to skip its input-sanity
checks, to save overhead. For `SUPERLUDIST` in parallel builds it asks the
library to reuse the symbolic factorization.

### 3.4 Stale-factor reuse with iterative refinement (`TYPE=IR`)

This undocumented solver wraps a direct solver (`IR_SOLVER_TYPE`, default
KLU) and tries to skip numeric factorizations within a Newton solve. Its
parameters:

| Option | Meaning | Default |
|---|---|---|
| `IR_SOLVER_TOL` | Relative residual at which a solution counts as accepted, $\tau$ | $10^{-9}$ |
| `IR_MIN_TOL` | Largest relative residual worth trying to refine, $\tau_{\min}$ | $10^{-2}$ |
| (fixed) | Maximum refinement steps | 10 |

For every right-hand side $k$, define the relative residual as
$$\rho_k = \frac{\lVert b_k - A x_k\rVert_2}{\lVert b_k\rVert_2},$$
using the unnormalised $\lVert b_k - A x_k\rVert_2$ when
$\lVert b_k\rVert_2$ is no larger than machine epsilon. Let
$\rho = \max_k \rho_k$. Here $A$ is always the **current** matrix. The
factors $\tilde L \tilde U$ may belong to an earlier matrix $\tilde A$.

Behaviour on each call:

1. On the first Newton iteration of a nonlinear solve, or when there are
   no factors yet, it factors the current matrix and solves normally.
   (The test uses the iteration count reported by the nonlinear solver.
   Whether that count is 0- or 1-based at the first iteration could not be
   confirmed; the intent is plainly "factor fresh at the start of each
   nonlinear solve".)
2. On later iterations it solves with the factors it already holds,
   $x = (\tilde L\tilde U)^{-1} b$, and computes $\rho$ against the current
   $A$.
   - If $\rho \le \tau$ for every right-hand side, it accepts $x$. No
     factorization happens.
   - Otherwise, if $\rho < \tau_{\min}$, it runs iterative refinement with
     the stale factors:
     $$r^{(i)} = b - A x^{(i)},\quad \delta^{(i)} = (\tilde L\tilde U)^{-1} r^{(i)},\quad x^{(i+1)} = x^{(i)} + \delta^{(i)},$$
     and recomputes $\rho$ after each step. It stops when $\rho \le \tau$,
     after 10 steps, or as soon as $\rho$ grows from one step to the next
     (divergence). It accepts the refined $x$ only if $\rho \le \tau$ at
     the end. The original $b$ is restored in all cases.
   - Otherwise it factors the current matrix numerically and solves (the
     same path as step 1). Those factors become the new stale factors.
3. Failure of that fresh factorization is handled as in §5.

In effect this is a chord-Newton linear solve whose accuracy is checked
against the true Jacobian: the factorization is skipped only when the old
factors already solve the new system to $\tau$.

### 3.5 The `KSPARSE` solver (Sparse 1.3 derivative)

This is a Markowitz-ordering LU that merges ordering and factorization.
Xyce's settings and the policy around it:

- **Pivot thresholds:** relative threshold $u = 10^{-3}$, absolute
  threshold $a = 10^{-13}$, **diagonal pivoting preferred**. A pivot is
  taken from the diagonal whenever a diagonal candidate passes the
  threshold tests; otherwise the whole reduced submatrix is searched. The
  library's compiled-in fallback relative threshold is $0.03$, used only
  when a value outside $(0, 1]$ is given. Xyce gives $10^{-3}$, so that
  fallback does not apply. None of these values can be set by the user.
- **Equilibration before every factorization.** Before each
  ordering-and-factorization, every column is scaled by the reciprocal of
  its largest absolute entry. Then every row of the column-scaled matrix
  is scaled the same way. The scale factors are kept and undone in the
  solve. A column or row whose entries are all zero, or that has no
  entries at all, is reported singular straight away.
- **First factorization:** a full Markowitz reordering with threshold
  pivoting.
- **Later factorizations: reuse the order, re-pivot only from the step
  that fails.** At step $k$, the previously chosen pivot $p_k$ is accepted
  if
  $$|p_k| > u \cdot \max_{i \text{ below } k \text{ in its column}} |a_{ik}|,$$
  i.e. it still dominates its column by the relative threshold. If every
  step passes, the factorization is complete with the old order. At the
  first step that fails, the fill-in created by earlier factorizations
  from that step onward is removed, Markowitz counts are rebuilt for the
  remaining submatrix, and the rest is reordered and factored with
  threshold pivoting (a *partial reorder*). Steps before $k$ keep their
  pivots.
- **No pivot found** at some step (every candidate fails both thresholds):
  singular.
- **Fallback to KLU.** When a `KSPARSE` factorization or solve reports any
  error, Xyce solves the same system with KLU instead. A KLU instance is
  created the first time this happens, its symbolic analysis runs once,
  and it is numerically refactored on every later fallback. The next
  solve still tries `KSPARSE` first. Only when KLU also fails is the solve
  reported as failed, with a zero solution (§5).
- In a parallel build the whole matrix is gathered to process 0, solved
  there, and the solution is scattered back. Errors are combined by a
  maximum over processes so that all processes agree.
- Several right-hand sides reuse one factorization.

---

## 4. Iterative solvers and preconditioning

### 4.1 Krylov solver defaults (AztecOO)

| Option | Meaning | Default |
|---|---|---|
| `AZ_solver` | Krylov method | GMRES |
| `AZ_kspace` | Restart length | 50 |
| `AZ_max_iter` | Iteration cap | 200 |
| `AZ_tol` | Relative residual tolerance | $10^{-9}$ |
| `AZ_conv` | Convergence norm | relative to the initial residual |
| `AZ_orthog` | Gram–Schmidt variant | modified |
| `AZ_scaling` | Library-side scaling | none |
| `AZ_reorder` | Library-side reordering | none |
| `AZ_pre_calc`, `AZ_keep_info` | Recalculate / keep preconditioner info | recalc, keep |
| `AZ_output`, `AZ_diagnostics` | Verbosity | none |

The convergence test is $\lVert r_i\rVert / \lVert r_0\rVert \le$
`AZ_tol`. For a Newton solve the update vector starts at zero, so
$r_0 = b$. GMRES judges convergence by its recursive residual estimate.
Afterwards Xyce records the **true** residual and the iteration count.

**Restart-length guard.** Before creating the Krylov solver, Xyce works
out the largest restart length whose basis,
$(\text{kspace}+1)\times(n_{\text{local}}+2)$ doubles, still fits in a
signed 32-bit byte count. If the requested length is larger, Xyce warns
and lowers it to that bound.

**Belos.** The same options, with defaults of 200 iterations, restart 50
and tolerance $10^{-9}$. The method is block GMRES (`BELOS_SOLVER_TYPE`;
undocumented alternatives include a recycling method and flexible GMRES).
Belos does not report a residual, so after every solve Xyce records a
nominal residual of `AZ_tol`/10. The preconditioner is applied on the
right.

### 4.2 Default preconditioner

The guide describes the default as non-overlapping additive Schwarz with
an incomplete LU on each subdomain. In practice:

- **Subdomains** are the processes' row blocks after partitioning, with
  overlap `AZ_overlap` = 0. With no overlap this is block Jacobi. In a
  serial run the one subdomain is the whole matrix.
- **Local factorization** is level-based ILU($k$) with
  $k = \lfloor$`AZ_ilut_fill`$\rfloor$ = 2 (the option is a real number
  defaulting to 2.0; its integer part is the level of fill).
- **Diagonal perturbation:** absolute threshold `AZ_athresh`
  $= 10^{-4}$, relative threshold `AZ_rthresh` $= 1.0001$. Before
  factoring, each diagonal entry is perturbed by the library's rule:
  $d \mapsto \text{rthresh}\cdot d + \operatorname{sign}(d)\cdot\text{athresh}$.
  This guards against zero or tiny pivots in the incomplete factors.
- `AZ_drop` = $10^{-3}$ is the drop tolerance. Level-based ILU(k) does not
  use it; the threshold variants below do.
- AztecOO's own preconditioners (`AZ_precond`, default domain
  decomposition, with `AZ_subdomain_solve` default ILUT) are used **only
  when `USE_AZTEC_PRECOND=1`**. By default Xyce builds and attaches its
  own preconditioner as above.
- `PREC_TYPE` = `IFPACK` (default) or `NONE` (undocumented). A
  matrix-free problem always gets no preconditioner in this path.

**Factory variants** (`USE_IFPACK_FACTORY=1`, choice made with
`IFPACK_TYPE`):

| `IFPACK_TYPE` | Subdomain solve |
|---|---|
| `Amesos` (default when the factory is on) | Exact sparse LU (KLU) on each subdomain: additive Schwarz with direct local solves. Undocumented `DIAG_PERTURB` adds a constant to the diagonal first (default 0). |
| `ILUT` | Threshold ILU with `AZ_ilut_fill` as the fill ratio, `AZ_drop`, `AZ_athresh` and `AZ_rthresh`. |
| `ILU` | Level-based ILU with integer level `AZ_ilut_fill`, plus the same thresholds. |

The guide says exact subdomain factorization beats incomplete
factorization unless a subdomain is numerically singular. It also
suggests combining exact subdomain factorization with global BTF for
circuits with unidirectional signal flow, such as CMOS memories.

### 4.3 How preconditioners are rebuilt

- **Structure (symbolic) once.** The fill graph of the ILU($k$), or the
  symbolic stage of the factory preconditioner, is built the first time
  the preconditioner is made, and kept for the rest of the run.
- **Values and numeric factorization on every solve.** For each linear
  solve, which in practice means every Newton iteration, the
  preconditioner reloads the current matrix values and refactors. Xyce
  does not lag or reuse a preconditioner across Newton iterations or time
  steps.
- **Transpose change.** If a solve asks for the transpose of the operator
  when the previous one did not, or the other way round, the
  preconditioner is attached to the solver again with the new transpose
  state.
- **Fallback from exact to incomplete.** In the factory `Amesos` variant,
  if the numeric factorization fails (some subdomain is numerically
  singular), Xyce warns, **permanently** changes that preconditioner to
  level-based ILU, rebuilds it and factors again. It does not switch back.
- A preconditioner that cannot be built, or whose values cannot be
  loaded, is a user-level error for AztecOO and a fatal error for Belos.

### 4.4 Iterative failures do not stop the step

AztecOO and Belos report **success** to the nonlinear solver whether or not
the Krylov iteration converged. An unconverged solve (iteration cap, an
ill-conditioned Hessenberg matrix, or a recursive residual that disagrees
with the true one) only produces a worse Newton direction. Afterwards the
nonlinear solver's own convergence tests, or the time integrator's
step-size control, deal with it. The guide calls this a hierarchy of
solvers and says such warnings can usually be ignored unless the whole run
ends in a time-step-too-small failure. Only a Belos exception during set-up
or the solve is returned as a failure.

### 4.5 Linear tolerance from the nonlinear solver (inexact Newton)

By default the Krylov tolerance is the fixed `AZ_tol`. With
`.OPTIONS NONLIN IN_FORCING=1` (or `=2`), the nonlinear solver chooses a
forcing term $\eta_k$ adaptively for each Newton step and passes it to the
iterative solver as its tolerance. The choice follows Eisenstat–Walker
choice 1 (value 1) or choice 2 (value 2), with a lower bound set by
`.OPTIONS NONLIN AZ_TOL` (default $10^{-12}$). Only the analyses whose
nonlinear options turn forcing on get this. In the older damped-Newton
path the forcing term is
$$\eta_k = \min\!\Big(0.1,\ \max\big(10^{-12},\ \tilde\eta_k\big)\Big),\qquad \tilde\eta_k = \Big(\tfrac{\big|\,\lVert F_k\rVert - \lVert r^{\text{lin}}_{k-1}\rVert\,\big|}{\lVert F_{k-1}\rVert}\Big)^2,$$
with the safeguard $\tilde\eta_k \leftarrow \max(\tilde\eta_k,\ \eta_{k-1}^{(1+\sqrt5)/2})$
applied when $\eta_{k-1}^{(1+\sqrt5)/2} > 0.1$, and $\eta_0 = 0.1$. Here
$\lVert r^{\text{lin}}\rVert$ is the residual the linear solver reports.
Two things in this older path are unclear from the source. The iterative
solver does not seem to answer that residual query, so the term may in
practice be zero. And I found no place where this $\eta_k$ is passed on as
the Krylov tolerance; it visibly sets only the line search's initial step
length, $1-\eta_k$ (1 with forcing off, the default).

---

## 5. Singular, ill-conditioned and non-finite systems

### 5.1 Detection

| Event | Detected by |
|---|---|
| Structural problem in the first symbolic analysis | the library's symbolic-phase return code |
| Numerically singular matrix (direct) | the library's numeric-factorization return code; for `KSPARSE`, an empty or all-zero row or column after scaling, or no pivot passing the thresholds |
| $1\times1$ zero pivot | an exact zero test |
| Non-finite solution | after every successful direct solve, the 2-norm of each solution vector is checked for NaN or $\pm\infty$ |
| Iterative non-convergence | not reported as failure (§4.4) |

Xyce does not estimate a condition number in normal runs. An estimate of
the ILU preconditioner's condition number is computed only in verbose
builds, for display.

### 5.2 What happens on failure

- **Singular (direct):** Xyce warns, sets the solution vector to
  **zero**, optionally writes the failed system to disk (§6), and returns
  a non-zero status. With `KSPARSE` this happens only after the KLU
  fallback has also failed.
- **Non-finite solution:** Xyce finds the source. If the right-hand side
  holds NaN or infinite entries, it records their global row indices.
  Otherwise it records every non-finite Jacobian entry as a (row, column)
  pair. The solve then returns a failure status.
- **How the nonlinear solver classifies it:** a failed linear solve ends
  the Newton iteration with a *linear-solver-failed* result, unless the
  non-finite check found entries. In that case the result is a
  *NaN failure* instead, because the fault is in the loaded system, not
  in the solver. In verbose mode the recorded locations are printed.
- **What follows:** as with any nonlinear failure. In transient the time
  integrator rejects the step and cuts it. In DC the operating-point
  strategies (continuation and stepping, outside this spec's scope) take
  over. A singular matrix never stops the run by itself.
- **Iterative:** see §4.4.

### 5.3 Robustness by construction

- Xyce's only diagonal-perturbation and equilibration controls are the
  ILU thresholds (§4.2), the `KSPARSE` equilibration (§3.5) and the
  optional factory `DIAG_PERTURB`. For KLU, Xyce does not add gmin,
  regularisation or scaling at the linear-solver level; any scaling is
  KLU's own default.
- The two fallback chains, `KSPARSE` → KLU and exact → incomplete
  subdomain preconditioner, both move towards the more robust choice.

---

## 6. Diagnostics a user can turn on

- `OUTPUT_LS=<k>`: every $k$-th solve, write the transformed matrix and
  right-hand side, and then the solution, in Matrix Market format. Direct
  solvers write the system only on solves that factor, not on solves that
  reuse factors.
- `OUTPUT_BASE_LS=<k>`: the same, for the system before any transform.
- `OUTPUT_FAILED_LS=<k>`: write every system whose factorization failed.
  Available for direct solvers only. Despite the documented "every #"
  wording, the code writes every failure whenever the value is nonzero.
- File numbering is a counter that runs for the whole process.

---

## 7. Per-analysis behaviour

### 7.1 AC

- The complex system $(G + j\omega C)\,x = b$ is solved in
  **real-equivalent block form**,
  $$\begin{pmatrix} G & -\omega C\\ \omega C & G\end{pmatrix}\begin{pmatrix}x_r\\ x_i\end{pmatrix} = \begin{pmatrix}b_r\\ b_i\end{pmatrix},$$
  of size $2N$, with $\omega = 2\pi f$. The block graph is the union of
  the patterns of $G$ and $C$, repeated in all four blocks. It is built
  once. The right-hand side is the AC source excitation, and the solution
  is the small-signal response about the DC operating point.
- The solver comes from the same selection rule (§1.1), applied to $2N$,
  with `.OPTIONS LINSOL-AC`. It has the same option set and defaults as
  `LINSOL`. One solver object serves every frequency. An Amesos direct
  solver reuses its symbolic analysis across the sweep.
- At each frequency Xyce reloads the block values. Ordinary AC issues one
  solve for the excitation at that frequency. On the ordinary LU path,
  this gives one fresh numeric factorization. For GMRES, any numeric
  factorization is part of preconditioning.
- **Multi-port network parameters** (S/Y/Z extraction) use one solve per
  port, each with a unit right-hand side. Each call requests fresh factors,
  so the ordinary LU path factors once per port per frequency even though
  all ports at a frequency share the matrix.
- AC adjoint sensitivity and noise use transpose solves. AC sensitivity
  defaults to reusing the direct factors of the forward solve at that
  frequency.

### 7.2 Harmonic balance

- The default is iterative and **matrix-free**: AztecOO GMRES applied to
  the HB Jacobian operator, which is never assembled. Defaults: restart
  50, 200 iterations, tolerance $10^{-9}$, set with `.OPTIONS LINSOL-HB`.
- **Preconditioner `PREC_TYPE=block_jacobi`** (default; `none` is also
  accepted). The time-varying Jacobians of the nonlinear devices are
  averaged over the period, each sample weighted by its share of the
  period:
  $$\bar C = \sum_i \frac{t_{i+1}-t_i}{T}\,C(t_i) + C_{\text{lin}},\qquad \bar G = \sum_i \frac{t_{i+1}-t_i}{T}\,G(t_i) + G_{\text{lin}}.$$
  The linear devices' constant parts are added without weighting. For
  each non-negative harmonic $k = 0,\dots,M$, a real-equivalent block
  $\begin{pmatrix}\bar G & -\omega_k\bar C\\ \omega_k\bar C & \bar G\end{pmatrix}$
  is formed, plus the frequency-domain contributions of
  frequency-dependent linear elements at $\omega_k$. Each block is
  factored by KLU. Negative harmonics are handled as complex conjugates.
  The preconditioner applies the block-diagonal inverse.
- **Rebuild policy:** each harmonic block's symbolic analysis runs once.
  Its averaged values are reassembled and refactored numerically on every
  linear solve.
- `BLOCK_JACOBI_CORRECTED=1` (default 0) also stores, for each time
  sample, the difference between the average and that sample's $C$ and
  $G$, and uses them in a one-step correction of the block-Jacobi
  application. I did not read the exact form of the correction.
- In a parallel run the harmonic blocks are shared out among processes,
  and each block is factored on one process.
- `TYPE=DIRECT` assembles the full HB Jacobian and solves it with a dense
  solver (`DIRECT_SOLVER`, default LAPACK). The guide calls this memory-
  and time-intensive, a fallback for when the iterative method fails. I
  did not read the internals of this path.

### 7.3 DC and transient

DC and transient both use `.OPTIONS LINSOL` and share one solver object
(§3.1). Each Newton iteration requests one linear solve for the current
residual. KLU normally refactors once for that request. `TYPE=IR` can
reuse prior factors, and an iterative solver factors only its preconditioner
if the selected preconditioner requires it (§§3.2, 4.3).

---

## 8. Option summary (`.OPTIONS LINSOL`; `LINSOL-AC` accepts the same set)

| Option | Default | Range or values | Notes |
|---|---|---|---|
| `TYPE` | KLU (serial); KLU below $10^4$, else AZTECOO (parallel) | see §1 | Overridden by `-linsolv` |
| `KLU_REPIVOT` | 1 | 0 or 1 | 0 = reuse the pivot order (serial only) |
| `PREC_TYPE` | IFPACK | IFPACK, NONE | Iterative only |
| `USE_AZTEC_PRECOND` | 0 | 0 or 1 | 1 = AztecOO's own domain decomposition |
| `USE_IFPACK_FACTORY` | 0 | 0 or 1 | |
| `IFPACK_TYPE` | Amesos | Amesos, ILU, ILUT | With the factory |
| `DIAG_PERTURB` | 0 | real | Undocumented |
| `AZ_max_iter` | 200 | integer > 0 | |
| `AZ_kspace` | 50 | integer > 0 | Capped by memory bound (§4.1) |
| `AZ_tol` | $10^{-9}$ | real > 0 | |
| `AZ_ilut_fill` | 2.0 | real ≥ 0 | Integer part = ILU level |
| `AZ_drop` | $10^{-3}$ | real ≥ 0 | |
| `AZ_athresh` | $10^{-4}$ | real ≥ 0 | |
| `AZ_rthresh` | 1.0001 | real, normally ≥ 1 | |
| `AZ_overlap` | 0 | integer ≥ 0 | |
| `TR_SINGLETON_FILTER` | 0 direct; 1 iterative | 0 or 1 | |
| `TR_AMD` | 0 serial or direct; 1 parallel iterative | 0 or 1 | Local graph only |
| `TR_PARTITION` | 0 serial or direct; 1 parallel iterative | 0 or 1 | |
| `TR_PARTITION_TYPE` | HYPERGRAPH | HYPERGRAPH, GRAPH | GRAPH needs ParMETIS |
| `TR_GLOBAL_BTF` | 0 | 0, 1, 2 | Parallel only |
| `TR_GLOBAL_BTF_DROPTOL` | machine epsilon | real ≥ 0 | |
| `TR_GLOBAL_AMD`, `TR_BTF`, `TR_SCALE*`, `TR_RCM` | 0 | | Undocumented; `TR_RCM` is accepted but I found no effect |
| `TR_REINDEX` | 1 | 0 or 1 | Final stage requires one of stages 1–7. Forced on by MPI Amesos, Amesos2 and IR. `KSPARSE` bypasses transforms (§2.2). |
| `TR_SOLVERMAP` | 1 | 0 or 1 | Final stage requires one of stages 1–7. `KSPARSE` bypasses transforms (§2.2). |
| `IR_SOLVER_TYPE`, `IR_SOLVER_TOL`, `IR_MIN_TOL` | KLU, $10^{-9}$, $10^{-2}$ | | `TYPE=IR` only |
| `SHYLU_RTHRESH` | $10^{-3}$ | real | ShyLU Schur-complement drop tolerance |
| `OUTPUT_LS`, `OUTPUT_BASE_LS`, `OUTPUT_FAILED_LS` | 0 | integer ≥ 0 | §6 |

A note on defaults. The option registry pairs some names with values that
differ from the ones above: an ILU fill of 3.0 and an AztecOO-native
preconditioner switched on. Those values are only used to recognise and
type the user's input; they are never applied as defaults. The values
that take effect are the solver-side ones listed above, and they agree
with the Reference Guide. ShyLU, per the guide, is a static Schur
complement method: KLU on the diagonal blocks of a wide-separator
partition, and GMRES on the Schur complement, with 30 iterations and
tolerance $10^{-12}$ by default.

---

## 9. Things I could not settle from the source

- With `KLU_REPIVOT=0`, whether a refactorization whose reused pivots have
  become bad falls back to a full factorization inside the library or
  just reports failure. Xyce itself adds no check.
- The exact iteration-count convention behind "first Newton iteration" in
  `TYPE=IR` (§3.4).
- The exact form of the corrected block-Jacobi step in HB, and how the
  HB direct path works inside.
- Whether the solver's count of factorizations is ever filled in. The
  statistics query for it appears to be answered by no direct solver, so
  the reported factorization count may stay at zero.

---

## Considerations for capsaicin

Xyce is studied here as a source of ideas, not as a target. capsaicin does not aim to reproduce Xyce: its reference and differential-test oracle stays ngspice, its goal stays a faster engine, and an idea below is adopted only where capsaicin's own measurements (the profile and benchmarks) justify it. Where a test against Xyce is mentioned, it is an optional experiment for judging whether an idea is worth having, never a parity requirement. Behaviour described in this spec is not a compatibility contract.

capsaicin's documents already settle that the pattern is fixed, there is
one symbolic phase per pattern, numeric refactoring happens per
iteration, batched refactor and solve share a pattern, the pivot policy
never reads the batch, and a singular Jacobian is reported with the
unknown named. Against that baseline, these are the Xyce behaviours
ranked by how much they would add to #15. Each comes with the measurement
that would test it.

1. **A guarded pivot-reuse refactor with partial reordering (the
   `KSPARSE` policy, §3.5).** This is the biggest gap in the documents:
   they say "refactor" but not what happens when the reused pivots go bad.
   The Sparse 1.3 policy keeps the previous pivot order, checks each
   reused pivot against $u\cdot\max|\text{column}|$ with $u = 10^{-3}$,
   and reorders only from the first failing step. Xyce's KLU default does
   the opposite (full re-pivot every time, §3.3), which shows that both
   ends of the trade-off are used in production. Because the check is
   made per variant, it fits the sweeps rule that the pivot policy never
   reads the batch.
   *Measure:* on the benchmark decks and the BSIM4 transients, (a) the
   fraction of refactors that need a partial reorder, and at which step;
   (b) refactor time against full-factor time; (c)
   $\lVert b-Ax\rVert/\lVert b\rVert$ and the largest growth factor for
   reuse against re-pivot; (d) Newton iteration counts, compared with the
   oracle's.

2. **Stale-factor reuse with a true-residual check and iterative
   refinement (`TYPE=IR`, §3.4).** Later Newton iterations, and nearby
   time steps, often barely change $J$. Solving with the old factors,
   checking the residual against the current $J$, refining up to 10 times
   while it improves, and refactoring only if that fails, skips whole
   numeric factorizations without giving up the accuracy of the Newton
   direction. It also suits `solve_batch`: a lane whose residual passes
   needs no refactor. The rule that sums happen in a fixed order holds,
   because each lane decides for itself.
   *Measure:* numeric factorizations per accepted time point, wall-time
   share of `factor` (docs/profile.md categories), and whether results stay
   within the oracle tolerance. Sweep $\tau \in \{10^{-12},10^{-9},10^{-6}\}$
   and $\tau_{\min}$.

3. **Equilibration and absolute pivot floor (§3.5).** Max-abs column then
   row scaling before pivot selection, and an absolute threshold of
   $10^{-13}$, address MNA matrices whose entries span many decades
   (1e-12 S gmin next to 1 S, and voltage-source rows of ±1). Today the
   dense LU only refuses an exactly zero pivot (newton.md).
   *Measure:* residual and pivot growth on gmin-stepping sequences and on
   circuits with $10^{-12}$ to $10^{3}$ S conductances, with and without
   scaling; how often a near-zero pivot is accepted in each case.

4. **Failure semantics that feed recovery and say where the fault is
   (§5).** Three things. A singular or non-finite solve is a recoverable
   step failure, never a crash. A non-finite solution is traced to the
   right-hand side rows or the Jacobian (row, column) entries, so the
   report says whether the device load or the solver is at fault. An
   optional dump of the failed system in Matrix Market form (§6) makes
   failures reproducible. capsaicin already names the unknown for a
   singular Jacobian; the classification of non-finite values and the
   dump are new.
   *Measure:* inject NaN into one stamp or the right-hand side and check
   that the failure is classified and located correctly; check that a
   singular step makes the transient cut its step rather than abort.

5. **A robust fallback chain and a size threshold (§1, §3.5, §4.3).**
   Xyce stays direct below about $10^4$ unknowns, and when its fast path
   fails it falls back to a more robust solver (`KSPARSE` → KLU,
   exact → incomplete). For capsaicin's #15 "measured choice", this
   suggests a fast primary path (pivot reuse) with a full re-pivoting
   factorization as an automatic fallback within the same solve, not a
   user switch. Iterative solvers are unlikely to pay off at capsaicin's
   sizes.
   *Measure:* a size sweep (the profile decks scaled up) to find where, if
   anywhere, the sparse direct solver's fill makes it lose. The fallback
   rate in item 1 says how often the robust path is needed.

6. **AC: one factorization per frequency, many right-hand sides, and
   complex arithmetic (§7.1).** Xyce doubles the system to a $2N$ real
   form and refactors for each port of a multi-port extraction. capsaicin
   plans complex values on the shared pattern. Factoring once per
   frequency and solving all ports, and the adjoint, from those factors
   avoids both costs.
   *Measure:* AC time per frequency against the number of ports, and the
   fill of the complex $N$ form against the real $2N$ form.

7. **Symbolic analysis kept across analyses (§3.1).** Xyce passes the DC
   solver, symbolic phase included, to the transient run. capsaicin's
   "once per pattern" already implies this; it is worth stating outright
   in `solver.md` that DC, transient and AC on one pattern share one
   `analyze`. (For AC, sharing needs the complex form to use the same
   pattern.)
