* Source and drain junction capacitances of the pinned sky130 pfet_g5v0d16v0 card.
* reltol: 1e-3
* observe: @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x1.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x2.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x3.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x4.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x5.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x6.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x7.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x8.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x9.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x10.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x11.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x11.msky130_fd_pr__pfet_g5v0d16v0__base[capbd] @m.x12.msky130_fd_pr__pfet_g5v0d16v0__base[capbs] @m.x12.msky130_fd_pr__pfet_g5v0d16v0__base[capbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd1 d1 0 -5
vg1 g1 0 0
vb1 b1 0 2.5
x2 d2 g2 0 b2 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd2 d2 0 -0.001
vg2 g2 0 0
vb2 b2 0 0.001
x3 d3 g3 0 b3 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd3 d3 0 0
vg3 g3 0 0
vb3 b3 0 -0.001
x4 d4 g4 0 b4 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66
vd4 d4 0 -0.1
vg4 g4 0 -5
vb4 b4 0 -0.4
x5 d5 g5 0 b5 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd5 d5 0 -5
vg5 g5 0 0
vb5 b5 0 2.5
x6 d6 g6 0 b6 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd6 d6 0 -0.001
vg6 g6 0 0
vb6 b6 0 0.001
x7 d7 g7 0 b7 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd7 d7 0 0
vg7 g7 0 0
vb7 b7 0 -0.001
x8 d8 g8 0 b8 sky130_fd_pr__pfet_g5v0d16v0__base w=20 l=0.66 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd8 d8 0 -0.1
vg8 g8 0 -5
vb8 b8 0 -0.4
x9 d9 g9 0 b9 sky130_fd_pr__pfet_g5v0d16v0__base w=40 l=0.66 nf=2 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd9 d9 0 -5
vg9 g9 0 0
vb9 b9 0 2.5
x10 d10 g10 0 b10 sky130_fd_pr__pfet_g5v0d16v0__base w=40 l=0.66 nf=2 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd10 d10 0 -0.001
vg10 g10 0 0
vb10 b10 0 0.001
x11 d11 g11 0 b11 sky130_fd_pr__pfet_g5v0d16v0__base w=40 l=0.66 nf=2 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd11 d11 0 0
vg11 g11 0 0
vb11 b11 0 -0.001
x12 d12 g12 0 b12 sky130_fd_pr__pfet_g5v0d16v0__base w=40 l=0.66 nf=2 ad=0.29 as=0.4 pd=2.58 ps=3.1
vd12 d12 0 -0.1
vg12 g12 0 -5
vb12 b12 0 -0.4
.op
.end
