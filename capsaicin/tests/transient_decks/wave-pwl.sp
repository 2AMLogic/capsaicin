* PWL: two voltage sources and a current source
* SPDX-License-Identifier: MIT
V1 in 0 PWL(0 0 10n 1 20n 1 30n 0)
R1 in 0 1k
V2 in2 0 PWL(0 1 5n 1 6n 3 8n 3 12n -1)
R2 in2 0 1k
I1 0 in3 PWL(0 0 5n 2m)
R3 in3 0 1k
.tran 1n 100n
.end
