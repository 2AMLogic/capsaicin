* Gate tunneling of a pinned gf180mcu card: igcmod = igbmod = 0.
* reltol: 1e-3
* observe: @m.x1.m0[igs] @m.x1.m0[igd] @m.x1.m0[igb] @m.x1.m0[igcs] @m.x1.m0[igcd] @m.x2.m0[igs] @m.x2.m0[igd] @m.x2.m0[igb] @m.x2.m0[igcs] @m.x2.m0[igcd] @m.x3.m0[igs] @m.x3.m0[igd] @m.x3.m0[igb] @m.x3.m0[igcs] @m.x3.m0[igcd] @m.x4.m0[igs] @m.x4.m0[igd] @m.x4.m0[igb] @m.x4.m0[igcs] @m.x4.m0[igcd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x1 d1 g1 0 b1 nfet_03v3 w=10u l=0.28u
vd1 d1 0 1.8
vg1 g1 0 1.8
vb1 b1 0 0
x2 d2 g2 0 b2 nfet_03v3 w=10u l=0.28u
vd2 d2 0 0
vg2 g2 0 -1.8
vb2 b2 0 0
x3 d3 g3 0 b3 nfet_03v3 w=10u l=0.28u
vd3 d3 0 0.05
vg3 g3 0 1.2
vb3 b3 0 -0.9
x4 d4 g4 0 b4 nfet_03v3 w=10u l=0.28u
vd4 d4 0 -1.0
vg4 g4 0 1.8
vb4 b4 0 0
.op
.end
