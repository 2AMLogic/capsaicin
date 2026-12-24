* The pinned sky130 5 V RF n-channel FETs `rf_nfet_g5v0d10v5` at the `tt` corner and 27 C:
* the second device family with `rdsmod = 1` after `rf_nfet_01v8` (docs/bsim4.md, the external
* source/drain resistance). The library entry point carries the cores `bM02`, `bM04` and
* `bM10` at 0.5 um, the only length the device is binned at, and the instances are the calls
* of the eight cells with their multiplier, their diffusion squares and their junction areas
* and perimeters, as the cells write them (docs/bsim4.md, the RF n-channel FETs). At 125 C the
* cell's junction carries 1.2 uA on x5 at the forward body bias and moves its `gmbs` by
* `5.9e-5`, the largest error of the seven decks. The biases are those of the 1.8 V deck
* scaled to the device: the
* gate bias to 4.5 V, the reverse body bias to -2 V and the forward body bias kept at 0.5 V.
* The drain bias is 4.5 V at the mid gate overdrive, where the substrate current of this card
* peaks (74.6 uA on the 5.05 um, ten-finger core at `Vds = 4.5 V` and `Vgs = 2.25 V`, against
* 14.4 uA at `Vds = 4 V` and 0.7 uA on the 3.01 um one at `Vgs = 4.5 V`), and 4 V at the high
* and the low gate overdrive. The card's body-resistance network lifts the intrinsic body by
* 16 Ohm times the current on the threshold, 1.2 mV at the peak, and the DC core models it
* (docs/bsim4.md, the substrate-resistance network); before it did, the mid and low gate
* overdrives had to stop at 3.5 V, where the current is 1.6 uA or below. The MOSFETs
* inside the wrappers are `msky130_fd_pr__rf_nfet_g5v0d10v5_bM02`, `..._bM04W3p00`,
* `..._bM04W5p00`, `..._bM04W7p00` and `..._bM10W3p00`, `..._bM10W5p00`,
* `..._bM10W7p00`, in lower case on the observe line as the oracle prints them. The biases
* cycle over the cells; the first cell is taken at all seven, then without squares and at
* `m = 1`. Channel current and conductances use the docs/models.md tolerance and floors.
* observe: @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x1.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[vth] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[vgsteff] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[vdsat] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[vdseff] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[isub] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[id] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[gm] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[gds] @m.x2.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04[gmbs] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[vth] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[vgsteff] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[vdsat] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[vdseff] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[isub] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[id] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[gm] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[gds] @m.x3.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w5p00[gmbs] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[vth] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[vgsteff] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[vdsat] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[vdseff] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[isub] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[id] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[gm] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[gds] @m.x4.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w5p00[gmbs] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[vth] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[vgsteff] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[vdsat] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[vdseff] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[isub] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[id] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[gm] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[gds] @m.x5.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10w7p00[gmbs] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[vth] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[vgsteff] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[vdsat] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[vdseff] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[isub] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[id] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[gm] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[gds] @m.x6.msky130_fd_pr__rf_nfet_g5v0d10v5_bm04w7p00[gmbs] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[vth] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[vgsteff] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[vdsat] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[vdseff] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[isub] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[id] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[gm] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[gds] @m.x7.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02w5p00[gmbs] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[vth] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[vgsteff] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[vdsat] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[vdseff] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[isub] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[id] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[gm] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[gds] @m.x8.msky130_fd_pr__rf_nfet_g5v0d10v5_bm02[gmbs] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x9.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x10.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x11.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x12.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x13.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x14.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x15.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x16.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x17.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vth] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vgsteff] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdsat] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[vdseff] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[isub] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[id] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gm] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gds] @m.x18.msky130_fd_pr__rf_nfet_g5v0d10v5_bm10[gmbs]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
x1 d1 g1 0 b1 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd1 d1 0 0.1
vg1 g1 0 4.5
vb1 b1 0 0.0
x2 d2 g2 0 b2 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04 ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96
vd2 d2 0 4.0
vg2 g2 0 4.5
vb2 b2 0 0.0
x3 d3 g3 0 b3 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00 ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22
vd3 d3 0 4.5
vg3 g3 0 2.25
vb3 b3 0 0.0
x4 d4 g4 0 b4 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00 ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178
vd4 d4 0 4.0
vg4 g4 0 4.5
vb4 b4 0 -2.0
x5 d5 g5 0 b5 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00 ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44
vd5 d5 0 2.0
vg5 g5 0 4.5
vb5 b5 0 0.5
x6 d6 g6 0 b6 sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00 ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56
vd6 d6 0 4.0
vg6 g6 0 0.0
vb6 b6 0 0.0
x7 d7 g7 0 b7 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133
vd7 d7 0 4.0
vg7 g7 0 1.25
vb7 b7 0 0.0
x8 d8 g8 0 b8 sky130_fd_pr__rf_nfet_g5v0d10v5_bM02 ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22
vd8 d8 0 0.1
vg8 g8 0 4.5
vb8 b8 0 0.0
x9 d9 g9 0 b9 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd9 d9 0 0.1
vg9 g9 0 4.5
vb9 b9 0 0.0
x10 d10 g10 0 b10 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd10 d10 0 4.0
vg10 g10 0 4.5
vb10 b10 0 0.0
x11 d11 g11 0 b11 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd11 d11 0 4.5
vg11 g11 0 2.25
vb11 b11 0 0.0
x12 d12 g12 0 b12 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd12 d12 0 4.0
vg12 g12 0 4.5
vb12 b12 0 -2.0
x13 d13 g13 0 b13 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd13 d13 0 2.0
vg13 g13 0 4.5
vb13 b13 0 0.5
x14 d14 g14 0 b14 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd14 d14 0 4.0
vg14 g14 0 0.0
vb14 b14 0 0.0
x15 d15 g15 0 b15 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd15 d15 0 4.0
vg15 g15 0 1.25
vb15 b15 0 0.0
x16 d16 g16 0 b16 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10
vd16 d16 0 0.1
vg16 g16 0 4.5
vb16 b16 0 0.0
x17 d17 g17 0 b17 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70
vd17 d17 0 4.0
vg17 g17 0 4.5
vb17 b17 0 0.0
x18 d18 g18 0 b18 sky130_fd_pr__rf_nfet_g5v0d10v5_bM10 ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=1 nrd=40.44 nrs=33.70
vd18 d18 0 4.0
vg18 g18 0 4.5
vb18 b18 0 0.0
.op
.end
