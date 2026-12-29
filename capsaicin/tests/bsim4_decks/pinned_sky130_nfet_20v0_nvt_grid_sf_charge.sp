* Intrinsic charges and capacitances at a stride of pinned_sky130_nfet_20v0_nvt_grid_sf.sp.
* reltol: 1e-3
* observe: @m.x5.m1[qg] @m.x5.m1[qd] @m.x5.m1[qs] @m.x5.m1[qb] @m.x5.m1[cgg] @m.x5.m1[cgd] @m.x5.m1[cdg] @m.x5.m1[cdd] @m.x5.m1[cbg] @m.x5.m1[cbd] @m.x18.m1[qg] @m.x18.m1[qd] @m.x18.m1[qs] @m.x18.m1[qb] @m.x18.m1[cgg] @m.x18.m1[cgd] @m.x18.m1[cdg] @m.x18.m1[cdd] @m.x18.m1[cbg] @m.x18.m1[cbd] @m.x31.m1[qg] @m.x31.m1[qd] @m.x31.m1[qs] @m.x31.m1[qb] @m.x31.m1[cgg] @m.x31.m1[cgd] @m.x31.m1[cdg] @m.x31.m1[cdd] @m.x31.m1[cbg] @m.x31.m1[cbd] @m.x44.m1[qg] @m.x44.m1[qd] @m.x44.m1[qs] @m.x44.m1[qb] @m.x44.m1[cgg] @m.x44.m1[cgd] @m.x44.m1[cdg] @m.x44.m1[cdd] @m.x44.m1[cbg] @m.x44.m1[cbd] @m.x57.m1[qg] @m.x57.m1[qd] @m.x57.m1[qs] @m.x57.m1[qb] @m.x57.m1[cgg] @m.x57.m1[cgd] @m.x57.m1[cdg] @m.x57.m1[cdd] @m.x57.m1[cbg] @m.x57.m1[cbd] @m.x70.m1[qg] @m.x70.m1[qd] @m.x70.m1[qs] @m.x70.m1[qb] @m.x70.m1[cgg] @m.x70.m1[cgd] @m.x70.m1[cdg] @m.x70.m1[cdd] @m.x70.m1[cbg] @m.x70.m1[cbd] @m.x83.m1[qg] @m.x83.m1[qd] @m.x83.m1[qs] @m.x83.m1[qb] @m.x83.m1[cgg] @m.x83.m1[cgd] @m.x83.m1[cdg] @m.x83.m1[cdd] @m.x83.m1[cbg] @m.x83.m1[cbd] @m.x96.m1[qg] @m.x96.m1[qd] @m.x96.m1[qs] @m.x96.m1[qb] @m.x96.m1[cgg] @m.x96.m1[cgd] @m.x96.m1[cdg] @m.x96.m1[cdd] @m.x96.m1[cbg] @m.x96.m1[cbd] @m.x109.m1[qg] @m.x109.m1[qd] @m.x109.m1[qs] @m.x109.m1[qb] @m.x109.m1[cgg] @m.x109.m1[cgd] @m.x109.m1[cdg] @m.x109.m1[cdd] @m.x109.m1[cbg] @m.x109.m1[cbd] @m.x122.m1[qg] @m.x122.m1[qd] @m.x122.m1[qs] @m.x122.m1[qb] @m.x122.m1[cgg] @m.x122.m1[cgd] @m.x122.m1[cdg] @m.x122.m1[cdd] @m.x122.m1[cbg] @m.x122.m1[cbd] @m.x135.m1[qg] @m.x135.m1[qd] @m.x135.m1[qs] @m.x135.m1[qb] @m.x135.m1[cgg] @m.x135.m1[cgd] @m.x135.m1[cdg] @m.x135.m1[cdd] @m.x135.m1[cbg] @m.x135.m1[cbd] @m.x149.m1[qg] @m.x149.m1[qd] @m.x149.m1[qs] @m.x149.m1[qb] @m.x149.m1[cgg] @m.x149.m1[cgd] @m.x149.m1[cdg] @m.x149.m1[cdd] @m.x149.m1[cbg] @m.x149.m1[cbd]
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" sf
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__sf_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__sf_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.temp 27
x5 d5 g5 0 b5 sky130_fd_pr__nfet_20v0_nvt
vd5 d5 0 5
vg5 g5 0 6.666666667
vb5 b5 0 0
x18 d18 g18 0 b18 sky130_fd_pr__nfet_20v0_nvt
vd18 d18 0 10
vg18 g18 0 6.666666667
vb18 b18 0 0
x31 d31 g31 0 b31 sky130_fd_pr__nfet_20v0_nvt
vd31 d31 0 15
vg31 g31 0 6.666666667
vb31 b31 0 0
x44 d44 g44 0 b44 sky130_fd_pr__nfet_20v0_nvt
vd44 d44 0 20
vg44 g44 0 6.666666667
vb44 b44 0 0
x57 d57 g57 0 b57 sky130_fd_pr__nfet_20v0_nvt
vd57 d57 0 5
vg57 g57 0 6.666666667
vb57 b57 0 -10
x70 d70 g70 0 b70 sky130_fd_pr__nfet_20v0_nvt
vd70 d70 0 10
vg70 g70 0 6.666666667
vb70 b70 0 -10
x83 d83 g83 0 b83 sky130_fd_pr__nfet_20v0_nvt
vd83 d83 0 15
vg83 g83 0 6.666666667
vb83 b83 0 -10
x96 d96 g96 0 b96 sky130_fd_pr__nfet_20v0_nvt
vd96 d96 0 20
vg96 g96 0 6.666666667
vb96 b96 0 -10
x109 d109 g109 0 b109 sky130_fd_pr__nfet_20v0_nvt
vd109 d109 0 5
vg109 g109 0 6.666666667
vb109 b109 0 -20
x122 d122 g122 0 b122 sky130_fd_pr__nfet_20v0_nvt
vd122 d122 0 10
vg122 g122 0 6.666666667
vb122 b122 0 -20
x135 d135 g135 0 b135 sky130_fd_pr__nfet_20v0_nvt
vd135 d135 0 15
vg135 g135 0 6.666666667
vb135 b135 0 -20
x149 d149 g149 0 b149 sky130_fd_pr__nfet_20v0_nvt
vd149 d149 0 20
vg149 g149 0 8.333333333
vb149 b149 0 -20
