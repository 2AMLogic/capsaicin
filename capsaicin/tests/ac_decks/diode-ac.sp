* A forward-biased diode with a series resistor and a capacitor. The
* oracle's reltol is tightened: at its default 1e-3 the operating point
* stops short of the root, and the diode's exponential turns that into
* 1e-4 on the small-signal conductance.
* SPDX-License-Identifier: MIT
.options reltol=1e-6
V1 in 0 DC 5 AC 1
R1 in a 1k
C1 a 0 10n
D1 a 0 dm
.model dm d(is=1e-14 n=1)
.ac dec 10 1k 100meg
.end
