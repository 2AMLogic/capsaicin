* A five-stage sky130 ring oscillator: a NAND gate and four inverters. It
* rests while `en` is low, and oscillates from the edge of `en` on, so both
* simulators start it from one operating point.
* SPDX-License-Identifier: MIT
* observe: v(en) v(n0) v(n4) i(vdd)
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
.options reltol=1e-5 vntol=1e-7 abstol=1e-13
vdd vdd 0 1.8
ven en 0 pulse(0 1.8 100p 20p 20p 1 2)
xpa n0 en vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xpb n0 n4 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xna n0 en mid 0 sky130_fd_pr__nfet_01v8 w=1.0 l=0.15
xnb mid n4 0 0 sky130_fd_pr__nfet_01v8 w=1.0 l=0.15
xp1 n1 n0 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xn1 n1 n0 0 0 sky130_fd_pr__nfet_01v8 w=0.65 l=0.15
xp2 n2 n1 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xn2 n2 n1 0 0 sky130_fd_pr__nfet_01v8 w=0.65 l=0.15
xp3 n3 n2 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xn3 n3 n2 0 0 sky130_fd_pr__nfet_01v8 w=0.65 l=0.15
xp4 n4 n3 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
xn4 n4 n3 0 0 sky130_fd_pr__nfet_01v8 w=0.65 l=0.15
.tran 2p 1n 0 0.5p
.end
