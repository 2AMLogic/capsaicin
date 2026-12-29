* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_06v0_dss_grid_cold.sp.
* reltol: 1e-3
* observe: @m.x13.m0[qg] @m.x13.m0[qd] @m.x13.m0[qs] @m.x13.m0[qb] @m.x13.m0[cgg] @m.x13.m0[cgd] @m.x13.m0[cdg] @m.x13.m0[cdd] @m.x13.m0[cbg] @m.x13.m0[cbd] @m.x26.m0[qg] @m.x26.m0[qd] @m.x26.m0[qs] @m.x26.m0[qb] @m.x26.m0[cgg] @m.x26.m0[cgd] @m.x26.m0[cdg] @m.x26.m0[cdd] @m.x26.m0[cbg] @m.x26.m0[cbd] @m.x39.m0[qg] @m.x39.m0[qd] @m.x39.m0[qs] @m.x39.m0[qb] @m.x39.m0[cgg] @m.x39.m0[cgd] @m.x39.m0[cdg] @m.x39.m0[cdd] @m.x39.m0[cbg] @m.x39.m0[cbd] @m.x52.m0[qg] @m.x52.m0[qd] @m.x52.m0[qs] @m.x52.m0[qb] @m.x52.m0[cgg] @m.x52.m0[cgd] @m.x52.m0[cdg] @m.x52.m0[cdd] @m.x52.m0[cbg] @m.x52.m0[cbd] @m.x65.m0[qg] @m.x65.m0[qd] @m.x65.m0[qs] @m.x65.m0[qb] @m.x65.m0[cgg] @m.x65.m0[cgd] @m.x65.m0[cdg] @m.x65.m0[cdd] @m.x65.m0[cbg] @m.x65.m0[cbd] @m.x78.m0[qg] @m.x78.m0[qd] @m.x78.m0[qs] @m.x78.m0[qb] @m.x78.m0[cgg] @m.x78.m0[cgd] @m.x78.m0[cdg] @m.x78.m0[cdd] @m.x78.m0[cbg] @m.x78.m0[cbd] @m.x91.m0[qg] @m.x91.m0[qd] @m.x91.m0[qs] @m.x91.m0[qb] @m.x91.m0[cgg] @m.x91.m0[cgd] @m.x91.m0[cdg] @m.x91.m0[cdd] @m.x91.m0[cbg] @m.x91.m0[cbd] @m.x104.m0[qg] @m.x104.m0[qd] @m.x104.m0[qs] @m.x104.m0[qb] @m.x104.m0[cgg] @m.x104.m0[cgd] @m.x104.m0[cdg] @m.x104.m0[cdd] @m.x104.m0[cbg] @m.x104.m0[cbd] @m.x117.m0[qg] @m.x117.m0[qd] @m.x117.m0[qs] @m.x117.m0[qb] @m.x117.m0[cgg] @m.x117.m0[cgd] @m.x117.m0[cdg] @m.x117.m0[cdd] @m.x117.m0[cbg] @m.x117.m0[cbd] @m.x130.m0[qg] @m.x130.m0[qd] @m.x130.m0[qs] @m.x130.m0[qb] @m.x130.m0[cgg] @m.x130.m0[cgd] @m.x130.m0[cdg] @m.x130.m0[cdd] @m.x130.m0[cbg] @m.x130.m0[cbd] @m.x143.m0[qg] @m.x143.m0[qd] @m.x143.m0[qs] @m.x143.m0[qb] @m.x143.m0[cgg] @m.x143.m0[cgd] @m.x143.m0[cdg] @m.x143.m0[cdd] @m.x143.m0[cbg] @m.x143.m0[cbd] @m.x156.m0[qg] @m.x156.m0[qd] @m.x156.m0[qs] @m.x156.m0[qb] @m.x156.m0[cgg] @m.x156.m0[cgd] @m.x156.m0[cdg] @m.x156.m0[cdd] @m.x156.m0[cbg] @m.x156.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x13 d13 g13 0 b13 nfet_06v0_dss w=10u l=0.6u
vd13 d13 0 1.5
vg13 g13 0 6
vb13 b13 0 0
x26 d26 g26 0 b26 nfet_06v0_dss w=10u l=0.6u
vd26 d26 0 3
vg26 g26 0 6
vb26 b26 0 0
x39 d39 g39 0 b39 nfet_06v0_dss w=10u l=0.6u
vd39 d39 0 4.5
vg39 g39 0 6
vb39 b39 0 0
x52 d52 g52 0 b52 nfet_06v0_dss w=10u l=0.6u
vd52 d52 0 6
vg52 g52 0 6
vb52 b52 0 0
x65 d65 g65 0 b65 nfet_06v0_dss w=10u l=0.6u
vd65 d65 0 1.5
vg65 g65 0 6
vb65 b65 0 -3
x78 d78 g78 0 b78 nfet_06v0_dss w=10u l=0.6u
vd78 d78 0 3
vg78 g78 0 6
vb78 b78 0 -3
x91 d91 g91 0 b91 nfet_06v0_dss w=10u l=0.6u
vd91 d91 0 4.5
vg91 g91 0 6
vb91 b91 0 -3
x104 d104 g104 0 b104 nfet_06v0_dss w=10u l=0.6u
vd104 d104 0 6
vg104 g104 0 6
vb104 b104 0 -3
x117 d117 g117 0 b117 nfet_06v0_dss w=10u l=0.6u
vd117 d117 0 1.5
vg117 g117 0 6
vb117 b117 0 -6
x130 d130 g130 0 b130 nfet_06v0_dss w=10u l=0.6u
vd130 d130 0 3
vg130 g130 0 6
vb130 b130 0 -6
x143 d143 g143 0 b143 nfet_06v0_dss w=10u l=0.6u
vd143 d143 0 4.5
vg143 g143 0 6
vb143 b143 0 -6
x156 d156 g156 0 b156 nfet_06v0_dss w=10u l=0.6u
vd156 d156 0 6
vg156 g156 0 6
vb156 b156 0 -6
