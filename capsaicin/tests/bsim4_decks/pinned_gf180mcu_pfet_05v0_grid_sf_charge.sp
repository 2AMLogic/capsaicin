* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_05v0_grid_sf.sp.
* reltol: 1e-3
* observe: @m.x3.m0[qg] @m.x3.m0[qd] @m.x3.m0[qs] @m.x3.m0[qb] @m.x3.m0[cgg] @m.x3.m0[cgd] @m.x3.m0[cdg] @m.x3.m0[cdd] @m.x3.m0[cbg] @m.x3.m0[cbd] @m.x16.m0[qg] @m.x16.m0[qd] @m.x16.m0[qs] @m.x16.m0[qb] @m.x16.m0[cgg] @m.x16.m0[cgd] @m.x16.m0[cdg] @m.x16.m0[cdd] @m.x16.m0[cbg] @m.x16.m0[cbd] @m.x29.m0[qg] @m.x29.m0[qd] @m.x29.m0[qs] @m.x29.m0[qb] @m.x29.m0[cgg] @m.x29.m0[cgd] @m.x29.m0[cdg] @m.x29.m0[cdd] @m.x29.m0[cbg] @m.x29.m0[cbd] @m.x42.m0[qg] @m.x42.m0[qd] @m.x42.m0[qs] @m.x42.m0[qb] @m.x42.m0[cgg] @m.x42.m0[cgd] @m.x42.m0[cdg] @m.x42.m0[cdd] @m.x42.m0[cbg] @m.x42.m0[cbd] @m.x55.m0[qg] @m.x55.m0[qd] @m.x55.m0[qs] @m.x55.m0[qb] @m.x55.m0[cgg] @m.x55.m0[cgd] @m.x55.m0[cdg] @m.x55.m0[cdd] @m.x55.m0[cbg] @m.x55.m0[cbd] @m.x68.m0[qg] @m.x68.m0[qd] @m.x68.m0[qs] @m.x68.m0[qb] @m.x68.m0[cgg] @m.x68.m0[cgd] @m.x68.m0[cdg] @m.x68.m0[cdd] @m.x68.m0[cbg] @m.x68.m0[cbd] @m.x81.m0[qg] @m.x81.m0[qd] @m.x81.m0[qs] @m.x81.m0[qb] @m.x81.m0[cgg] @m.x81.m0[cgd] @m.x81.m0[cdg] @m.x81.m0[cdd] @m.x81.m0[cbg] @m.x81.m0[cbd] @m.x94.m0[qg] @m.x94.m0[qd] @m.x94.m0[qs] @m.x94.m0[qb] @m.x94.m0[cgg] @m.x94.m0[cgd] @m.x94.m0[cdg] @m.x94.m0[cdd] @m.x94.m0[cbg] @m.x94.m0[cbd] @m.x107.m0[qg] @m.x107.m0[qd] @m.x107.m0[qs] @m.x107.m0[qb] @m.x107.m0[cgg] @m.x107.m0[cgd] @m.x107.m0[cdg] @m.x107.m0[cdd] @m.x107.m0[cbg] @m.x107.m0[cbd] @m.x120.m0[qg] @m.x120.m0[qd] @m.x120.m0[qs] @m.x120.m0[qb] @m.x120.m0[cgg] @m.x120.m0[cgd] @m.x120.m0[cdg] @m.x120.m0[cdd] @m.x120.m0[cbg] @m.x120.m0[cbd] @m.x133.m0[qg] @m.x133.m0[qd] @m.x133.m0[qs] @m.x133.m0[qb] @m.x133.m0[cgg] @m.x133.m0[cgd] @m.x133.m0[cdg] @m.x133.m0[cdd] @m.x133.m0[cbg] @m.x133.m0[cbd] @m.x146.m0[qg] @m.x146.m0[qd] @m.x146.m0[qs] @m.x146.m0[qb] @m.x146.m0[cgg] @m.x146.m0[cgd] @m.x146.m0[cdg] @m.x146.m0[cdd] @m.x146.m0[cbg] @m.x146.m0[cbd] @m.x159.m0[qg] @m.x159.m0[qd] @m.x159.m0[qs] @m.x159.m0[qb] @m.x159.m0[cgg] @m.x159.m0[cgd] @m.x159.m0[cdg] @m.x159.m0[cdd] @m.x159.m0[cbg] @m.x159.m0[cbd] @m.x172.m0[qg] @m.x172.m0[qd] @m.x172.m0[qs] @m.x172.m0[qb] @m.x172.m0[cgg] @m.x172.m0[cgd] @m.x172.m0[cdg] @m.x172.m0[cdd] @m.x172.m0[cbg] @m.x172.m0[cbd] @m.x185.m0[qg] @m.x185.m0[qd] @m.x185.m0[qs] @m.x185.m0[qb] @m.x185.m0[cgg] @m.x185.m0[cgd] @m.x185.m0[cdg] @m.x185.m0[cdd] @m.x185.m0[cbg] @m.x185.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" sf
.temp 27
x3 d3 g3 0 b3 pfet_05v0 w=10u l=0.5u
vd3 d3 0 0
vg3 g3 0 -0.833333333
vb3 b3 0 0
x16 d16 g16 0 b16 pfet_05v0 w=10u l=0.5u
vd16 d16 0 -1.25
vg16 g16 0 -0.833333333
vb16 b16 0 0
x29 d29 g29 0 b29 pfet_05v0 w=10u l=0.5u
vd29 d29 0 -2.5
vg29 g29 0 -0.833333333
vb29 b29 0 0
x42 d42 g42 0 b42 pfet_05v0 w=10u l=0.5u
vd42 d42 0 -3.75
vg42 g42 0 -0.833333333
vb42 b42 0 0
x55 d55 g55 0 b55 pfet_05v0 w=10u l=0.5u
vd55 d55 0 -5
vg55 g55 0 -0.833333333
vb55 b55 0 0
x68 d68 g68 0 b68 pfet_05v0 w=10u l=0.5u
vd68 d68 0 0
vg68 g68 0 -0.833333333
vb68 b68 0 2.5
x81 d81 g81 0 b81 pfet_05v0 w=10u l=0.5u
vd81 d81 0 -1.25
vg81 g81 0 -0.833333333
vb81 b81 0 2.5
x94 d94 g94 0 b94 pfet_05v0 w=10u l=0.5u
vd94 d94 0 -2.5
vg94 g94 0 -0.833333333
vb94 b94 0 2.5
x107 d107 g107 0 b107 pfet_05v0 w=10u l=0.5u
vd107 d107 0 -3.75
vg107 g107 0 -0.833333333
vb107 b107 0 2.5
x120 d120 g120 0 b120 pfet_05v0 w=10u l=0.5u
vd120 d120 0 -5
vg120 g120 0 -0.833333333
vb120 b120 0 2.5
x133 d133 g133 0 b133 pfet_05v0 w=10u l=0.5u
vd133 d133 0 0
vg133 g133 0 -0.833333333
vb133 b133 0 5
x146 d146 g146 0 b146 pfet_05v0 w=10u l=0.5u
vd146 d146 0 -1.25
vg146 g146 0 -0.833333333
vb146 b146 0 5
x159 d159 g159 0 b159 pfet_05v0 w=10u l=0.5u
vd159 d159 0 -2.5
vg159 g159 0 -0.833333333
vb159 b159 0 5
x172 d172 g172 0 b172 pfet_05v0 w=10u l=0.5u
vd172 d172 0 -3.75
vg172 g172 0 -0.833333333
vb172 b172 0 5
x185 d185 g185 0 b185 pfet_05v0 w=10u l=0.5u
vd185 d185 0 -5
vg185 g185 0 -0.833333333
vb185 b185 0 5
