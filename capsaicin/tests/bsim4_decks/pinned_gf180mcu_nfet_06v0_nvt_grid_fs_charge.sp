* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_06v0_nvt_grid_fs.sp.
* reltol: 1e-3
* observe: @m.x3.m0[qg] @m.x3.m0[qd] @m.x3.m0[qs] @m.x3.m0[qb] @m.x3.m0[cgg] @m.x3.m0[cgd] @m.x3.m0[cdg] @m.x3.m0[cdd] @m.x3.m0[cbg] @m.x3.m0[cbd] @m.x16.m0[qg] @m.x16.m0[qd] @m.x16.m0[qs] @m.x16.m0[qb] @m.x16.m0[cgg] @m.x16.m0[cgd] @m.x16.m0[cdg] @m.x16.m0[cdd] @m.x16.m0[cbg] @m.x16.m0[cbd] @m.x29.m0[qg] @m.x29.m0[qd] @m.x29.m0[qs] @m.x29.m0[qb] @m.x29.m0[cgg] @m.x29.m0[cgd] @m.x29.m0[cdg] @m.x29.m0[cdd] @m.x29.m0[cbg] @m.x29.m0[cbd] @m.x42.m0[qg] @m.x42.m0[qd] @m.x42.m0[qs] @m.x42.m0[qb] @m.x42.m0[cgg] @m.x42.m0[cgd] @m.x42.m0[cdg] @m.x42.m0[cdd] @m.x42.m0[cbg] @m.x42.m0[cbd] @m.x55.m0[qg] @m.x55.m0[qd] @m.x55.m0[qs] @m.x55.m0[qb] @m.x55.m0[cgg] @m.x55.m0[cgd] @m.x55.m0[cdg] @m.x55.m0[cdd] @m.x55.m0[cbg] @m.x55.m0[cbd] @m.x68.m0[qg] @m.x68.m0[qd] @m.x68.m0[qs] @m.x68.m0[qb] @m.x68.m0[cgg] @m.x68.m0[cgd] @m.x68.m0[cdg] @m.x68.m0[cdd] @m.x68.m0[cbg] @m.x68.m0[cbd] @m.x81.m0[qg] @m.x81.m0[qd] @m.x81.m0[qs] @m.x81.m0[qb] @m.x81.m0[cgg] @m.x81.m0[cgd] @m.x81.m0[cdg] @m.x81.m0[cdd] @m.x81.m0[cbg] @m.x81.m0[cbd] @m.x94.m0[qg] @m.x94.m0[qd] @m.x94.m0[qs] @m.x94.m0[qb] @m.x94.m0[cgg] @m.x94.m0[cgd] @m.x94.m0[cdg] @m.x94.m0[cdd] @m.x94.m0[cbg] @m.x94.m0[cbd] @m.x107.m0[qg] @m.x107.m0[qd] @m.x107.m0[qs] @m.x107.m0[qb] @m.x107.m0[cgg] @m.x107.m0[cgd] @m.x107.m0[cdg] @m.x107.m0[cdd] @m.x107.m0[cbg] @m.x107.m0[cbd] @m.x120.m0[qg] @m.x120.m0[qd] @m.x120.m0[qs] @m.x120.m0[qb] @m.x120.m0[cgg] @m.x120.m0[cgd] @m.x120.m0[cdg] @m.x120.m0[cdd] @m.x120.m0[cbg] @m.x120.m0[cbd] @m.x133.m0[qg] @m.x133.m0[qd] @m.x133.m0[qs] @m.x133.m0[qb] @m.x133.m0[cgg] @m.x133.m0[cgd] @m.x133.m0[cdg] @m.x133.m0[cdd] @m.x133.m0[cbg] @m.x133.m0[cbd] @m.x146.m0[qg] @m.x146.m0[qd] @m.x146.m0[qs] @m.x146.m0[qb] @m.x146.m0[cgg] @m.x146.m0[cgd] @m.x146.m0[cdg] @m.x146.m0[cdd] @m.x146.m0[cbg] @m.x146.m0[cbd] @m.x159.m0[qg] @m.x159.m0[qd] @m.x159.m0[qs] @m.x159.m0[qb] @m.x159.m0[cgg] @m.x159.m0[cgd] @m.x159.m0[cdg] @m.x159.m0[cdd] @m.x159.m0[cbg] @m.x159.m0[cbd] @m.x172.m0[qg] @m.x172.m0[qd] @m.x172.m0[qs] @m.x172.m0[qb] @m.x172.m0[cgg] @m.x172.m0[cgd] @m.x172.m0[cdg] @m.x172.m0[cdd] @m.x172.m0[cbg] @m.x172.m0[cbd] @m.x185.m0[qg] @m.x185.m0[qd] @m.x185.m0[qs] @m.x185.m0[qb] @m.x185.m0[cgg] @m.x185.m0[cgd] @m.x185.m0[cdg] @m.x185.m0[cdd] @m.x185.m0[cbg] @m.x185.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" fs
.temp 27
x3 d3 g3 0 b3 nfet_06v0_nvt w=10u l=1.8u
vd3 d3 0 0
vg3 g3 0 1
vb3 b3 0 0
x16 d16 g16 0 b16 nfet_06v0_nvt w=10u l=1.8u
vd16 d16 0 1.5
vg16 g16 0 1
vb16 b16 0 0
x29 d29 g29 0 b29 nfet_06v0_nvt w=10u l=1.8u
vd29 d29 0 3
vg29 g29 0 1
vb29 b29 0 0
x42 d42 g42 0 b42 nfet_06v0_nvt w=10u l=1.8u
vd42 d42 0 4.5
vg42 g42 0 1
vb42 b42 0 0
x55 d55 g55 0 b55 nfet_06v0_nvt w=10u l=1.8u
vd55 d55 0 6
vg55 g55 0 1
vb55 b55 0 0
x68 d68 g68 0 b68 nfet_06v0_nvt w=10u l=1.8u
vd68 d68 0 0
vg68 g68 0 1
vb68 b68 0 -3
x81 d81 g81 0 b81 nfet_06v0_nvt w=10u l=1.8u
vd81 d81 0 1.5
vg81 g81 0 1
vb81 b81 0 -3
x94 d94 g94 0 b94 nfet_06v0_nvt w=10u l=1.8u
vd94 d94 0 3
vg94 g94 0 1
vb94 b94 0 -3
x107 d107 g107 0 b107 nfet_06v0_nvt w=10u l=1.8u
vd107 d107 0 4.5
vg107 g107 0 1
vb107 b107 0 -3
x120 d120 g120 0 b120 nfet_06v0_nvt w=10u l=1.8u
vd120 d120 0 6
vg120 g120 0 1
vb120 b120 0 -3
x133 d133 g133 0 b133 nfet_06v0_nvt w=10u l=1.8u
vd133 d133 0 0
vg133 g133 0 1
vb133 b133 0 -6
x146 d146 g146 0 b146 nfet_06v0_nvt w=10u l=1.8u
vd146 d146 0 1.5
vg146 g146 0 1
vb146 b146 0 -6
x159 d159 g159 0 b159 nfet_06v0_nvt w=10u l=1.8u
vd159 d159 0 3
vg159 g159 0 1
vb159 b159 0 -6
x172 d172 g172 0 b172 nfet_06v0_nvt w=10u l=1.8u
vd172 d172 0 4.5
vg172 g172 0 1
vb172 b172 0 -6
x185 d185 g185 0 b185 nfet_06v0_nvt w=10u l=1.8u
vd185 d185 0 6
vg185 g185 0 1
vb185 b185 0 -6
