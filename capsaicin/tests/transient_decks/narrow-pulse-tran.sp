* A 100 ns pulse under a 1 us step ceiling: only its breakpoints find it
* SPDX-License-Identifier: MIT
V1 in 0 PULSE(0 1 50u 10n 10n 100n 1)
R1 in out 10k
C1 out 0 1n
.tran 1u 200u
.end
