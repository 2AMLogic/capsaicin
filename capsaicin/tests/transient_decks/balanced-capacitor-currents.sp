RC load with balanced capacitor currents
* SPDX-License-Identifier: MIT
I1 0 out SIN(0 10n 1G)
C1 out 0 1n
R1 out sense 1
Vsense sense 0 0
Vp p 0 PWL(0 1 100n 2)
Vm m 0 PWL(0 -1 100n -2)
Cp sense p 100n
Cm sense m 100n
.tran 10p 100n 0 2n
.end
