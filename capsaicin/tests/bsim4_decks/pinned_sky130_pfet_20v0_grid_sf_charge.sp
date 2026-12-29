* Intrinsic charges and capacitances at a stride of pinned_sky130_pfet_20v0_grid_sf.sp.
* reltol: 1e-3
* observe: @m.x12.m1[qg] @m.x12.m1[qd] @m.x12.m1[qs] @m.x12.m1[qb] @m.x12.m1[cgg] @m.x12.m1[cgd] @m.x12.m1[cdg] @m.x12.m1[cdd] @m.x12.m1[cbg] @m.x12.m1[cbd] @m.x25.m1[qg] @m.x25.m1[qd] @m.x25.m1[qs] @m.x25.m1[qb] @m.x25.m1[cgg] @m.x25.m1[cgd] @m.x25.m1[cdg] @m.x25.m1[cdd] @m.x25.m1[cbg] @m.x25.m1[cbd] @m.x38.m1[qg] @m.x38.m1[qd] @m.x38.m1[qs] @m.x38.m1[qb] @m.x38.m1[cgg] @m.x38.m1[cgd] @m.x38.m1[cdg] @m.x38.m1[cdd] @m.x38.m1[cbg] @m.x38.m1[cbd] @m.x51.m1[qg] @m.x51.m1[qd] @m.x51.m1[qs] @m.x51.m1[qb] @m.x51.m1[cgg] @m.x51.m1[cgd] @m.x51.m1[cdg] @m.x51.m1[cdd] @m.x51.m1[cbg] @m.x51.m1[cbd] @m.x64.m1[qg] @m.x64.m1[qd] @m.x64.m1[qs] @m.x64.m1[qb] @m.x64.m1[cgg] @m.x64.m1[cgd] @m.x64.m1[cdg] @m.x64.m1[cdd] @m.x64.m1[cbg] @m.x64.m1[cbd] @m.x77.m1[qg] @m.x77.m1[qd] @m.x77.m1[qs] @m.x77.m1[qb] @m.x77.m1[cgg] @m.x77.m1[cgd] @m.x77.m1[cdg] @m.x77.m1[cdd] @m.x77.m1[cbg] @m.x77.m1[cbd] @m.x90.m1[qg] @m.x90.m1[qd] @m.x90.m1[qs] @m.x90.m1[qb] @m.x90.m1[cgg] @m.x90.m1[cgd] @m.x90.m1[cdg] @m.x90.m1[cdd] @m.x90.m1[cbg] @m.x90.m1[cbd] @m.x103.m1[qg] @m.x103.m1[qd] @m.x103.m1[qs] @m.x103.m1[qb] @m.x103.m1[cgg] @m.x103.m1[cgd] @m.x103.m1[cdg] @m.x103.m1[cdd] @m.x103.m1[cbg] @m.x103.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" sf
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__sf_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp 27
x12 d12 g12 0 b12 sky130_fd_pr__pfet_20v0
vd12 d12 0 -5
vg12 g12 0 -18.333333333
vb12 b12 0 0
x25 d25 g25 0 b25 sky130_fd_pr__pfet_20v0
vd25 d25 0 -10
vg25 g25 0 -18.333333333
vb25 b25 0 0
x38 d38 g38 0 b38 sky130_fd_pr__pfet_20v0
vd38 d38 0 -15
vg38 g38 0 -18.333333333
vb38 b38 0 0
x51 d51 g51 0 b51 sky130_fd_pr__pfet_20v0
vd51 d51 0 -20
vg51 g51 0 -18.333333333
vb51 b51 0 0
x64 d64 g64 0 b64 sky130_fd_pr__pfet_20v0
vd64 d64 0 -5
vg64 g64 0 -18.333333333
vb64 b64 0 10
x77 d77 g77 0 b77 sky130_fd_pr__pfet_20v0
vd77 d77 0 -10
vg77 g77 0 -18.333333333
vb77 b77 0 10
x90 d90 g90 0 b90 sky130_fd_pr__pfet_20v0
vd90 d90 0 -15
vg90 g90 0 -18.333333333
vb90 b90 0 10
x103 d103 g103 0 b103 sky130_fd_pr__pfet_20v0
vd103 d103 0 -20
vg103 g103 0 -18.333333333
vb103 b103 0 10
