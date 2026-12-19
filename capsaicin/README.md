# capsaicin

A from-scratch, MIT-licensed Rust circuit simulator in the SPICE problem
class. This `0.0.0` release holds the name and three stages of the engine.
`mna`, the modified nodal analysis assembly of a circuit, numbers a
circuit's unknowns, fixes the sparsity pattern of the system matrix and
writes every element's stamp into it, for real and complex values, without
allocating; the formulation and the stamp table are in
[`docs/mna.md`](../docs/mna.md). `solver` is the sparse LU behind one
trait ([`docs/solver.md`](../docs/solver.md)). `newton` finds the DC
operating point of a circuit whose nonlinear devices are blocks, with
device limiting, gmin stepping and source stepping, checked against
ngspice; no production device model exists yet, and the scheme is in
[`docs/newton.md`](../docs/newton.md). A measurement harness (`study`)
sits beside them. The plan and status are in the repository:
<https://github.com/2AMLogic/capsaicin>.
