* RC low-pass step response: the oracle smoke deck.
* A 1 V step drives R1 into C1, so V(out) charges towards 1 V with
* tau = R1 * C1 = 1 ms: V(out, t) = 1 - exp(-t / tau). The divider V2, R2, R3
* is the DC operating point the transient starts from. tools/oracle/test.sh
* checks these results against the closed form.
V1 in 0 PULSE(0 1 0 1n 1n 100m 200m)
R1 in out 1k
C1 out 0 1u
V2 in2 0 1.5
R2 in2 mid 1k
R3 mid 0 1k
.tran 50u 5m 0 50u
.meas tran v_tau FIND V(out) AT=1m
.meas tran v_late FIND V(out) AT=4.9m
.end
