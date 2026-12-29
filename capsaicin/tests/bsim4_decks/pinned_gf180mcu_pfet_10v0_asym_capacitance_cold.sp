* Source and drain junction capacitances of the pinned gf180mcu pfet_10v0_asym card.
* reltol: 1e-3
* observe: @m.x1.m0[capbs] @m.x1.m0[capbd] @m.x2.m0[capbs] @m.x2.m0[capbd] @m.x3.m0[capbs] @m.x3.m0[capbd] @m.x4.m0[capbs] @m.x4.m0[capbd] @m.x5.m0[capbs] @m.x5.m0[capbd] @m.x6.m0[capbs] @m.x6.m0[capbd] @m.x7.m0[capbs] @m.x7.m0[capbd] @m.x8.m0[capbs] @m.x8.m0[capbd] @m.x9.m0[capbs] @m.x9.m0[capbd] @m.x10.m0[capbs] @m.x10.m0[capbd] @m.x11.m0[capbs] @m.x11.m0[capbd] @m.x12.m0[capbs] @m.x12.m0[capbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/smbb000149.spice" typical
.temp -40
x1 d1 g1 0 b1 pfet_10v0_asym w=2.5e-5 l=6e-7
vd1 d1 0 -10
vg1 g1 0 0
vb1 b1 0 5
x2 d2 g2 0 b2 pfet_10v0_asym w=2.5e-5 l=6e-7
vd2 d2 0 -0.001
vg2 g2 0 0
vb2 b2 0 0.001
x3 d3 g3 0 b3 pfet_10v0_asym w=2.5e-5 l=6e-7
vd3 d3 0 0
vg3 g3 0 0
vb3 b3 0 -0.001
x4 d4 g4 0 b4 pfet_10v0_asym w=2.5e-5 l=6e-7
vd4 d4 0 -0.1
vg4 g4 0 -10
vb4 b4 0 -0.4
x5 d5 g5 0 b5 pfet_10v0_asym w=2.5e-5 l=6e-7 ad=4p as=5p pd=21u ps=23u
vd5 d5 0 -10
vg5 g5 0 0
vb5 b5 0 5
x6 d6 g6 0 b6 pfet_10v0_asym w=2.5e-5 l=6e-7 ad=4p as=5p pd=21u ps=23u
vd6 d6 0 -0.001
vg6 g6 0 0
vb6 b6 0 0.001
x7 d7 g7 0 b7 pfet_10v0_asym w=2.5e-5 l=6e-7 ad=4p as=5p pd=21u ps=23u
vd7 d7 0 0
vg7 g7 0 0
vb7 b7 0 -0.001
x8 d8 g8 0 b8 pfet_10v0_asym w=2.5e-5 l=6e-7 ad=4p as=5p pd=21u ps=23u
vd8 d8 0 -0.1
vg8 g8 0 -10
vb8 b8 0 -0.4
x9 d9 g9 0 b9 pfet_10v0_asym w=5e-05 l=6e-7 nf=2
vd9 d9 0 -10
vg9 g9 0 0
vb9 b9 0 5
x10 d10 g10 0 b10 pfet_10v0_asym w=5e-05 l=6e-7 nf=2
vd10 d10 0 -0.001
vg10 g10 0 0
vb10 b10 0 0.001
x11 d11 g11 0 b11 pfet_10v0_asym w=5e-05 l=6e-7 nf=2
vd11 d11 0 0
vg11 g11 0 0
vb11 b11 0 -0.001
x12 d12 g12 0 b12 pfet_10v0_asym w=5e-05 l=6e-7 nf=2
vd12 d12 0 -0.1
vg12 g12 0 -10
vb12 b12 0 -0.4
.op
.end
