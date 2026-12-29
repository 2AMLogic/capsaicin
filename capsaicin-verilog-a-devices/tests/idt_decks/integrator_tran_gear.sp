idt oracle deck: integrator_tran_gear
* fixture: integrator
* observe: v(out)
vin in 0 sin(0.6 0.4 1k)
vctl ctl 0 dc 0.4
n1 in ctl out m
.model m smoke_integrator
r1 out 0 1meg
.options method=gear maxord=2
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 20u 4m 0 1u
