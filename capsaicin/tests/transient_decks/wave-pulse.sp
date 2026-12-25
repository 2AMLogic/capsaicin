* PULSE: omitted parameters, a periodic pulse, and a current source
* SPDX-License-Identifier: MIT
V1 in 0 PULSE(0 1 10n)
R1 in 0 1k
V2 in2 0 PULSE(-1 2 5n 2n 3n 10n 40n)
R2 in2 0 1k
I1 0 in3 PULSE(0 2m 5n)
R3 in3 0 1k
.tran 1n 100n
.end
