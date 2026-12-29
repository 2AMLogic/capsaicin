* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_fs.sp.
* reltol: 1e-3
* observe: @m.x10.m1[qg] @m.x10.m1[qd] @m.x10.m1[qs] @m.x10.m1[qb] @m.x10.m1[cgg] @m.x10.m1[cgd] @m.x10.m1[cdg] @m.x10.m1[cdd] @m.x10.m1[cbg] @m.x10.m1[cbd] @m.x23.m1[qg] @m.x23.m1[qd] @m.x23.m1[qs] @m.x23.m1[qb] @m.x23.m1[cgg] @m.x23.m1[cgd] @m.x23.m1[cdg] @m.x23.m1[cdd] @m.x23.m1[cbg] @m.x23.m1[cbd] @m.x36.m1[qg] @m.x36.m1[qd] @m.x36.m1[qs] @m.x36.m1[qb] @m.x36.m1[cgg] @m.x36.m1[cgd] @m.x36.m1[cdg] @m.x36.m1[cdd] @m.x36.m1[cbg] @m.x36.m1[cbd] @m.x49.m1[qg] @m.x49.m1[qd] @m.x49.m1[qs] @m.x49.m1[qb] @m.x49.m1[cgg] @m.x49.m1[cgd] @m.x49.m1[cdg] @m.x49.m1[cdd] @m.x49.m1[cbg] @m.x49.m1[cbd] @m.x62.m1[qg] @m.x62.m1[qd] @m.x62.m1[qs] @m.x62.m1[qb] @m.x62.m1[cgg] @m.x62.m1[cgd] @m.x62.m1[cdg] @m.x62.m1[cdd] @m.x62.m1[cbg] @m.x62.m1[cbd] @m.x75.m1[qg] @m.x75.m1[qd] @m.x75.m1[qs] @m.x75.m1[qb] @m.x75.m1[cgg] @m.x75.m1[cgd] @m.x75.m1[cdg] @m.x75.m1[cdd] @m.x75.m1[cbg] @m.x75.m1[cbd] @m.x88.m1[qg] @m.x88.m1[qd] @m.x88.m1[qs] @m.x88.m1[qb] @m.x88.m1[cgg] @m.x88.m1[cgd] @m.x88.m1[cdg] @m.x88.m1[cdd] @m.x88.m1[cbg] @m.x88.m1[cbd] @m.x101.m1[qg] @m.x101.m1[qd] @m.x101.m1[qs] @m.x101.m1[qb] @m.x101.m1[cgg] @m.x101.m1[cgd] @m.x101.m1[cdg] @m.x101.m1[cdd] @m.x101.m1[cbg] @m.x101.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" fs
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__fs_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
x10 d10 g10 0 b10 sky130_fd_pr__pfet_20v0
vd10 d10 0 -5
vg10 g10 0 -15
vb10 b10 0 0
x23 d23 g23 0 b23 sky130_fd_pr__pfet_20v0
vd23 d23 0 -10
vg23 g23 0 -15
vb23 b23 0 0
x36 d36 g36 0 b36 sky130_fd_pr__pfet_20v0
vd36 d36 0 -15
vg36 g36 0 -15
vb36 b36 0 0
x49 d49 g49 0 b49 sky130_fd_pr__pfet_20v0
vd49 d49 0 -20
vg49 g49 0 -15
vb49 b49 0 0
x62 d62 g62 0 b62 sky130_fd_pr__pfet_20v0
vd62 d62 0 -5
vg62 g62 0 -15
vb62 b62 0 10
x75 d75 g75 0 b75 sky130_fd_pr__pfet_20v0
vd75 d75 0 -10
vg75 g75 0 -15
vb75 b75 0 10
x88 d88 g88 0 b88 sky130_fd_pr__pfet_20v0
vd88 d88 0 -15
vg88 g88 0 -15
vb88 b88 0 10
x101 d101 g101 0 b101 sky130_fd_pr__pfet_20v0
vd101 d101 0 -20
vg101 g101 0 -15
vb101 b101 0 10
