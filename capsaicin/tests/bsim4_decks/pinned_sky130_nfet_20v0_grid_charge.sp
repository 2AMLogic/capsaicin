* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_grid.sp.
* reltol: 1e-3
* observe: @m.x9.m1[qg] @m.x9.m1[qd] @m.x9.m1[qs] @m.x9.m1[qb] @m.x9.m1[cgg] @m.x9.m1[cgd] @m.x9.m1[cdg] @m.x9.m1[cdd] @m.x9.m1[cbg] @m.x9.m1[cbd] @m.x22.m1[qg] @m.x22.m1[qd] @m.x22.m1[qs] @m.x22.m1[qb] @m.x22.m1[cgg] @m.x22.m1[cgd] @m.x22.m1[cdg] @m.x22.m1[cdd] @m.x22.m1[cbg] @m.x22.m1[cbd] @m.x35.m1[qg] @m.x35.m1[qd] @m.x35.m1[qs] @m.x35.m1[qb] @m.x35.m1[cgg] @m.x35.m1[cgd] @m.x35.m1[cdg] @m.x35.m1[cdd] @m.x35.m1[cbg] @m.x35.m1[cbd] @m.x48.m1[qg] @m.x48.m1[qd] @m.x48.m1[qs] @m.x48.m1[qb] @m.x48.m1[cgg] @m.x48.m1[cgd] @m.x48.m1[cdg] @m.x48.m1[cdd] @m.x48.m1[cbg] @m.x48.m1[cbd] @m.x61.m1[qg] @m.x61.m1[qd] @m.x61.m1[qs] @m.x61.m1[qb] @m.x61.m1[cgg] @m.x61.m1[cgd] @m.x61.m1[cdg] @m.x61.m1[cdd] @m.x61.m1[cbg] @m.x61.m1[cbd] @m.x74.m1[qg] @m.x74.m1[qd] @m.x74.m1[qs] @m.x74.m1[qb] @m.x74.m1[cgg] @m.x74.m1[cgd] @m.x74.m1[cdg] @m.x74.m1[cdd] @m.x74.m1[cbg] @m.x74.m1[cbd] @m.x87.m1[qg] @m.x87.m1[qd] @m.x87.m1[qs] @m.x87.m1[qb] @m.x87.m1[cgg] @m.x87.m1[cgd] @m.x87.m1[cdg] @m.x87.m1[cdd] @m.x87.m1[cbg] @m.x87.m1[cbd] @m.x100.m1[qg] @m.x100.m1[qd] @m.x100.m1[qs] @m.x100.m1[qb] @m.x100.m1[cgg] @m.x100.m1[cgd] @m.x100.m1[cdg] @m.x100.m1[cdd] @m.x100.m1[cbg] @m.x100.m1[cbd] @m.x113.m1[qg] @m.x113.m1[qd] @m.x113.m1[qs] @m.x113.m1[qb] @m.x113.m1[cgg] @m.x113.m1[cgd] @m.x113.m1[cdg] @m.x113.m1[cdd] @m.x113.m1[cbg] @m.x113.m1[cbd] @m.x126.m1[qg] @m.x126.m1[qd] @m.x126.m1[qs] @m.x126.m1[qb] @m.x126.m1[cgg] @m.x126.m1[cgd] @m.x126.m1[cdg] @m.x126.m1[cdd] @m.x126.m1[cbg] @m.x126.m1[cbd] @m.x139.m1[qg] @m.x139.m1[qd] @m.x139.m1[qs] @m.x139.m1[qb] @m.x139.m1[cgg] @m.x139.m1[cgd] @m.x139.m1[cdg] @m.x139.m1[cdd] @m.x139.m1[cbg] @m.x139.m1[cbd] @m.x152.m1[qg] @m.x152.m1[qd] @m.x152.m1[qs] @m.x152.m1[qb] @m.x152.m1[cgg] @m.x152.m1[cgd] @m.x152.m1[cdg] @m.x152.m1[cdd] @m.x152.m1[cbg] @m.x152.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0 dndrain2
.temp 27
x9 d9 g9 0 b9 sky130_fd_pr__nfet_20v0
vd9 d9 0 5
vg9 g9 0 13.333333333
vb9 b9 0 0
x22 d22 g22 0 b22 sky130_fd_pr__nfet_20v0
vd22 d22 0 10
vg22 g22 0 13.333333333
vb22 b22 0 0
x35 d35 g35 0 b35 sky130_fd_pr__nfet_20v0
vd35 d35 0 15
vg35 g35 0 13.333333333
vb35 b35 0 0
x48 d48 g48 0 b48 sky130_fd_pr__nfet_20v0
vd48 d48 0 20
vg48 g48 0 13.333333333
vb48 b48 0 0
x61 d61 g61 0 b61 sky130_fd_pr__nfet_20v0
vd61 d61 0 5
vg61 g61 0 13.333333333
vb61 b61 0 -10
x74 d74 g74 0 b74 sky130_fd_pr__nfet_20v0
vd74 d74 0 10
vg74 g74 0 13.333333333
vb74 b74 0 -10
x87 d87 g87 0 b87 sky130_fd_pr__nfet_20v0
vd87 d87 0 15
vg87 g87 0 13.333333333
vb87 b87 0 -10
x100 d100 g100 0 b100 sky130_fd_pr__nfet_20v0
vd100 d100 0 20
vg100 g100 0 13.333333333
vb100 b100 0 -10
x113 d113 g113 0 b113 sky130_fd_pr__nfet_20v0
vd113 d113 0 5
vg113 g113 0 13.333333333
vb113 b113 0 -20
x126 d126 g126 0 b126 sky130_fd_pr__nfet_20v0
vd126 d126 0 10
vg126 g126 0 13.333333333
vb126 b126 0 -20
x139 d139 g139 0 b139 sky130_fd_pr__nfet_20v0
vd139 d139 0 15
vg139 g139 0 13.333333333
vb139 b139 0 -20
x152 d152 g152 0 b152 sky130_fd_pr__nfet_20v0
vd152 d152 0 20
vg152 g152 0 13.333333333
vb152 b152 0 -20
