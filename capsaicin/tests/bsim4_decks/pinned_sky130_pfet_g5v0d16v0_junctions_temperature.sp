* Junction-active biases of the pinned sky130 pfet_g5v0d16v0 card at 125 C: reverse and forward
* body bias, the drain junction reverse biased by the drain, and both junctions forward.
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd1 d1 0 -5
vg1 g1 0 -5
vb1 b1 0 2.5
x2 d2 g2 0 b2 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd2 d2 0 -0.1
vg2 g2 0 0
vb2 b2 0 5
x3 d3 g3 0 b3 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd3 d3 0 -5
vg3 g3 0 0
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd4 d4 0 -5
vg4 g4 0 -2.5
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd5 d5 0 -0.5
vg5 g5 0 -2.5
vb5 b5 0 -0.35
x6 d6 g6 0 b6 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd6 d6 0 -0.1
vg6 g6 0 0
vb6 b6 0 -0.5
x7 d7 g7 0 b7 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd7 d7 0 -2.5
vg7 g7 0 -5
vb7 b7 0 -0.35
x8 d8 g8 0 b8 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd8 d8 0 -0.1
vg8 g8 0 -2.5
vb8 b8 0 -0.45
x9 d9 g9 0 b9 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd9 d9 0 0.3
vg9 g9 0 -2.5
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd10 d10 0 -5
vg10 g10 0 0
vb10 b10 0 1
* observe: @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[gbd] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[ibs] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[ibd] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[gbs] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[gbd]
.op
.end
