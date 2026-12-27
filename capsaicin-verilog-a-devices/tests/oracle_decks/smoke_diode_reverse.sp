* the smoke diode (capsaicin-verilog-a/tests/fixtures/smoke/diode.va) in
* reverse bias through 1k from -1 V, below -3 n vt, where the oracle's
* built-in diode has another expression (ngspice-47 manual, section 7.2.2)
* and the fixture keeps is (exp(vd / (n $vt)) - 1). The reference element is
* therefore a behavioural source with the fixture's own equation: $vt at
* 300.15 K from the CODATA 2014 k and q, which the oracle's constants match.
* The behavioural source carries no gmin and the generated block places the
* circuit's gmin across its branch, so the deck sets gmin = 0 on both sides.
* smoke_diode: is=1n n=1 at 300.15 K
v1 in 0 -1
r1 in a 1k
b1 a 0 I = 1n * (exp(v(a) / (1.0 * (1.38064852e-23 * 300.15 / 1.6021766208e-19))) - 1)
.options gmin=0
.op
* observe: a i(v1)
