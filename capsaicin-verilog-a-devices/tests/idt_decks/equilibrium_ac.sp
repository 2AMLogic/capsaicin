idt oracle deck: equilibrium_ac
* fixture: equilibrium
* observe: v(out)
vin in 0 dc 10 ac 1
n1 in out m
.model m smoke_equilibrium
r1 out 0 1meg
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.ac dec 2 100 100k
