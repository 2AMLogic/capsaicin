* A nonlinear charge q = 1n (v + v^2) with a leak, biased at the initial
* operating point: v(out) starts at 2 V over the divider, where the charge
* is 5.9 nC, and follows the pulse. Blocks: cq1 is the charge block of
* tests/transient_nonlinear.rs, c = 1n over v + v^2.
* The DC card is 0 V while the transient waveform starts at 2 V.
v1 in 0 DC 0 PULSE(2 4 5u 10u 10u 20u 80u)
r1 in out 10k
r2 out 0 1meg
cq1 out 0 Q='1n*v(out)+1n*v(out)*v(out)'
.tran 1u 80u 0 0.1u
.options reltol=1e-6 vntol=1e-9 abstol=1e-15
.end
