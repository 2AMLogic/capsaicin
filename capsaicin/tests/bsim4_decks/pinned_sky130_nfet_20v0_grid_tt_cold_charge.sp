* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_grid_tt_cold.sp.
* reltol: 1e-3
* observe: @m.x13.m1[qg] @m.x13.m1[qd] @m.x13.m1[qs] @m.x13.m1[qb] @m.x13.m1[cgg] @m.x13.m1[cgd] @m.x13.m1[cdg] @m.x13.m1[cdd] @m.x13.m1[cbg] @m.x13.m1[cbd] @m.x26.m1[qg] @m.x26.m1[qd] @m.x26.m1[qs] @m.x26.m1[qb] @m.x26.m1[cgg] @m.x26.m1[cgd] @m.x26.m1[cdg] @m.x26.m1[cdd] @m.x26.m1[cbg] @m.x26.m1[cbd] @m.x39.m1[qg] @m.x39.m1[qd] @m.x39.m1[qs] @m.x39.m1[qb] @m.x39.m1[cgg] @m.x39.m1[cgd] @m.x39.m1[cdg] @m.x39.m1[cdd] @m.x39.m1[cbg] @m.x39.m1[cbd] @m.x52.m1[qg] @m.x52.m1[qd] @m.x52.m1[qs] @m.x52.m1[qb] @m.x52.m1[cgg] @m.x52.m1[cgd] @m.x52.m1[cdg] @m.x52.m1[cdd] @m.x52.m1[cbg] @m.x52.m1[cbd] @m.x65.m1[qg] @m.x65.m1[qd] @m.x65.m1[qs] @m.x65.m1[qb] @m.x65.m1[cgg] @m.x65.m1[cgd] @m.x65.m1[cdg] @m.x65.m1[cdd] @m.x65.m1[cbg] @m.x65.m1[cbd] @m.x78.m1[qg] @m.x78.m1[qd] @m.x78.m1[qs] @m.x78.m1[qb] @m.x78.m1[cgg] @m.x78.m1[cgd] @m.x78.m1[cdg] @m.x78.m1[cdd] @m.x78.m1[cbg] @m.x78.m1[cbd] @m.x91.m1[qg] @m.x91.m1[qd] @m.x91.m1[qs] @m.x91.m1[qb] @m.x91.m1[cgg] @m.x91.m1[cgd] @m.x91.m1[cdg] @m.x91.m1[cdd] @m.x91.m1[cbg] @m.x91.m1[cbd] @m.x104.m1[qg] @m.x104.m1[qd] @m.x104.m1[qs] @m.x104.m1[qb] @m.x104.m1[cgg] @m.x104.m1[cgd] @m.x104.m1[cdg] @m.x104.m1[cdd] @m.x104.m1[cbg] @m.x104.m1[cbd] @m.x117.m1[qg] @m.x117.m1[qd] @m.x117.m1[qs] @m.x117.m1[qb] @m.x117.m1[cgg] @m.x117.m1[cgd] @m.x117.m1[cdg] @m.x117.m1[cdd] @m.x117.m1[cbg] @m.x117.m1[cbd] @m.x130.m1[qg] @m.x130.m1[qd] @m.x130.m1[qs] @m.x130.m1[qb] @m.x130.m1[cgg] @m.x130.m1[cgd] @m.x130.m1[cdg] @m.x130.m1[cdd] @m.x130.m1[cbg] @m.x130.m1[cbd] @m.x143.m1[qg] @m.x143.m1[qd] @m.x143.m1[qs] @m.x143.m1[qb] @m.x143.m1[cgg] @m.x143.m1[cgd] @m.x143.m1[cdg] @m.x143.m1[cdd] @m.x143.m1[cbg] @m.x143.m1[cbd] @m.x156.m1[qg] @m.x156.m1[qd] @m.x156.m1[qs] @m.x156.m1[qb] @m.x156.m1[cgg] @m.x156.m1[cgd] @m.x156.m1[cdg] @m.x156.m1[cdd] @m.x156.m1[cbg] @m.x156.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0 dndrain2
.temp -40
x13 d13 g13 0 b13 sky130_fd_pr__nfet_20v0
vd13 d13 0 5
vg13 g13 0 20
vb13 b13 0 0
x26 d26 g26 0 b26 sky130_fd_pr__nfet_20v0
vd26 d26 0 10
vg26 g26 0 20
vb26 b26 0 0
x39 d39 g39 0 b39 sky130_fd_pr__nfet_20v0
vd39 d39 0 15
vg39 g39 0 20
vb39 b39 0 0
x52 d52 g52 0 b52 sky130_fd_pr__nfet_20v0
vd52 d52 0 20
vg52 g52 0 20
vb52 b52 0 0
x65 d65 g65 0 b65 sky130_fd_pr__nfet_20v0
vd65 d65 0 5
vg65 g65 0 20
vb65 b65 0 -10
x78 d78 g78 0 b78 sky130_fd_pr__nfet_20v0
vd78 d78 0 10
vg78 g78 0 20
vb78 b78 0 -10
x91 d91 g91 0 b91 sky130_fd_pr__nfet_20v0
vd91 d91 0 15
vg91 g91 0 20
vb91 b91 0 -10
x104 d104 g104 0 b104 sky130_fd_pr__nfet_20v0
vd104 d104 0 20
vg104 g104 0 20
vb104 b104 0 -10
x117 d117 g117 0 b117 sky130_fd_pr__nfet_20v0
vd117 d117 0 5
vg117 g117 0 20
vb117 b117 0 -20
x130 d130 g130 0 b130 sky130_fd_pr__nfet_20v0
vd130 d130 0 10
vg130 g130 0 20
vb130 b130 0 -20
x143 d143 g143 0 b143 sky130_fd_pr__nfet_20v0
vd143 d143 0 15
vg143 g143 0 20
vb143 b143 0 -20
x156 d156 g156 0 b156 sky130_fd_pr__nfet_20v0
vd156 d156 0 20
vg156 g156 0 20
vb156 b156 0 -20
