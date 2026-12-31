* A two-stage Miller op-amp on gf180mcu, connected for unity gain: an n-channel
* pair with a mirror load, a p-channel common-source second stage, and a
* step at its input.
* SPDX-License-Identifier: MIT
* observe: v(in) v(out) v(x1) v(x2) v(tail) v(nbias) i(vdd)
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
.options reltol=1e-5 vntol=1e-7 abstol=1e-13
vdd vdd 0 3.3
vin in 0 pulse(1.65 1.95 20n 1n 1n 100n 300n)
rb vdd nbias 40k
xm8 nbias nbias 0 0 nfet_03v3 w=5u l=1u
xm5 tail nbias 0 0 nfet_03v3 w=5u l=1u
xm1 x1 out tail 0 nfet_03v3 w=5u l=0.7u
xm2 x2 in tail 0 nfet_03v3 w=5u l=0.7u
xm3 x1 x1 vdd vdd pfet_03v3 w=5u l=0.7u
xm4 x2 x1 vdd vdd pfet_03v3 w=5u l=0.7u
xm6 out x2 vdd vdd pfet_03v3 w=5u l=0.7u m=4
xm7 out nbias 0 0 nfet_03v3 w=5u l=1u m=2
cc x2 z 1p
rz z out 2k
cl out 0 2p
.tran 0.5n 200n 0 0.5n
.end
