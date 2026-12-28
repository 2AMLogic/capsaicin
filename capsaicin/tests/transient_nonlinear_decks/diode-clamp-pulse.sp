* A pulse-driven diode clamp: a diode to the ground across the output of
* a divider, with a capacitor. The pulse edges have corners the step lands
* on exactly. Blocks: d1 is the diode of tests/common, is=1e-14 and n=1.
v1 in 0 PULSE(-5 5 5u 1u 1u 10u 30u)
r1 in out 1k
d1 out 0 dm
r2 out 0 10k
c1 out 0 1n
.model dm d(is=1e-14 n=1)
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 0.5u 40u 0 25n
.end
