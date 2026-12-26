Hierarchical current sensor
.subckt bias p
Vs p 0 1
.ends
X1 in bias
R1 in 0 1k
H1 out 0 v.x1.vs 1000
R2 out 0 1k
.op
.end
