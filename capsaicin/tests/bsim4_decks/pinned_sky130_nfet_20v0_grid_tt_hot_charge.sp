* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_grid_tt_hot.sp.
* reltol: 1e-3
* observe: @m.x1.m1[qg] @m.x1.m1[qd] @m.x1.m1[qs] @m.x1.m1[qb] @m.x1.m1[cgg] @m.x1.m1[cgd] @m.x1.m1[cdg] @m.x1.m1[cdd] @m.x1.m1[cbg] @m.x1.m1[cbd] @m.x14.m1[qg] @m.x14.m1[qd] @m.x14.m1[qs] @m.x14.m1[qb] @m.x14.m1[cgg] @m.x14.m1[cgd] @m.x14.m1[cdg] @m.x14.m1[cdd] @m.x14.m1[cbg] @m.x14.m1[cbd] @m.x27.m1[qg] @m.x27.m1[qd] @m.x27.m1[qs] @m.x27.m1[qb] @m.x27.m1[cgg] @m.x27.m1[cgd] @m.x27.m1[cdg] @m.x27.m1[cdd] @m.x27.m1[cbg] @m.x27.m1[cbd] @m.x40.m1[qg] @m.x40.m1[qd] @m.x40.m1[qs] @m.x40.m1[qb] @m.x40.m1[cgg] @m.x40.m1[cgd] @m.x40.m1[cdg] @m.x40.m1[cdd] @m.x40.m1[cbg] @m.x40.m1[cbd] @m.x53.m1[qg] @m.x53.m1[qd] @m.x53.m1[qs] @m.x53.m1[qb] @m.x53.m1[cgg] @m.x53.m1[cgd] @m.x53.m1[cdg] @m.x53.m1[cdd] @m.x53.m1[cbg] @m.x53.m1[cbd] @m.x66.m1[qg] @m.x66.m1[qd] @m.x66.m1[qs] @m.x66.m1[qb] @m.x66.m1[cgg] @m.x66.m1[cgd] @m.x66.m1[cdg] @m.x66.m1[cdd] @m.x66.m1[cbg] @m.x66.m1[cbd] @m.x79.m1[qg] @m.x79.m1[qd] @m.x79.m1[qs] @m.x79.m1[qb] @m.x79.m1[cgg] @m.x79.m1[cgd] @m.x79.m1[cdg] @m.x79.m1[cdd] @m.x79.m1[cbg] @m.x79.m1[cbd] @m.x92.m1[qg] @m.x92.m1[qd] @m.x92.m1[qs] @m.x92.m1[qb] @m.x92.m1[cgg] @m.x92.m1[cgd] @m.x92.m1[cdg] @m.x92.m1[cdd] @m.x92.m1[cbg] @m.x92.m1[cbd] @m.x105.m1[qg] @m.x105.m1[qd] @m.x105.m1[qs] @m.x105.m1[qb] @m.x105.m1[cgg] @m.x105.m1[cgd] @m.x105.m1[cdg] @m.x105.m1[cdd] @m.x105.m1[cbg] @m.x105.m1[cbd] @m.x118.m1[qg] @m.x118.m1[qd] @m.x118.m1[qs] @m.x118.m1[qb] @m.x118.m1[cgg] @m.x118.m1[cgd] @m.x118.m1[cdg] @m.x118.m1[cdd] @m.x118.m1[cbg] @m.x118.m1[cbd] @m.x131.m1[qg] @m.x131.m1[qd] @m.x131.m1[qs] @m.x131.m1[qb] @m.x131.m1[cgg] @m.x131.m1[cgd] @m.x131.m1[cdg] @m.x131.m1[cdd] @m.x131.m1[cbg] @m.x131.m1[cbd] @m.x144.m1[qg] @m.x144.m1[qd] @m.x144.m1[qs] @m.x144.m1[qb] @m.x144.m1[cgg] @m.x144.m1[cgd] @m.x144.m1[cdg] @m.x144.m1[cdd] @m.x144.m1[cbg] @m.x144.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0 dndrain2
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__nfet_20v0
vd1 d1 0 5
vg1 g1 0 0
vb1 b1 0 0
x14 d14 g14 0 b14 sky130_fd_pr__nfet_20v0
vd14 d14 0 10
vg14 g14 0 0
vb14 b14 0 0
x27 d27 g27 0 b27 sky130_fd_pr__nfet_20v0
vd27 d27 0 15
vg27 g27 0 0
vb27 b27 0 0
x40 d40 g40 0 b40 sky130_fd_pr__nfet_20v0
vd40 d40 0 20
vg40 g40 0 0
vb40 b40 0 0
x53 d53 g53 0 b53 sky130_fd_pr__nfet_20v0
vd53 d53 0 5
vg53 g53 0 0
vb53 b53 0 -10
x66 d66 g66 0 b66 sky130_fd_pr__nfet_20v0
vd66 d66 0 10
vg66 g66 0 0
vb66 b66 0 -10
x79 d79 g79 0 b79 sky130_fd_pr__nfet_20v0
vd79 d79 0 15
vg79 g79 0 0
vb79 b79 0 -10
x92 d92 g92 0 b92 sky130_fd_pr__nfet_20v0
vd92 d92 0 20
vg92 g92 0 0
vb92 b92 0 -10
x105 d105 g105 0 b105 sky130_fd_pr__nfet_20v0
vd105 d105 0 5
vg105 g105 0 0
vb105 b105 0 -20
x118 d118 g118 0 b118 sky130_fd_pr__nfet_20v0
vd118 d118 0 10
vg118 g118 0 0
vb118 b118 0 -20
x131 d131 g131 0 b131 sky130_fd_pr__nfet_20v0
vd131 d131 0 15
vg131 g131 0 0
vb131 b131 0 -20
x144 d144 g144 0 b144 sky130_fd_pr__nfet_20v0
vd144 d144 0 20
vg144 g144 0 0
vb144 b144 0 -20
