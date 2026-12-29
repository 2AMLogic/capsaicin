idt oracle deck: equilibrium_tran_gear
* fixture: equilibrium
* observe: v(out)
vin in 0 sin(1 0.5 1k)
n1 in out m
.model m smoke_equilibrium
r1 out 0 1meg
.options method=gear maxord=2
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 20u 3m 0 1u
