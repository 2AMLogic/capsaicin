* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid.sp.
* reltol: 1e-3
* observe: @m.x3.m1[qg] @m.x3.m1[qd] @m.x3.m1[qs] @m.x3.m1[qb] @m.x3.m1[cgg] @m.x3.m1[cgd] @m.x3.m1[cdg] @m.x3.m1[cdd] @m.x3.m1[cbg] @m.x3.m1[cbd] @m.x16.m1[qg] @m.x16.m1[qd] @m.x16.m1[qs] @m.x16.m1[qb] @m.x16.m1[cgg] @m.x16.m1[cgd] @m.x16.m1[cdg] @m.x16.m1[cdd] @m.x16.m1[cbg] @m.x16.m1[cbd] @m.x29.m1[qg] @m.x29.m1[qd] @m.x29.m1[qs] @m.x29.m1[qb] @m.x29.m1[cgg] @m.x29.m1[cgd] @m.x29.m1[cdg] @m.x29.m1[cdd] @m.x29.m1[cbg] @m.x29.m1[cbd] @m.x42.m1[qg] @m.x42.m1[qd] @m.x42.m1[qs] @m.x42.m1[qb] @m.x42.m1[cgg] @m.x42.m1[cgd] @m.x42.m1[cdg] @m.x42.m1[cdd] @m.x42.m1[cbg] @m.x42.m1[cbd] @m.x55.m1[qg] @m.x55.m1[qd] @m.x55.m1[qs] @m.x55.m1[qb] @m.x55.m1[cgg] @m.x55.m1[cgd] @m.x55.m1[cdg] @m.x55.m1[cdd] @m.x55.m1[cbg] @m.x55.m1[cbd] @m.x68.m1[qg] @m.x68.m1[qd] @m.x68.m1[qs] @m.x68.m1[qb] @m.x68.m1[cgg] @m.x68.m1[cgd] @m.x68.m1[cdg] @m.x68.m1[cdd] @m.x68.m1[cbg] @m.x68.m1[cbd] @m.x81.m1[qg] @m.x81.m1[qd] @m.x81.m1[qs] @m.x81.m1[qb] @m.x81.m1[cgg] @m.x81.m1[cgd] @m.x81.m1[cdg] @m.x81.m1[cdd] @m.x81.m1[cbg] @m.x81.m1[cbd] @m.x94.m1[qg] @m.x94.m1[qd] @m.x94.m1[qs] @m.x94.m1[qb] @m.x94.m1[cgg] @m.x94.m1[cgd] @m.x94.m1[cdg] @m.x94.m1[cdd] @m.x94.m1[cbg] @m.x94.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
x3 d3 g3 0 b3 sky130_fd_pr__pfet_20v0
vd3 d3 0 -5
vg3 g3 0 -3.333333333
vb3 b3 0 0
x16 d16 g16 0 b16 sky130_fd_pr__pfet_20v0
vd16 d16 0 -10
vg16 g16 0 -3.333333333
vb16 b16 0 0
x29 d29 g29 0 b29 sky130_fd_pr__pfet_20v0
vd29 d29 0 -15
vg29 g29 0 -3.333333333
vb29 b29 0 0
x42 d42 g42 0 b42 sky130_fd_pr__pfet_20v0
vd42 d42 0 -20
vg42 g42 0 -3.333333333
vb42 b42 0 0
x55 d55 g55 0 b55 sky130_fd_pr__pfet_20v0
vd55 d55 0 -5
vg55 g55 0 -3.333333333
vb55 b55 0 10
x68 d68 g68 0 b68 sky130_fd_pr__pfet_20v0
vd68 d68 0 -10
vg68 g68 0 -3.333333333
vb68 b68 0 10
x81 d81 g81 0 b81 sky130_fd_pr__pfet_20v0
vd81 d81 0 -15
vg81 g81 0 -3.333333333
vb81 b81 0 10
x94 d94 g94 0 b94 sky130_fd_pr__pfet_20v0
vd94 d94 0 -20
vg94 g94 0 -3.333333333
vb94 b94 0 10
