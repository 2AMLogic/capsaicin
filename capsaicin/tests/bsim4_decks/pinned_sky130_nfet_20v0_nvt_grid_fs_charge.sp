* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_nvt_grid_fs.sp.
* reltol: 1e-3
* observe: @m.x4.m1[qg] @m.x4.m1[qd] @m.x4.m1[qs] @m.x4.m1[qb] @m.x4.m1[cgg] @m.x4.m1[cgd] @m.x4.m1[cdg] @m.x4.m1[cdd] @m.x4.m1[cbg] @m.x4.m1[cbd] @m.x17.m1[qg] @m.x17.m1[qd] @m.x17.m1[qs] @m.x17.m1[qb] @m.x17.m1[cgg] @m.x17.m1[cgd] @m.x17.m1[cdg] @m.x17.m1[cdd] @m.x17.m1[cbg] @m.x17.m1[cbd] @m.x30.m1[qg] @m.x30.m1[qd] @m.x30.m1[qs] @m.x30.m1[qb] @m.x30.m1[cgg] @m.x30.m1[cgd] @m.x30.m1[cdg] @m.x30.m1[cdd] @m.x30.m1[cbg] @m.x30.m1[cbd] @m.x43.m1[qg] @m.x43.m1[qd] @m.x43.m1[qs] @m.x43.m1[qb] @m.x43.m1[cgg] @m.x43.m1[cgd] @m.x43.m1[cdg] @m.x43.m1[cdd] @m.x43.m1[cbg] @m.x43.m1[cbd] @m.x56.m1[qg] @m.x56.m1[qd] @m.x56.m1[qs] @m.x56.m1[qb] @m.x56.m1[cgg] @m.x56.m1[cgd] @m.x56.m1[cdg] @m.x56.m1[cdd] @m.x56.m1[cbg] @m.x56.m1[cbd] @m.x69.m1[qg] @m.x69.m1[qd] @m.x69.m1[qs] @m.x69.m1[qb] @m.x69.m1[cgg] @m.x69.m1[cgd] @m.x69.m1[cdg] @m.x69.m1[cdd] @m.x69.m1[cbg] @m.x69.m1[cbd] @m.x82.m1[qg] @m.x82.m1[qd] @m.x82.m1[qs] @m.x82.m1[qb] @m.x82.m1[cgg] @m.x82.m1[cgd] @m.x82.m1[cdg] @m.x82.m1[cdd] @m.x82.m1[cbg] @m.x82.m1[cbd] @m.x95.m1[qg] @m.x95.m1[qd] @m.x95.m1[qs] @m.x95.m1[qb] @m.x95.m1[cgg] @m.x95.m1[cgd] @m.x95.m1[cdg] @m.x95.m1[cdd] @m.x95.m1[cbg] @m.x95.m1[cbd] @m.x108.m1[qg] @m.x108.m1[qd] @m.x108.m1[qs] @m.x108.m1[qb] @m.x108.m1[cgg] @m.x108.m1[cgd] @m.x108.m1[cdg] @m.x108.m1[cdd] @m.x108.m1[cbg] @m.x108.m1[cbd] @m.x121.m1[qg] @m.x121.m1[qd] @m.x121.m1[qs] @m.x121.m1[qb] @m.x121.m1[cgg] @m.x121.m1[cgd] @m.x121.m1[cdg] @m.x121.m1[cdd] @m.x121.m1[cbg] @m.x121.m1[cbd] @m.x134.m1[qg] @m.x134.m1[qd] @m.x134.m1[qs] @m.x134.m1[qb] @m.x134.m1[cgg] @m.x134.m1[cgd] @m.x134.m1[cdg] @m.x134.m1[cdd] @m.x134.m1[cbg] @m.x134.m1[cbd] @m.x148.m1[qg] @m.x148.m1[qd] @m.x148.m1[qs] @m.x148.m1[qb] @m.x148.m1[cgg] @m.x148.m1[cgd] @m.x148.m1[cdg] @m.x148.m1[cdd] @m.x148.m1[cbg] @m.x148.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" fs
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__fs_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__fs_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.temp 27
x4 d4 g4 0 b4 sky130_fd_pr__nfet_20v0_nvt
vd4 d4 0 5
vg4 g4 0 5
vb4 b4 0 0
x17 d17 g17 0 b17 sky130_fd_pr__nfet_20v0_nvt
vd17 d17 0 10
vg17 g17 0 5
vb17 b17 0 0
x30 d30 g30 0 b30 sky130_fd_pr__nfet_20v0_nvt
vd30 d30 0 15
vg30 g30 0 5
vb30 b30 0 0
x43 d43 g43 0 b43 sky130_fd_pr__nfet_20v0_nvt
vd43 d43 0 20
vg43 g43 0 5
vb43 b43 0 0
x56 d56 g56 0 b56 sky130_fd_pr__nfet_20v0_nvt
vd56 d56 0 5
vg56 g56 0 5
vb56 b56 0 -10
x69 d69 g69 0 b69 sky130_fd_pr__nfet_20v0_nvt
vd69 d69 0 10
vg69 g69 0 5
vb69 b69 0 -10
x82 d82 g82 0 b82 sky130_fd_pr__nfet_20v0_nvt
vd82 d82 0 15
vg82 g82 0 5
vb82 b82 0 -10
x95 d95 g95 0 b95 sky130_fd_pr__nfet_20v0_nvt
vd95 d95 0 20
vg95 g95 0 5
vb95 b95 0 -10
x108 d108 g108 0 b108 sky130_fd_pr__nfet_20v0_nvt
vd108 d108 0 5
vg108 g108 0 5
vb108 b108 0 -20
x121 d121 g121 0 b121 sky130_fd_pr__nfet_20v0_nvt
vd121 d121 0 10
vg121 g121 0 5
vb121 b121 0 -20
x134 d134 g134 0 b134 sky130_fd_pr__nfet_20v0_nvt
vd134 d134 0 15
vg134 g134 0 5
vb134 b134 0 -20
x148 d148 g148 0 b148 sky130_fd_pr__nfet_20v0_nvt
vd148 d148 0 20
vg148 g148 0 6.666666667
vb148 b148 0 -20
