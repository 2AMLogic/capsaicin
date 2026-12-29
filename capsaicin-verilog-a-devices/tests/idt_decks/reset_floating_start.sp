A floating divider forces transient startup alongside an idt with a nonzero initial value
* fixture: reset
* observe: v(out) v(mid)
* Voltage tolerance: 1e-6 V on the 20 us grid.
vin in 0 PWL(0 0 1u 0 2u 1 160u 1)
vrst rst 0 0
c1 in mid 1n
c2 mid 0 1n
n1 in rst out m
.model m smoke_reset leak=0
r1 out 0 1meg
.options method=trap reltol=1e-6 vntol=1e-9 abstol=1e-15
.tran 20u 160u 0 1u
