* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_body_sf.sp.
* reltol: 1e-3
* observe: @m.x7.m1[qg] @m.x7.m1[qd] @m.x7.m1[qs] @m.x7.m1[qb] @m.x7.m1[cgg] @m.x7.m1[cgd] @m.x7.m1[cdg] @m.x7.m1[cdd] @m.x7.m1[cbg] @m.x7.m1[cbd] @m.x20.m1[qg] @m.x20.m1[qd] @m.x20.m1[qs] @m.x20.m1[qb] @m.x20.m1[cgg] @m.x20.m1[cgd] @m.x20.m1[cdg] @m.x20.m1[cdd] @m.x20.m1[cbg] @m.x20.m1[cbd] @m.x33.m1[qg] @m.x33.m1[qd] @m.x33.m1[qs] @m.x33.m1[qb] @m.x33.m1[cgg] @m.x33.m1[cgd] @m.x33.m1[cdg] @m.x33.m1[cdd] @m.x33.m1[cbg] @m.x33.m1[cbd] @m.x46.m1[qg] @m.x46.m1[qd] @m.x46.m1[qs] @m.x46.m1[qb] @m.x46.m1[cgg] @m.x46.m1[cgd] @m.x46.m1[cdg] @m.x46.m1[cdd] @m.x46.m1[cbg] @m.x46.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" sf
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__sf_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
* drain node: m.x46.m1 -1.10039173703062e+01
x7 d7 g7 0 b7 sky130_fd_pr__pfet_20v0
vd7 d7 0 -5
vg7 g7 0 -10
vb7 b7 0 20
x20 d20 g20 0 b20 sky130_fd_pr__pfet_20v0
vd20 d20 0 -10
vg20 g20 0 -10
vb20 b20 0 20
x33 d33 g33 0 b33 sky130_fd_pr__pfet_20v0
vd33 d33 0 -15
vg33 g33 0 -10
vb33 b33 0 20
x46 d46 g46 0 b46 sky130_fd_pr__pfet_20v0
vd46 d46 0 -20
vg46 g46 0 -10
vb46 b46 0 20
