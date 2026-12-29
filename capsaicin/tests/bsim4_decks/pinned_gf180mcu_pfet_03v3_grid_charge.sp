* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_03v3_grid.sp.
* reltol: 1e-3
* observe: @m.x4.m0[qg] @m.x4.m0[qd] @m.x4.m0[qs] @m.x4.m0[qb] @m.x4.m0[cgg] @m.x4.m0[cgd] @m.x4.m0[cdg] @m.x4.m0[cdd] @m.x4.m0[cbg] @m.x4.m0[cbd] @m.x17.m0[qg] @m.x17.m0[qd] @m.x17.m0[qs] @m.x17.m0[qb] @m.x17.m0[cgg] @m.x17.m0[cgd] @m.x17.m0[cdg] @m.x17.m0[cdd] @m.x17.m0[cbg] @m.x17.m0[cbd] @m.x30.m0[qg] @m.x30.m0[qd] @m.x30.m0[qs] @m.x30.m0[qb] @m.x30.m0[cgg] @m.x30.m0[cgd] @m.x30.m0[cdg] @m.x30.m0[cdd] @m.x30.m0[cbg] @m.x30.m0[cbd] @m.x43.m0[qg] @m.x43.m0[qd] @m.x43.m0[qs] @m.x43.m0[qb] @m.x43.m0[cgg] @m.x43.m0[cgd] @m.x43.m0[cdg] @m.x43.m0[cdd] @m.x43.m0[cbg] @m.x43.m0[cbd] @m.x56.m0[qg] @m.x56.m0[qd] @m.x56.m0[qs] @m.x56.m0[qb] @m.x56.m0[cgg] @m.x56.m0[cgd] @m.x56.m0[cdg] @m.x56.m0[cdd] @m.x56.m0[cbg] @m.x56.m0[cbd] @m.x69.m0[qg] @m.x69.m0[qd] @m.x69.m0[qs] @m.x69.m0[qb] @m.x69.m0[cgg] @m.x69.m0[cgd] @m.x69.m0[cdg] @m.x69.m0[cdd] @m.x69.m0[cbg] @m.x69.m0[cbd] @m.x82.m0[qg] @m.x82.m0[qd] @m.x82.m0[qs] @m.x82.m0[qb] @m.x82.m0[cgg] @m.x82.m0[cgd] @m.x82.m0[cdg] @m.x82.m0[cdd] @m.x82.m0[cbg] @m.x82.m0[cbd] @m.x95.m0[qg] @m.x95.m0[qd] @m.x95.m0[qs] @m.x95.m0[qb] @m.x95.m0[cgg] @m.x95.m0[cgd] @m.x95.m0[cdg] @m.x95.m0[cdd] @m.x95.m0[cbg] @m.x95.m0[cbd] @m.x108.m0[qg] @m.x108.m0[qd] @m.x108.m0[qs] @m.x108.m0[qb] @m.x108.m0[cgg] @m.x108.m0[cgd] @m.x108.m0[cdg] @m.x108.m0[cdd] @m.x108.m0[cbg] @m.x108.m0[cbd] @m.x121.m0[qg] @m.x121.m0[qd] @m.x121.m0[qs] @m.x121.m0[qb] @m.x121.m0[cgg] @m.x121.m0[cgd] @m.x121.m0[cdg] @m.x121.m0[cdd] @m.x121.m0[cbg] @m.x121.m0[cbd] @m.x134.m0[qg] @m.x134.m0[qd] @m.x134.m0[qs] @m.x134.m0[qb] @m.x134.m0[cgg] @m.x134.m0[cgd] @m.x134.m0[cdg] @m.x134.m0[cdd] @m.x134.m0[cbg] @m.x134.m0[cbd] @m.x147.m0[qg] @m.x147.m0[qd] @m.x147.m0[qs] @m.x147.m0[qb] @m.x147.m0[cgg] @m.x147.m0[cgd] @m.x147.m0[cdg] @m.x147.m0[cdd] @m.x147.m0[cbg] @m.x147.m0[cbd] @m.x160.m0[qg] @m.x160.m0[qd] @m.x160.m0[qs] @m.x160.m0[qb] @m.x160.m0[cgg] @m.x160.m0[cgd] @m.x160.m0[cdg] @m.x160.m0[cdd] @m.x160.m0[cbg] @m.x160.m0[cbd] @m.x173.m0[qg] @m.x173.m0[qd] @m.x173.m0[qs] @m.x173.m0[qb] @m.x173.m0[cgg] @m.x173.m0[cgd] @m.x173.m0[cdg] @m.x173.m0[cdd] @m.x173.m0[cbg] @m.x173.m0[cbd] @m.x186.m0[qg] @m.x186.m0[qd] @m.x186.m0[qs] @m.x186.m0[qb] @m.x186.m0[cgg] @m.x186.m0[cgd] @m.x186.m0[cdg] @m.x186.m0[cdd] @m.x186.m0[cbg] @m.x186.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x4 d4 g4 0 b4 pfet_03v3 w=1u l=0.28u
vd4 d4 0 0
vg4 g4 0 -0.825
vb4 b4 0 0
x17 d17 g17 0 b17 pfet_03v3 w=1u l=0.28u
vd17 d17 0 -0.825
vg17 g17 0 -0.825
vb17 b17 0 0
x30 d30 g30 0 b30 pfet_03v3 w=1u l=0.28u
vd30 d30 0 -1.65
vg30 g30 0 -0.825
vb30 b30 0 0
x43 d43 g43 0 b43 pfet_03v3 w=1u l=0.28u
vd43 d43 0 -2.475
vg43 g43 0 -0.825
vb43 b43 0 0
x56 d56 g56 0 b56 pfet_03v3 w=1u l=0.28u
vd56 d56 0 -3.3
vg56 g56 0 -0.825
vb56 b56 0 0
x69 d69 g69 0 b69 pfet_03v3 w=1u l=0.28u
vd69 d69 0 0
vg69 g69 0 -0.825
vb69 b69 0 1.65
x82 d82 g82 0 b82 pfet_03v3 w=1u l=0.28u
vd82 d82 0 -0.825
vg82 g82 0 -0.825
vb82 b82 0 1.65
x95 d95 g95 0 b95 pfet_03v3 w=1u l=0.28u
vd95 d95 0 -1.65
vg95 g95 0 -0.825
vb95 b95 0 1.65
x108 d108 g108 0 b108 pfet_03v3 w=1u l=0.28u
vd108 d108 0 -2.475
vg108 g108 0 -0.825
vb108 b108 0 1.65
x121 d121 g121 0 b121 pfet_03v3 w=1u l=0.28u
vd121 d121 0 -3.3
vg121 g121 0 -0.825
vb121 b121 0 1.65
x134 d134 g134 0 b134 pfet_03v3 w=1u l=0.28u
vd134 d134 0 0
vg134 g134 0 -0.825
vb134 b134 0 3.3
x147 d147 g147 0 b147 pfet_03v3 w=1u l=0.28u
vd147 d147 0 -0.825
vg147 g147 0 -0.825
vb147 b147 0 3.3
x160 d160 g160 0 b160 pfet_03v3 w=1u l=0.28u
vd160 d160 0 -1.65
vg160 g160 0 -0.825
vb160 b160 0 3.3
x173 d173 g173 0 b173 pfet_03v3 w=1u l=0.28u
vd173 d173 0 -2.475
vg173 g173 0 -0.825
vb173 b173 0 3.3
x186 d186 g186 0 b186 pfet_03v3 w=1u l=0.28u
vd186 d186 0 -3.3
vg186 g186 0 -0.825
vb186 b186 0 3.3
