* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_06v0_dss_grid_cold.sp.
* reltol: 1e-3
* observe: @m.x6.m0[qg] @m.x6.m0[qd] @m.x6.m0[qs] @m.x6.m0[qb] @m.x6.m0[cgg] @m.x6.m0[cgd] @m.x6.m0[cdg] @m.x6.m0[cdd] @m.x6.m0[cbg] @m.x6.m0[cbd] @m.x19.m0[qg] @m.x19.m0[qd] @m.x19.m0[qs] @m.x19.m0[qb] @m.x19.m0[cgg] @m.x19.m0[cgd] @m.x19.m0[cdg] @m.x19.m0[cdd] @m.x19.m0[cbg] @m.x19.m0[cbd] @m.x32.m0[qg] @m.x32.m0[qd] @m.x32.m0[qs] @m.x32.m0[qb] @m.x32.m0[cgg] @m.x32.m0[cgd] @m.x32.m0[cdg] @m.x32.m0[cdd] @m.x32.m0[cbg] @m.x32.m0[cbd] @m.x45.m0[qg] @m.x45.m0[qd] @m.x45.m0[qs] @m.x45.m0[qb] @m.x45.m0[cgg] @m.x45.m0[cgd] @m.x45.m0[cdg] @m.x45.m0[cdd] @m.x45.m0[cbg] @m.x45.m0[cbd] @m.x58.m0[qg] @m.x58.m0[qd] @m.x58.m0[qs] @m.x58.m0[qb] @m.x58.m0[cgg] @m.x58.m0[cgd] @m.x58.m0[cdg] @m.x58.m0[cdd] @m.x58.m0[cbg] @m.x58.m0[cbd] @m.x71.m0[qg] @m.x71.m0[qd] @m.x71.m0[qs] @m.x71.m0[qb] @m.x71.m0[cgg] @m.x71.m0[cgd] @m.x71.m0[cdg] @m.x71.m0[cdd] @m.x71.m0[cbg] @m.x71.m0[cbd] @m.x84.m0[qg] @m.x84.m0[qd] @m.x84.m0[qs] @m.x84.m0[qb] @m.x84.m0[cgg] @m.x84.m0[cgd] @m.x84.m0[cdg] @m.x84.m0[cdd] @m.x84.m0[cbg] @m.x84.m0[cbd] @m.x97.m0[qg] @m.x97.m0[qd] @m.x97.m0[qs] @m.x97.m0[qb] @m.x97.m0[cgg] @m.x97.m0[cgd] @m.x97.m0[cdg] @m.x97.m0[cdd] @m.x97.m0[cbg] @m.x97.m0[cbd] @m.x110.m0[qg] @m.x110.m0[qd] @m.x110.m0[qs] @m.x110.m0[qb] @m.x110.m0[cgg] @m.x110.m0[cgd] @m.x110.m0[cdg] @m.x110.m0[cdd] @m.x110.m0[cbg] @m.x110.m0[cbd] @m.x123.m0[qg] @m.x123.m0[qd] @m.x123.m0[qs] @m.x123.m0[qb] @m.x123.m0[cgg] @m.x123.m0[cgd] @m.x123.m0[cdg] @m.x123.m0[cdd] @m.x123.m0[cbg] @m.x123.m0[cbd] @m.x136.m0[qg] @m.x136.m0[qd] @m.x136.m0[qs] @m.x136.m0[qb] @m.x136.m0[cgg] @m.x136.m0[cgd] @m.x136.m0[cdg] @m.x136.m0[cdd] @m.x136.m0[cbg] @m.x136.m0[cbd] @m.x149.m0[qg] @m.x149.m0[qd] @m.x149.m0[qs] @m.x149.m0[qb] @m.x149.m0[cgg] @m.x149.m0[cgd] @m.x149.m0[cdg] @m.x149.m0[cdd] @m.x149.m0[cbg] @m.x149.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x6 d6 g6 0 b6 pfet_06v0_dss w=10u l=0.5u
vd6 d6 0 -1.5
vg6 g6 0 -2.5
vb6 b6 0 0
x19 d19 g19 0 b19 pfet_06v0_dss w=10u l=0.5u
vd19 d19 0 -3
vg19 g19 0 -2.5
vb19 b19 0 0
x32 d32 g32 0 b32 pfet_06v0_dss w=10u l=0.5u
vd32 d32 0 -4.5
vg32 g32 0 -2.5
vb32 b32 0 0
x45 d45 g45 0 b45 pfet_06v0_dss w=10u l=0.5u
vd45 d45 0 -6
vg45 g45 0 -2.5
vb45 b45 0 0
x58 d58 g58 0 b58 pfet_06v0_dss w=10u l=0.5u
vd58 d58 0 -1.5
vg58 g58 0 -2.5
vb58 b58 0 3
x71 d71 g71 0 b71 pfet_06v0_dss w=10u l=0.5u
vd71 d71 0 -3
vg71 g71 0 -2.5
vb71 b71 0 3
x84 d84 g84 0 b84 pfet_06v0_dss w=10u l=0.5u
vd84 d84 0 -4.5
vg84 g84 0 -2.5
vb84 b84 0 3
x97 d97 g97 0 b97 pfet_06v0_dss w=10u l=0.5u
vd97 d97 0 -6
vg97 g97 0 -2.5
vb97 b97 0 3
x110 d110 g110 0 b110 pfet_06v0_dss w=10u l=0.5u
vd110 d110 0 -1.5
vg110 g110 0 -2.5
vb110 b110 0 6
x123 d123 g123 0 b123 pfet_06v0_dss w=10u l=0.5u
vd123 d123 0 -3
vg123 g123 0 -2.5
vb123 b123 0 6
x136 d136 g136 0 b136 pfet_06v0_dss w=10u l=0.5u
vd136 d136 0 -4.5
vg136 g136 0 -2.5
vb136 b136 0 6
x149 d149 g149 0 b149 pfet_06v0_dss w=10u l=0.5u
vd149 d149 0 -6
vg149 g149 0 -2.5
vb149 b149 0 6
