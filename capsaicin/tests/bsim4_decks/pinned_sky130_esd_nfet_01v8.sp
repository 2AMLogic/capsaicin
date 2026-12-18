* The pinned sky130 `esd_nfet_01v8` card at the `tt` corner and 27 C: the 1.8 V ESD n-channel
* device. The MOSFET inside the wrapper is `msky130_fd_pr__esd_nfet_01v8`.
* The card is binned to a 0.165 um length at 20.35 um and 40.31 um widths and to a 0.18 um length
* at a 5.4 um width, one size to a bin; it writes no stress coefficient, so the stress distances
* move nothing.
* The biases are those of the 1.8 V deck.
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
* observe: @m.x1.msky130_fd_pr__esd_nfet_01v8[vth] @m.x1.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x1.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x1.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x1.msky130_fd_pr__esd_nfet_01v8[isub] @m.x1.msky130_fd_pr__esd_nfet_01v8[id] @m.x1.msky130_fd_pr__esd_nfet_01v8[gm] @m.x1.msky130_fd_pr__esd_nfet_01v8[gds] @m.x1.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x2.msky130_fd_pr__esd_nfet_01v8[vth] @m.x2.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x2.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x2.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x2.msky130_fd_pr__esd_nfet_01v8[isub] @m.x2.msky130_fd_pr__esd_nfet_01v8[id] @m.x2.msky130_fd_pr__esd_nfet_01v8[gm] @m.x2.msky130_fd_pr__esd_nfet_01v8[gds] @m.x2.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x3.msky130_fd_pr__esd_nfet_01v8[vth] @m.x3.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x3.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x3.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x3.msky130_fd_pr__esd_nfet_01v8[isub] @m.x3.msky130_fd_pr__esd_nfet_01v8[id] @m.x3.msky130_fd_pr__esd_nfet_01v8[gm] @m.x3.msky130_fd_pr__esd_nfet_01v8[gds] @m.x3.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x4.msky130_fd_pr__esd_nfet_01v8[vth] @m.x4.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x4.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x4.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x4.msky130_fd_pr__esd_nfet_01v8[isub] @m.x4.msky130_fd_pr__esd_nfet_01v8[id] @m.x4.msky130_fd_pr__esd_nfet_01v8[gm] @m.x4.msky130_fd_pr__esd_nfet_01v8[gds] @m.x4.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x5.msky130_fd_pr__esd_nfet_01v8[vth] @m.x5.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x5.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x5.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x5.msky130_fd_pr__esd_nfet_01v8[isub] @m.x5.msky130_fd_pr__esd_nfet_01v8[id] @m.x5.msky130_fd_pr__esd_nfet_01v8[gm] @m.x5.msky130_fd_pr__esd_nfet_01v8[gds] @m.x5.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x6.msky130_fd_pr__esd_nfet_01v8[vth] @m.x6.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x6.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x6.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x6.msky130_fd_pr__esd_nfet_01v8[isub] @m.x6.msky130_fd_pr__esd_nfet_01v8[id] @m.x6.msky130_fd_pr__esd_nfet_01v8[gm] @m.x6.msky130_fd_pr__esd_nfet_01v8[gds] @m.x6.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x7.msky130_fd_pr__esd_nfet_01v8[vth] @m.x7.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x7.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x7.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x7.msky130_fd_pr__esd_nfet_01v8[isub] @m.x7.msky130_fd_pr__esd_nfet_01v8[id] @m.x7.msky130_fd_pr__esd_nfet_01v8[gm] @m.x7.msky130_fd_pr__esd_nfet_01v8[gds] @m.x7.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x8.msky130_fd_pr__esd_nfet_01v8[vth] @m.x8.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x8.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x8.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x8.msky130_fd_pr__esd_nfet_01v8[isub] @m.x8.msky130_fd_pr__esd_nfet_01v8[id] @m.x8.msky130_fd_pr__esd_nfet_01v8[gm] @m.x8.msky130_fd_pr__esd_nfet_01v8[gds] @m.x8.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x9.msky130_fd_pr__esd_nfet_01v8[vth] @m.x9.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x9.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x9.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x9.msky130_fd_pr__esd_nfet_01v8[isub] @m.x9.msky130_fd_pr__esd_nfet_01v8[id] @m.x9.msky130_fd_pr__esd_nfet_01v8[gm] @m.x9.msky130_fd_pr__esd_nfet_01v8[gds] @m.x9.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x10.msky130_fd_pr__esd_nfet_01v8[vth] @m.x10.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x10.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x10.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x10.msky130_fd_pr__esd_nfet_01v8[isub] @m.x10.msky130_fd_pr__esd_nfet_01v8[id] @m.x10.msky130_fd_pr__esd_nfet_01v8[gm] @m.x10.msky130_fd_pr__esd_nfet_01v8[gds] @m.x10.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x11.msky130_fd_pr__esd_nfet_01v8[vth] @m.x11.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x11.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x11.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x11.msky130_fd_pr__esd_nfet_01v8[isub] @m.x11.msky130_fd_pr__esd_nfet_01v8[id] @m.x11.msky130_fd_pr__esd_nfet_01v8[gm] @m.x11.msky130_fd_pr__esd_nfet_01v8[gds] @m.x11.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x12.msky130_fd_pr__esd_nfet_01v8[vth] @m.x12.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x12.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x12.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x12.msky130_fd_pr__esd_nfet_01v8[isub] @m.x12.msky130_fd_pr__esd_nfet_01v8[id] @m.x12.msky130_fd_pr__esd_nfet_01v8[gm] @m.x12.msky130_fd_pr__esd_nfet_01v8[gds] @m.x12.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x13.msky130_fd_pr__esd_nfet_01v8[vth] @m.x13.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x13.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x13.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x13.msky130_fd_pr__esd_nfet_01v8[isub] @m.x13.msky130_fd_pr__esd_nfet_01v8[id] @m.x13.msky130_fd_pr__esd_nfet_01v8[gm] @m.x13.msky130_fd_pr__esd_nfet_01v8[gds] @m.x13.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x14.msky130_fd_pr__esd_nfet_01v8[vth] @m.x14.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x14.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x14.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x14.msky130_fd_pr__esd_nfet_01v8[isub] @m.x14.msky130_fd_pr__esd_nfet_01v8[id] @m.x14.msky130_fd_pr__esd_nfet_01v8[gm] @m.x14.msky130_fd_pr__esd_nfet_01v8[gds] @m.x14.msky130_fd_pr__esd_nfet_01v8[gmbs] @m.x15.msky130_fd_pr__esd_nfet_01v8[vth] @m.x15.msky130_fd_pr__esd_nfet_01v8[vgsteff] @m.x15.msky130_fd_pr__esd_nfet_01v8[vdsat] @m.x15.msky130_fd_pr__esd_nfet_01v8[vdseff] @m.x15.msky130_fd_pr__esd_nfet_01v8[isub] @m.x15.msky130_fd_pr__esd_nfet_01v8[id] @m.x15.msky130_fd_pr__esd_nfet_01v8[gm] @m.x15.msky130_fd_pr__esd_nfet_01v8[gds] @m.x15.msky130_fd_pr__esd_nfet_01v8[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd1 d1 0 0.05
vg1 g1 0 1.8
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd2 d2 0 1.8
vg2 g2 0 1.8
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd3 d3 0 1.8
vg3 g3 0 0.9
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd4 d4 0 0.05
vg4 g4 0 0.9
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd5 d5 0 1.8
vg5 g5 0 1.8
vb5 b5 0 -0.9
x6 d6 g6 0 b6 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd6 d6 0 0.05
vg6 g6 0 1.8
vb6 b6 0 -0.9
x7 d7 g7 0 b7 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd7 d7 0 0.9
vg7 g7 0 1.8
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd8 d8 0 1.8
vg8 g8 0 0
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165
vd9 d9 0 1.8
vg9 g9 0 0.5
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__esd_nfet_01v8 w=40.31 l=0.165
vd10 d10 0 1.8
vg10 g10 0 1.8
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__esd_nfet_01v8 w=5.4 l=0.18
vd11 d11 0 1.8
vg11 g11 0 1.8
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165 nf=2
vd12 d12 0 1.8
vg12 g12 0 1.8
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165 sa=0.3 sb=0.6
vd13 d13 0 1.8
vg13 g13 0 1.8
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165 nf=2 sa=0.2 sb=0.2 sd=0.3
vd14 d14 0 0.05
vg14 g14 0 1.8
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__esd_nfet_01v8 w=20.35 l=0.165 nrs=2 nrd=1
vd15 d15 0 0.05
vg15 g15 0 1.8
vb15 b15 0 0
.op
.end
