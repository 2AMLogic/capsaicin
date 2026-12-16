* a square-law FET with its bulk junctions: the channel is a behavioural
* source and the junctions the oracle's diodes. Both junctions are limited
* on the way to the operating point, where the source one is forward-biased
* and the drain one reverse.
v1 in 0 5
v2 gate 0 3
r1 in b 1k
r2 in d 1k
b1 d 0 i = V(gate) <= 1 ? 0 : (V(d) < 0 ? 0 : (V(d) < V(gate) - 1 ?
+ 1e-3*((V(gate)-1)*V(d) - V(d)*V(d)/2) : 1e-3*(V(gate)-1)*(V(gate)-1)/2))
d1 b d dm
d2 b 0 dm
.model dm d(is=1e-14 n=1)
.op
* observe: b d i(v1) i(v2)
