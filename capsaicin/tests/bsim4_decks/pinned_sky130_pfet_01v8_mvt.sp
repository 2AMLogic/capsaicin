* The pinned sky130 `pfet_01v8_mvt` wrapper at the `tt` corner and 27 C: the 1.8 V
* medium-threshold p-channel device, the core of the three `rf_pfet_01v8_mvt`
* cells. The MOSFET inside the wrapper is `msky130_fd_pr__pfet_01v8_mvt`; the card
* sets `rbodymod = 1`, so every instance needs its bulk source. The wrapper passes
* `nf`, the stress distances and the diffusion squares to the MOSFET.
* The entry point of the library loads the wrapper without a further `.include`:
* the discrete corner file of `rf_pfet_01v8_mvt`, which `corners/<corner>/rf.spice`
* includes, includes the card beside its corner parameters.
* The card is binned to a 0.15 um length at 1.68 um and 0.84 um widths, one size
* to a bin; the wrapper defaults (`w = l = 1 um`) lie in no bin, so every instance
* gives its size. The card carries the stress effect (`kvth0`, `ku0` and `kvsat`
* are nonzero) and a series resistance with a gate and a body dependence
* (`prwg = 0.1376`, `prwb = -0.3235`).
* The biases are those of the 1.8 V p-channel deck, with the drain and gate sources
* negated and the body source positive for reverse body bias: linear and
* saturation bias, reverse and forward body bias, the off state and subthreshold
* on the first bin, the second bin in saturation, two and four fingers with and
* without the stress distances of the RF cells, other stress distances and
* diffusion squares.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* Channel current and conductances use the docs/models.md tolerance and floors; the deck
* needs `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
* observe: @m.x1.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x1.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x1.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x1.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x1.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x1.msky130_fd_pr__pfet_01v8_mvt[id] @m.x1.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x1.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x1.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x2.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x2.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x2.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x2.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x2.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x2.msky130_fd_pr__pfet_01v8_mvt[id] @m.x2.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x2.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x2.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x3.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x3.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x3.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x3.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x3.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x3.msky130_fd_pr__pfet_01v8_mvt[id] @m.x3.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x3.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x3.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x4.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x4.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x4.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x4.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x4.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x4.msky130_fd_pr__pfet_01v8_mvt[id] @m.x4.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x4.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x4.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x5.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x5.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x5.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x5.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x5.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x5.msky130_fd_pr__pfet_01v8_mvt[id] @m.x5.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x5.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x5.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x6.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x6.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x6.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x6.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x6.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x6.msky130_fd_pr__pfet_01v8_mvt[id] @m.x6.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x6.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x6.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x7.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x7.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x7.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x7.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x7.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x7.msky130_fd_pr__pfet_01v8_mvt[id] @m.x7.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x7.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x7.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x8.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x8.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x8.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x8.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x8.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x8.msky130_fd_pr__pfet_01v8_mvt[id] @m.x8.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x8.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x8.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x9.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x9.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x9.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x9.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x9.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x9.msky130_fd_pr__pfet_01v8_mvt[id] @m.x9.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x9.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x9.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x10.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x10.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x10.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x10.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x10.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x10.msky130_fd_pr__pfet_01v8_mvt[id] @m.x10.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x10.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x10.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x11.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x11.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x11.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x11.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x11.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x11.msky130_fd_pr__pfet_01v8_mvt[id] @m.x11.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x11.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x11.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x12.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x12.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x12.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x12.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x12.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x12.msky130_fd_pr__pfet_01v8_mvt[id] @m.x12.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x12.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x12.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x13.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x13.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x13.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x13.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x13.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x13.msky130_fd_pr__pfet_01v8_mvt[id] @m.x13.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x13.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x13.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x14.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x14.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x14.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x14.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x14.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x14.msky130_fd_pr__pfet_01v8_mvt[id] @m.x14.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x14.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x14.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x16.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x16.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x16.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x16.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x16.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x16.msky130_fd_pr__pfet_01v8_mvt[id] @m.x16.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x16.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x16.msky130_fd_pr__pfet_01v8_mvt[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd1 d1 0 -0.05
vg1 g1 0 -1.8
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd2 d2 0 -1.8
vg2 g2 0 -1.8
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd3 d3 0 -1.8
vg3 g3 0 -0.9
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd4 d4 0 -0.05
vg4 g4 0 -0.9
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd5 d5 0 -1.8
vg5 g5 0 -1.8
vb5 b5 0 0.9
x6 d6 g6 0 b6 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd6 d6 0 -0.05
vg6 g6 0 -1.8
vb6 b6 0 0.9
x7 d7 g7 0 b7 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd7 d7 0 -0.9
vg7 g7 0 -1.8
vb7 b7 0 -0.5
x8 d8 g8 0 b8 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd8 d8 0 -1.8
vg8 g8 0 0
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15
vd9 d9 0 -1.8
vg9 g9 0 -0.5
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__pfet_01v8_mvt w=0.84 l=0.15
vd10 d10 0 -1.8
vg10 g10 0 -1.8
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15 nf=2
vd11 d11 0 -1.8
vg11 g11 0 -1.8
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15 nf=4
vd12 d12 0 -1.8
vg12 g12 0 -1.8
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__pfet_01v8_mvt w=0.84 l=0.15 nf=2 sa=0.265 sb=0.265 sd=0.28
vd13 d13 0 -1.8
vg13 g13 0 -1.8
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15 nf=2 sa=0.265 sb=0.265 sd=0.28
vd14 d14 0 -0.9
vg14 g14 0 -1.8
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15 sa=0.3 sb=0.6
vd15 d15 0 -1.8
vg15 g15 0 -1.8
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__pfet_01v8_mvt w=1.68 l=0.15 nrs=2 nrd=1
vd16 d16 0 -0.05
vg16 g16 0 -1.8
vb16 b16 0 0
.op
.end
