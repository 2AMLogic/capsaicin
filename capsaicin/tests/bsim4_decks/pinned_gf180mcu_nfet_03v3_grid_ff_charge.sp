* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_nfet_03v3_grid_ff.sp.
* reltol: 1e-3
* observe: @m.x13.m0[qg] @m.x13.m0[qd] @m.x13.m0[qs] @m.x13.m0[qb] @m.x13.m0[cgg] @m.x13.m0[cgd] @m.x13.m0[cdg] @m.x13.m0[cdd] @m.x13.m0[cbg] @m.x13.m0[cbd] @m.x26.m0[qg] @m.x26.m0[qd] @m.x26.m0[qs] @m.x26.m0[qb] @m.x26.m0[cgg] @m.x26.m0[cgd] @m.x26.m0[cdg] @m.x26.m0[cdd] @m.x26.m0[cbg] @m.x26.m0[cbd] @m.x39.m0[qg] @m.x39.m0[qd] @m.x39.m0[qs] @m.x39.m0[qb] @m.x39.m0[cgg] @m.x39.m0[cgd] @m.x39.m0[cdg] @m.x39.m0[cdd] @m.x39.m0[cbg] @m.x39.m0[cbd] @m.x52.m0[qg] @m.x52.m0[qd] @m.x52.m0[qs] @m.x52.m0[qb] @m.x52.m0[cgg] @m.x52.m0[cgd] @m.x52.m0[cdg] @m.x52.m0[cdd] @m.x52.m0[cbg] @m.x52.m0[cbd] @m.x65.m0[qg] @m.x65.m0[qd] @m.x65.m0[qs] @m.x65.m0[qb] @m.x65.m0[cgg] @m.x65.m0[cgd] @m.x65.m0[cdg] @m.x65.m0[cdd] @m.x65.m0[cbg] @m.x65.m0[cbd] @m.x78.m0[qg] @m.x78.m0[qd] @m.x78.m0[qs] @m.x78.m0[qb] @m.x78.m0[cgg] @m.x78.m0[cgd] @m.x78.m0[cdg] @m.x78.m0[cdd] @m.x78.m0[cbg] @m.x78.m0[cbd] @m.x91.m0[qg] @m.x91.m0[qd] @m.x91.m0[qs] @m.x91.m0[qb] @m.x91.m0[cgg] @m.x91.m0[cgd] @m.x91.m0[cdg] @m.x91.m0[cdd] @m.x91.m0[cbg] @m.x91.m0[cbd] @m.x104.m0[qg] @m.x104.m0[qd] @m.x104.m0[qs] @m.x104.m0[qb] @m.x104.m0[cgg] @m.x104.m0[cgd] @m.x104.m0[cdg] @m.x104.m0[cdd] @m.x104.m0[cbg] @m.x104.m0[cbd] @m.x117.m0[qg] @m.x117.m0[qd] @m.x117.m0[qs] @m.x117.m0[qb] @m.x117.m0[cgg] @m.x117.m0[cgd] @m.x117.m0[cdg] @m.x117.m0[cdd] @m.x117.m0[cbg] @m.x117.m0[cbd] @m.x130.m0[qg] @m.x130.m0[qd] @m.x130.m0[qs] @m.x130.m0[qb] @m.x130.m0[cgg] @m.x130.m0[cgd] @m.x130.m0[cdg] @m.x130.m0[cdd] @m.x130.m0[cbg] @m.x130.m0[cbd] @m.x143.m0[qg] @m.x143.m0[qd] @m.x143.m0[qs] @m.x143.m0[qb] @m.x143.m0[cgg] @m.x143.m0[cgd] @m.x143.m0[cdg] @m.x143.m0[cdd] @m.x143.m0[cbg] @m.x143.m0[cbd] @m.x156.m0[qg] @m.x156.m0[qd] @m.x156.m0[qs] @m.x156.m0[qb] @m.x156.m0[cgg] @m.x156.m0[cgd] @m.x156.m0[cdg] @m.x156.m0[cdd] @m.x156.m0[cbg] @m.x156.m0[cbd] @m.x169.m0[qg] @m.x169.m0[qd] @m.x169.m0[qs] @m.x169.m0[qb] @m.x169.m0[cgg] @m.x169.m0[cgd] @m.x169.m0[cdg] @m.x169.m0[cdd] @m.x169.m0[cbg] @m.x169.m0[cbd] @m.x182.m0[qg] @m.x182.m0[qd] @m.x182.m0[qs] @m.x182.m0[qb] @m.x182.m0[cgg] @m.x182.m0[cgd] @m.x182.m0[cdg] @m.x182.m0[cdd] @m.x182.m0[cbg] @m.x182.m0[cbd] @m.x195.m0[qg] @m.x195.m0[qd] @m.x195.m0[qs] @m.x195.m0[qb] @m.x195.m0[cgg] @m.x195.m0[cgd] @m.x195.m0[cdg] @m.x195.m0[cdd] @m.x195.m0[cbg] @m.x195.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" ff
.temp 27
x13 d13 g13 0 b13 nfet_03v3 w=1u l=0.28u
vd13 d13 0 0
vg13 g13 0 3.3
vb13 b13 0 0
x26 d26 g26 0 b26 nfet_03v3 w=1u l=0.28u
vd26 d26 0 0.825
vg26 g26 0 3.3
vb26 b26 0 0
x39 d39 g39 0 b39 nfet_03v3 w=1u l=0.28u
vd39 d39 0 1.65
vg39 g39 0 3.3
vb39 b39 0 0
x52 d52 g52 0 b52 nfet_03v3 w=1u l=0.28u
vd52 d52 0 2.475
vg52 g52 0 3.3
vb52 b52 0 0
x65 d65 g65 0 b65 nfet_03v3 w=1u l=0.28u
vd65 d65 0 3.3
vg65 g65 0 3.3
vb65 b65 0 0
x78 d78 g78 0 b78 nfet_03v3 w=1u l=0.28u
vd78 d78 0 0
vg78 g78 0 3.3
vb78 b78 0 -1.65
x91 d91 g91 0 b91 nfet_03v3 w=1u l=0.28u
vd91 d91 0 0.825
vg91 g91 0 3.3
vb91 b91 0 -1.65
x104 d104 g104 0 b104 nfet_03v3 w=1u l=0.28u
vd104 d104 0 1.65
vg104 g104 0 3.3
vb104 b104 0 -1.65
x117 d117 g117 0 b117 nfet_03v3 w=1u l=0.28u
vd117 d117 0 2.475
vg117 g117 0 3.3
vb117 b117 0 -1.65
x130 d130 g130 0 b130 nfet_03v3 w=1u l=0.28u
vd130 d130 0 3.3
vg130 g130 0 3.3
vb130 b130 0 -1.65
x143 d143 g143 0 b143 nfet_03v3 w=1u l=0.28u
vd143 d143 0 0
vg143 g143 0 3.3
vb143 b143 0 -3.3
x156 d156 g156 0 b156 nfet_03v3 w=1u l=0.28u
vd156 d156 0 0.825
vg156 g156 0 3.3
vb156 b156 0 -3.3
x169 d169 g169 0 b169 nfet_03v3 w=1u l=0.28u
vd169 d169 0 1.65
vg169 g169 0 3.3
vb169 b169 0 -3.3
x182 d182 g182 0 b182 nfet_03v3 w=1u l=0.28u
vd182 d182 0 2.475
vg182 g182 0 3.3
vb182 b182 0 -3.3
x195 d195 g195 0 b195 nfet_03v3 w=1u l=0.28u
vd195 d195 0 3.3
vg195 g195 0 3.3
vb195 b195 0 -3.3
