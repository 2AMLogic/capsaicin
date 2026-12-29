* Forward diode breakdown contribution behind terminal resistance.
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* Each adjacent pair uses xjbv=100 and xjbv=1 at the same unloaded bias.
* x5-x8: the drain inherits the source breakdown parameters, on diode selectors 0 and 2.
.include "junction_forward_breakdown.lib"
x1 d1 g1 0 b1 source_diode factor=100
vd1 d1 0 0.0001
vg1 g1 0 0.15
vb1 b1 0 0.02
x2 d2 g2 0 b2 source_diode factor=1
vd2 d2 0 0.0001
vg2 g2 0 0.15
vb2 b2 0 0.02
x3 d3 g3 0 b3 drain_diode factor=100
vd3 d3 0 -0.0001
vg3 g3 0 0.1499
vb3 b3 0 0.0199
x4 d4 g4 0 b4 drain_diode factor=1
vd4 d4 0 -0.0001
vg4 g4 0 0.1499
vb4 b4 0 0.0199
x5 d5 g5 0 b5 inherited_diode factor=100 mode=0
vd5 d5 0 -0.0001
vg5 g5 0 0.1499
vb5 b5 0 0.0199
x6 d6 g6 0 b6 inherited_diode factor=1 mode=0
vd6 d6 0 -0.0001
vg6 g6 0 0.1499
vb6 b6 0 0.0199
x7 d7 g7 0 b7 inherited_diode factor=100 mode=2
vd7 d7 0 -0.0001
vg7 g7 0 0.1499
vb7 b7 0 0.0199
x8 d8 g8 0 b8 inherited_diode factor=1 mode=2
vd8 d8 0 -0.0001
vg8 g8 0 0.1499
vb8 b8 0 0.0199
.temp 27
* reltol: 2e-4
* observe: @m.x1.m1[id] @m.x1.m1[gm] @m.x1.m1[gds] @m.x1.m1[gmbs] @m.x1.m1[ibs] @m.x1.m1[ibd] @m.x1.m1[gbs] @m.x1.m1[gbd] @m.x2.m1[id] @m.x2.m1[gm] @m.x2.m1[gds] @m.x2.m1[gmbs] @m.x2.m1[ibs] @m.x2.m1[ibd] @m.x2.m1[gbs] @m.x2.m1[gbd] @m.x3.m1[id] @m.x3.m1[gm] @m.x3.m1[gds] @m.x3.m1[gmbs] @m.x3.m1[ibs] @m.x3.m1[ibd] @m.x3.m1[gbs] @m.x3.m1[gbd] @m.x4.m1[id] @m.x4.m1[gm] @m.x4.m1[gds] @m.x4.m1[gmbs] @m.x4.m1[ibs] @m.x4.m1[ibd] @m.x4.m1[gbs] @m.x4.m1[gbd] @m.x5.m1[id] @m.x5.m1[gm] @m.x5.m1[gds] @m.x5.m1[gmbs] @m.x5.m1[ibs] @m.x5.m1[ibd] @m.x5.m1[gbs] @m.x5.m1[gbd] @m.x6.m1[id] @m.x6.m1[gm] @m.x6.m1[gds] @m.x6.m1[gmbs] @m.x6.m1[ibs] @m.x6.m1[ibd] @m.x6.m1[gbs] @m.x6.m1[gbd] @m.x7.m1[id] @m.x7.m1[gm] @m.x7.m1[gds] @m.x7.m1[gmbs] @m.x7.m1[ibs] @m.x7.m1[ibd] @m.x7.m1[gbs] @m.x7.m1[gbd] @m.x8.m1[id] @m.x8.m1[gm] @m.x8.m1[gds] @m.x8.m1[gmbs] @m.x8.m1[ibs] @m.x8.m1[ibd] @m.x8.m1[gbs] @m.x8.m1[gbd]
.op
.end
