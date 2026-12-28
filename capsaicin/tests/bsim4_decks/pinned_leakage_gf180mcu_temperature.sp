* The pinned gf180mcu cards at the typical corner at 125 C: the gate-induced leakage of the card where it is above the
* current floor: a gate at and below the source with the drain at the supply, the mirrored
* reverse bias for the source side, and reverse body bias.
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 125
x1 d1 g1 0 b1 nfet_03v3 w=10u l=0.5u
vd1 d1 0 3.3
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 nfet_03v3 w=10u l=0.5u
vd2 d2 0 3.3
vg2 g2 0 -1.65
vb2 b2 0 0
x3 d3 g3 0 b3 nfet_03v3 w=10u l=0.5u
vd3 d3 0 3.3
vg3 g3 0 -3.3
vb3 b3 0 -1.65
x4 d4 g4 0 b4 nfet_03v3 w=10u l=0.5u
vd4 d4 0 1.65
vg4 g4 0 -3.3
vb4 b4 0 0
x5 d5 g5 0 b5 nfet_03v3 w=10u l=0.5u
vd5 d5 0 -3.3
vg5 g5 0 -4.95
vb5 b5 0 -4.95
x6 d6 g6 0 b6 pfet_03v3 w=10u l=0.5u
vd6 d6 0 -3.3
vg6 g6 0 0
vb6 b6 0 0
x7 d7 g7 0 b7 pfet_03v3 w=10u l=0.5u
vd7 d7 0 -3.3
vg7 g7 0 1.65
vb7 b7 0 0
x8 d8 g8 0 b8 pfet_03v3 w=10u l=0.5u
vd8 d8 0 -3.3
vg8 g8 0 3.3
vb8 b8 0 1.65
x9 d9 g9 0 b9 pfet_03v3 w=10u l=0.5u
vd9 d9 0 -1.65
vg9 g9 0 3.3
vb9 b9 0 0
x10 d10 g10 0 b10 pfet_03v3 w=10u l=0.5u
vd10 d10 0 3.3
vg10 g10 0 4.95
vb10 b10 0 4.95
x11 d11 g11 0 b11 nfet_06v0 w=10u l=1u
vd11 d11 0 5
vg11 g11 0 0
vb11 b11 0 0
x12 d12 g12 0 b12 nfet_06v0 w=10u l=1u
vd12 d12 0 5
vg12 g12 0 -2.5
vb12 b12 0 0
x13 d13 g13 0 b13 nfet_06v0 w=10u l=1u
vd13 d13 0 5
vg13 g13 0 -5
vb13 b13 0 -2.5
x14 d14 g14 0 b14 nfet_06v0 w=10u l=1u
vd14 d14 0 2.5
vg14 g14 0 -5
vb14 b14 0 0
x15 d15 g15 0 b15 nfet_06v0 w=10u l=1u
vd15 d15 0 -5
vg15 g15 0 -7.5
vb15 b15 0 -7.5
.op
* observe: @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x1.m0[igidl] @m.x1.m0[igisl] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x2.m0[igidl] @m.x2.m0[igisl] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x3.m0[igidl] @m.x3.m0[igisl] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x4.m0[igidl] @m.x4.m0[igisl] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x5.m0[igidl] @m.x5.m0[igisl] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x6.m0[igidl] @m.x6.m0[igisl] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x7.m0[igidl] @m.x7.m0[igisl] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x8.m0[igidl] @m.x8.m0[igisl] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x9.m0[igidl] @m.x9.m0[igisl] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x10.m0[igidl] @m.x10.m0[igisl] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x11.m0[igidl] @m.x11.m0[igisl] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x12.m0[igidl] @m.x12.m0[igisl] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x13.m0[igidl] @m.x13.m0[igisl] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x14.m0[igidl] @m.x14.m0[igisl] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x15.m0[igidl] @m.x15.m0[igisl]
