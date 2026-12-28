# Modified nodal analysis

**Status: assembled.** `capsaicin::mna` numbers a linear
circuit's unknowns, fixes the sparsity pattern of its system matrix and
writes every element's stamp into that matrix, for real and complex
values. A nonlinear instance adds its terminals to the pattern and no
stamp; the Newton iteration computes its companion model
([`newton.md`](newton.md)). The AC analysis of a linear circuit
(`capsaicin::ac`, [`architecture.md`](architecture.md#ac-analysis)) solves the
complex system. [Linear transient analysis](transient.md) reuses the
pattern for its real system at every trial time. Neither analysis reads a
deck directly.

This document is the reference for what the module does: the formulation
and its sign conventions, the stamp table the tests are checked against,
the pattern and slot design, and the guarantees a device block can rely on.

The formulation is the published one: modified nodal analysis as Nagel
described it for SPICE2 (UCB/ERL M520, 1975) and as Vlach and Singhal set
it out in *Computer Methods for Circuit Analysis and Design* (1983). Both
are listed in [`sources.md`](sources.md).

## The system

A circuit with `n` nodes other than ground and `b` branches is the linear
system `A x = b` of dimension `n + b`:

- `x` holds the voltage of every node but the ground, then the current
  through every element that has one as an unknown. The ground node, named
  `0`, has no unknown.
- Rows `0..n` are Kirchhoff's current law at each node: the sum of the
  currents leaving the node is zero.
- Rows `n..n + b` are the branch equations of the elements with an unknown
  current.

The elements with a branch current are the voltage source, the inductor,
the voltage-controlled voltage source (`E`) and the current-controlled
voltage source (`H`). A resistor, a capacitor, a current source and the two
controlled current sources (`G`, `F`) add no unknown.

The unknowns are ordered by first appearance. A node is numbered when the
first element that names it is reached, in the order elements appear in the
flattened circuit and in the order each element names its nodes; a branch
is numbered when its element is reached. The same circuit always assembles
to the same matrix.

## Conventions

These are SPICE's conventions, and the differential tests against ngspice
in phase 2 depend on them.

- **Ground** is the node named `0`. Names are compared exactly: folding
  case and mapping aliases such as `gnd` is the expander's job.
- **Terminals.** For a two-terminal element, `a` is its positive node and
  `b` its negative node.
- **Branch current.** The current `i` of a voltage source, an inductor, an
  `E` or an `H` flows from `a` through the element to `b`. A source that
  delivers power therefore has a negative current, as in ngspice's
  `@v1[i]`.
- **Current source.** `I a b value` drives `value` amperes from `a` through
  the source to `b`: out of node `a` and into node `b`.
- **Controlled sources.** `E` and `G` sense `v(control_a) - v(control_b)`.
  `H` and `F` sense the branch current of a voltage source, named by
  element name.
- **Coupling.** `K` couples two inductors named by element name with the
  coefficient `k`; the mutual inductance is `k sqrt(L1 L2)`.

## The stamp table

Each element writes a fixed set of entries. In the table, `p` and `m` are
the unknowns of the element's own nodes, `cp` and `cm` those of the control
nodes, `i` the unknown of the element's own branch and `s` the unknown of
the sensed branch. An entry whose row or column is the ground is dropped.

| Element | Node rows (KCL) | Branch row | Right-hand side |
|---|---|---|---|
| `R`, `g = 1/R` | `A[p][p] += g`, `A[p][m] -= g`, `A[m][p] -= g`, `A[m][m] += g` | | |
| `C` | at DC nothing; at AC the `R` stamp with `y = j w C`; in transient the `R` stamp with the companion admittance and the `I` stamp with the companion current | | |
| `I`, value `I` | | | `b[p] -= I`, `b[m] += I` |
| `V`, value `V` | `A[p][i] += 1`, `A[m][i] -= 1` | `A[i][p] += 1`, `A[i][m] -= 1` | `b[i] += V` |
| `L`, impedance `Z` | `A[p][i] += 1`, `A[m][i] -= 1` | `A[i][p] += 1`, `A[i][m] -= 1`, `A[i][i] -= Z` | `b[i] += h` |
| `E`, gain `g` | `A[p][i] += 1`, `A[m][i] -= 1` | `A[i][p] += 1`, `A[i][m] -= 1`, `A[i][cp] -= g`, `A[i][cm] += g` | |
| `G`, gain `g` | `A[p][cp] += g`, `A[p][cm] -= g`, `A[m][cp] -= g`, `A[m][cm] += g` | | |
| `H`, gain `g` | `A[p][i] += 1`, `A[m][i] -= 1` | `A[i][p] += 1`, `A[i][m] -= 1`, `A[i][s] -= g` | |
| `F`, gain `g` | `A[p][s] += g`, `A[m][s] -= g` | | |
| `K`, mutual impedance `Z_M` | | `A[i1][i2] -= Z_M`, `A[i2][i1] -= Z_M` | |
| A nonlinear instance of `t` terminals, expanded at `v~` | `A[n_i][n_j] += g_ij` for every pair of its terminals `i`, `j` | | `b[n_i] += sum_j g_ij v~_j - I_i` for every terminal |

Notes on the table:

- **A current source's sign.** The current leaves node `p`, so the KCL row
  of `p` gains `+I`; the right-hand side is the negative of that. The same
  reasoning fixes the direction of `G` and `F`: their current leaves their
  positive node and enters their negative node, whatever the sign of the
  controlling quantity.
- **The inductor's impedance.** `Z` is the coefficient of `di/dt` times the
  inductance in the branch equation `v(p) - v(m) = Z i + h`: `0` at DC,
  where the inductor is a short circuit; `j w L` at AC; the companion-model
  coefficient in a transient analysis, with the model's history term as
  `h`. A coupling uses the same coefficient times the mutual inductance.
  At DC a coupling writes nothing.
- **A capacitor at DC** keeps its slots in the pattern and leaves them at
  zero. The pattern does not change between the DC, the AC and the
  transient system of one circuit.
- **A nonlinear instance** carries no value of its own: `Element::Nonlinear`
  names its terminals, and assembly reserves every pair of them in the
  pattern, so that whatever the device's companion model at an iteration
  (the currents `I_i` into its terminals and the conductances
  `g_ij = dI_i / dV_j` at the expansion point `v~`), its stamp has a slot.
  An entry on the ground is dropped as for any element. The instance adds
  no unknown.

The tests in `capsaicin/tests/mna_hand_solved.rs` assemble circuits whose
systems are written out by hand from this table and compare every entry,
the number of entries and, where the circuit has a closed-form solution,
the solution.

## The pattern and the slots

The matrix is stored in compressed sparse column form. The `Pattern` holds,
for each column, the rows that have an entry, in ascending order, and is
computed once per circuit from the stamp table: every element contributes
the `(row, column)` pairs of its stamp, repeats are kept once.

An entry's **slot** is its index in the value array. Assembly resolves each
element's stamp into a slot record, one `u32` per entry of the stamp, and
keeps the records grouped by element kind next to the elements' values:

```rust
pub struct Resistors {
    pub slots: Vec<AdmittanceSlots>,
    pub ohms: Vec<f64>,
}
```

Writing a stamp is then one addition per entry to a known index. No search
is made and nothing is allocated. An entry on the ground node has the slot
`NO_SLOT`, and a write to it is dropped, so a record is the same shape
whether or not the element touches ground.

`Matrix<T>` holds the values of one system over a shared pattern: the
entries in slot order, and the right-hand side. Any number of matrices
share one pattern through an `Arc`, which is what a batch of same-pattern
systems needs. `T` is `f64` or `Complex`; both implement `Scalar`, and
every stamp is written once, generic over it.

## Many instances per call

A device block evaluates its instances together and produces its values as
arrays, one per quantity, in the instance order of the circuit. The stamp
kernels take exactly that: a slice of slot records and a slice of values,
and write every instance in one call.

```rust
use capsaicin::mna::stamp;

stamp::admittances(&assembly.resistors.slots, &conductance, &mut matrix);
stamp::inductors(&assembly.inductors.slots, &impedance, &history, &mut matrix);
```

The same kernels serve one element: a slice of length one. The per-kind
`stamp_dc` and `stamp_ac` methods use them that way, with the element's own
values, so that they allocate nothing either.

## What is guaranteed, and what is tested

- **The pattern is fixed.** It depends on the circuit's elements and nodes
  only. The DC and the AC system of one circuit are stored in the same
  pattern (`rc_low_pass_dc_open_and_ac_admittance`).
- **Re-stamping allocates nothing.** A counting global allocator wraps
  `clear`, `stamp_dc`, `stamp_ac` and every batched kernel and observes zero
  allocations (`capsaicin/tests/mna_no_alloc.rs`).
- **The assembled system is the hand-solved one.** Four circuits with every
  element kind, compared entry by entry and solved by a dense elimination
  to the hand-computed solution (`capsaicin/tests/mna_hand_solved.rs`).
- **A faulty circuit says why.** A duplicate name, a zero resistance, a
  non-finite value, an empty node name, a controlled source sensing
  something that is not a voltage source, or a coupling naming something
  that is not an inductor is a `BuildError` before anything is numbered.
- **A nonlinear instance reserves its terminals.** `Assembly::nonlinear`
  holds, for each instance in circuit order, the unknown of every terminal
  and the slot of every pair, with the ground as `NO_SLOT`
  (`capsaicin/src/mna/tests.rs`).

## Not in this module

- **The solve.** `Pattern::column_ptr`, `Pattern::rows`, `Matrix::values_mut`
  and `Matrix::rhs_values_mut` are what the solver takes (#15).
- [**Transient companion models**](transient.md) use the capacitor's current
  slots and the inductor's terminal indices to recover voltages. Each
  coupling records both branch rows for its mutual history terms. The
  analysis computes the coefficients and history and calls the stamp kernels.
- **Source waveforms and initial conditions** belong to a run. Assembly
  retains the source, capacitor and inductor names so the transient
  analysis can resolve them once, before the first step.
- **The companion model of a nonlinear device.** The currents and
  conductances at the expansion point, and the expansion point itself, are
  the Newton iteration's ([`newton.md`](newton.md)).
- **Aliases and multipliers.** Ground aliases, `m`, temperature and
  `tc` belong to the expander or to a later device model.
