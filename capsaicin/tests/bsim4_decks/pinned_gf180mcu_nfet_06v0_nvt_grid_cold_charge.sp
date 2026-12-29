* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_06v0_nvt_grid_cold.sp.
* reltol: 1e-3
* observe: @m.x1.m0[qg] @m.x1.m0[qd] @m.x1.m0[qs] @m.x1.m0[qb] @m.x1.m0[cgg] @m.x1.m0[cgd] @m.x1.m0[cdg] @m.x1.m0[cdd] @m.x1.m0[cbg] @m.x1.m0[cbd] @m.x14.m0[qg] @m.x14.m0[qd] @m.x14.m0[qs] @m.x14.m0[qb] @m.x14.m0[cgg] @m.x14.m0[cgd] @m.x14.m0[cdg] @m.x14.m0[cdd] @m.x14.m0[cbg] @m.x14.m0[cbd] @m.x27.m0[qg] @m.x27.m0[qd] @m.x27.m0[qs] @m.x27.m0[qb] @m.x27.m0[cgg] @m.x27.m0[cgd] @m.x27.m0[cdg] @m.x27.m0[cdd] @m.x27.m0[cbg] @m.x27.m0[cbd] @m.x40.m0[qg] @m.x40.m0[qd] @m.x40.m0[qs] @m.x40.m0[qb] @m.x40.m0[cgg] @m.x40.m0[cgd] @m.x40.m0[cdg] @m.x40.m0[cdd] @m.x40.m0[cbg] @m.x40.m0[cbd] @m.x53.m0[qg] @m.x53.m0[qd] @m.x53.m0[qs] @m.x53.m0[qb] @m.x53.m0[cgg] @m.x53.m0[cgd] @m.x53.m0[cdg] @m.x53.m0[cdd] @m.x53.m0[cbg] @m.x53.m0[cbd] @m.x66.m0[qg] @m.x66.m0[qd] @m.x66.m0[qs] @m.x66.m0[qb] @m.x66.m0[cgg] @m.x66.m0[cgd] @m.x66.m0[cdg] @m.x66.m0[cdd] @m.x66.m0[cbg] @m.x66.m0[cbd] @m.x79.m0[qg] @m.x79.m0[qd] @m.x79.m0[qs] @m.x79.m0[qb] @m.x79.m0[cgg] @m.x79.m0[cgd] @m.x79.m0[cdg] @m.x79.m0[cdd] @m.x79.m0[cbg] @m.x79.m0[cbd] @m.x92.m0[qg] @m.x92.m0[qd] @m.x92.m0[qs] @m.x92.m0[qb] @m.x92.m0[cgg] @m.x92.m0[cgd] @m.x92.m0[cdg] @m.x92.m0[cdd] @m.x92.m0[cbg] @m.x92.m0[cbd] @m.x105.m0[qg] @m.x105.m0[qd] @m.x105.m0[qs] @m.x105.m0[qb] @m.x105.m0[cgg] @m.x105.m0[cgd] @m.x105.m0[cdg] @m.x105.m0[cdd] @m.x105.m0[cbg] @m.x105.m0[cbd] @m.x118.m0[qg] @m.x118.m0[qd] @m.x118.m0[qs] @m.x118.m0[qb] @m.x118.m0[cgg] @m.x118.m0[cgd] @m.x118.m0[cdg] @m.x118.m0[cdd] @m.x118.m0[cbg] @m.x118.m0[cbd] @m.x131.m0[qg] @m.x131.m0[qd] @m.x131.m0[qs] @m.x131.m0[qb] @m.x131.m0[cgg] @m.x131.m0[cgd] @m.x131.m0[cdg] @m.x131.m0[cdd] @m.x131.m0[cbg] @m.x131.m0[cbd] @m.x144.m0[qg] @m.x144.m0[qd] @m.x144.m0[qs] @m.x144.m0[qb] @m.x144.m0[cgg] @m.x144.m0[cgd] @m.x144.m0[cdg] @m.x144.m0[cdd] @m.x144.m0[cbg] @m.x144.m0[cbd] @m.x157.m0[qg] @m.x157.m0[qd] @m.x157.m0[qs] @m.x157.m0[qb] @m.x157.m0[cgg] @m.x157.m0[cgd] @m.x157.m0[cdg] @m.x157.m0[cdd] @m.x157.m0[cbg] @m.x157.m0[cbd] @m.x170.m0[qg] @m.x170.m0[qd] @m.x170.m0[qs] @m.x170.m0[qb] @m.x170.m0[cgg] @m.x170.m0[cgd] @m.x170.m0[cdg] @m.x170.m0[cdd] @m.x170.m0[cbg] @m.x170.m0[cbd] @m.x183.m0[qg] @m.x183.m0[qd] @m.x183.m0[qs] @m.x183.m0[qb] @m.x183.m0[cgg] @m.x183.m0[cgd] @m.x183.m0[cdg] @m.x183.m0[cdd] @m.x183.m0[cbg] @m.x183.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x1 d1 g1 0 b1 nfet_06v0_nvt w=10u l=1.8u
vd1 d1 0 0
vg1 g1 0 0
vb1 b1 0 0
x14 d14 g14 0 b14 nfet_06v0_nvt w=10u l=1.8u
vd14 d14 0 1.5
vg14 g14 0 0
vb14 b14 0 0
x27 d27 g27 0 b27 nfet_06v0_nvt w=10u l=1.8u
vd27 d27 0 3
vg27 g27 0 0
vb27 b27 0 0
x40 d40 g40 0 b40 nfet_06v0_nvt w=10u l=1.8u
vd40 d40 0 4.5
vg40 g40 0 0
vb40 b40 0 0
x53 d53 g53 0 b53 nfet_06v0_nvt w=10u l=1.8u
vd53 d53 0 6
vg53 g53 0 0
vb53 b53 0 0
x66 d66 g66 0 b66 nfet_06v0_nvt w=10u l=1.8u
vd66 d66 0 0
vg66 g66 0 0
vb66 b66 0 -3
x79 d79 g79 0 b79 nfet_06v0_nvt w=10u l=1.8u
vd79 d79 0 1.5
vg79 g79 0 0
vb79 b79 0 -3
x92 d92 g92 0 b92 nfet_06v0_nvt w=10u l=1.8u
vd92 d92 0 3
vg92 g92 0 0
vb92 b92 0 -3
x105 d105 g105 0 b105 nfet_06v0_nvt w=10u l=1.8u
vd105 d105 0 4.5
vg105 g105 0 0
vb105 b105 0 -3
x118 d118 g118 0 b118 nfet_06v0_nvt w=10u l=1.8u
vd118 d118 0 6
vg118 g118 0 0
vb118 b118 0 -3
x131 d131 g131 0 b131 nfet_06v0_nvt w=10u l=1.8u
vd131 d131 0 0
vg131 g131 0 0
vb131 b131 0 -6
x144 d144 g144 0 b144 nfet_06v0_nvt w=10u l=1.8u
vd144 d144 0 1.5
vg144 g144 0 0
vb144 b144 0 -6
x157 d157 g157 0 b157 nfet_06v0_nvt w=10u l=1.8u
vd157 d157 0 3
vg157 g157 0 0
vb157 b157 0 -6
x170 d170 g170 0 b170 nfet_06v0_nvt w=10u l=1.8u
vd170 d170 0 4.5
vg170 g170 0 0
vb170 b170 0 -6
x183 d183 g183 0 b183 nfet_06v0_nvt w=10u l=1.8u
vd183 d183 0 6
vg183 g183 0 0
vb183 b183 0 -6
