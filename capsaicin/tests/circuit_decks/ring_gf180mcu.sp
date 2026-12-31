* A five-stage gf180mcu ring oscillator: a NAND gate and four inverters. It
* rests while `en` is low, and oscillates from the edge of `en` on, so both
* simulators start it from one operating point.
* SPDX-License-Identifier: MIT
* observe: v(en) v(n0) v(n4) i(vdd)
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
.options reltol=1e-5 vntol=1e-7 abstol=1e-13
vdd vdd 0 3.3
ven en 0 pulse(0 3.3 100p 20p 20p 1 2)
xpa n0 en vdd vdd pfet_03v3 w=1u l=0.28u
xpb n0 n4 vdd vdd pfet_03v3 w=1u l=0.28u
xna n0 en mid 0 nfet_03v3 w=1u l=0.28u
xnb mid n4 0 0 nfet_03v3 w=1u l=0.28u
xp1 n1 n0 vdd vdd pfet_03v3 w=1u l=0.28u
xn1 n1 n0 0 0 nfet_03v3 w=0.65u l=0.28u
xp2 n2 n1 vdd vdd pfet_03v3 w=1u l=0.28u
xn2 n2 n1 0 0 nfet_03v3 w=0.65u l=0.28u
xp3 n3 n2 vdd vdd pfet_03v3 w=1u l=0.28u
xn3 n3 n2 0 0 nfet_03v3 w=0.65u l=0.28u
xp4 n4 n3 vdd vdd pfet_03v3 w=1u l=0.28u
xn4 n4 n3 0 0 nfet_03v3 w=0.65u l=0.28u
.tran 2p 1n 0 0.5p
.end
