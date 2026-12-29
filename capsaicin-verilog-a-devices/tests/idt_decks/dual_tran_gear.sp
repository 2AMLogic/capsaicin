idt oracle deck: dual_tran_gear
* fixture: dual
* observe: v(aeq) v(b)
* v(b) is the fixture, compiled by OpenVAF. The first integral has a reset,
* which OpenVAF does not implement (see reset_tran_gear.sp): the instance's
* rst is grounded, and v(aeq) is a circuit of ngspice elements that solves
* the first integral's equations with the reset.
vin in 0 sin(0.6 0.4 1k)
vrst rst 0 pulse(0 1 1m 1u 1u 0.5m 10m)
n1 in 0 a b m
.model m smoke_dual
r1 a 0 1meg
r2 b 0 1meg
c1 y 0 1
.ic v(y)=0.1
b1 0 y i = v(rst) > 0.5 ? 1e6*(0.1 - v(y)) : 1000*v(in)*v(in)
g1 0 aeq y aeq 1
r3 aeq 0 1meg
.options method=gear maxord=2
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 20u 3m 0 0.1u
