* The pinned sky130 `nfet_03v3_nvt` card at the `tt` corner and 27 C: the 3.3 V native n-channel
* device, whose bins set `vth0` between `-0.023 V` and `0.071 V` at this corner. The MOSFET inside
* the wrapper is `msky130_fd_pr__nfet_03v3_nvt`.
* The card is binned to 0.5 um, 0.6 um and 0.8 um lengths and to 0.42 um, 0.7 um, 1 um, 4 um and
* 10 um widths, one size to a bin.
* The drain, gate and reverse body biases are those of the 1.8 V deck scaled by 1.83.
* The card carries the stress effect of chapter 13: with `sa = 0.3 um` and `sb = 0.6 um` the
* threshold of the 10 um by 0.5 um device falls by `4.0 mV` and its current by 1.1 %, at `tt` and
* at `ff` alike.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms.
* Linear and saturation bias, reverse and forward body bias, the off state, subthreshold, every
* bin, fingers, the stress distances and diffusion squares on the wrapper, whose `rsh` reaches the
* terminals only through the squares.
* The wrapper defaults (`w = l = 1 um`) lie in no bin, so every instance gives its size.
* Channel current and conductances use the docs/models.md tolerance and floors; the deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
* observe: @m.x1.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x1.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x1.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x1.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x1.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x1.msky130_fd_pr__nfet_03v3_nvt[id] @m.x1.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x1.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x1.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x2.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x2.msky130_fd_pr__nfet_03v3_nvt[id] @m.x2.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x2.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x2.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x3.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x3.msky130_fd_pr__nfet_03v3_nvt[id] @m.x3.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x3.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x3.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x4.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x4.msky130_fd_pr__nfet_03v3_nvt[id] @m.x4.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x4.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x4.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x5.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x5.msky130_fd_pr__nfet_03v3_nvt[id] @m.x5.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x5.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x5.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x6.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x6.msky130_fd_pr__nfet_03v3_nvt[id] @m.x6.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x6.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x6.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x7.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x7.msky130_fd_pr__nfet_03v3_nvt[id] @m.x7.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x7.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x7.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x8.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x8.msky130_fd_pr__nfet_03v3_nvt[id] @m.x8.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x8.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x8.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x9.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x9.msky130_fd_pr__nfet_03v3_nvt[id] @m.x9.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x9.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x9.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x10.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x10.msky130_fd_pr__nfet_03v3_nvt[id] @m.x10.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x10.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x10.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x11.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x11.msky130_fd_pr__nfet_03v3_nvt[id] @m.x11.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x11.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x11.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x12.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x12.msky130_fd_pr__nfet_03v3_nvt[id] @m.x12.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x12.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x12.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x13.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x13.msky130_fd_pr__nfet_03v3_nvt[id] @m.x13.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x13.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x13.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x14.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x14.msky130_fd_pr__nfet_03v3_nvt[id] @m.x14.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x14.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x14.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x15.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x15.msky130_fd_pr__nfet_03v3_nvt[id] @m.x15.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x15.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x15.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x16.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x16.msky130_fd_pr__nfet_03v3_nvt[id] @m.x16.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x16.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x16.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x17.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x17.msky130_fd_pr__nfet_03v3_nvt[id] @m.x17.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x17.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x17.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x18.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x18.msky130_fd_pr__nfet_03v3_nvt[id] @m.x18.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x18.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x18.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x19.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x19.msky130_fd_pr__nfet_03v3_nvt[id] @m.x19.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x19.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x19.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x20.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x20.msky130_fd_pr__nfet_03v3_nvt[id] @m.x20.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x20.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x20.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x21.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x21.msky130_fd_pr__nfet_03v3_nvt[id] @m.x21.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x21.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x21.msky130_fd_pr__nfet_03v3_nvt[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd1 d1 0 0.091667
vg1 g1 0 3.3
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd2 d2 0 3.3
vg2 g2 0 3.3
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd3 d3 0 3.3
vg3 g3 0 1.65
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd4 d4 0 0.091667
vg4 g4 0 1.65
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd5 d5 0 3.3
vg5 g5 0 3.3
vb5 b5 0 -1.65
x6 d6 g6 0 b6 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd6 d6 0 0.091667
vg6 g6 0 3.3
vb6 b6 0 -1.65
x7 d7 g7 0 b7 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd7 d7 0 1.65
vg7 g7 0 3.3
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd8 d8 0 3.3
vg8 g8 0 0
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5
vd9 d9 0 3.3
vg9 g9 0 0.916667
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd10 d10 0 3.3
vg10 g10 0 3.3
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.6
vd11 d11 0 3.3
vg11 g11 0 3.3
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__nfet_03v3_nvt w=4 l=0.5
vd12 d12 0 3.3
vg12 g12 0 3.3
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__nfet_03v3_nvt w=0.42 l=0.5
vd13 d13 0 3.3
vg13 g13 0 3.3
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__nfet_03v3_nvt w=0.42 l=0.6
vd14 d14 0 3.3
vg14 g14 0 3.3
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_03v3_nvt w=0.42 l=0.8
vd15 d15 0 3.3
vg15 g15 0 3.3
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__nfet_03v3_nvt w=0.7 l=0.5
vd16 d16 0 3.3
vg16 g16 0 3.3
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__nfet_03v3_nvt w=0.7 l=0.6
vd17 d17 0 3.3
vg17 g17 0 3.3
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5 nf=2
vd18 d18 0 3.3
vg18 g18 0 3.3
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5 sa=0.3 sb=0.6
vd19 d19 0 3.3
vg19 g19 0 3.3
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5 nf=2 sa=0.2 sb=0.2 sd=0.3
vd20 d20 0 0.091667
vg20 g20 0 3.3
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__nfet_03v3_nvt w=10 l=0.5 nrs=2 nrd=1
vd21 d21 0 0.091667
vg21 g21 0 3.3
vb21 b21 0 0
.op
.end
