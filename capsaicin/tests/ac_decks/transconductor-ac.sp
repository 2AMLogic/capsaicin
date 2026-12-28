* Two two-port transconductors, the halves of a behavioural inverter,
* each matched by a behavioural source: the current into `out` is
* (1m f(v_in) + 1e-12) times the voltage from `out` to the half's rail,
* with f = (1 - tanh((v_in - 0.9) / 0.1)) / 2 for the pull-up and
* (1 + tanh(...)) / 2 for the pull-down.
* SPDX-License-Identifier: MIT
.options reltol=1e-6
V1 in 0 DC 1.1 AC 1
V2 vdd 0 1.8
C1 out 0 1n
B1 out vdd I = (1m * (1 - tanh((V(in) - 0.9) / 0.1)) / 2 + 1e-12) * (V(out) - V(vdd))
B2 out 0 I = (1m * (1 + tanh((V(in) - 0.9) / 0.1)) / 2 + 1e-12) * V(out)
.ac dec 10 1k 100meg
.end
