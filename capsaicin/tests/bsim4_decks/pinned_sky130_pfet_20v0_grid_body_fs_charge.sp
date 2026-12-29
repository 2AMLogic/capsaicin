* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_body_fs.sp.
* reltol: 1e-3
* observe: @m.x5.m1[qg] @m.x5.m1[qd] @m.x5.m1[qs] @m.x5.m1[qb] @m.x5.m1[cgg] @m.x5.m1[cgd] @m.x5.m1[cdg] @m.x5.m1[cdd] @m.x5.m1[cbg] @m.x5.m1[cbd] @m.x18.m1[qg] @m.x18.m1[qd] @m.x18.m1[qs] @m.x18.m1[qb] @m.x18.m1[cgg] @m.x18.m1[cgd] @m.x18.m1[cdg] @m.x18.m1[cdd] @m.x18.m1[cbg] @m.x18.m1[cbd] @m.x31.m1[qg] @m.x31.m1[qd] @m.x31.m1[qs] @m.x31.m1[qb] @m.x31.m1[cgg] @m.x31.m1[cgd] @m.x31.m1[cdg] @m.x31.m1[cdd] @m.x31.m1[cbg] @m.x31.m1[cbd] @m.x44.m1[qg] @m.x44.m1[qd] @m.x44.m1[qs] @m.x44.m1[qb] @m.x44.m1[cgg] @m.x44.m1[cgd] @m.x44.m1[cdg] @m.x44.m1[cdd] @m.x44.m1[cbg] @m.x44.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" fs
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__fs_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
* drain node: m.x31.m1 -1.08909637103402e+01
* drain node: m.x44.m1 -1.11145519530524e+01
x5 d5 g5 0 b5 sky130_fd_pr__pfet_20v0
vd5 d5 0 -5
vg5 g5 0 -6.666666667
vb5 b5 0 20
x18 d18 g18 0 b18 sky130_fd_pr__pfet_20v0
vd18 d18 0 -10
vg18 g18 0 -6.666666667
vb18 b18 0 20
x31 d31 g31 0 b31 sky130_fd_pr__pfet_20v0
vd31 d31 0 -15
vg31 g31 0 -6.666666667
vb31 b31 0 20
x44 d44 g44 0 b44 sky130_fd_pr__pfet_20v0
vd44 d44 0 -20
vg44 g44 0 -6.666666667
vb44 b44 0 20
