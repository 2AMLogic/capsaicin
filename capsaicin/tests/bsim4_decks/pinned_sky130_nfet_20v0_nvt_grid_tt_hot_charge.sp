* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_nvt_grid_tt_hot.sp.
* reltol: 1e-3
* observe: @m.x7.m1[qg] @m.x7.m1[qd] @m.x7.m1[qs] @m.x7.m1[qb] @m.x7.m1[cgg] @m.x7.m1[cgd] @m.x7.m1[cdg] @m.x7.m1[cdd] @m.x7.m1[cbg] @m.x7.m1[cbd] @m.x20.m1[qg] @m.x20.m1[qd] @m.x20.m1[qs] @m.x20.m1[qb] @m.x20.m1[cgg] @m.x20.m1[cgd] @m.x20.m1[cdg] @m.x20.m1[cdd] @m.x20.m1[cbg] @m.x20.m1[cbd] @m.x33.m1[qg] @m.x33.m1[qd] @m.x33.m1[qs] @m.x33.m1[qb] @m.x33.m1[cgg] @m.x33.m1[cgd] @m.x33.m1[cdg] @m.x33.m1[cdd] @m.x33.m1[cbg] @m.x33.m1[cbd] @m.x46.m1[qg] @m.x46.m1[qd] @m.x46.m1[qs] @m.x46.m1[qb] @m.x46.m1[cgg] @m.x46.m1[cgd] @m.x46.m1[cdg] @m.x46.m1[cdd] @m.x46.m1[cbg] @m.x46.m1[cbd] @m.x59.m1[qg] @m.x59.m1[qd] @m.x59.m1[qs] @m.x59.m1[qb] @m.x59.m1[cgg] @m.x59.m1[cgd] @m.x59.m1[cdg] @m.x59.m1[cdd] @m.x59.m1[cbg] @m.x59.m1[cbd] @m.x72.m1[qg] @m.x72.m1[qd] @m.x72.m1[qs] @m.x72.m1[qb] @m.x72.m1[cgg] @m.x72.m1[cgd] @m.x72.m1[cdg] @m.x72.m1[cdd] @m.x72.m1[cbg] @m.x72.m1[cbd] @m.x85.m1[qg] @m.x85.m1[qd] @m.x85.m1[qs] @m.x85.m1[qb] @m.x85.m1[cgg] @m.x85.m1[cgd] @m.x85.m1[cdg] @m.x85.m1[cdd] @m.x85.m1[cbg] @m.x85.m1[cbd] @m.x98.m1[qg] @m.x98.m1[qd] @m.x98.m1[qs] @m.x98.m1[qb] @m.x98.m1[cgg] @m.x98.m1[cgd] @m.x98.m1[cdg] @m.x98.m1[cdd] @m.x98.m1[cbg] @m.x98.m1[cbd] @m.x111.m1[qg] @m.x111.m1[qd] @m.x111.m1[qs] @m.x111.m1[qb] @m.x111.m1[cgg] @m.x111.m1[cgd] @m.x111.m1[cdg] @m.x111.m1[cdd] @m.x111.m1[cbg] @m.x111.m1[cbd] @m.x124.m1[qg] @m.x124.m1[qd] @m.x124.m1[qs] @m.x124.m1[qb] @m.x124.m1[cgg] @m.x124.m1[cgd] @m.x124.m1[cdg] @m.x124.m1[cdd] @m.x124.m1[cbg] @m.x124.m1[cbd] @m.x137.m1[qg] @m.x137.m1[qd] @m.x137.m1[qs] @m.x137.m1[qb] @m.x137.m1[cgg] @m.x137.m1[cgd] @m.x137.m1[cdg] @m.x137.m1[cdd] @m.x137.m1[cbg] @m.x137.m1[cbd] @m.x151.m1[qg] @m.x151.m1[qd] @m.x151.m1[qs] @m.x151.m1[qb] @m.x151.m1[cgg] @m.x151.m1[cgd] @m.x151.m1[cdg] @m.x151.m1[cdd] @m.x151.m1[cbg] @m.x151.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.temp 125
x7 d7 g7 0 b7 sky130_fd_pr__nfet_20v0_nvt
vd7 d7 0 5
vg7 g7 0 10
vb7 b7 0 0
x20 d20 g20 0 b20 sky130_fd_pr__nfet_20v0_nvt
vd20 d20 0 10
vg20 g20 0 10
vb20 b20 0 0
x33 d33 g33 0 b33 sky130_fd_pr__nfet_20v0_nvt
vd33 d33 0 15
vg33 g33 0 10
vb33 b33 0 0
x46 d46 g46 0 b46 sky130_fd_pr__nfet_20v0_nvt
vd46 d46 0 20
vg46 g46 0 10
vb46 b46 0 0
x59 d59 g59 0 b59 sky130_fd_pr__nfet_20v0_nvt
vd59 d59 0 5
vg59 g59 0 10
vb59 b59 0 -10
x72 d72 g72 0 b72 sky130_fd_pr__nfet_20v0_nvt
vd72 d72 0 10
vg72 g72 0 10
vb72 b72 0 -10
x85 d85 g85 0 b85 sky130_fd_pr__nfet_20v0_nvt
vd85 d85 0 15
vg85 g85 0 10
vb85 b85 0 -10
x98 d98 g98 0 b98 sky130_fd_pr__nfet_20v0_nvt
vd98 d98 0 20
vg98 g98 0 10
vb98 b98 0 -10
x111 d111 g111 0 b111 sky130_fd_pr__nfet_20v0_nvt
vd111 d111 0 5
vg111 g111 0 10
vb111 b111 0 -20
x124 d124 g124 0 b124 sky130_fd_pr__nfet_20v0_nvt
vd124 d124 0 10
vg124 g124 0 10
vb124 b124 0 -20
x137 d137 g137 0 b137 sky130_fd_pr__nfet_20v0_nvt
vd137 d137 0 15
vg137 g137 0 10
vb137 b137 0 -20
x151 d151 g151 0 b151 sky130_fd_pr__nfet_20v0_nvt
vd151 d151 0 20
vg151 g151 0 11.666666667
vb151 b151 0 -20
