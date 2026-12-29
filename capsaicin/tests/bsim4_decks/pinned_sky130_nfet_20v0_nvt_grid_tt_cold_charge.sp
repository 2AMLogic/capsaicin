* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_nvt_grid_tt_cold.sp.
* reltol: 1e-3
* observe: @m.x6.m1[qg] @m.x6.m1[qd] @m.x6.m1[qs] @m.x6.m1[qb] @m.x6.m1[cgg] @m.x6.m1[cgd] @m.x6.m1[cdg] @m.x6.m1[cdd] @m.x6.m1[cbg] @m.x6.m1[cbd] @m.x19.m1[qg] @m.x19.m1[qd] @m.x19.m1[qs] @m.x19.m1[qb] @m.x19.m1[cgg] @m.x19.m1[cgd] @m.x19.m1[cdg] @m.x19.m1[cdd] @m.x19.m1[cbg] @m.x19.m1[cbd] @m.x32.m1[qg] @m.x32.m1[qd] @m.x32.m1[qs] @m.x32.m1[qb] @m.x32.m1[cgg] @m.x32.m1[cgd] @m.x32.m1[cdg] @m.x32.m1[cdd] @m.x32.m1[cbg] @m.x32.m1[cbd] @m.x45.m1[qg] @m.x45.m1[qd] @m.x45.m1[qs] @m.x45.m1[qb] @m.x45.m1[cgg] @m.x45.m1[cgd] @m.x45.m1[cdg] @m.x45.m1[cdd] @m.x45.m1[cbg] @m.x45.m1[cbd] @m.x58.m1[qg] @m.x58.m1[qd] @m.x58.m1[qs] @m.x58.m1[qb] @m.x58.m1[cgg] @m.x58.m1[cgd] @m.x58.m1[cdg] @m.x58.m1[cdd] @m.x58.m1[cbg] @m.x58.m1[cbd] @m.x71.m1[qg] @m.x71.m1[qd] @m.x71.m1[qs] @m.x71.m1[qb] @m.x71.m1[cgg] @m.x71.m1[cgd] @m.x71.m1[cdg] @m.x71.m1[cdd] @m.x71.m1[cbg] @m.x71.m1[cbd] @m.x84.m1[qg] @m.x84.m1[qd] @m.x84.m1[qs] @m.x84.m1[qb] @m.x84.m1[cgg] @m.x84.m1[cgd] @m.x84.m1[cdg] @m.x84.m1[cdd] @m.x84.m1[cbg] @m.x84.m1[cbd] @m.x97.m1[qg] @m.x97.m1[qd] @m.x97.m1[qs] @m.x97.m1[qb] @m.x97.m1[cgg] @m.x97.m1[cgd] @m.x97.m1[cdg] @m.x97.m1[cdd] @m.x97.m1[cbg] @m.x97.m1[cbd] @m.x110.m1[qg] @m.x110.m1[qd] @m.x110.m1[qs] @m.x110.m1[qb] @m.x110.m1[cgg] @m.x110.m1[cgd] @m.x110.m1[cdg] @m.x110.m1[cdd] @m.x110.m1[cbg] @m.x110.m1[cbd] @m.x123.m1[qg] @m.x123.m1[qd] @m.x123.m1[qs] @m.x123.m1[qb] @m.x123.m1[cgg] @m.x123.m1[cgd] @m.x123.m1[cdg] @m.x123.m1[cdd] @m.x123.m1[cbg] @m.x123.m1[cbd] @m.x136.m1[qg] @m.x136.m1[qd] @m.x136.m1[qs] @m.x136.m1[qb] @m.x136.m1[cgg] @m.x136.m1[cgd] @m.x136.m1[cdg] @m.x136.m1[cdd] @m.x136.m1[cbg] @m.x136.m1[cbd] @m.x150.m1[qg] @m.x150.m1[qd] @m.x150.m1[qs] @m.x150.m1[qb] @m.x150.m1[cgg] @m.x150.m1[cgd] @m.x150.m1[cdg] @m.x150.m1[cdd] @m.x150.m1[cbg] @m.x150.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.temp -40
x6 d6 g6 0 b6 sky130_fd_pr__nfet_20v0_nvt
vd6 d6 0 5
vg6 g6 0 8.333333333
vb6 b6 0 0
x19 d19 g19 0 b19 sky130_fd_pr__nfet_20v0_nvt
vd19 d19 0 10
vg19 g19 0 8.333333333
vb19 b19 0 0
x32 d32 g32 0 b32 sky130_fd_pr__nfet_20v0_nvt
vd32 d32 0 15
vg32 g32 0 8.333333333
vb32 b32 0 0
x45 d45 g45 0 b45 sky130_fd_pr__nfet_20v0_nvt
vd45 d45 0 20
vg45 g45 0 8.333333333
vb45 b45 0 0
x58 d58 g58 0 b58 sky130_fd_pr__nfet_20v0_nvt
vd58 d58 0 5
vg58 g58 0 8.333333333
vb58 b58 0 -10
x71 d71 g71 0 b71 sky130_fd_pr__nfet_20v0_nvt
vd71 d71 0 10
vg71 g71 0 8.333333333
vb71 b71 0 -10
x84 d84 g84 0 b84 sky130_fd_pr__nfet_20v0_nvt
vd84 d84 0 15
vg84 g84 0 8.333333333
vb84 b84 0 -10
x97 d97 g97 0 b97 sky130_fd_pr__nfet_20v0_nvt
vd97 d97 0 20
vg97 g97 0 8.333333333
vb97 b97 0 -10
x110 d110 g110 0 b110 sky130_fd_pr__nfet_20v0_nvt
vd110 d110 0 5
vg110 g110 0 8.333333333
vb110 b110 0 -20
x123 d123 g123 0 b123 sky130_fd_pr__nfet_20v0_nvt
vd123 d123 0 10
vg123 g123 0 8.333333333
vb123 b123 0 -20
x136 d136 g136 0 b136 sky130_fd_pr__nfet_20v0_nvt
vd136 d136 0 15
vg136 g136 0 8.333333333
vb136 b136 0 -20
x150 d150 g150 0 b150 sky130_fd_pr__nfet_20v0_nvt
vd150 d150 0 20
vg150 g150 0 10
vb150 b150 0 -20
