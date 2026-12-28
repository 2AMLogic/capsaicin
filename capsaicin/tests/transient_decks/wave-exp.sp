* EXP: the omitted delays and time constants, and every parameter given
* SPDX-License-Identifier: MIT
V1 in 0 EXP(0 1)
R1 in 0 1k
V2 in2 0 EXP(0 1 10n 5n 50n 10n)
R2 in2 0 1k
* Mark the four corners so the oracle samples the changes in slope.
Vmark mark 0 PWL(0 0 1n 0 2n 1 10n 0 50n 1)
.tran 1n 100n 0 20p
.end
