* Controlled sources, a coupling and two excitations at nonzero phase
* SPDX-License-Identifier: MIT
V1 in 0 AC 2 45
I1 0 n3 AC 1m -30
R1 in n1 100
L1 n1 0 100u
L2 n2 0 400u
K1 L1 L2 0.8
C2 n2 0 1n
R2 n2 n3 1k
E1 n4 0 n3 0 2.5
R4 n4 n5 1k
C5 n5 0 10n
G1 0 n6 n5 0 1m
R6 n6 0 2k
F1 0 n7 V1 3
R7 n7 0 50
H1 n8 0 V1 20
R8 n8 0 1k
.ac dec 10 1k 10meg
.end
