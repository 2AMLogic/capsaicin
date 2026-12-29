* Gate tunneling of a pinned sky130 card: igcmod = igbmod = 0.
* reltol: 1e-3
* observe: @m.x1.msky130_fd_pr__nfet_01v8[igs] @m.x1.msky130_fd_pr__nfet_01v8[igd] @m.x1.msky130_fd_pr__nfet_01v8[igb] @m.x1.msky130_fd_pr__nfet_01v8[igcs] @m.x1.msky130_fd_pr__nfet_01v8[igcd] @m.x2.msky130_fd_pr__nfet_01v8[igs] @m.x2.msky130_fd_pr__nfet_01v8[igd] @m.x2.msky130_fd_pr__nfet_01v8[igb] @m.x2.msky130_fd_pr__nfet_01v8[igcs] @m.x2.msky130_fd_pr__nfet_01v8[igcd] @m.x3.msky130_fd_pr__nfet_01v8[igs] @m.x3.msky130_fd_pr__nfet_01v8[igd] @m.x3.msky130_fd_pr__nfet_01v8[igb] @m.x3.msky130_fd_pr__nfet_01v8[igcs] @m.x3.msky130_fd_pr__nfet_01v8[igcd] @m.x4.msky130_fd_pr__nfet_01v8[igs] @m.x4.msky130_fd_pr__nfet_01v8[igd] @m.x4.msky130_fd_pr__nfet_01v8[igb] @m.x4.msky130_fd_pr__nfet_01v8[igcs] @m.x4.msky130_fd_pr__nfet_01v8[igcd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
x1 d1 g1 0 b1 sky130_fd_pr__nfet_01v8 w=1 l=0.15
vd1 d1 0 1.8
vg1 g1 0 1.8
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__nfet_01v8 w=1 l=0.15
vd2 d2 0 0
vg2 g2 0 -1.8
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__nfet_01v8 w=1 l=0.15
vd3 d3 0 0.05
vg3 g3 0 1.2
vb3 b3 0 -0.9
x4 d4 g4 0 b4 sky130_fd_pr__nfet_01v8 w=1 l=0.15
vd4 d4 0 -1.0
vg4 g4 0 1.8
vb4 b4 0 0
.op
.end
