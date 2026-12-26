* The voltage probe exposes the outer coordinate without interpolation
* SPDX-License-Identifier: MIT
Vin in 0 1
Ibias 0 bias 1m
Rbias bias 0 1k
E1 gate 0 bias 0 1
R1 in out 1k
R2 gate out 1k
.dc Vin 0 1 0.3 Ibias 1m 0 -0.5m
.end
