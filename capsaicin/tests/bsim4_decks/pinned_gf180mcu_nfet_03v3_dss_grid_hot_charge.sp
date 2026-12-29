* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_03v3_dss_grid_hot.sp.
* reltol: 1e-3
* observe: @m.x8.m0[qg] @m.x8.m0[qd] @m.x8.m0[qs] @m.x8.m0[qb] @m.x8.m0[cgg] @m.x8.m0[cgd] @m.x8.m0[cdg] @m.x8.m0[cdd] @m.x8.m0[cbg] @m.x8.m0[cbd] @m.x21.m0[qg] @m.x21.m0[qd] @m.x21.m0[qs] @m.x21.m0[qb] @m.x21.m0[cgg] @m.x21.m0[cgd] @m.x21.m0[cdg] @m.x21.m0[cdd] @m.x21.m0[cbg] @m.x21.m0[cbd] @m.x34.m0[qg] @m.x34.m0[qd] @m.x34.m0[qs] @m.x34.m0[qb] @m.x34.m0[cgg] @m.x34.m0[cgd] @m.x34.m0[cdg] @m.x34.m0[cdd] @m.x34.m0[cbg] @m.x34.m0[cbd] @m.x47.m0[qg] @m.x47.m0[qd] @m.x47.m0[qs] @m.x47.m0[qb] @m.x47.m0[cgg] @m.x47.m0[cgd] @m.x47.m0[cdg] @m.x47.m0[cdd] @m.x47.m0[cbg] @m.x47.m0[cbd] @m.x60.m0[qg] @m.x60.m0[qd] @m.x60.m0[qs] @m.x60.m0[qb] @m.x60.m0[cgg] @m.x60.m0[cgd] @m.x60.m0[cdg] @m.x60.m0[cdd] @m.x60.m0[cbg] @m.x60.m0[cbd] @m.x73.m0[qg] @m.x73.m0[qd] @m.x73.m0[qs] @m.x73.m0[qb] @m.x73.m0[cgg] @m.x73.m0[cgd] @m.x73.m0[cdg] @m.x73.m0[cdd] @m.x73.m0[cbg] @m.x73.m0[cbd] @m.x86.m0[qg] @m.x86.m0[qd] @m.x86.m0[qs] @m.x86.m0[qb] @m.x86.m0[cgg] @m.x86.m0[cgd] @m.x86.m0[cdg] @m.x86.m0[cdd] @m.x86.m0[cbg] @m.x86.m0[cbd] @m.x99.m0[qg] @m.x99.m0[qd] @m.x99.m0[qs] @m.x99.m0[qb] @m.x99.m0[cgg] @m.x99.m0[cgd] @m.x99.m0[cdg] @m.x99.m0[cdd] @m.x99.m0[cbg] @m.x99.m0[cbd] @m.x112.m0[qg] @m.x112.m0[qd] @m.x112.m0[qs] @m.x112.m0[qb] @m.x112.m0[cgg] @m.x112.m0[cgd] @m.x112.m0[cdg] @m.x112.m0[cdd] @m.x112.m0[cbg] @m.x112.m0[cbd] @m.x125.m0[qg] @m.x125.m0[qd] @m.x125.m0[qs] @m.x125.m0[qb] @m.x125.m0[cgg] @m.x125.m0[cgd] @m.x125.m0[cdg] @m.x125.m0[cdd] @m.x125.m0[cbg] @m.x125.m0[cbd] @m.x138.m0[qg] @m.x138.m0[qd] @m.x138.m0[qs] @m.x138.m0[qb] @m.x138.m0[cgg] @m.x138.m0[cgd] @m.x138.m0[cdg] @m.x138.m0[cdd] @m.x138.m0[cbg] @m.x138.m0[cbd] @m.x151.m0[qg] @m.x151.m0[qd] @m.x151.m0[qs] @m.x151.m0[qb] @m.x151.m0[cgg] @m.x151.m0[cgd] @m.x151.m0[cdg] @m.x151.m0[cdd] @m.x151.m0[cbg] @m.x151.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 125
x8 d8 g8 0 b8 nfet_03v3_dss w=10u l=0.28u
vd8 d8 0 0.825
vg8 g8 0 1.925
vb8 b8 0 0
x21 d21 g21 0 b21 nfet_03v3_dss w=10u l=0.28u
vd21 d21 0 1.65
vg21 g21 0 1.925
vb21 b21 0 0
x34 d34 g34 0 b34 nfet_03v3_dss w=10u l=0.28u
vd34 d34 0 2.475
vg34 g34 0 1.925
vb34 b34 0 0
x47 d47 g47 0 b47 nfet_03v3_dss w=10u l=0.28u
vd47 d47 0 3.3
vg47 g47 0 1.925
vb47 b47 0 0
x60 d60 g60 0 b60 nfet_03v3_dss w=10u l=0.28u
vd60 d60 0 0.825
vg60 g60 0 1.925
vb60 b60 0 -1.65
x73 d73 g73 0 b73 nfet_03v3_dss w=10u l=0.28u
vd73 d73 0 1.65
vg73 g73 0 1.925
vb73 b73 0 -1.65
x86 d86 g86 0 b86 nfet_03v3_dss w=10u l=0.28u
vd86 d86 0 2.475
vg86 g86 0 1.925
vb86 b86 0 -1.65
x99 d99 g99 0 b99 nfet_03v3_dss w=10u l=0.28u
vd99 d99 0 3.3
vg99 g99 0 1.925
vb99 b99 0 -1.65
x112 d112 g112 0 b112 nfet_03v3_dss w=10u l=0.28u
vd112 d112 0 0.825
vg112 g112 0 1.925
vb112 b112 0 -3.3
x125 d125 g125 0 b125 nfet_03v3_dss w=10u l=0.28u
vd125 d125 0 1.65
vg125 g125 0 1.925
vb125 b125 0 -3.3
x138 d138 g138 0 b138 nfet_03v3_dss w=10u l=0.28u
vd138 d138 0 2.475
vg138 g138 0 1.925
vb138 b138 0 -3.3
x151 d151 g151 0 b151 nfet_03v3_dss w=10u l=0.28u
vd151 d151 0 3.3
vg151 g151 0 1.925
vb151 b151 0 -3.3
