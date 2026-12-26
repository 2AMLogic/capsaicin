* Bias from waveforms, including a source inside a subcircuit
* SPDX-License-Identifier: MIT
.subckt bias output
Vstart output mid SIN(2 1 1k 1n 0 90)
R1 mid 0 1k
.ends
X1 out bias
Rload out 0 2k
Istart 0 lin PWL(0 2m 1n 3m)
Rlin lin 0 1k
Vexp expout 0 EXP(2 3 1n 1n 1u 1u)
.op
.end
