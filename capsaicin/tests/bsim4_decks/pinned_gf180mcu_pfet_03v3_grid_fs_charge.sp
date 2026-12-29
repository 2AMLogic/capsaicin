* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_03v3_grid_fs.sp.
* reltol: 1e-3
* observe: @m.x7.m0[qg] @m.x7.m0[qd] @m.x7.m0[qs] @m.x7.m0[qb] @m.x7.m0[cgg] @m.x7.m0[cgd] @m.x7.m0[cdg] @m.x7.m0[cdd] @m.x7.m0[cbg] @m.x7.m0[cbd] @m.x20.m0[qg] @m.x20.m0[qd] @m.x20.m0[qs] @m.x20.m0[qb] @m.x20.m0[cgg] @m.x20.m0[cgd] @m.x20.m0[cdg] @m.x20.m0[cdd] @m.x20.m0[cbg] @m.x20.m0[cbd] @m.x33.m0[qg] @m.x33.m0[qd] @m.x33.m0[qs] @m.x33.m0[qb] @m.x33.m0[cgg] @m.x33.m0[cgd] @m.x33.m0[cdg] @m.x33.m0[cdd] @m.x33.m0[cbg] @m.x33.m0[cbd] @m.x46.m0[qg] @m.x46.m0[qd] @m.x46.m0[qs] @m.x46.m0[qb] @m.x46.m0[cgg] @m.x46.m0[cgd] @m.x46.m0[cdg] @m.x46.m0[cdd] @m.x46.m0[cbg] @m.x46.m0[cbd] @m.x59.m0[qg] @m.x59.m0[qd] @m.x59.m0[qs] @m.x59.m0[qb] @m.x59.m0[cgg] @m.x59.m0[cgd] @m.x59.m0[cdg] @m.x59.m0[cdd] @m.x59.m0[cbg] @m.x59.m0[cbd] @m.x72.m0[qg] @m.x72.m0[qd] @m.x72.m0[qs] @m.x72.m0[qb] @m.x72.m0[cgg] @m.x72.m0[cgd] @m.x72.m0[cdg] @m.x72.m0[cdd] @m.x72.m0[cbg] @m.x72.m0[cbd] @m.x85.m0[qg] @m.x85.m0[qd] @m.x85.m0[qs] @m.x85.m0[qb] @m.x85.m0[cgg] @m.x85.m0[cgd] @m.x85.m0[cdg] @m.x85.m0[cdd] @m.x85.m0[cbg] @m.x85.m0[cbd] @m.x98.m0[qg] @m.x98.m0[qd] @m.x98.m0[qs] @m.x98.m0[qb] @m.x98.m0[cgg] @m.x98.m0[cgd] @m.x98.m0[cdg] @m.x98.m0[cdd] @m.x98.m0[cbg] @m.x98.m0[cbd] @m.x111.m0[qg] @m.x111.m0[qd] @m.x111.m0[qs] @m.x111.m0[qb] @m.x111.m0[cgg] @m.x111.m0[cgd] @m.x111.m0[cdg] @m.x111.m0[cdd] @m.x111.m0[cbg] @m.x111.m0[cbd] @m.x124.m0[qg] @m.x124.m0[qd] @m.x124.m0[qs] @m.x124.m0[qb] @m.x124.m0[cgg] @m.x124.m0[cgd] @m.x124.m0[cdg] @m.x124.m0[cdd] @m.x124.m0[cbg] @m.x124.m0[cbd] @m.x137.m0[qg] @m.x137.m0[qd] @m.x137.m0[qs] @m.x137.m0[qb] @m.x137.m0[cgg] @m.x137.m0[cgd] @m.x137.m0[cdg] @m.x137.m0[cdd] @m.x137.m0[cbg] @m.x137.m0[cbd] @m.x150.m0[qg] @m.x150.m0[qd] @m.x150.m0[qs] @m.x150.m0[qb] @m.x150.m0[cgg] @m.x150.m0[cgd] @m.x150.m0[cdg] @m.x150.m0[cdd] @m.x150.m0[cbg] @m.x150.m0[cbd] @m.x163.m0[qg] @m.x163.m0[qd] @m.x163.m0[qs] @m.x163.m0[qb] @m.x163.m0[cgg] @m.x163.m0[cgd] @m.x163.m0[cdg] @m.x163.m0[cdd] @m.x163.m0[cbg] @m.x163.m0[cbd] @m.x176.m0[qg] @m.x176.m0[qd] @m.x176.m0[qs] @m.x176.m0[qb] @m.x176.m0[cgg] @m.x176.m0[cgd] @m.x176.m0[cdg] @m.x176.m0[cdd] @m.x176.m0[cbg] @m.x176.m0[cbd] @m.x189.m0[qg] @m.x189.m0[qd] @m.x189.m0[qs] @m.x189.m0[qb] @m.x189.m0[cgg] @m.x189.m0[cgd] @m.x189.m0[cdg] @m.x189.m0[cdd] @m.x189.m0[cbg] @m.x189.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" fs
.temp 27
x7 d7 g7 0 b7 pfet_03v3 w=1u l=0.28u
vd7 d7 0 0
vg7 g7 0 -1.65
vb7 b7 0 0
x20 d20 g20 0 b20 pfet_03v3 w=1u l=0.28u
vd20 d20 0 -0.825
vg20 g20 0 -1.65
vb20 b20 0 0
x33 d33 g33 0 b33 pfet_03v3 w=1u l=0.28u
vd33 d33 0 -1.65
vg33 g33 0 -1.65
vb33 b33 0 0
x46 d46 g46 0 b46 pfet_03v3 w=1u l=0.28u
vd46 d46 0 -2.475
vg46 g46 0 -1.65
vb46 b46 0 0
x59 d59 g59 0 b59 pfet_03v3 w=1u l=0.28u
vd59 d59 0 -3.3
vg59 g59 0 -1.65
vb59 b59 0 0
x72 d72 g72 0 b72 pfet_03v3 w=1u l=0.28u
vd72 d72 0 0
vg72 g72 0 -1.65
vb72 b72 0 1.65
x85 d85 g85 0 b85 pfet_03v3 w=1u l=0.28u
vd85 d85 0 -0.825
vg85 g85 0 -1.65
vb85 b85 0 1.65
x98 d98 g98 0 b98 pfet_03v3 w=1u l=0.28u
vd98 d98 0 -1.65
vg98 g98 0 -1.65
vb98 b98 0 1.65
x111 d111 g111 0 b111 pfet_03v3 w=1u l=0.28u
vd111 d111 0 -2.475
vg111 g111 0 -1.65
vb111 b111 0 1.65
x124 d124 g124 0 b124 pfet_03v3 w=1u l=0.28u
vd124 d124 0 -3.3
vg124 g124 0 -1.65
vb124 b124 0 1.65
x137 d137 g137 0 b137 pfet_03v3 w=1u l=0.28u
vd137 d137 0 0
vg137 g137 0 -1.65
vb137 b137 0 3.3
x150 d150 g150 0 b150 pfet_03v3 w=1u l=0.28u
vd150 d150 0 -0.825
vg150 g150 0 -1.65
vb150 b150 0 3.3
x163 d163 g163 0 b163 pfet_03v3 w=1u l=0.28u
vd163 d163 0 -1.65
vg163 g163 0 -1.65
vb163 b163 0 3.3
x176 d176 g176 0 b176 pfet_03v3 w=1u l=0.28u
vd176 d176 0 -2.475
vg176 g176 0 -1.65
vb176 b176 0 3.3
x189 d189 g189 0 b189 pfet_03v3 w=1u l=0.28u
vd189 d189 0 -3.3
vg189 g189 0 -1.65
vb189 b189 0 3.3
