* The pinned gf180mcu `pfet_03v3` card at the `typical` corner and 125 C, 100 C above the `tnom` of 25 C of the card: the instances of
* `pinned_gf180mcu_pfet_03v3_bins.sp`, one at the centre of every bin of the card, 16 bins,
* at a low drain bias and a reverse body bias (`Vds = -0.825 V`, `Vgs = -3.3 V`, `Vbs = 1.65 V`).
* The drain, gate and body sources are negated, as the main deck has them.
* The centre of a bin is the geometric mean of its edges, so that no instance sits on one.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms. The MOSFET inside the wrapper is `m0`.
* The bias is a point of the default grid of docs/models.md, laid out on the
* supply of the saturation deck, which that deck does not take:
* the drain at a quarter of the supply of the saturation deck, the gate at
* that supply and the body at half of it, towards reverse bias.
* The bulk has its source even at zero bias: floating, the impact-ionisation current of the
* card forward-biases the body. Channel current and conductances use the docs/models.md
* tolerance and floors; the deck needs `CAPSAICIN_PDK_GF180MCU` and is skipped without it.
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 125
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[isub] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[isub] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[isub] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[isub] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[isub] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[isub] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[isub] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[isub] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[isub] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[isub] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[isub] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[isub] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[isub] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[isub] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[isub] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[isub] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs]
x1 d1 g1 0 b1 pfet_03v3 w=0.3317u l=0.3742u
vd1 d1 0 -0.825
vg1 g1 0 -3.3
vb1 b1 0 1.65
x2 d2 g2 0 b2 pfet_03v3 w=0.7746u l=0.3742u
vd2 d2 0 -0.825
vg2 g2 0 -3.3
vb2 b2 0 1.65
x3 d3 g3 0 b3 pfet_03v3 w=3.4641u l=0.3742u
vd3 d3 0 -0.825
vg3 g3 0 -3.3
vb3 b3 0 1.65
x4 d4 g4 0 b4 pfet_03v3 w=31.6229u l=0.3742u
vd4 d4 0 -0.825
vg4 g4 0 -3.3
vb4 b4 0 1.65
x5 d5 g5 0 b5 pfet_03v3 w=0.3317u l=0.7746u
vd5 d5 0 -0.825
vg5 g5 0 -3.3
vb5 b5 0 1.65
x6 d6 g6 0 b6 pfet_03v3 w=0.7746u l=0.7746u
vd6 d6 0 -0.825
vg6 g6 0 -3.3
vb6 b6 0 1.65
x7 d7 g7 0 b7 pfet_03v3 w=3.4641u l=0.7746u
vd7 d7 0 -0.825
vg7 g7 0 -3.3
vb7 b7 0 1.65
x8 d8 g8 0 b8 pfet_03v3 w=31.6229u l=0.7746u
vd8 d8 0 -0.825
vg8 g8 0 -3.3
vb8 b8 0 1.65
x9 d9 g9 0 b9 pfet_03v3 w=0.3317u l=3.4641u
vd9 d9 0 -0.825
vg9 g9 0 -3.3
vb9 b9 0 1.65
x10 d10 g10 0 b10 pfet_03v3 w=0.7746u l=3.4641u
vd10 d10 0 -0.825
vg10 g10 0 -3.3
vb10 b10 0 1.65
x11 d11 g11 0 b11 pfet_03v3 w=3.4641u l=3.4641u
vd11 d11 0 -0.825
vg11 g11 0 -3.3
vb11 b11 0 1.65
x12 d12 g12 0 b12 pfet_03v3 w=31.6229u l=3.4641u
vd12 d12 0 -0.825
vg12 g12 0 -3.3
vb12 b12 0 1.65
x13 d13 g13 0 b13 pfet_03v3 w=0.3317u l=22.3609u
vd13 d13 0 -0.825
vg13 g13 0 -3.3
vb13 b13 0 1.65
x14 d14 g14 0 b14 pfet_03v3 w=0.7746u l=22.3609u
vd14 d14 0 -0.825
vg14 g14 0 -3.3
vb14 b14 0 1.65
x15 d15 g15 0 b15 pfet_03v3 w=3.4641u l=22.3609u
vd15 d15 0 -0.825
vg15 g15 0 -3.3
vb15 b15 0 1.65
x16 d16 g16 0 b16 pfet_03v3 w=31.6229u l=22.3609u
vd16 d16 0 -0.825
vg16 g16 0 -3.3
vb16 b16 0 1.65
.op
.end
