* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_body_tt_cold.sp.
* reltol: 1e-3
* observe: @m.x8.m1[qg] @m.x8.m1[qd] @m.x8.m1[qs] @m.x8.m1[qb] @m.x8.m1[cgg] @m.x8.m1[cgd] @m.x8.m1[cdg] @m.x8.m1[cdd] @m.x8.m1[cbg] @m.x8.m1[cbd] @m.x21.m1[qg] @m.x21.m1[qd] @m.x21.m1[qs] @m.x21.m1[qb] @m.x21.m1[cgg] @m.x21.m1[cgd] @m.x21.m1[cdg] @m.x21.m1[cdd] @m.x21.m1[cbg] @m.x21.m1[cbd] @m.x34.m1[qg] @m.x34.m1[qd] @m.x34.m1[qs] @m.x34.m1[qb] @m.x34.m1[cgg] @m.x34.m1[cgd] @m.x34.m1[cdg] @m.x34.m1[cdd] @m.x34.m1[cbg] @m.x34.m1[cbd] @m.x47.m1[qg] @m.x47.m1[qd] @m.x47.m1[qs] @m.x47.m1[qb] @m.x47.m1[cgg] @m.x47.m1[cgd] @m.x47.m1[cdg] @m.x47.m1[cdd] @m.x47.m1[cbg] @m.x47.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp -40
* drain node: m.x47.m1 -1.10757124366404e+01
x8 d8 g8 0 b8 sky130_fd_pr__pfet_20v0
vd8 d8 0 -5
vg8 g8 0 -11.666666667
vb8 b8 0 20
x21 d21 g21 0 b21 sky130_fd_pr__pfet_20v0
vd21 d21 0 -10
vg21 g21 0 -11.666666667
vb21 b21 0 20
x34 d34 g34 0 b34 sky130_fd_pr__pfet_20v0
vd34 d34 0 -15
vg34 g34 0 -11.666666667
vb34 b34 0 20
x47 d47 g47 0 b47 sky130_fd_pr__pfet_20v0
vd47 d47 0 -20
vg47 g47 0 -11.666666667
vb47 b47 0 20
