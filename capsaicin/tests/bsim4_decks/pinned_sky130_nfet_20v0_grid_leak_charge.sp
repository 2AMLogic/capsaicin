* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_grid_leak.sp.
* reltol: 1e-3
* observe: @m.x11.m1[qg] @m.x11.m1[qd] @m.x11.m1[qs] @m.x11.m1[qb] @m.x11.m1[cgg] @m.x11.m1[cgd] @m.x11.m1[cdg] @m.x11.m1[cdd] @m.x11.m1[cbg] @m.x11.m1[cbd] @m.x24.m1[qg] @m.x24.m1[qd] @m.x24.m1[qs] @m.x24.m1[qb] @m.x24.m1[cgg] @m.x24.m1[cgd] @m.x24.m1[cdg] @m.x24.m1[cdd] @m.x24.m1[cbg] @m.x24.m1[cbd] @m.x37.m1[qg] @m.x37.m1[qd] @m.x37.m1[qs] @m.x37.m1[qb] @m.x37.m1[cgg] @m.x37.m1[cgd] @m.x37.m1[cdg] @m.x37.m1[cdd] @m.x37.m1[cbg] @m.x37.m1[cbd] @m.x50.m1[qg] @m.x50.m1[qd] @m.x50.m1[qs] @m.x50.m1[qb] @m.x50.m1[cgg] @m.x50.m1[cgd] @m.x50.m1[cdg] @m.x50.m1[cdd] @m.x50.m1[cbg] @m.x50.m1[cbd] @m.x63.m1[qg] @m.x63.m1[qd] @m.x63.m1[qs] @m.x63.m1[qb] @m.x63.m1[cgg] @m.x63.m1[cgd] @m.x63.m1[cdg] @m.x63.m1[cdd] @m.x63.m1[cbg] @m.x63.m1[cbd] @m.x76.m1[qg] @m.x76.m1[qd] @m.x76.m1[qs] @m.x76.m1[qb] @m.x76.m1[cgg] @m.x76.m1[cgd] @m.x76.m1[cdg] @m.x76.m1[cdd] @m.x76.m1[cbg] @m.x76.m1[cbd] @m.x89.m1[qg] @m.x89.m1[qd] @m.x89.m1[qs] @m.x89.m1[qb] @m.x89.m1[cgg] @m.x89.m1[cgd] @m.x89.m1[cdg] @m.x89.m1[cdd] @m.x89.m1[cbg] @m.x89.m1[cbd] @m.x102.m1[qg] @m.x102.m1[qd] @m.x102.m1[qs] @m.x102.m1[qb] @m.x102.m1[cgg] @m.x102.m1[cgd] @m.x102.m1[cdg] @m.x102.m1[cdd] @m.x102.m1[cbg] @m.x102.m1[cbd] @m.x115.m1[qg] @m.x115.m1[qd] @m.x115.m1[qs] @m.x115.m1[qb] @m.x115.m1[cgg] @m.x115.m1[cgd] @m.x115.m1[cdg] @m.x115.m1[cdd] @m.x115.m1[cbg] @m.x115.m1[cbd] @m.x128.m1[qg] @m.x128.m1[qd] @m.x128.m1[qs] @m.x128.m1[qb] @m.x128.m1[cgg] @m.x128.m1[cgd] @m.x128.m1[cdg] @m.x128.m1[cdd] @m.x128.m1[cbg] @m.x128.m1[cbd] @m.x141.m1[qg] @m.x141.m1[qd] @m.x141.m1[qs] @m.x141.m1[qb] @m.x141.m1[cgg] @m.x141.m1[cgd] @m.x141.m1[cdg] @m.x141.m1[cdd] @m.x141.m1[cbg] @m.x141.m1[cbd] @m.x154.m1[qg] @m.x154.m1[qd] @m.x154.m1[qs] @m.x154.m1[qb] @m.x154.m1[cgg] @m.x154.m1[cgd] @m.x154.m1[cdg] @m.x154.m1[cdd] @m.x154.m1[cbg] @m.x154.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__leak_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0 dndrain2
.temp 27
x11 d11 g11 0 b11 sky130_fd_pr__nfet_20v0
vd11 d11 0 5
vg11 g11 0 16.666666667
vb11 b11 0 0
x24 d24 g24 0 b24 sky130_fd_pr__nfet_20v0
vd24 d24 0 10
vg24 g24 0 16.666666667
vb24 b24 0 0
x37 d37 g37 0 b37 sky130_fd_pr__nfet_20v0
vd37 d37 0 15
vg37 g37 0 16.666666667
vb37 b37 0 0
x50 d50 g50 0 b50 sky130_fd_pr__nfet_20v0
vd50 d50 0 20
vg50 g50 0 16.666666667
vb50 b50 0 0
x63 d63 g63 0 b63 sky130_fd_pr__nfet_20v0
vd63 d63 0 5
vg63 g63 0 16.666666667
vb63 b63 0 -10
x76 d76 g76 0 b76 sky130_fd_pr__nfet_20v0
vd76 d76 0 10
vg76 g76 0 16.666666667
vb76 b76 0 -10
x89 d89 g89 0 b89 sky130_fd_pr__nfet_20v0
vd89 d89 0 15
vg89 g89 0 16.666666667
vb89 b89 0 -10
x102 d102 g102 0 b102 sky130_fd_pr__nfet_20v0
vd102 d102 0 20
vg102 g102 0 16.666666667
vb102 b102 0 -10
x115 d115 g115 0 b115 sky130_fd_pr__nfet_20v0
vd115 d115 0 5
vg115 g115 0 16.666666667
vb115 b115 0 -20
x128 d128 g128 0 b128 sky130_fd_pr__nfet_20v0
vd128 d128 0 10
vg128 g128 0 16.666666667
vb128 b128 0 -20
x141 d141 g141 0 b141 sky130_fd_pr__nfet_20v0
vd141 d141 0 15
vg141 g141 0 16.666666667
vb141 b141 0 -20
x154 d154 g154 0 b154 sky130_fd_pr__nfet_20v0
vd154 d154 0 20
vg154 g154 0 16.666666667
vb154 b154 0 -20
