* RLC band-pass with parameter expressions
.param f0={10k} q={5} r={50}
.param l={r/(2*pi_f*q)} c={1/(2*pi_f*q*r)} pi_f={2*3.14159265358979*f0}
V1 in 0 AC 1 DC 0
R1 in n1 {r}
L1 n1 out {l}
C1 out 0 {c}
R2 out 0 {4*r}
.ac dec 20 1k 100k
.op
.end
