* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_05v0_grid_ff.sp.
* reltol: 1e-3
* observe: @m.x13.m0[qg] @m.x13.m0[qd] @m.x13.m0[qs] @m.x13.m0[qb] @m.x13.m0[cgg] @m.x13.m0[cgd] @m.x13.m0[cdg] @m.x13.m0[cdd] @m.x13.m0[cbg] @m.x13.m0[cbd] @m.x26.m0[qg] @m.x26.m0[qd] @m.x26.m0[qs] @m.x26.m0[qb] @m.x26.m0[cgg] @m.x26.m0[cgd] @m.x26.m0[cdg] @m.x26.m0[cdd] @m.x26.m0[cbg] @m.x26.m0[cbd] @m.x39.m0[qg] @m.x39.m0[qd] @m.x39.m0[qs] @m.x39.m0[qb] @m.x39.m0[cgg] @m.x39.m0[cgd] @m.x39.m0[cdg] @m.x39.m0[cdd] @m.x39.m0[cbg] @m.x39.m0[cbd] @m.x52.m0[qg] @m.x52.m0[qd] @m.x52.m0[qs] @m.x52.m0[qb] @m.x52.m0[cgg] @m.x52.m0[cgd] @m.x52.m0[cdg] @m.x52.m0[cdd] @m.x52.m0[cbg] @m.x52.m0[cbd] @m.x65.m0[qg] @m.x65.m0[qd] @m.x65.m0[qs] @m.x65.m0[qb] @m.x65.m0[cgg] @m.x65.m0[cgd] @m.x65.m0[cdg] @m.x65.m0[cdd] @m.x65.m0[cbg] @m.x65.m0[cbd] @m.x78.m0[qg] @m.x78.m0[qd] @m.x78.m0[qs] @m.x78.m0[qb] @m.x78.m0[cgg] @m.x78.m0[cgd] @m.x78.m0[cdg] @m.x78.m0[cdd] @m.x78.m0[cbg] @m.x78.m0[cbd] @m.x91.m0[qg] @m.x91.m0[qd] @m.x91.m0[qs] @m.x91.m0[qb] @m.x91.m0[cgg] @m.x91.m0[cgd] @m.x91.m0[cdg] @m.x91.m0[cdd] @m.x91.m0[cbg] @m.x91.m0[cbd] @m.x104.m0[qg] @m.x104.m0[qd] @m.x104.m0[qs] @m.x104.m0[qb] @m.x104.m0[cgg] @m.x104.m0[cgd] @m.x104.m0[cdg] @m.x104.m0[cdd] @m.x104.m0[cbg] @m.x104.m0[cbd] @m.x117.m0[qg] @m.x117.m0[qd] @m.x117.m0[qs] @m.x117.m0[qb] @m.x117.m0[cgg] @m.x117.m0[cgd] @m.x117.m0[cdg] @m.x117.m0[cdd] @m.x117.m0[cbg] @m.x117.m0[cbd] @m.x130.m0[qg] @m.x130.m0[qd] @m.x130.m0[qs] @m.x130.m0[qb] @m.x130.m0[cgg] @m.x130.m0[cgd] @m.x130.m0[cdg] @m.x130.m0[cdd] @m.x130.m0[cbg] @m.x130.m0[cbd] @m.x143.m0[qg] @m.x143.m0[qd] @m.x143.m0[qs] @m.x143.m0[qb] @m.x143.m0[cgg] @m.x143.m0[cgd] @m.x143.m0[cdg] @m.x143.m0[cdd] @m.x143.m0[cbg] @m.x143.m0[cbd] @m.x156.m0[qg] @m.x156.m0[qd] @m.x156.m0[qs] @m.x156.m0[qb] @m.x156.m0[cgg] @m.x156.m0[cgd] @m.x156.m0[cdg] @m.x156.m0[cdd] @m.x156.m0[cbg] @m.x156.m0[cbd] @m.x169.m0[qg] @m.x169.m0[qd] @m.x169.m0[qs] @m.x169.m0[qb] @m.x169.m0[cgg] @m.x169.m0[cgd] @m.x169.m0[cdg] @m.x169.m0[cdd] @m.x169.m0[cbg] @m.x169.m0[cbd] @m.x182.m0[qg] @m.x182.m0[qd] @m.x182.m0[qs] @m.x182.m0[qb] @m.x182.m0[cgg] @m.x182.m0[cgd] @m.x182.m0[cdg] @m.x182.m0[cdd] @m.x182.m0[cbg] @m.x182.m0[cbd] @m.x195.m0[qg] @m.x195.m0[qd] @m.x195.m0[qs] @m.x195.m0[qb] @m.x195.m0[cgg] @m.x195.m0[cgd] @m.x195.m0[cdg] @m.x195.m0[cdd] @m.x195.m0[cbg] @m.x195.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" ff
.temp 27
x13 d13 g13 0 b13 pfet_05v0 w=10u l=0.5u
vd13 d13 0 0
vg13 g13 0 -5
vb13 b13 0 0
x26 d26 g26 0 b26 pfet_05v0 w=10u l=0.5u
vd26 d26 0 -1.25
vg26 g26 0 -5
vb26 b26 0 0
x39 d39 g39 0 b39 pfet_05v0 w=10u l=0.5u
vd39 d39 0 -2.5
vg39 g39 0 -5
vb39 b39 0 0
x52 d52 g52 0 b52 pfet_05v0 w=10u l=0.5u
vd52 d52 0 -3.75
vg52 g52 0 -5
vb52 b52 0 0
x65 d65 g65 0 b65 pfet_05v0 w=10u l=0.5u
vd65 d65 0 -5
vg65 g65 0 -5
vb65 b65 0 0
x78 d78 g78 0 b78 pfet_05v0 w=10u l=0.5u
vd78 d78 0 0
vg78 g78 0 -5
vb78 b78 0 2.5
x91 d91 g91 0 b91 pfet_05v0 w=10u l=0.5u
vd91 d91 0 -1.25
vg91 g91 0 -5
vb91 b91 0 2.5
x104 d104 g104 0 b104 pfet_05v0 w=10u l=0.5u
vd104 d104 0 -2.5
vg104 g104 0 -5
vb104 b104 0 2.5
x117 d117 g117 0 b117 pfet_05v0 w=10u l=0.5u
vd117 d117 0 -3.75
vg117 g117 0 -5
vb117 b117 0 2.5
x130 d130 g130 0 b130 pfet_05v0 w=10u l=0.5u
vd130 d130 0 -5
vg130 g130 0 -5
vb130 b130 0 2.5
x143 d143 g143 0 b143 pfet_05v0 w=10u l=0.5u
vd143 d143 0 0
vg143 g143 0 -5
vb143 b143 0 5
x156 d156 g156 0 b156 pfet_05v0 w=10u l=0.5u
vd156 d156 0 -1.25
vg156 g156 0 -5
vb156 b156 0 5
x169 d169 g169 0 b169 pfet_05v0 w=10u l=0.5u
vd169 d169 0 -2.5
vg169 g169 0 -5
vb169 b169 0 5
x182 d182 g182 0 b182 pfet_05v0 w=10u l=0.5u
vd182 d182 0 -3.75
vg182 g182 0 -5
vb182 b182 0 5
x195 d195 g195 0 b195 pfet_05v0 w=10u l=0.5u
vd195 d195 0 -5
vg195 g195 0 -5
vb195 b195 0 5
