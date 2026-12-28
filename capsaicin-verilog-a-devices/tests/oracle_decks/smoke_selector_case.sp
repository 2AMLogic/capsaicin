* the smoke selector (capsaicin-verilog-a/tests/fixtures/smoke/selector.va),
* whose two case statements select the conductance by geometry and the
* quadratic term by the sign of the bias. The oracle's behavioural sources
* evaluate the same equations written as ternaries. d1 to d3 are in forward
* bias and d4 in reverse, one per item of the cases. A behavioural source
* carries no gmin where the block places it; the currents here are near a
* milliampere, so the gmin current is below the oracle's tolerance.
* smoke_selector: geometry=0, 2, 3 and 1 with r=1000 at 300.15 K
v1 in 0 5
r1 in a 1k
b1 a 0 i = v(a) > 0 ? v(a)*(1+v(a))/1000 : v(a)/1000
b2 a b i = v(a,b) > 0 ? 2*v(a,b)*(1+v(a,b))/1000 : 2*v(a,b)/1000
b3 b 0 i = v(b) > 0 ? 4*v(b)*(1+v(b))/1000 : 4*v(b)/1000
v2 c 0 -2
r2 c e 1k
b4 e 0 i = v(e) > 0 ? 2*v(e)*(1+v(e))/1000 : 2*v(e)/1000
.op
* observe: a b e i(v1) i(v2)
