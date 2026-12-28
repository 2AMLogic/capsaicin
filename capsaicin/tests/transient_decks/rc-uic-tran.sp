* RC and RL under uic: ic= on a capacitor and an inductor, and a .ic node
* SPDX-License-Identifier: MIT
V1 in 0 PULSE(0 1 10n 1n 1n 100n 1)
R1 in out 10k
C1 out 0 1n IC=2
L1 out n2 1m IC=0.5m
R2 n2 0 1k
* This capacitor takes its voltage from .ic, unlike C1.
C2 n2 0 1n
.ic v(n2)=0.7
.tran 1n 200n uic
.end
