* Intrinsic charges at -40 C with tempmod 2 and 3.
* reltol: 2e-5
* observe: @m1[qg] @m1[qd] @m1[qs] @m1[qb] @m1[cgd] @m1[cgg] @m1[cdd] @m1[cdg] @m1[cbd] @m1[cbg] @m2[qg] @m2[qd] @m2[qs] @m2[qb] @m2[cgd] @m2[cgg] @m2[cdd] @m2[cdg] @m2[cbd] @m2[cbg] @m3[qg] @m3[qd] @m3[qs] @m3[qb] @m3[cgd] @m3[cgg] @m3[cdd] @m3[cdg] @m3[cbd] @m3[cbg] @m4[qg] @m4[qd] @m4[qs] @m4[qb] @m4[cgd] @m4[cgg] @m4[cdd] @m4[cdg] @m4[cbd] @m4[cbg] @m5[qg] @m5[qd] @m5[qs] @m5[qb] @m5[cgd] @m5[cgg] @m5[cdd] @m5[cdg] @m5[cbd] @m5[cbg] @m6[qg] @m6[qd] @m6[qs] @m6[qb] @m6[cgd] @m6[cgg] @m6[cdd] @m6[cdg] @m6[cbd] @m6[cbg] @m7[qg] @m7[qd] @m7[qs] @m7[qb] @m7[cgd] @m7[cgg] @m7[cdd] @m7[cdg] @m7[cbd] @m7[cbg] @m8[qg] @m8[qd] @m8[qs] @m8[qb] @m8[cgd] @m8[cgg] @m8[cdd] @m8[cdg] @m8[cbd] @m8[cbg] @m9[qg] @m9[qd] @m9[qs] @m9[qb] @m9[cgd] @m9[cgg] @m9[cdd] @m9[cdg] @m9[cbd] @m9[cbg] @m10[qg] @m10[qd] @m10[qs] @m10[qb] @m10[cgd] @m10[cgg] @m10[cdd] @m10[cdg] @m10[cbd] @m10[cbg] @m11[qg] @m11[qd] @m11[qs] @m11[qb] @m11[cgd] @m11[cgg] @m11[cdd] @m11[cdg] @m11[cbd] @m11[cbg] @m12[qg] @m12[qd] @m12[qs] @m12[qb] @m12[cgd] @m12[cgg] @m12[cdd] @m12[cdg] @m12[cbd] @m12[cbg] @m13[qg] @m13[qd] @m13[qs] @m13[qb] @m13[cgd] @m13[cgg] @m13[cdd] @m13[cdg] @m13[cbd] @m13[cbg] @m14[qg] @m14[qd] @m14[qs] @m14[qb] @m14[cgd] @m14[cgg] @m14[cdd] @m14[cdg] @m14[cbd] @m14[cbg] @m15[qg] @m15[qd] @m15[qs] @m15[qb] @m15[cgd] @m15[cgg] @m15[cdd] @m15[cdg] @m15[cbd] @m15[cbg] @m16[qg] @m16[qd] @m16[qs] @m16[qb] @m16[cgd] @m16[cgg] @m16[cdd] @m16[cdg] @m16[cbd] @m16[cbg]
.temp -40
.model m2a nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 at=0 kt1=-0.11 kt1l=2e-8 kt2=0.022 version=4.5 tempmod=2
.model m2b nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 at=0 kt1=-0.11 kt1l=2e-8 kt2=0.022 version=4.6 tempmod=2
.model m3a nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 at=0 kt1=-0.11 kt1l=2e-8 kt2=0.022 version=4.5 tempmod=3
.model m3b nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 at=0 kt1=-0.11 kt1l=2e-8 kt2=0.022 version=4.6 tempmod=3
m1 d1 g1 0 b1 m2a w=1u l=0.5u
vd1 d1 0 0
vg1 g1 0 -1
vb1 b1 0 0
m2 d2 g2 0 b2 m2a w=1u l=0.5u
vd2 d2 0 0
vg2 g2 0 0
vb2 b2 0 -0.8
m3 d3 g3 0 b3 m2a w=1u l=0.5u
vd3 d3 0 0
vg3 g3 0 0.6
vb3 b3 0 -0.5
m4 d4 g4 0 b4 m2a w=1u l=0.5u
vd4 d4 0 0
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 m2b w=1u l=0.5u
vd5 d5 0 0
vg5 g5 0 -1
vb5 b5 0 0
m6 d6 g6 0 b6 m2b w=1u l=0.5u
vd6 d6 0 0
vg6 g6 0 0
vb6 b6 0 -0.8
m7 d7 g7 0 b7 m2b w=1u l=0.5u
vd7 d7 0 0
vg7 g7 0 0.6
vb7 b7 0 -0.5
m8 d8 g8 0 b8 m2b w=1u l=0.5u
vd8 d8 0 0
vg8 g8 0 1.5
vb8 b8 0 0
m9 d9 g9 0 b9 m3a w=1u l=0.5u
vd9 d9 0 0
vg9 g9 0 -1
vb9 b9 0 0
m10 d10 g10 0 b10 m3a w=1u l=0.5u
vd10 d10 0 0
vg10 g10 0 0
vb10 b10 0 -0.8
m11 d11 g11 0 b11 m3a w=1u l=0.5u
vd11 d11 0 0
vg11 g11 0 0.6
vb11 b11 0 -0.5
m12 d12 g12 0 b12 m3a w=1u l=0.5u
vd12 d12 0 0
vg12 g12 0 1.5
vb12 b12 0 0
m13 d13 g13 0 b13 m3b w=1u l=0.5u
vd13 d13 0 0
vg13 g13 0 -1
vb13 b13 0 0
m14 d14 g14 0 b14 m3b w=1u l=0.5u
vd14 d14 0 0
vg14 g14 0 0
vb14 b14 0 -0.8
m15 d15 g15 0 b15 m3b w=1u l=0.5u
vd15 d15 0 0
vg15 g15 0 0.6
vb15 b15 0 -0.5
m16 d16 g16 0 b16 m3b w=1u l=0.5u
vd16 d16 0 0
vg16 g16 0 1.5
vb16 b16 0 0
.end
