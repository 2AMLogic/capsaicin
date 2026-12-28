* The pinned sky130 1.8 V cards at the tt corner at 125 C: the gate-induced leakage of the card where it is above the
* current floor: a gate at and below the source with the drain at the supply, the mirrored
* reverse bias for the source side, and reverse body bias.
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__pfet_01v8 w=2 l=0.15
vd1 d1 0 -1.8
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__pfet_01v8 w=2 l=0.15
vd2 d2 0 -1.8
vg2 g2 0 0.9
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__pfet_01v8 w=2 l=0.15
vd3 d3 0 -1.8
vg3 g3 0 1.8
vb3 b3 0 0.9
x4 d4 g4 0 b4 sky130_fd_pr__pfet_01v8 w=2 l=0.15
vd4 d4 0 -0.9
vg4 g4 0 1.8
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__pfet_01v8 w=2 l=0.15
vd5 d5 0 1.8
vg5 g5 0 2.7
vb5 b5 0 2.7
x6 d6 g6 0 b6 sky130_fd_pr__pfet_01v8_hvt w=5 l=0.5 nf=2
vd6 d6 0 -1.8
vg6 g6 0 0
vb6 b6 0 0
x7 d7 g7 0 b7 sky130_fd_pr__pfet_01v8_hvt w=5 l=0.5 nf=2
vd7 d7 0 -1.8
vg7 g7 0 0.9
vb7 b7 0 0
x8 d8 g8 0 b8 sky130_fd_pr__pfet_01v8_hvt w=5 l=0.5 nf=2
vd8 d8 0 -1.8
vg8 g8 0 1.8
vb8 b8 0 0.9
x9 d9 g9 0 b9 sky130_fd_pr__pfet_01v8_hvt w=5 l=0.5 nf=2
vd9 d9 0 -0.9
vg9 g9 0 1.8
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__pfet_01v8_hvt w=5 l=0.5 nf=2
vd10 d10 0 1.8
vg10 g10 0 2.7
vb10 b10 0 2.7
x11 d11 g11 0 b11 sky130_fd_pr__nfet_g5v0d10v5 w=5 l=0.5
vd11 d11 0 5
vg11 g11 0 0
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__nfet_g5v0d10v5 w=5 l=0.5
vd12 d12 0 5
vg12 g12 0 -2.5
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__nfet_g5v0d10v5 w=5 l=0.5
vd13 d13 0 5
vg13 g13 0 -5
vb13 b13 0 -2.5
x14 d14 g14 0 b14 sky130_fd_pr__nfet_g5v0d10v5 w=5 l=0.5
vd14 d14 0 2.5
vg14 g14 0 -5
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_g5v0d10v5 w=5 l=0.5
vd15 d15 0 -5
vg15 g15 0 -7.5
vb15 b15 0 -7.5
x16 d16 g16 0 b16 sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.5
vd16 d16 0 -5
vg16 g16 0 0
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.5
vd17 d17 0 -5
vg17 g17 0 2.5
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.5
vd18 d18 0 -5
vg18 g18 0 5
vb18 b18 0 2.5
x19 d19 g19 0 b19 sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.5
vd19 d19 0 -2.5
vg19 g19 0 5
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__pfet_g5v0d10v5 w=5 l=0.5
vd20 d20 0 5
vg20 g20 0 7.5
vb20 b20 0 7.5
.op
* observe: @m.x1.msky130_fd_pr__pfet_01v8[id] @m.x1.msky130_fd_pr__pfet_01v8[gm] @m.x1.msky130_fd_pr__pfet_01v8[gds] @m.x1.msky130_fd_pr__pfet_01v8[gmbs] @m.x1.msky130_fd_pr__pfet_01v8[igidl] @m.x1.msky130_fd_pr__pfet_01v8[igisl] @m.x2.msky130_fd_pr__pfet_01v8[id] @m.x2.msky130_fd_pr__pfet_01v8[gm] @m.x2.msky130_fd_pr__pfet_01v8[gds] @m.x2.msky130_fd_pr__pfet_01v8[gmbs] @m.x2.msky130_fd_pr__pfet_01v8[igidl] @m.x2.msky130_fd_pr__pfet_01v8[igisl] @m.x3.msky130_fd_pr__pfet_01v8[id] @m.x3.msky130_fd_pr__pfet_01v8[gm] @m.x3.msky130_fd_pr__pfet_01v8[gds] @m.x3.msky130_fd_pr__pfet_01v8[gmbs] @m.x3.msky130_fd_pr__pfet_01v8[igidl] @m.x3.msky130_fd_pr__pfet_01v8[igisl] @m.x4.msky130_fd_pr__pfet_01v8[id] @m.x4.msky130_fd_pr__pfet_01v8[gm] @m.x4.msky130_fd_pr__pfet_01v8[gds] @m.x4.msky130_fd_pr__pfet_01v8[gmbs] @m.x4.msky130_fd_pr__pfet_01v8[igidl] @m.x4.msky130_fd_pr__pfet_01v8[igisl] @m.x5.msky130_fd_pr__pfet_01v8[id] @m.x5.msky130_fd_pr__pfet_01v8[gm] @m.x5.msky130_fd_pr__pfet_01v8[gds] @m.x5.msky130_fd_pr__pfet_01v8[gmbs] @m.x5.msky130_fd_pr__pfet_01v8[igidl] @m.x5.msky130_fd_pr__pfet_01v8[igisl] @m.x6.msky130_fd_pr__pfet_01v8_hvt[id] @m.x6.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x6.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x6.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x6.msky130_fd_pr__pfet_01v8_hvt[igidl] @m.x6.msky130_fd_pr__pfet_01v8_hvt[igisl] @m.x7.msky130_fd_pr__pfet_01v8_hvt[id] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x7.msky130_fd_pr__pfet_01v8_hvt[igidl] @m.x7.msky130_fd_pr__pfet_01v8_hvt[igisl] @m.x8.msky130_fd_pr__pfet_01v8_hvt[id] @m.x8.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x8.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x8.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x8.msky130_fd_pr__pfet_01v8_hvt[igidl] @m.x8.msky130_fd_pr__pfet_01v8_hvt[igisl] @m.x9.msky130_fd_pr__pfet_01v8_hvt[id] @m.x9.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x9.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x9.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x9.msky130_fd_pr__pfet_01v8_hvt[igidl] @m.x9.msky130_fd_pr__pfet_01v8_hvt[igisl] @m.x10.msky130_fd_pr__pfet_01v8_hvt[id] @m.x10.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x10.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x10.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x10.msky130_fd_pr__pfet_01v8_hvt[igidl] @m.x10.msky130_fd_pr__pfet_01v8_hvt[igisl] @m.x11.msky130_fd_pr__nfet_g5v0d10v5[id] @m.x11.msky130_fd_pr__nfet_g5v0d10v5[gm] @m.x11.msky130_fd_pr__nfet_g5v0d10v5[gds] @m.x11.msky130_fd_pr__nfet_g5v0d10v5[gmbs] @m.x11.msky130_fd_pr__nfet_g5v0d10v5[igidl] @m.x11.msky130_fd_pr__nfet_g5v0d10v5[igisl] @m.x12.msky130_fd_pr__nfet_g5v0d10v5[id] @m.x12.msky130_fd_pr__nfet_g5v0d10v5[gm] @m.x12.msky130_fd_pr__nfet_g5v0d10v5[gds] @m.x12.msky130_fd_pr__nfet_g5v0d10v5[gmbs] @m.x12.msky130_fd_pr__nfet_g5v0d10v5[igidl] @m.x12.msky130_fd_pr__nfet_g5v0d10v5[igisl] @m.x13.msky130_fd_pr__nfet_g5v0d10v5[id] @m.x13.msky130_fd_pr__nfet_g5v0d10v5[gm] @m.x13.msky130_fd_pr__nfet_g5v0d10v5[gds] @m.x13.msky130_fd_pr__nfet_g5v0d10v5[gmbs] @m.x13.msky130_fd_pr__nfet_g5v0d10v5[igidl] @m.x13.msky130_fd_pr__nfet_g5v0d10v5[igisl] @m.x14.msky130_fd_pr__nfet_g5v0d10v5[id] @m.x14.msky130_fd_pr__nfet_g5v0d10v5[gm] @m.x14.msky130_fd_pr__nfet_g5v0d10v5[gds] @m.x14.msky130_fd_pr__nfet_g5v0d10v5[gmbs] @m.x14.msky130_fd_pr__nfet_g5v0d10v5[igidl] @m.x14.msky130_fd_pr__nfet_g5v0d10v5[igisl] @m.x15.msky130_fd_pr__nfet_g5v0d10v5[id] @m.x15.msky130_fd_pr__nfet_g5v0d10v5[gm] @m.x15.msky130_fd_pr__nfet_g5v0d10v5[gds] @m.x15.msky130_fd_pr__nfet_g5v0d10v5[gmbs] @m.x15.msky130_fd_pr__nfet_g5v0d10v5[igidl] @m.x15.msky130_fd_pr__nfet_g5v0d10v5[igisl] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[igidl] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[igisl] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[igidl] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[igisl] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[igidl] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[igisl] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[igidl] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[igisl] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[igidl] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[igisl]
