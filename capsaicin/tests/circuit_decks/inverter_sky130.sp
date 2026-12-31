* A sky130 inverter driving 5 fF: transfer characteristic and switching
* SPDX-License-Identifier: MIT
* observe: v(in) v(out) i(vdd)
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
.options reltol=1e-5 vntol=1e-7 abstol=1e-13
vdd vdd 0 1.8
vin in 0 pulse(0 1.8 100p 20p 20p 300p 800p)
xp out in vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xn out in 0 0 sky130_fd_pr__nfet_01v8 w=0.65 l=0.15
cl out 0 5f
.dc vin 0 1.8 0.05
.tran 2p 800p 0 0.5p
.end
