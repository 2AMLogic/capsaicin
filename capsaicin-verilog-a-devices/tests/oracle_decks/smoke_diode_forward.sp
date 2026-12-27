* the smoke diode (capsaicin-verilog-a/tests/fixtures/smoke/diode.va) in
* forward bias through 1k from 5 V, where the oracle's built-in diode
* (ngspice-47 manual, eq. 7.1) is the fixture's equation plus v GMIN, which
* the generated block places across its branch too. At and above -3 n vt
* the two equations coincide; the constants of $vt are the oracle's.
* smoke_diode: is=1e-14 n=1 at 300.15 K
v1 in 0 5
r1 in a 1k
d1 a 0 dm
.model dm d(is=1e-14 n=1)
.op
* observe: a i(v1)
