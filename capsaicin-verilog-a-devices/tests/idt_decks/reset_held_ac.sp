idt oracle deck: reset_held_ac
* observe: v(out)
* No fixture: OpenVAF (openvaf-r v24.0.2mob) compiles idt with an assert but
* does not return the initial value while it is asserted: the reset fixture
* reads 0 V in transient, and its AC response has an added -jw term in place
* of the initial condition alone (LRM 4.5.4). This circuit of ngspice elements
* solves the same equations.
* Held: y = 0.25 + 0.25 v(in), and out takes (y - out) amperes.
vin in 0 dc 0.6 ac 1
by y 0 v = 0.25 + 0.25*v(in)
g1 0 out y out 1
r1 out 0 1meg
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.ac dec 2 10 10k
