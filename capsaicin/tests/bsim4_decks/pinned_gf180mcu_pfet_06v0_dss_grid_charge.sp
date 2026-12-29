* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_06v0_dss_grid.sp.
* reltol: 1e-3
* observe: @m.x5.m0[qg] @m.x5.m0[qd] @m.x5.m0[qs] @m.x5.m0[qb] @m.x5.m0[cgg] @m.x5.m0[cgd] @m.x5.m0[cdg] @m.x5.m0[cdd] @m.x5.m0[cbg] @m.x5.m0[cbd] @m.x18.m0[qg] @m.x18.m0[qd] @m.x18.m0[qs] @m.x18.m0[qb] @m.x18.m0[cgg] @m.x18.m0[cgd] @m.x18.m0[cdg] @m.x18.m0[cdd] @m.x18.m0[cbg] @m.x18.m0[cbd] @m.x31.m0[qg] @m.x31.m0[qd] @m.x31.m0[qs] @m.x31.m0[qb] @m.x31.m0[cgg] @m.x31.m0[cgd] @m.x31.m0[cdg] @m.x31.m0[cdd] @m.x31.m0[cbg] @m.x31.m0[cbd] @m.x44.m0[qg] @m.x44.m0[qd] @m.x44.m0[qs] @m.x44.m0[qb] @m.x44.m0[cgg] @m.x44.m0[cgd] @m.x44.m0[cdg] @m.x44.m0[cdd] @m.x44.m0[cbg] @m.x44.m0[cbd] @m.x57.m0[qg] @m.x57.m0[qd] @m.x57.m0[qs] @m.x57.m0[qb] @m.x57.m0[cgg] @m.x57.m0[cgd] @m.x57.m0[cdg] @m.x57.m0[cdd] @m.x57.m0[cbg] @m.x57.m0[cbd] @m.x70.m0[qg] @m.x70.m0[qd] @m.x70.m0[qs] @m.x70.m0[qb] @m.x70.m0[cgg] @m.x70.m0[cgd] @m.x70.m0[cdg] @m.x70.m0[cdd] @m.x70.m0[cbg] @m.x70.m0[cbd] @m.x83.m0[qg] @m.x83.m0[qd] @m.x83.m0[qs] @m.x83.m0[qb] @m.x83.m0[cgg] @m.x83.m0[cgd] @m.x83.m0[cdg] @m.x83.m0[cdd] @m.x83.m0[cbg] @m.x83.m0[cbd] @m.x96.m0[qg] @m.x96.m0[qd] @m.x96.m0[qs] @m.x96.m0[qb] @m.x96.m0[cgg] @m.x96.m0[cgd] @m.x96.m0[cdg] @m.x96.m0[cdd] @m.x96.m0[cbg] @m.x96.m0[cbd] @m.x109.m0[qg] @m.x109.m0[qd] @m.x109.m0[qs] @m.x109.m0[qb] @m.x109.m0[cgg] @m.x109.m0[cgd] @m.x109.m0[cdg] @m.x109.m0[cdd] @m.x109.m0[cbg] @m.x109.m0[cbd] @m.x122.m0[qg] @m.x122.m0[qd] @m.x122.m0[qs] @m.x122.m0[qb] @m.x122.m0[cgg] @m.x122.m0[cgd] @m.x122.m0[cdg] @m.x122.m0[cdd] @m.x122.m0[cbg] @m.x122.m0[cbd] @m.x135.m0[qg] @m.x135.m0[qd] @m.x135.m0[qs] @m.x135.m0[qb] @m.x135.m0[cgg] @m.x135.m0[cgd] @m.x135.m0[cdg] @m.x135.m0[cdd] @m.x135.m0[cbg] @m.x135.m0[cbd] @m.x148.m0[qg] @m.x148.m0[qd] @m.x148.m0[qs] @m.x148.m0[qb] @m.x148.m0[cgg] @m.x148.m0[cgd] @m.x148.m0[cdg] @m.x148.m0[cdd] @m.x148.m0[cbg] @m.x148.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x5 d5 g5 0 b5 pfet_06v0_dss w=10u l=0.5u
vd5 d5 0 -1.5
vg5 g5 0 -2
vb5 b5 0 0
x18 d18 g18 0 b18 pfet_06v0_dss w=10u l=0.5u
vd18 d18 0 -3
vg18 g18 0 -2
vb18 b18 0 0
x31 d31 g31 0 b31 pfet_06v0_dss w=10u l=0.5u
vd31 d31 0 -4.5
vg31 g31 0 -2
vb31 b31 0 0
x44 d44 g44 0 b44 pfet_06v0_dss w=10u l=0.5u
vd44 d44 0 -6
vg44 g44 0 -2
vb44 b44 0 0
x57 d57 g57 0 b57 pfet_06v0_dss w=10u l=0.5u
vd57 d57 0 -1.5
vg57 g57 0 -2
vb57 b57 0 3
x70 d70 g70 0 b70 pfet_06v0_dss w=10u l=0.5u
vd70 d70 0 -3
vg70 g70 0 -2
vb70 b70 0 3
x83 d83 g83 0 b83 pfet_06v0_dss w=10u l=0.5u
vd83 d83 0 -4.5
vg83 g83 0 -2
vb83 b83 0 3
x96 d96 g96 0 b96 pfet_06v0_dss w=10u l=0.5u
vd96 d96 0 -6
vg96 g96 0 -2
vb96 b96 0 3
x109 d109 g109 0 b109 pfet_06v0_dss w=10u l=0.5u
vd109 d109 0 -1.5
vg109 g109 0 -2
vb109 b109 0 6
x122 d122 g122 0 b122 pfet_06v0_dss w=10u l=0.5u
vd122 d122 0 -3
vg122 g122 0 -2
vb122 b122 0 6
x135 d135 g135 0 b135 pfet_06v0_dss w=10u l=0.5u
vd135 d135 0 -4.5
vg135 g135 0 -2
vb135 b135 0 6
x148 d148 g148 0 b148 pfet_06v0_dss w=10u l=0.5u
vd148 d148 0 -6
vg148 g148 0 -2
vb148 b148 0 6
