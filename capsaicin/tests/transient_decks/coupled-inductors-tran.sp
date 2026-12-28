* A coupled inductor pair driven by a step
* SPDX-License-Identifier: MIT
V1 in 0 PULSE(0 1 0 1n 1n 1 2)
R1 in a 10
L1 a 0 1m
L2 b 0 2m
R2 b 0 20
K1 L1 L2 0.9
.tran 100n 50u
.end
