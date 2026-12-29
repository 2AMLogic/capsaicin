* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_06v0_nvt_grid_ff.sp.
* reltol: 1e-3
* observe: @m.x2.m0[qg] @m.x2.m0[qd] @m.x2.m0[qs] @m.x2.m0[qb] @m.x2.m0[cgg] @m.x2.m0[cgd] @m.x2.m0[cdg] @m.x2.m0[cdd] @m.x2.m0[cbg] @m.x2.m0[cbd] @m.x15.m0[qg] @m.x15.m0[qd] @m.x15.m0[qs] @m.x15.m0[qb] @m.x15.m0[cgg] @m.x15.m0[cgd] @m.x15.m0[cdg] @m.x15.m0[cdd] @m.x15.m0[cbg] @m.x15.m0[cbd] @m.x28.m0[qg] @m.x28.m0[qd] @m.x28.m0[qs] @m.x28.m0[qb] @m.x28.m0[cgg] @m.x28.m0[cgd] @m.x28.m0[cdg] @m.x28.m0[cdd] @m.x28.m0[cbg] @m.x28.m0[cbd] @m.x41.m0[qg] @m.x41.m0[qd] @m.x41.m0[qs] @m.x41.m0[qb] @m.x41.m0[cgg] @m.x41.m0[cgd] @m.x41.m0[cdg] @m.x41.m0[cdd] @m.x41.m0[cbg] @m.x41.m0[cbd] @m.x54.m0[qg] @m.x54.m0[qd] @m.x54.m0[qs] @m.x54.m0[qb] @m.x54.m0[cgg] @m.x54.m0[cgd] @m.x54.m0[cdg] @m.x54.m0[cdd] @m.x54.m0[cbg] @m.x54.m0[cbd] @m.x67.m0[qg] @m.x67.m0[qd] @m.x67.m0[qs] @m.x67.m0[qb] @m.x67.m0[cgg] @m.x67.m0[cgd] @m.x67.m0[cdg] @m.x67.m0[cdd] @m.x67.m0[cbg] @m.x67.m0[cbd] @m.x80.m0[qg] @m.x80.m0[qd] @m.x80.m0[qs] @m.x80.m0[qb] @m.x80.m0[cgg] @m.x80.m0[cgd] @m.x80.m0[cdg] @m.x80.m0[cdd] @m.x80.m0[cbg] @m.x80.m0[cbd] @m.x93.m0[qg] @m.x93.m0[qd] @m.x93.m0[qs] @m.x93.m0[qb] @m.x93.m0[cgg] @m.x93.m0[cgd] @m.x93.m0[cdg] @m.x93.m0[cdd] @m.x93.m0[cbg] @m.x93.m0[cbd] @m.x106.m0[qg] @m.x106.m0[qd] @m.x106.m0[qs] @m.x106.m0[qb] @m.x106.m0[cgg] @m.x106.m0[cgd] @m.x106.m0[cdg] @m.x106.m0[cdd] @m.x106.m0[cbg] @m.x106.m0[cbd] @m.x119.m0[qg] @m.x119.m0[qd] @m.x119.m0[qs] @m.x119.m0[qb] @m.x119.m0[cgg] @m.x119.m0[cgd] @m.x119.m0[cdg] @m.x119.m0[cdd] @m.x119.m0[cbg] @m.x119.m0[cbd] @m.x132.m0[qg] @m.x132.m0[qd] @m.x132.m0[qs] @m.x132.m0[qb] @m.x132.m0[cgg] @m.x132.m0[cgd] @m.x132.m0[cdg] @m.x132.m0[cdd] @m.x132.m0[cbg] @m.x132.m0[cbd] @m.x145.m0[qg] @m.x145.m0[qd] @m.x145.m0[qs] @m.x145.m0[qb] @m.x145.m0[cgg] @m.x145.m0[cgd] @m.x145.m0[cdg] @m.x145.m0[cdd] @m.x145.m0[cbg] @m.x145.m0[cbd] @m.x158.m0[qg] @m.x158.m0[qd] @m.x158.m0[qs] @m.x158.m0[qb] @m.x158.m0[cgg] @m.x158.m0[cgd] @m.x158.m0[cdg] @m.x158.m0[cdd] @m.x158.m0[cbg] @m.x158.m0[cbd] @m.x171.m0[qg] @m.x171.m0[qd] @m.x171.m0[qs] @m.x171.m0[qb] @m.x171.m0[cgg] @m.x171.m0[cgd] @m.x171.m0[cdg] @m.x171.m0[cdd] @m.x171.m0[cbg] @m.x171.m0[cbd] @m.x184.m0[qg] @m.x184.m0[qd] @m.x184.m0[qs] @m.x184.m0[qb] @m.x184.m0[cgg] @m.x184.m0[cgd] @m.x184.m0[cdg] @m.x184.m0[cdd] @m.x184.m0[cbg] @m.x184.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" ff
.temp 27
x2 d2 g2 0 b2 nfet_06v0_nvt w=10u l=1.8u
vd2 d2 0 0
vg2 g2 0 0.5
vb2 b2 0 0
x15 d15 g15 0 b15 nfet_06v0_nvt w=10u l=1.8u
vd15 d15 0 1.5
vg15 g15 0 0.5
vb15 b15 0 0
x28 d28 g28 0 b28 nfet_06v0_nvt w=10u l=1.8u
vd28 d28 0 3
vg28 g28 0 0.5
vb28 b28 0 0
x41 d41 g41 0 b41 nfet_06v0_nvt w=10u l=1.8u
vd41 d41 0 4.5
vg41 g41 0 0.5
vb41 b41 0 0
x54 d54 g54 0 b54 nfet_06v0_nvt w=10u l=1.8u
vd54 d54 0 6
vg54 g54 0 0.5
vb54 b54 0 0
x67 d67 g67 0 b67 nfet_06v0_nvt w=10u l=1.8u
vd67 d67 0 0
vg67 g67 0 0.5
vb67 b67 0 -3
x80 d80 g80 0 b80 nfet_06v0_nvt w=10u l=1.8u
vd80 d80 0 1.5
vg80 g80 0 0.5
vb80 b80 0 -3
x93 d93 g93 0 b93 nfet_06v0_nvt w=10u l=1.8u
vd93 d93 0 3
vg93 g93 0 0.5
vb93 b93 0 -3
x106 d106 g106 0 b106 nfet_06v0_nvt w=10u l=1.8u
vd106 d106 0 4.5
vg106 g106 0 0.5
vb106 b106 0 -3
x119 d119 g119 0 b119 nfet_06v0_nvt w=10u l=1.8u
vd119 d119 0 6
vg119 g119 0 0.5
vb119 b119 0 -3
x132 d132 g132 0 b132 nfet_06v0_nvt w=10u l=1.8u
vd132 d132 0 0
vg132 g132 0 0.5
vb132 b132 0 -6
x145 d145 g145 0 b145 nfet_06v0_nvt w=10u l=1.8u
vd145 d145 0 1.5
vg145 g145 0 0.5
vb145 b145 0 -6
x158 d158 g158 0 b158 nfet_06v0_nvt w=10u l=1.8u
vd158 d158 0 3
vg158 g158 0 0.5
vb158 b158 0 -6
x171 d171 g171 0 b171 nfet_06v0_nvt w=10u l=1.8u
vd171 d171 0 4.5
vg171 g171 0 0.5
vb171 b171 0 -6
x184 d184 g184 0 b184 nfet_06v0_nvt w=10u l=1.8u
vd184 d184 0 6
vg184 g184 0 0.5
vb184 b184 0 -6
