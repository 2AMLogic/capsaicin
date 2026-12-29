* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_body_leak.sp.
* reltol: 1e-3
* observe: @m.x6.m1[qg] @m.x6.m1[qd] @m.x6.m1[qs] @m.x6.m1[qb] @m.x6.m1[cgg] @m.x6.m1[cgd] @m.x6.m1[cdg] @m.x6.m1[cdd] @m.x6.m1[cbg] @m.x6.m1[cbd] @m.x19.m1[qg] @m.x19.m1[qd] @m.x19.m1[qs] @m.x19.m1[qb] @m.x19.m1[cgg] @m.x19.m1[cgd] @m.x19.m1[cdg] @m.x19.m1[cdd] @m.x19.m1[cbg] @m.x19.m1[cbd] @m.x32.m1[qg] @m.x32.m1[qd] @m.x32.m1[qs] @m.x32.m1[qb] @m.x32.m1[cgg] @m.x32.m1[cgd] @m.x32.m1[cdg] @m.x32.m1[cdd] @m.x32.m1[cbg] @m.x32.m1[cbd] @m.x45.m1[qg] @m.x45.m1[qd] @m.x45.m1[qs] @m.x45.m1[qb] @m.x45.m1[cgg] @m.x45.m1[cgd] @m.x45.m1[cdg] @m.x45.m1[cdd] @m.x45.m1[cbg] @m.x45.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__leak_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
* drain node: m.x45.m1 -1.10620548579007e+01
x6 d6 g6 0 b6 sky130_fd_pr__pfet_20v0
vd6 d6 0 -5
vg6 g6 0 -8.333333333
vb6 b6 0 20
x19 d19 g19 0 b19 sky130_fd_pr__pfet_20v0
vd19 d19 0 -10
vg19 g19 0 -8.333333333
vb19 b19 0 20
x32 d32 g32 0 b32 sky130_fd_pr__pfet_20v0
vd32 d32 0 -15
vg32 g32 0 -8.333333333
vb32 b32 0 20
x45 d45 g45 0 b45 sky130_fd_pr__pfet_20v0
vd45 d45 0 -20
vg45 g45 0 -8.333333333
vb45 b45 0 20
