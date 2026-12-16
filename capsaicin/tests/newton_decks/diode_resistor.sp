* a junction diode in series with a resistor: the direct iteration needs
* junction limiting, whose result is checked at the operating point
v1 in 0 5
r1 in a 1k
d1 a 0 dm
.model dm d(is=1e-14 n=1)
.op
* observe: a i(v1)
