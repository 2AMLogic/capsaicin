* DC paths through two coupled windings and all four controlled sources
* SPDX-License-Identifier: MIT
Vin in 0 PULSE(2 3 0 1n 1n 1u 2u)
Vzero zero 0 DC 0 PULSE(2 3 0 1n 1n 1u 2u)
Iload 0 out 1m
Rin in a 1k
L1 a 0 100u
L2 b 0 400u
K12 L1 L2 0.8
Rout out b 2k
Cout out 0 1n
E1 e 0 out zero 2
Re e 0 2k
G1 0 g in 0 1m
Rg g 0 2k
F1 0 f Vin 3
Rf f 0 100
H1 h 0 Vin 50
Rh h 0 1k
.op
.end
