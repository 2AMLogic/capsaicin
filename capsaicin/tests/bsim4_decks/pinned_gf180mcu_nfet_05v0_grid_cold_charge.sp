* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_05v0_grid_cold.sp.
* reltol: 1e-3
* observe: @m.x6.m0[qg] @m.x6.m0[qd] @m.x6.m0[qs] @m.x6.m0[qb] @m.x6.m0[cgg] @m.x6.m0[cgd] @m.x6.m0[cdg] @m.x6.m0[cdd] @m.x6.m0[cbg] @m.x6.m0[cbd] @m.x19.m0[qg] @m.x19.m0[qd] @m.x19.m0[qs] @m.x19.m0[qb] @m.x19.m0[cgg] @m.x19.m0[cgd] @m.x19.m0[cdg] @m.x19.m0[cdd] @m.x19.m0[cbg] @m.x19.m0[cbd] @m.x32.m0[qg] @m.x32.m0[qd] @m.x32.m0[qs] @m.x32.m0[qb] @m.x32.m0[cgg] @m.x32.m0[cgd] @m.x32.m0[cdg] @m.x32.m0[cdd] @m.x32.m0[cbg] @m.x32.m0[cbd] @m.x45.m0[qg] @m.x45.m0[qd] @m.x45.m0[qs] @m.x45.m0[qb] @m.x45.m0[cgg] @m.x45.m0[cgd] @m.x45.m0[cdg] @m.x45.m0[cdd] @m.x45.m0[cbg] @m.x45.m0[cbd] @m.x58.m0[qg] @m.x58.m0[qd] @m.x58.m0[qs] @m.x58.m0[qb] @m.x58.m0[cgg] @m.x58.m0[cgd] @m.x58.m0[cdg] @m.x58.m0[cdd] @m.x58.m0[cbg] @m.x58.m0[cbd] @m.x71.m0[qg] @m.x71.m0[qd] @m.x71.m0[qs] @m.x71.m0[qb] @m.x71.m0[cgg] @m.x71.m0[cgd] @m.x71.m0[cdg] @m.x71.m0[cdd] @m.x71.m0[cbg] @m.x71.m0[cbd] @m.x84.m0[qg] @m.x84.m0[qd] @m.x84.m0[qs] @m.x84.m0[qb] @m.x84.m0[cgg] @m.x84.m0[cgd] @m.x84.m0[cdg] @m.x84.m0[cdd] @m.x84.m0[cbg] @m.x84.m0[cbd] @m.x97.m0[qg] @m.x97.m0[qd] @m.x97.m0[qs] @m.x97.m0[qb] @m.x97.m0[cgg] @m.x97.m0[cgd] @m.x97.m0[cdg] @m.x97.m0[cdd] @m.x97.m0[cbg] @m.x97.m0[cbd] @m.x110.m0[qg] @m.x110.m0[qd] @m.x110.m0[qs] @m.x110.m0[qb] @m.x110.m0[cgg] @m.x110.m0[cgd] @m.x110.m0[cdg] @m.x110.m0[cdd] @m.x110.m0[cbg] @m.x110.m0[cbd] @m.x123.m0[qg] @m.x123.m0[qd] @m.x123.m0[qs] @m.x123.m0[qb] @m.x123.m0[cgg] @m.x123.m0[cgd] @m.x123.m0[cdg] @m.x123.m0[cdd] @m.x123.m0[cbg] @m.x123.m0[cbd] @m.x136.m0[qg] @m.x136.m0[qd] @m.x136.m0[qs] @m.x136.m0[qb] @m.x136.m0[cgg] @m.x136.m0[cgd] @m.x136.m0[cdg] @m.x136.m0[cdd] @m.x136.m0[cbg] @m.x136.m0[cbd] @m.x149.m0[qg] @m.x149.m0[qd] @m.x149.m0[qs] @m.x149.m0[qb] @m.x149.m0[cgg] @m.x149.m0[cgd] @m.x149.m0[cdg] @m.x149.m0[cdd] @m.x149.m0[cbg] @m.x149.m0[cbd] @m.x162.m0[qg] @m.x162.m0[qd] @m.x162.m0[qs] @m.x162.m0[qb] @m.x162.m0[cgg] @m.x162.m0[cgd] @m.x162.m0[cdg] @m.x162.m0[cdd] @m.x162.m0[cbg] @m.x162.m0[cbd] @m.x175.m0[qg] @m.x175.m0[qd] @m.x175.m0[qs] @m.x175.m0[qb] @m.x175.m0[cgg] @m.x175.m0[cgd] @m.x175.m0[cdg] @m.x175.m0[cdd] @m.x175.m0[cbg] @m.x175.m0[cbd] @m.x188.m0[qg] @m.x188.m0[qd] @m.x188.m0[qs] @m.x188.m0[qb] @m.x188.m0[cgg] @m.x188.m0[cgd] @m.x188.m0[cdg] @m.x188.m0[cdd] @m.x188.m0[cbg] @m.x188.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x6 d6 g6 0 b6 nfet_05v0 w=1u l=0.6u
vd6 d6 0 0
vg6 g6 0 2.083333333
vb6 b6 0 0
x19 d19 g19 0 b19 nfet_05v0 w=1u l=0.6u
vd19 d19 0 1.25
vg19 g19 0 2.083333333
vb19 b19 0 0
x32 d32 g32 0 b32 nfet_05v0 w=1u l=0.6u
vd32 d32 0 2.5
vg32 g32 0 2.083333333
vb32 b32 0 0
x45 d45 g45 0 b45 nfet_05v0 w=1u l=0.6u
vd45 d45 0 3.75
vg45 g45 0 2.083333333
vb45 b45 0 0
x58 d58 g58 0 b58 nfet_05v0 w=1u l=0.6u
vd58 d58 0 5
vg58 g58 0 2.083333333
vb58 b58 0 0
x71 d71 g71 0 b71 nfet_05v0 w=1u l=0.6u
vd71 d71 0 0
vg71 g71 0 2.083333333
vb71 b71 0 -2.5
x84 d84 g84 0 b84 nfet_05v0 w=1u l=0.6u
vd84 d84 0 1.25
vg84 g84 0 2.083333333
vb84 b84 0 -2.5
x97 d97 g97 0 b97 nfet_05v0 w=1u l=0.6u
vd97 d97 0 2.5
vg97 g97 0 2.083333333
vb97 b97 0 -2.5
x110 d110 g110 0 b110 nfet_05v0 w=1u l=0.6u
vd110 d110 0 3.75
vg110 g110 0 2.083333333
vb110 b110 0 -2.5
x123 d123 g123 0 b123 nfet_05v0 w=1u l=0.6u
vd123 d123 0 5
vg123 g123 0 2.083333333
vb123 b123 0 -2.5
x136 d136 g136 0 b136 nfet_05v0 w=1u l=0.6u
vd136 d136 0 0
vg136 g136 0 2.083333333
vb136 b136 0 -5
x149 d149 g149 0 b149 nfet_05v0 w=1u l=0.6u
vd149 d149 0 1.25
vg149 g149 0 2.083333333
vb149 b149 0 -5
x162 d162 g162 0 b162 nfet_05v0 w=1u l=0.6u
vd162 d162 0 2.5
vg162 g162 0 2.083333333
vb162 b162 0 -5
x175 d175 g175 0 b175 nfet_05v0 w=1u l=0.6u
vd175 d175 0 3.75
vg175 g175 0 2.083333333
vb175 b175 0 -5
x188 d188 g188 0 b188 nfet_05v0 w=1u l=0.6u
vd188 d188 0 5
vg188 g188 0 2.083333333
vb188 b188 0 -5
