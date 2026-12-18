* three diode branches of different resistances and model parameters
v1 in 0 5
r1 in a 1k
r2 in b 2.2k
r3 in c 47
d1 a 0 dm1
d2 b 0 dm2
d3 c 0 dm1
.model dm1 d(is=1e-14 n=1)
.model dm2 d(is=1e-15 n=1.2)
.op
* observe: a b c i(v1)
