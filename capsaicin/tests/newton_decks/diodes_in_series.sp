* two equal junctions in series share a node and drop equal voltages
v1 in 0 5
r1 in a 1k
d1 a b dm
d2 b 0 dm
.model dm d(is=1e-14 n=1)
.op
* observe: a b i(v1)
