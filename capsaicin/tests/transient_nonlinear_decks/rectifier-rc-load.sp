* A half-wave rectifier with an RC load: a junction diode without series
* resistance or charge, in series with a resistor, across a sine. Blocks:
* d1 is the diode of tests/common, is=1e-14 and n=1 at the oracle's 27 C.
v1 in 0 SIN(0 5 1k)
d1 in out dm
r1 out 0 10k
c1 out 0 1u
.model dm d(is=1e-14 n=1)
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 10u 2m 0 2u
.end
