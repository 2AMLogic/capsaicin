* The same diode at a second bias and temperature. The model's tnom is
* that temperature, so `is` is its saturation current there, which is
* what the block under test takes.
* SPDX-License-Identifier: MIT
.options reltol=1e-6
.temp 100
V1 in 0 DC 3 AC 1
R1 in a 1k
C1 a 0 10n
D1 a 0 dm
.model dm d(is=1e-14 n=1 tnom=100)
.ac dec 10 1k 100meg
.end
