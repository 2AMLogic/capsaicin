* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_06v0_dss_grid_ss.sp.
* reltol: 1e-3
* observe: @m.x11.m0[qg] @m.x11.m0[qd] @m.x11.m0[qs] @m.x11.m0[qb] @m.x11.m0[cgg] @m.x11.m0[cgd] @m.x11.m0[cdg] @m.x11.m0[cdd] @m.x11.m0[cbg] @m.x11.m0[cbd] @m.x24.m0[qg] @m.x24.m0[qd] @m.x24.m0[qs] @m.x24.m0[qb] @m.x24.m0[cgg] @m.x24.m0[cgd] @m.x24.m0[cdg] @m.x24.m0[cdd] @m.x24.m0[cbg] @m.x24.m0[cbd] @m.x37.m0[qg] @m.x37.m0[qd] @m.x37.m0[qs] @m.x37.m0[qb] @m.x37.m0[cgg] @m.x37.m0[cgd] @m.x37.m0[cdg] @m.x37.m0[cdd] @m.x37.m0[cbg] @m.x37.m0[cbd] @m.x50.m0[qg] @m.x50.m0[qd] @m.x50.m0[qs] @m.x50.m0[qb] @m.x50.m0[cgg] @m.x50.m0[cgd] @m.x50.m0[cdg] @m.x50.m0[cdd] @m.x50.m0[cbg] @m.x50.m0[cbd] @m.x63.m0[qg] @m.x63.m0[qd] @m.x63.m0[qs] @m.x63.m0[qb] @m.x63.m0[cgg] @m.x63.m0[cgd] @m.x63.m0[cdg] @m.x63.m0[cdd] @m.x63.m0[cbg] @m.x63.m0[cbd] @m.x76.m0[qg] @m.x76.m0[qd] @m.x76.m0[qs] @m.x76.m0[qb] @m.x76.m0[cgg] @m.x76.m0[cgd] @m.x76.m0[cdg] @m.x76.m0[cdd] @m.x76.m0[cbg] @m.x76.m0[cbd] @m.x89.m0[qg] @m.x89.m0[qd] @m.x89.m0[qs] @m.x89.m0[qb] @m.x89.m0[cgg] @m.x89.m0[cgd] @m.x89.m0[cdg] @m.x89.m0[cdd] @m.x89.m0[cbg] @m.x89.m0[cbd] @m.x102.m0[qg] @m.x102.m0[qd] @m.x102.m0[qs] @m.x102.m0[qb] @m.x102.m0[cgg] @m.x102.m0[cgd] @m.x102.m0[cdg] @m.x102.m0[cdd] @m.x102.m0[cbg] @m.x102.m0[cbd] @m.x115.m0[qg] @m.x115.m0[qd] @m.x115.m0[qs] @m.x115.m0[qb] @m.x115.m0[cgg] @m.x115.m0[cgd] @m.x115.m0[cdg] @m.x115.m0[cdd] @m.x115.m0[cbg] @m.x115.m0[cbd] @m.x128.m0[qg] @m.x128.m0[qd] @m.x128.m0[qs] @m.x128.m0[qb] @m.x128.m0[cgg] @m.x128.m0[cgd] @m.x128.m0[cdg] @m.x128.m0[cdd] @m.x128.m0[cbg] @m.x128.m0[cbd] @m.x141.m0[qg] @m.x141.m0[qd] @m.x141.m0[qs] @m.x141.m0[qb] @m.x141.m0[cgg] @m.x141.m0[cgd] @m.x141.m0[cdg] @m.x141.m0[cdd] @m.x141.m0[cbg] @m.x141.m0[cbd] @m.x154.m0[qg] @m.x154.m0[qd] @m.x154.m0[qs] @m.x154.m0[qb] @m.x154.m0[cgg] @m.x154.m0[cgd] @m.x154.m0[cdg] @m.x154.m0[cdd] @m.x154.m0[cbg] @m.x154.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" ss
.temp 27
x11 d11 g11 0 b11 pfet_06v0_dss w=10u l=0.5u
vd11 d11 0 -1.5
vg11 g11 0 -5
vb11 b11 0 0
x24 d24 g24 0 b24 pfet_06v0_dss w=10u l=0.5u
vd24 d24 0 -3
vg24 g24 0 -5
vb24 b24 0 0
x37 d37 g37 0 b37 pfet_06v0_dss w=10u l=0.5u
vd37 d37 0 -4.5
vg37 g37 0 -5
vb37 b37 0 0
x50 d50 g50 0 b50 pfet_06v0_dss w=10u l=0.5u
vd50 d50 0 -6
vg50 g50 0 -5
vb50 b50 0 0
x63 d63 g63 0 b63 pfet_06v0_dss w=10u l=0.5u
vd63 d63 0 -1.5
vg63 g63 0 -5
vb63 b63 0 3
x76 d76 g76 0 b76 pfet_06v0_dss w=10u l=0.5u
vd76 d76 0 -3
vg76 g76 0 -5
vb76 b76 0 3
x89 d89 g89 0 b89 pfet_06v0_dss w=10u l=0.5u
vd89 d89 0 -4.5
vg89 g89 0 -5
vb89 b89 0 3
x102 d102 g102 0 b102 pfet_06v0_dss w=10u l=0.5u
vd102 d102 0 -6
vg102 g102 0 -5
vb102 b102 0 3
x115 d115 g115 0 b115 pfet_06v0_dss w=10u l=0.5u
vd115 d115 0 -1.5
vg115 g115 0 -5
vb115 b115 0 6
x128 d128 g128 0 b128 pfet_06v0_dss w=10u l=0.5u
vd128 d128 0 -3
vg128 g128 0 -5
vb128 b128 0 6
x141 d141 g141 0 b141 pfet_06v0_dss w=10u l=0.5u
vd141 d141 0 -4.5
vg141 g141 0 -5
vb141 b141 0 6
x154 d154 g154 0 b154 pfet_06v0_dss w=10u l=0.5u
vd154 d154 0 -6
vg154 g154 0 -5
vb154 b154 0 6
