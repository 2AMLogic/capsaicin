* An RC step with every hook of a benchmark deck. The models it names are a
* stand-in, so the hermetic tests need no PDK.
.lib models.lib tt
.temp 27
.param vdd=1.8
V1 in 0 PULSE(0 {vdd} 1n 1n 1n 20n 40n)
R1 out in 1k
C1 out 0 1n
.tran 1n 50n
.meas tran vhigh MAX v(out) FROM=30n TO=35n
.meas tran vlow MIN v(out) FROM=1n TO=2n
.end
