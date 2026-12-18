* The pinned sky130 `nfet_01v8_lvt` card at the `tt` corner and 27 C: the instances of
* `pinned_sky130_nfet_01v8.sp` at geometries chosen bin by bin (docs/bsim4.md, the other pinned
* sky130 devices). The MOSFET inside the wrapper is `msky130_fd_pr__nfet_01v8_lvt`; the card sets
* `rbodymod = 1`, so every instance needs its bulk source. The biases, the bins of the
* one-finger instances and the wrapper defaults are those of the n-channel deck. The fitted
* geometry terms of this device take the mobility and the channel-length modulation below zero
* where a finger is half a micrometre wide at the shortest length, and the oracle stops there:
* `w = 1 um`, `l = 0.15 um` with two fingers has a negative `u0`, and `w = 4 um` with four
* fingers a negative `pclm`. The two-finger instances take 3 um and the four-finger one 2 um,
* which keep the fingers at 1.5 um and 0.5 um. Channel current and conductances use the
* docs/models.md tolerance and floors.
* observe: @m.x1.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x1.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x1.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x1.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x1.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x1.msky130_fd_pr__nfet_01v8_lvt[id] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x2.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x2.msky130_fd_pr__nfet_01v8_lvt[id] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x3.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x3.msky130_fd_pr__nfet_01v8_lvt[id] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x4.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x4.msky130_fd_pr__nfet_01v8_lvt[id] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x5.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x5.msky130_fd_pr__nfet_01v8_lvt[id] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x6.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x6.msky130_fd_pr__nfet_01v8_lvt[id] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x7.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x7.msky130_fd_pr__nfet_01v8_lvt[id] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x8.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x8.msky130_fd_pr__nfet_01v8_lvt[id] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x9.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x9.msky130_fd_pr__nfet_01v8_lvt[id] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x10.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x10.msky130_fd_pr__nfet_01v8_lvt[id] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x11.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x11.msky130_fd_pr__nfet_01v8_lvt[id] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x12.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x12.msky130_fd_pr__nfet_01v8_lvt[id] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x13.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x13.msky130_fd_pr__nfet_01v8_lvt[id] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x14.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x14.msky130_fd_pr__nfet_01v8_lvt[id] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x16.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x16.msky130_fd_pr__nfet_01v8_lvt[id] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x17.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x17.msky130_fd_pr__nfet_01v8_lvt[id] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x18.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x18.msky130_fd_pr__nfet_01v8_lvt[id] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x19.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x19.msky130_fd_pr__nfet_01v8_lvt[id] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x20.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x20.msky130_fd_pr__nfet_01v8_lvt[id] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x21.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x21.msky130_fd_pr__nfet_01v8_lvt[id] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x22.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x22.msky130_fd_pr__nfet_01v8_lvt[id] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x23.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x23.msky130_fd_pr__nfet_01v8_lvt[id] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x24.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x24.msky130_fd_pr__nfet_01v8_lvt[id] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gmbs]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
x1 d1 g1 0 b1 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd1 d1 0 0.05
vg1 g1 0 1.8
vb1 b1 0 0.0
x2 d2 g2 0 b2 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd2 d2 0 1.8
vg2 g2 0 1.8
vb2 b2 0 0.0
x3 d3 g3 0 b3 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd3 d3 0 1.8
vg3 g3 0 0.9
vb3 b3 0 0.0
x4 d4 g4 0 b4 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd4 d4 0 0.05
vg4 g4 0 0.9
vb4 b4 0 0.0
x5 d5 g5 0 b5 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd5 d5 0 1.8
vg5 g5 0 1.8
vb5 b5 0 -0.9
x6 d6 g6 0 b6 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd6 d6 0 0.05
vg6 g6 0 1.8
vb6 b6 0 -0.9
x7 d7 g7 0 b7 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd7 d7 0 0.9
vg7 g7 0 1.8
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd8 d8 0 1.8
vg8 g8 0 0.0
vb8 b8 0 0.0
x9 d9 g9 0 b9 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15
vd9 d9 0 1.8
vg9 g9 0 0.5
vb9 b9 0 0.0
* Use all the wrapper defaults.
x10 d10 g10 0 b10 sky130_fd_pr__nfet_01v8_lvt
vd10 d10 0 1.8
vg10 g10 0 1.8
vb10 b10 0 0.0
x11 d11 g11 0 b11 sky130_fd_pr__nfet_01v8_lvt w=10 l=0.15
vd11 d11 0 1.8
vg11 g11 0 1.8
vb11 b11 0 0.0
x12 d12 g12 0 b12 sky130_fd_pr__nfet_01v8_lvt w=1 l=1
vd12 d12 0 1.8
vg12 g12 0 1.8
vb12 b12 0 0.0
x13 d13 g13 0 b13 sky130_fd_pr__nfet_01v8_lvt w=10 l=10
vd13 d13 0 1.8
vg13 g13 0 1.8
vb13 b13 0 0.0
x14 d14 g14 0 b14 sky130_fd_pr__nfet_01v8_lvt w=1.1 l=0.15
vd14 d14 0 0.05
vg14 g14 0 1.8
vb14 b14 0 0.0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_01v8_lvt w=2.5 l=0.15
vd15 d15 0 1.8
vg15 g15 0 1.8
vb15 b15 0 0.0
x16 d16 g16 0 b16 sky130_fd_pr__nfet_01v8_lvt w=3 l=0.15 nf=2
vd16 d16 0 1.8
vg16 g16 0 1.8
vb16 b16 0 0.0
x17 d17 g17 0 b17 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.15 sa=0.3 sb=0.6
vd17 d17 0 1.8
vg17 g17 0 1.8
vb17 b17 0 0.0
x18 d18 g18 0 b18 sky130_fd_pr__nfet_01v8_lvt w=3 l=0.15 nf=2 sa=0.2 sb=0.2 sd=0.3
vd18 d18 0 0.05
vg18 g18 0 1.8
vb18 b18 0 0.0
x19 d19 g19 0 b19 sky130_fd_pr__nfet_01v8_lvt w=1 l=0.5
vd19 d19 0 1.8
vg19 g19 0 1.8
vb19 b19 0 0.0
x20 d20 g20 0 b20 sky130_fd_pr__nfet_01v8_lvt w=1 l=3
vd20 d20 0 0.05
vg20 g20 0 1.8
vb20 b20 0 0.0
x21 d21 g21 0 b21 sky130_fd_pr__nfet_01v8_lvt w=10 l=0.15 sa=0.3 sb=0.6
vd21 d21 0 1.8
vg21 g21 0 1.8
vb21 b21 0 0.0
x22 d22 g22 0 b22 sky130_fd_pr__nfet_01v8_lvt w=2 l=0.15 nf=4 sa=0.5 sb=1.0 sd=0.4
vd22 d22 0 0.9
vg22 g22 0 1.8
vb22 b22 0 0.0
* Four fingers of a 1 um device: the narrow bin's negative nfactor takes the
* swing factor below 0.5 at a quarter-micrometre finger.
x23 d23 g23 0 b23 sky130_fd_pr__nfet_01v8_lvt w=1 l=1 nf=4
vd23 d23 0 1.8
vg23 g23 0 1.8
vb23 b23 0 0.0
x24 d24 g24 0 b24 sky130_fd_pr__nfet_01v8_lvt w=1 l=1 nf=4
vd24 d24 0 0.05
vg24 g24 0 0.5
vb24 b24 0 0.0
.op
.end

