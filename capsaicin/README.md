# capsaicin

A from-scratch, MIT-licensed Rust circuit simulator in the SPICE problem
class. This `0.0.0` release holds the name and the first stages of the engine.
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
ngspice, and the scheme is in [`docs/newton.md`](../docs/newton.md). `diode`
is the SPICE junction diode, the first device model that runs as a block
([`docs/diode.md`](../docs/diode.md)), and `bjt` the Gummel-Poon bipolar
transistor ([`docs/bjt.md`](../docs/bjt.md)). The plan and status are in the
repository: <https://github.com/2AMLogic/capsaicin>.
