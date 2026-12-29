* Intrinsic charges and capacitances at a stride of pinned_gf180mcu_pfet_03v3_bins_fingers.sp.
* reltol: 1e-3
* observe: @m.x1.m0[qg] @m.x1.m0[qd] @m.x1.m0[qs] @m.x1.m0[qb] @m.x1.m0[cgg] @m.x1.m0[cgd] @m.x1.m0[cdg] @m.x1.m0[cdd] @m.x1.m0[cbg] @m.x1.m0[cbd] @m.x2.m0[qg] @m.x2.m0[qd] @m.x2.m0[qs] @m.x2.m0[qb] @m.x2.m0[cgg] @m.x2.m0[cgd] @m.x2.m0[cdg] @m.x2.m0[cdd] @m.x2.m0[cbg] @m.x2.m0[cbd] @m.x3.m0[qg] @m.x3.m0[qd] @m.x3.m0[qs] @m.x3.m0[qb] @m.x3.m0[cgg] @m.x3.m0[cgd] @m.x3.m0[cdg] @m.x3.m0[cdd] @m.x3.m0[cbg] @m.x3.m0[cbd] @m.x4.m0[qg] @m.x4.m0[qd] @m.x4.m0[qs] @m.x4.m0[qb] @m.x4.m0[cgg] @m.x4.m0[cgd] @m.x4.m0[cdg] @m.x4.m0[cdd] @m.x4.m0[cbg] @m.x4.m0[cbd] @m.x5.m0[qg] @m.x5.m0[qd] @m.x5.m0[qs] @m.x5.m0[qb] @m.x5.m0[cgg] @m.x5.m0[cgd] @m.x5.m0[cdg] @m.x5.m0[cdd] @m.x5.m0[cbg] @m.x5.m0[cbd] @m.x6.m0[qg] @m.x6.m0[qd] @m.x6.m0[qs] @m.x6.m0[qb] @m.x6.m0[cgg] @m.x6.m0[cgd] @m.x6.m0[cdg] @m.x6.m0[cdd] @m.x6.m0[cbg] @m.x6.m0[cbd] @m.x7.m0[qg] @m.x7.m0[qd] @m.x7.m0[qs] @m.x7.m0[qb] @m.x7.m0[cgg] @m.x7.m0[cgd] @m.x7.m0[cdg] @m.x7.m0[cdd] @m.x7.m0[cbg] @m.x7.m0[cbd] @m.x8.m0[qg] @m.x8.m0[qd] @m.x8.m0[qs] @m.x8.m0[qb] @m.x8.m0[cgg] @m.x8.m0[cgd] @m.x8.m0[cdg] @m.x8.m0[cdd] @m.x8.m0[cbg] @m.x8.m0[cbd] @m.x9.m0[qg] @m.x9.m0[qd] @m.x9.m0[qs] @m.x9.m0[qb] @m.x9.m0[cgg] @m.x9.m0[cgd] @m.x9.m0[cdg] @m.x9.m0[cdd] @m.x9.m0[cbg] @m.x9.m0[cbd] @m.x10.m0[qg] @m.x10.m0[qd] @m.x10.m0[qs] @m.x10.m0[qb] @m.x10.m0[cgg] @m.x10.m0[cgd] @m.x10.m0[cdg] @m.x10.m0[cdd] @m.x10.m0[cbg] @m.x10.m0[cbd] @m.x11.m0[qg] @m.x11.m0[qd] @m.x11.m0[qs] @m.x11.m0[qb] @m.x11.m0[cgg] @m.x11.m0[cgd] @m.x11.m0[cdg] @m.x11.m0[cdd] @m.x11.m0[cbg] @m.x11.m0[cbd] @m.x12.m0[qg] @m.x12.m0[qd] @m.x12.m0[qs] @m.x12.m0[qb] @m.x12.m0[cgg] @m.x12.m0[cgd] @m.x12.m0[cdg] @m.x12.m0[cdd] @m.x12.m0[cbg] @m.x12.m0[cbd] @m.x13.m0[qg] @m.x13.m0[qd] @m.x13.m0[qs] @m.x13.m0[qb] @m.x13.m0[cgg] @m.x13.m0[cgd] @m.x13.m0[cdg] @m.x13.m0[cdd] @m.x13.m0[cbg] @m.x13.m0[cbd] @m.x14.m0[qg] @m.x14.m0[qd] @m.x14.m0[qs] @m.x14.m0[qb] @m.x14.m0[cgg] @m.x14.m0[cgd] @m.x14.m0[cdg] @m.x14.m0[cdd] @m.x14.m0[cbg] @m.x14.m0[cbd] @m.x15.m0[qg] @m.x15.m0[qd] @m.x15.m0[qs] @m.x15.m0[qb] @m.x15.m0[cgg] @m.x15.m0[cgd] @m.x15.m0[cdg] @m.x15.m0[cdd] @m.x15.m0[cbg] @m.x15.m0[cbd] @m.x16.m0[qg] @m.x16.m0[qd] @m.x16.m0[qs] @m.x16.m0[qb] @m.x16.m0[cgg] @m.x16.m0[cgd] @m.x16.m0[cdg] @m.x16.m0[cdd] @m.x16.m0[cbg] @m.x16.m0[cbd]
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x1 d1 g1 0 b1 pfet_03v3 w=0.3317u l=0.3742u nf=2
vd1 d1 0 -3.3
vg1 g1 0 -3.3
vb1 b1 0 0
x2 d2 g2 0 b2 pfet_03v3 w=0.7746u l=0.3742u nf=2
vd2 d2 0 -3.3
vg2 g2 0 -3.3
vb2 b2 0 0
x3 d3 g3 0 b3 pfet_03v3 w=3.4641u l=0.3742u nf=2
vd3 d3 0 -3.3
vg3 g3 0 -3.3
vb3 b3 0 0
x4 d4 g4 0 b4 pfet_03v3 w=31.6229u l=0.3742u nf=2
vd4 d4 0 -3.3
vg4 g4 0 -3.3
vb4 b4 0 0
x5 d5 g5 0 b5 pfet_03v3 w=0.3317u l=0.7746u nf=2
vd5 d5 0 -3.3
vg5 g5 0 -3.3
vb5 b5 0 0
x6 d6 g6 0 b6 pfet_03v3 w=0.7746u l=0.7746u nf=2
vd6 d6 0 -3.3
vg6 g6 0 -3.3
vb6 b6 0 0
x7 d7 g7 0 b7 pfet_03v3 w=3.4641u l=0.7746u nf=2
vd7 d7 0 -3.3
vg7 g7 0 -3.3
vb7 b7 0 0
x8 d8 g8 0 b8 pfet_03v3 w=31.6229u l=0.7746u nf=2
vd8 d8 0 -3.3
vg8 g8 0 -3.3
vb8 b8 0 0
x9 d9 g9 0 b9 pfet_03v3 w=0.3317u l=3.4641u nf=2
vd9 d9 0 -3.3
vg9 g9 0 -3.3
vb9 b9 0 0
x10 d10 g10 0 b10 pfet_03v3 w=0.7746u l=3.4641u nf=2
vd10 d10 0 -3.3
vg10 g10 0 -3.3
vb10 b10 0 0
x11 d11 g11 0 b11 pfet_03v3 w=3.4641u l=3.4641u nf=2
vd11 d11 0 -3.3
vg11 g11 0 -3.3
vb11 b11 0 0
x12 d12 g12 0 b12 pfet_03v3 w=31.6229u l=3.4641u nf=2
vd12 d12 0 -3.3
vg12 g12 0 -3.3
vb12 b12 0 0
x13 d13 g13 0 b13 pfet_03v3 w=0.3317u l=22.3609u nf=2
vd13 d13 0 -3.3
vg13 g13 0 -3.3
vb13 b13 0 0
x14 d14 g14 0 b14 pfet_03v3 w=0.7746u l=22.3609u nf=2
vd14 d14 0 -3.3
vg14 g14 0 -3.3
vb14 b14 0 0
x15 d15 g15 0 b15 pfet_03v3 w=3.4641u l=22.3609u nf=2
vd15 d15 0 -3.3
vg15 g15 0 -3.3
vb15 b15 0 0
x16 d16 g16 0 b16 pfet_03v3 w=31.6229u l=22.3609u nf=2
vd16 d16 0 -3.3
vg16 g16 0 -3.3
vb16 b16 0 0
.op
.end
