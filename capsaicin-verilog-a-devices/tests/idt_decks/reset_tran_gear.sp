idt oracle deck: reset_tran_gear
* observe: v(out)
* No fixture: OpenVAF (openvaf-r v24.0.2mob) compiles idt with an assert but
* does not return the initial value while it is asserted: the reset fixture
* reads 0 V in transient, and its AC response has an added -jw term in place
* of the initial condition alone (LRM 4.5.4). This circuit of ngspice elements
* solves the same equations.
* A 1 F capacitor integrates dy/dt into y. While rst is above 0.5 V a 1 MS
* conductance holds y at its initial value, to within 1 us of lag.
vin in 0 sin(0.6 0.4 700)
vrst rst 0 pulse(0 1 1m 1u 1u 1m 10m)
c1 y 0 1
.ic v(y)=0.4
b1 0 y i = v(rst) > 0.5 ? 1e6*(0.25 + 0.25*v(in) - v(y)) : 1000*(v(in) - 0.5*v(out)*v(out))
g1 0 out y out 1
r1 out 0 1meg
.options method=gear maxord=2
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 20u 4m 0 0.1u
