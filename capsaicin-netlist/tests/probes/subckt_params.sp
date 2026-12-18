* nested subcircuit parameter probes: every value is the node voltage at the operating point
* observe: 2 3 4 5 6 7 8 9
.param g1=2 g2={g1*3}
.param f1={f2+1}
.param f2=10
X1 2 leaf v={g1+1}
X2 3 mid a=5
X3 4 mid
X4 5 mid a={g2}
V5 6 0 {f1}
X6 7 top k=3
X7 8 top k={g1} 
V9 9 0 {g2+f1}
.subckt top out params: k=1
.param m={k+1}
X1 out mid a={m}
.ends top
.subckt mid out params: a=1 b={a*2}
.param loc={a+b+g1}
.param extra={loc*2}
X1 out leaf v={loc} c={extra} d={a+6}
.ends mid
.subckt leaf out params: v=0 c={v*2} d=7
V1 out 0 {v+c-d}
.ends leaf
.op
