* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_grid_wafer.sp.
* reltol: 1e-3
* observe: @m.x2.m1[qg] @m.x2.m1[qd] @m.x2.m1[qs] @m.x2.m1[qb] @m.x2.m1[cgg] @m.x2.m1[cgd] @m.x2.m1[cdg] @m.x2.m1[cdd] @m.x2.m1[cbg] @m.x2.m1[cbd] @m.x15.m1[qg] @m.x15.m1[qd] @m.x15.m1[qs] @m.x15.m1[qb] @m.x15.m1[cgg] @m.x15.m1[cgd] @m.x15.m1[cdg] @m.x15.m1[cdd] @m.x15.m1[cbg] @m.x15.m1[cbd] @m.x28.m1[qg] @m.x28.m1[qd] @m.x28.m1[qs] @m.x28.m1[qb] @m.x28.m1[cgg] @m.x28.m1[cgd] @m.x28.m1[cdg] @m.x28.m1[cdd] @m.x28.m1[cbg] @m.x28.m1[cbd] @m.x41.m1[qg] @m.x41.m1[qd] @m.x41.m1[qs] @m.x41.m1[qb] @m.x41.m1[cgg] @m.x41.m1[cgd] @m.x41.m1[cdg] @m.x41.m1[cdd] @m.x41.m1[cbg] @m.x41.m1[cbd] @m.x54.m1[qg] @m.x54.m1[qd] @m.x54.m1[qs] @m.x54.m1[qb] @m.x54.m1[cgg] @m.x54.m1[cgd] @m.x54.m1[cdg] @m.x54.m1[cdd] @m.x54.m1[cbg] @m.x54.m1[cbd] @m.x67.m1[qg] @m.x67.m1[qd] @m.x67.m1[qs] @m.x67.m1[qb] @m.x67.m1[cgg] @m.x67.m1[cgd] @m.x67.m1[cdg] @m.x67.m1[cdd] @m.x67.m1[cbg] @m.x67.m1[cbd] @m.x80.m1[qg] @m.x80.m1[qd] @m.x80.m1[qs] @m.x80.m1[qb] @m.x80.m1[cgg] @m.x80.m1[cgd] @m.x80.m1[cdg] @m.x80.m1[cdd] @m.x80.m1[cbg] @m.x80.m1[cbd] @m.x93.m1[qg] @m.x93.m1[qd] @m.x93.m1[qs] @m.x93.m1[qb] @m.x93.m1[cgg] @m.x93.m1[cgd] @m.x93.m1[cdg] @m.x93.m1[cdd] @m.x93.m1[cbg] @m.x93.m1[cbd] @m.x106.m1[qg] @m.x106.m1[qd] @m.x106.m1[qs] @m.x106.m1[qb] @m.x106.m1[cgg] @m.x106.m1[cgd] @m.x106.m1[cdg] @m.x106.m1[cdd] @m.x106.m1[cbg] @m.x106.m1[cbd] @m.x119.m1[qg] @m.x119.m1[qd] @m.x119.m1[qs] @m.x119.m1[qb] @m.x119.m1[cgg] @m.x119.m1[cgd] @m.x119.m1[cdg] @m.x119.m1[cdd] @m.x119.m1[cbg] @m.x119.m1[cbd] @m.x132.m1[qg] @m.x132.m1[qd] @m.x132.m1[qs] @m.x132.m1[qb] @m.x132.m1[cgg] @m.x132.m1[cgd] @m.x132.m1[cdg] @m.x132.m1[cdd] @m.x132.m1[cbg] @m.x132.m1[cbd] @m.x145.m1[qg] @m.x145.m1[qd] @m.x145.m1[qs] @m.x145.m1[qb] @m.x145.m1[cgg] @m.x145.m1[cgd] @m.x145.m1[cdg] @m.x145.m1[cdd] @m.x145.m1[cbg] @m.x145.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__wafer_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0 dndrain2
.temp 27
* drain node: m.x145.m1 1.985680372533031e+01
x2 d2 g2 0 b2 sky130_fd_pr__nfet_20v0
vd2 d2 0 5
vg2 g2 0 1.666666667
vb2 b2 0 0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_20v0
vd15 d15 0 10
vg15 g15 0 1.666666667
vb15 b15 0 0
x28 d28 g28 0 b28 sky130_fd_pr__nfet_20v0
vd28 d28 0 15
vg28 g28 0 1.666666667
vb28 b28 0 0
x41 d41 g41 0 b41 sky130_fd_pr__nfet_20v0
vd41 d41 0 20
vg41 g41 0 1.666666667
vb41 b41 0 0
x54 d54 g54 0 b54 sky130_fd_pr__nfet_20v0
vd54 d54 0 5
vg54 g54 0 1.666666667
vb54 b54 0 -10
x67 d67 g67 0 b67 sky130_fd_pr__nfet_20v0
vd67 d67 0 10
vg67 g67 0 1.666666667
vb67 b67 0 -10
x80 d80 g80 0 b80 sky130_fd_pr__nfet_20v0
vd80 d80 0 15
vg80 g80 0 1.666666667
vb80 b80 0 -10
x93 d93 g93 0 b93 sky130_fd_pr__nfet_20v0
vd93 d93 0 20
vg93 g93 0 1.666666667
vb93 b93 0 -10
x106 d106 g106 0 b106 sky130_fd_pr__nfet_20v0
vd106 d106 0 5
vg106 g106 0 1.666666667
vb106 b106 0 -20
x119 d119 g119 0 b119 sky130_fd_pr__nfet_20v0
vd119 d119 0 10
vg119 g119 0 1.666666667
vb119 b119 0 -20
x132 d132 g132 0 b132 sky130_fd_pr__nfet_20v0
vd132 d132 0 15
vg132 g132 0 1.666666667
vb132 b132 0 -20
x145 d145 g145 0 b145 sky130_fd_pr__nfet_20v0
vd145 d145 0 20
vg145 g145 0 1.666666667
vb145 b145 0 -20
