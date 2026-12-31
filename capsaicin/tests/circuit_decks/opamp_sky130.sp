* A two-stage Miller op-amp on sky130, connected for unity gain: an n-channel
* pair with a mirror load, a p-channel common-source second stage, and a
* step at its input.
* SPDX-License-Identifier: MIT
* observe: v(in) v(out) v(x1) v(x2) v(tail) v(nbias) i(vdd)
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
.options reltol=1e-5 vntol=1e-7 abstol=1e-13
vdd vdd 0 1.8
vin in 0 pulse(0.9 1.1 20n 1n 1n 100n 300n)
rb vdd nbias 40k
xm8 nbias nbias 0 0 sky130_fd_pr__nfet_01v8 w=5 l=1
xm5 tail nbias 0 0 sky130_fd_pr__nfet_01v8 w=5 l=1
xm1 x1 out tail 0 sky130_fd_pr__nfet_01v8 w=5 l=0.5
xm2 x2 in tail 0 sky130_fd_pr__nfet_01v8 w=5 l=0.5
xm3 x1 x1 vdd vdd sky130_fd_pr__pfet_01v8 w=5 l=0.5
xm4 x2 x1 vdd vdd sky130_fd_pr__pfet_01v8 w=5 l=0.5
xm6 out x2 vdd vdd sky130_fd_pr__pfet_01v8 w=5 l=0.5 m=4
xm7 out nbias 0 0 sky130_fd_pr__nfet_01v8 w=5 l=1 m=2
cc x2 z 1p
rz z out 2k
cl out 0 2p
.tran 0.5n 200n 0 0.5n
.end
