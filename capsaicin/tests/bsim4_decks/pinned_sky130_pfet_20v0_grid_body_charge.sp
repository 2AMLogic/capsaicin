* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_body.sp.
* reltol: 1e-3
* observe: @m.x4.m1[qg] @m.x4.m1[qd] @m.x4.m1[qs] @m.x4.m1[qb] @m.x4.m1[cgg] @m.x4.m1[cgd] @m.x4.m1[cdg] @m.x4.m1[cdd] @m.x4.m1[cbg] @m.x4.m1[cbd] @m.x17.m1[qg] @m.x17.m1[qd] @m.x17.m1[qs] @m.x17.m1[qb] @m.x17.m1[cgg] @m.x17.m1[cgd] @m.x17.m1[cdg] @m.x17.m1[cdd] @m.x17.m1[cbg] @m.x17.m1[cbd] @m.x30.m1[qg] @m.x30.m1[qd] @m.x30.m1[qs] @m.x30.m1[qb] @m.x30.m1[cgg] @m.x30.m1[cgd] @m.x30.m1[cdg] @m.x30.m1[cdd] @m.x30.m1[cbg] @m.x30.m1[cbd] @m.x43.m1[qg] @m.x43.m1[qd] @m.x43.m1[qs] @m.x43.m1[qb] @m.x43.m1[cgg] @m.x43.m1[cgd] @m.x43.m1[cdg] @m.x43.m1[cdd] @m.x43.m1[cbg] @m.x43.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
* drain node: m.x30.m1 -1.09886578897944e+01
* drain node: m.x43.m1 -1.11430580920905e+01
x4 d4 g4 0 b4 sky130_fd_pr__pfet_20v0
vd4 d4 0 -5
vg4 g4 0 -5
vb4 b4 0 20
x17 d17 g17 0 b17 sky130_fd_pr__pfet_20v0
vd17 d17 0 -10
vg17 g17 0 -5
vb17 b17 0 20
x30 d30 g30 0 b30 sky130_fd_pr__pfet_20v0
vd30 d30 0 -15
vg30 g30 0 -5
vb30 b30 0 20
x43 d43 g43 0 b43 sky130_fd_pr__pfet_20v0
vd43 d43 0 -20
vg43 g43 0 -5
vb43 b43 0 20
