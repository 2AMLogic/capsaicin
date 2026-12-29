idt oracle deck: integrator_control_ac
* fixture: integrator
* observe: v(out)
vin in 0 dc 0.6
vctl ctl 0 dc 0.4 ac 1
n1 in ctl out m
.model m smoke_integrator
r1 out 0 1meg
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.ac dec 2 10 10k
