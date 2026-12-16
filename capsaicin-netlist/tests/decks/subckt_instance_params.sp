* Subcircuit instances with parameter overrides
.param g=2
V1 1 0 {g}
X1 2 0 stage gain={g*3}
X2 3 0 stage gain=1
.subckt stage out 0 params: gain=1 rin={10k}
.param rout={rin*gain}
Rin out 0 {rin}
Rout out 0 {rout}
.ends stage
.op
.end
