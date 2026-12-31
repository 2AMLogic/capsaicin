* A gf180mcu inverter driving 5 fF: transfer characteristic and switching
* SPDX-License-Identifier: MIT
* observe: v(in) v(out) i(vdd)
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
.options reltol=1e-5 vntol=1e-7 abstol=1e-13
vdd vdd 0 3.3
vin in 0 pulse(0 3.3 100p 20p 20p 300p 800p)
xp out in vdd vdd pfet_03v3 w=1u l=0.28u
xn out in 0 0 nfet_03v3 w=0.65u l=0.28u
cl out 0 5f
.dc vin 0 3.3 0.05
.tran 2p 800p 0 0.5p
.end
