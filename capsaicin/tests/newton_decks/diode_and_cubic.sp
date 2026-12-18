* a diode branch and a cubic branch from one source
v1 in 0 5
r1 in a 1k
r2 in b 470
d1 a 0 dm
b1 b 0 i = 1e-3*V(b) + 1e-4*V(b)^3
.model dm d(is=1e-14 n=1)
.op
* observe: a b i(v1)
