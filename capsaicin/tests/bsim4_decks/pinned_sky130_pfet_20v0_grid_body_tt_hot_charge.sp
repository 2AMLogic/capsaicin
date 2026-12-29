* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_body_tt_hot.sp.
* reltol: 1e-3
* observe: @m.x9.m1[qg] @m.x9.m1[qd] @m.x9.m1[qs] @m.x9.m1[qb] @m.x9.m1[cgg] @m.x9.m1[cgd] @m.x9.m1[cdg] @m.x9.m1[cdd] @m.x9.m1[cbg] @m.x9.m1[cbd] @m.x22.m1[qg] @m.x22.m1[qd] @m.x22.m1[qs] @m.x22.m1[qb] @m.x22.m1[cgg] @m.x22.m1[cgd] @m.x22.m1[cdg] @m.x22.m1[cdd] @m.x22.m1[cbg] @m.x22.m1[cbd] @m.x35.m1[qg] @m.x35.m1[qd] @m.x35.m1[qs] @m.x35.m1[qb] @m.x35.m1[cgg] @m.x35.m1[cgd] @m.x35.m1[cdg] @m.x35.m1[cdd] @m.x35.m1[cbg] @m.x35.m1[cbd] @m.x48.m1[qg] @m.x48.m1[qd] @m.x48.m1[qs] @m.x48.m1[qb] @m.x48.m1[cgg] @m.x48.m1[cgd] @m.x48.m1[cdg] @m.x48.m1[cdd] @m.x48.m1[cbg] @m.x48.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 125
x9 d9 g9 0 b9 sky130_fd_pr__pfet_20v0
vd9 d9 0 -5
vg9 g9 0 -13.333333333
vb9 b9 0 20
x22 d22 g22 0 b22 sky130_fd_pr__pfet_20v0
vd22 d22 0 -10
vg22 g22 0 -13.333333333
vb22 b22 0 20
x35 d35 g35 0 b35 sky130_fd_pr__pfet_20v0
vd35 d35 0 -15
vg35 g35 0 -13.333333333
vb35 b35 0 20
x48 d48 g48 0 b48 sky130_fd_pr__pfet_20v0
vd48 d48 0 -20
vg48 g48 0 -13.333333333
vb48 b48 0 20
