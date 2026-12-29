* Junction-active biases of the pinned gf180mcu pfet_10v0_asym card at 125 C: reverse and forward
* body bias, the drain junction reverse biased by the drain, and both junctions forward.
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/smbb000149.spice" typical
.temp 125
x1 d1 g1 0 b1 pfet_10v0_asym w=2.5e-5 l=6e-7
vd1 d1 0 -5
vg1 g1 0 -5
vb1 b1 0 2.5
x2 d2 g2 0 b2 pfet_10v0_asym w=2.5e-5 l=6e-7
vd2 d2 0 -0.1
vg2 g2 0 0
vb2 b2 0 5
x3 d3 g3 0 b3 pfet_10v0_asym w=2.5e-5 l=6e-7
vd3 d3 0 -5
vg3 g3 0 0
vb3 b3 0 0
x4 d4 g4 0 b4 pfet_10v0_asym w=2.5e-5 l=6e-7
vd4 d4 0 -5
vg4 g4 0 -2.5
vb4 b4 0 0
x5 d5 g5 0 b5 pfet_10v0_asym w=2.5e-5 l=6e-7
vd5 d5 0 -0.5
vg5 g5 0 -2.5
vb5 b5 0 -0.35
x6 d6 g6 0 b6 pfet_10v0_asym w=2.5e-5 l=6e-7
vd6 d6 0 -0.1
vg6 g6 0 0
vb6 b6 0 -0.5
x7 d7 g7 0 b7 pfet_10v0_asym w=2.5e-5 l=6e-7
vd7 d7 0 -2.5
vg7 g7 0 -5
vb7 b7 0 -0.35
x8 d8 g8 0 b8 pfet_10v0_asym w=2.5e-5 l=6e-7
vd8 d8 0 -0.1
vg8 g8 0 -2.5
vb8 b8 0 -0.45
x9 d9 g9 0 b9 pfet_10v0_asym w=2.5e-5 l=6e-7
vd9 d9 0 0.3
vg9 g9 0 -2.5
vb9 b9 0 0
x10 d10 g10 0 b10 pfet_10v0_asym w=2.5e-5 l=6e-7
vd10 d10 0 -5
vg10 g10 0 0
vb10 b10 0 1
* observe: @m.x1.m0[vth] @m.x1.m0[id] @m.x1.m0[ibs] @m.x1.m0[ibd] @m.x1.m0[gbs] @m.x1.m0[gbd] @m.x2.m0[vth] @m.x2.m0[id] @m.x2.m0[ibs] @m.x2.m0[ibd] @m.x2.m0[gbs] @m.x2.m0[gbd] @m.x3.m0[vth] @m.x3.m0[id] @m.x3.m0[ibs] @m.x3.m0[ibd] @m.x3.m0[gbs] @m.x3.m0[gbd] @m.x4.m0[vth] @m.x4.m0[id] @m.x4.m0[ibs] @m.x4.m0[ibd] @m.x4.m0[gbs] @m.x4.m0[gbd] @m.x5.m0[vth] @m.x5.m0[id] @m.x5.m0[ibs] @m.x5.m0[ibd] @m.x5.m0[gbs] @m.x5.m0[gbd] @m.x6.m0[vth] @m.x6.m0[id] @m.x6.m0[ibs] @m.x6.m0[ibd] @m.x6.m0[gbs] @m.x6.m0[gbd] @m.x7.m0[vth] @m.x7.m0[id] @m.x7.m0[ibs] @m.x7.m0[ibd] @m.x7.m0[gbs] @m.x7.m0[gbd] @m.x8.m0[vth] @m.x8.m0[id] @m.x8.m0[ibs] @m.x8.m0[ibd] @m.x8.m0[gbs] @m.x8.m0[gbd] @m.x9.m0[vth] @m.x9.m0[id] @m.x9.m0[ibs] @m.x9.m0[ibd] @m.x9.m0[gbs] @m.x9.m0[gbd] @m.x10.m0[vth] @m.x10.m0[id] @m.x10.m0[ibs] @m.x10.m0[ibd] @m.x10.m0[gbs] @m.x10.m0[gbd]
.op
.end
