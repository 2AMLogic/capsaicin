* the potential-contribution fixtures
* (capsaicin-verilog-a/tests/fixtures/smoke/potential.va) in time: a
* step charges an inductor with 100 ohms through 100 ohms; a
* voltage-controlled source drives a capacitor through a resistor; a series
* resistance charges a capacitor.
v1 in 0 pwl(0 0 1u 1 40u 1 41u 0 80u 0)
r1 in q 100
n1 q 0 coil
n2 o 0 in 0 half
r2 o c 1k
c2 c 0 5n
n3 in d series1k
c3 d 0 5n
n4 in e series1k m=2
c4 e 0 5n
.model coil smoke_inductor l=1m r=100
.model half smoke_vcvs gain=0.5
.model series1k smoke_series r=1k
.tran 10n 80u 0 10n
* observe: q o c d e i(v1)
* times: 2u 5u 10u 20u 39u 45u 60u 79u
