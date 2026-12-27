* the smoke diode (capsaicin-verilog-a/tests/fixtures/smoke/diode.va) at
* 77 C in forward bias through 1k from 5 V: $vt follows $temperature (LRM
* 9.15), so the lane carries 350.15 K. The oracle's diode would change is
* with its own temperature model, which the fixture has not, so the
* reference element is a behavioural source with the fixture's equation at
* 350.15 K, from the CODATA 2014 k and q.
* smoke_diode: is=1e-14 n=1 at 350.15 K
v1 in 0 5
r1 in a 1k
b1 a 0 I = 1e-14 * (exp(v(a) / (1.0 * (1.38064852e-23 * 350.15 / 1.6021766208e-19))) - 1)
.temp 77
.op
* observe: a i(v1)
