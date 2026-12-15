# capsaicin

A from-scratch, MIT-licensed Rust circuit simulator in the SPICE problem
class. This `0.0.0` release holds the name and one stage of the engine:
`mna`, the modified nodal analysis assembly of a linear circuit. It numbers
a circuit's unknowns, fixes the sparsity pattern of the system matrix and
writes every element's stamp into it, for real and complex values, without
allocating. Nothing solves the system yet. The formulation and the stamp
table are in [`docs/mna.md`](../docs/mna.md); the plan and status are in
the repository: <https://github.com/2AMLogic/capsaicin>.
