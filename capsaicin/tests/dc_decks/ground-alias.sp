Ground alias at the top level and in subcircuits
V1 a 0 2
R1 a out 1k
R2 out gnd 1k
* The alias is ground even as the name of a formal port.
.subckt load p gnd
R1 p mid 1k
R2 mid gnd 1k
.ends
X1 a q load
Rq q 0 1k
.save v(a) v(out) v(x1.mid) v(q) i(v1)
.op
.end
