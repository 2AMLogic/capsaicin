# capsaicin

A from-scratch, MIT-licensed Rust circuit simulator in the SPICE problem
class. [`dc::run`](../docs/newton.md#linear-dc-decks) runs operating points
and one- or two-source sweeps on linear decks parsed by `capsaicin-netlist`.

`mna`, the modified nodal analysis assembly of a circuit, numbers a
circuit's unknowns, fixes the sparsity pattern of the system matrix and
writes every element's stamp into it, for real and complex values, without
allocating; the formulation and the stamp table are in
[`docs/mna.md`](../docs/mna.md). `solver` is the sparse LU behind one
trait ([`docs/solver.md`](../docs/solver.md)). For linear circuits, `ac`
sweeps frequency and `transient` integrates in time using trapezoidal or
Gear-2 steps ([`docs/transient.md`](../docs/transient.md)). `newton` finds the DC
operating point of a circuit whose nonlinear devices are blocks, with
device limiting, gmin stepping and source stepping, checked against
ngspice; no production device model exists yet, and the scheme is in
[`docs/newton.md`](../docs/newton.md). The plan and status are in the
repository: <https://github.com/2AMLogic/capsaicin>.
