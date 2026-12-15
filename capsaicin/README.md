# capsaicin

A from-scratch, MIT-licensed Rust circuit simulator in the SPICE problem
class. This `0.0.0` release holds the name and two stages of the engine:
`mna`, the modified nodal analysis assembly of a linear circuit, and
`solver`, the sparse LU behind one trait; a measurement harness (`study`)
sits beside them. `mna` numbers a circuit's unknowns, fixes the sparsity
pattern of the system matrix and writes every element's stamp into it, for
real and complex values, without allocating. No netlist or analysis runs
yet. The formulation and the stamp table are in
[`docs/mna.md`](../docs/mna.md); the plan and status are in the repository:
<https://github.com/2AMLogic/capsaicin>.
