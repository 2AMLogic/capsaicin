* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_06v0_grid_fs.sp.
* reltol: 1e-3
* observe: @m.x9.m0[qg] @m.x9.m0[qd] @m.x9.m0[qs] @m.x9.m0[qb] @m.x9.m0[cgg] @m.x9.m0[cgd] @m.x9.m0[cdg] @m.x9.m0[cdd] @m.x9.m0[cbg] @m.x9.m0[cbd] @m.x22.m0[qg] @m.x22.m0[qd] @m.x22.m0[qs] @m.x22.m0[qb] @m.x22.m0[cgg] @m.x22.m0[cgd] @m.x22.m0[cdg] @m.x22.m0[cdd] @m.x22.m0[cbg] @m.x22.m0[cbd] @m.x35.m0[qg] @m.x35.m0[qd] @m.x35.m0[qs] @m.x35.m0[qb] @m.x35.m0[cgg] @m.x35.m0[cgd] @m.x35.m0[cdg] @m.x35.m0[cdd] @m.x35.m0[cbg] @m.x35.m0[cbd] @m.x48.m0[qg] @m.x48.m0[qd] @m.x48.m0[qs] @m.x48.m0[qb] @m.x48.m0[cgg] @m.x48.m0[cgd] @m.x48.m0[cdg] @m.x48.m0[cdd] @m.x48.m0[cbg] @m.x48.m0[cbd] @m.x61.m0[qg] @m.x61.m0[qd] @m.x61.m0[qs] @m.x61.m0[qb] @m.x61.m0[cgg] @m.x61.m0[cgd] @m.x61.m0[cdg] @m.x61.m0[cdd] @m.x61.m0[cbg] @m.x61.m0[cbd] @m.x74.m0[qg] @m.x74.m0[qd] @m.x74.m0[qs] @m.x74.m0[qb] @m.x74.m0[cgg] @m.x74.m0[cgd] @m.x74.m0[cdg] @m.x74.m0[cdd] @m.x74.m0[cbg] @m.x74.m0[cbd] @m.x87.m0[qg] @m.x87.m0[qd] @m.x87.m0[qs] @m.x87.m0[qb] @m.x87.m0[cgg] @m.x87.m0[cgd] @m.x87.m0[cdg] @m.x87.m0[cdd] @m.x87.m0[cbg] @m.x87.m0[cbd] @m.x100.m0[qg] @m.x100.m0[qd] @m.x100.m0[qs] @m.x100.m0[qb] @m.x100.m0[cgg] @m.x100.m0[cgd] @m.x100.m0[cdg] @m.x100.m0[cdd] @m.x100.m0[cbg] @m.x100.m0[cbd] @m.x113.m0[qg] @m.x113.m0[qd] @m.x113.m0[qs] @m.x113.m0[qb] @m.x113.m0[cgg] @m.x113.m0[cgd] @m.x113.m0[cdg] @m.x113.m0[cdd] @m.x113.m0[cbg] @m.x113.m0[cbd] @m.x126.m0[qg] @m.x126.m0[qd] @m.x126.m0[qs] @m.x126.m0[qb] @m.x126.m0[cgg] @m.x126.m0[cgd] @m.x126.m0[cdg] @m.x126.m0[cdd] @m.x126.m0[cbg] @m.x126.m0[cbd] @m.x139.m0[qg] @m.x139.m0[qd] @m.x139.m0[qs] @m.x139.m0[qb] @m.x139.m0[cgg] @m.x139.m0[cgd] @m.x139.m0[cdg] @m.x139.m0[cdd] @m.x139.m0[cbg] @m.x139.m0[cbd] @m.x152.m0[qg] @m.x152.m0[qd] @m.x152.m0[qs] @m.x152.m0[qb] @m.x152.m0[cgg] @m.x152.m0[cgd] @m.x152.m0[cdg] @m.x152.m0[cdd] @m.x152.m0[cbg] @m.x152.m0[cbd] @m.x165.m0[qg] @m.x165.m0[qd] @m.x165.m0[qs] @m.x165.m0[qb] @m.x165.m0[cgg] @m.x165.m0[cgd] @m.x165.m0[cdg] @m.x165.m0[cdd] @m.x165.m0[cbg] @m.x165.m0[cbd] @m.x178.m0[qg] @m.x178.m0[qd] @m.x178.m0[qs] @m.x178.m0[qb] @m.x178.m0[cgg] @m.x178.m0[cgd] @m.x178.m0[cdg] @m.x178.m0[cdd] @m.x178.m0[cbg] @m.x178.m0[cbd] @m.x191.m0[qg] @m.x191.m0[qd] @m.x191.m0[qs] @m.x191.m0[qb] @m.x191.m0[cgg] @m.x191.m0[cgd] @m.x191.m0[cdg] @m.x191.m0[cdd] @m.x191.m0[cbg] @m.x191.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" fs
.temp 27
x9 d9 g9 0 b9 nfet_06v0 w=10u l=1u
vd9 d9 0 0
vg9 g9 0 4
vb9 b9 0 0
x22 d22 g22 0 b22 nfet_06v0 w=10u l=1u
vd22 d22 0 1.5
vg22 g22 0 4
vb22 b22 0 0
x35 d35 g35 0 b35 nfet_06v0 w=10u l=1u
vd35 d35 0 3
vg35 g35 0 4
vb35 b35 0 0
x48 d48 g48 0 b48 nfet_06v0 w=10u l=1u
vd48 d48 0 4.5
vg48 g48 0 4
vb48 b48 0 0
x61 d61 g61 0 b61 nfet_06v0 w=10u l=1u
vd61 d61 0 6
vg61 g61 0 4
vb61 b61 0 0
x74 d74 g74 0 b74 nfet_06v0 w=10u l=1u
vd74 d74 0 0
vg74 g74 0 4
vb74 b74 0 -3
x87 d87 g87 0 b87 nfet_06v0 w=10u l=1u
vd87 d87 0 1.5
vg87 g87 0 4
vb87 b87 0 -3
x100 d100 g100 0 b100 nfet_06v0 w=10u l=1u
vd100 d100 0 3
vg100 g100 0 4
vb100 b100 0 -3
x113 d113 g113 0 b113 nfet_06v0 w=10u l=1u
vd113 d113 0 4.5
vg113 g113 0 4
vb113 b113 0 -3
x126 d126 g126 0 b126 nfet_06v0 w=10u l=1u
vd126 d126 0 6
vg126 g126 0 4
vb126 b126 0 -3
x139 d139 g139 0 b139 nfet_06v0 w=10u l=1u
vd139 d139 0 0
vg139 g139 0 4
vb139 b139 0 -6
x152 d152 g152 0 b152 nfet_06v0 w=10u l=1u
vd152 d152 0 1.5
vg152 g152 0 4
vb152 b152 0 -6
x165 d165 g165 0 b165 nfet_06v0 w=10u l=1u
vd165 d165 0 3
vg165 g165 0 4
vb165 b165 0 -6
x178 d178 g178 0 b178 nfet_06v0 w=10u l=1u
vd178 d178 0 4.5
vg178 g178 0 4
vb178 b178 0 -6
x191 d191 g191 0 b191 nfet_06v0 w=10u l=1u
vd191 d191 0 6
vg191 g191 0 4
vb191 b191 0 -6
