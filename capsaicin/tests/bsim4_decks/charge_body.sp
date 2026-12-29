* Charges around saturation points, for the body column.
* reltol: 2e-5
* observe: @m1[qg] @m1[qd] @m1[qs] @m1[qb] @m2[qg] @m2[qd] @m2[qs] @m2[qb] @m3[qg] @m3[qd] @m3[qs] @m3[qb] @m4[qg] @m4[qd] @m4[qs] @m4[qb] @m5[qg] @m5[qd] @m5[qs] @m5[qb] @m6[qg] @m6[qd] @m6[qs] @m6[qb] @m7[qg] @m7[qd] @m7[qs] @m7[qb] @m8[qg] @m8[qd] @m8[qs] @m8[qb] @m9[qg] @m9[qd] @m9[qs] @m9[qb] @m10[qg] @m10[qd] @m10[qs] @m10[qb] @m11[qg] @m11[qd] @m11[qs] @m11[qb] @m12[qg] @m12[qd] @m12[qs] @m12[qb] @m13[qg] @m13[qd] @m13[qs] @m13[qb] @m14[qg] @m14[qd] @m14[qs] @m14[qb] @m15[qg] @m15[qd] @m15[qs] @m15[qb] @m16[qg] @m16[qd] @m16[qs] @m16[qb] @m17[qg] @m17[qd] @m17[qs] @m17[qb] @m18[qg] @m18[qd] @m18[qs] @m18[qb] @m19[qg] @m19[qd] @m19[qs] @m19[qb] @m20[qg] @m20[qd] @m20[qs] @m20[qb] @m21[qg] @m21[qd] @m21[qs] @m21[qb] @m22[qg] @m22[qd] @m22[qs] @m22[qb] @m23[qg] @m23[qd] @m23[qs] @m23[qb] @m24[qg] @m24[qd] @m24[qs] @m24[qb] @m25[qg] @m25[qd] @m25[qs] @m25[qb] @m26[qg] @m26[qd] @m26[qs] @m26[qb] @m27[qg] @m27[qd] @m27[qs] @m27[qb] @m28[qg] @m28[qd] @m28[qs] @m28[qb] @m29[qg] @m29[qd] @m29[qs] @m29[qb] @m30[qg] @m30[qd] @m30[qs] @m30[qb] @m31[qg] @m31[qd] @m31[qs] @m31[qb] @m32[qg] @m32[qd] @m32[qs] @m32[qb] @m33[qg] @m33[qd] @m33[qs] @m33[qb] @m34[qg] @m34[qd] @m34[qs] @m34[qb] @m35[qg] @m35[qd] @m35[qs] @m35[qb] @m36[qg] @m36[qd] @m36[qs] @m36[qb] @m37[qg] @m37[qd] @m37[qs] @m37[qb] @m38[qg] @m38[qd] @m38[qs] @m38[qb] @m39[qg] @m39[qd] @m39[qs] @m39[qb] @m40[qg] @m40[qd] @m40[qs] @m40[qb] @m41[qg] @m41[qd] @m41[qs] @m41[qb] @m42[qg] @m42[qd] @m42[qs] @m42[qb] @m43[qg] @m43[qd] @m43[qs] @m43[qb] @m44[qg] @m44[qd] @m44[qs] @m44[qb] @m45[qg] @m45[qd] @m45[qs] @m45[qb] @m46[qg] @m46[qd] @m46[qs] @m46[qb] @m47[qg] @m47[qd] @m47[qs] @m47[qb] @m48[qg] @m48[qd] @m48[qs] @m48[qb] @m49[qg] @m49[qd] @m49[qs] @m49[qb] @m50[qg] @m50[qd] @m50[qs] @m50[qb] @m51[qg] @m51[qd] @m51[qs] @m51[qb] @m52[qg] @m52[qd] @m52[qs] @m52[qb] @m53[qg] @m53[qd] @m53[qs] @m53[qb] @m54[qg] @m54[qd] @m54[qs] @m54[qb]
.temp 27
.model base nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5
.model abulk nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 a0=1.5 keta=-0.05
.model x40 nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 xpart=0.4 ngate=1e20
m1 d1 g1 0 b1 base w=1u l=1u
vd1 d1 0 0.3
vg1 g1 0 0.8
vb1 b1 0 -0.0001
m2 d2 g2 0 b2 base w=1u l=1u
vd2 d2 0 0.3
vg2 g2 0 0.8
vb2 b2 0 0
m3 d3 g3 0 b3 base w=1u l=1u
vd3 d3 0 0.3
vg3 g3 0 0.8
vb3 b3 0 0.0001
m4 d4 g4 0 b4 base w=1u l=1u
vd4 d4 0 0.3
vg4 g4 0 0.5
vb4 b4 0 -0.0001
m5 d5 g5 0 b5 base w=1u l=1u
vd5 d5 0 0.3
vg5 g5 0 0.5
vb5 b5 0 0
m6 d6 g6 0 b6 base w=1u l=1u
vd6 d6 0 0.3
vg6 g6 0 0.5
vb6 b6 0 0.0001
m7 d7 g7 0 b7 base w=1u l=1u
vd7 d7 0 0.6
vg7 g7 0 0.8
vb7 b7 0 -0.0001
m8 d8 g8 0 b8 base w=1u l=1u
vd8 d8 0 0.6
vg8 g8 0 0.8
vb8 b8 0 0
m9 d9 g9 0 b9 base w=1u l=1u
vd9 d9 0 0.6
vg9 g9 0 0.8
vb9 b9 0 0.0001
m10 d10 g10 0 b10 base w=1u l=1u
vd10 d10 0 1.5
vg10 g10 0 1.2
vb10 b10 0 -0.5001
m11 d11 g11 0 b11 base w=1u l=1u
vd11 d11 0 1.5
vg11 g11 0 1.2
vb11 b11 0 -0.5
m12 d12 g12 0 b12 base w=1u l=1u
vd12 d12 0 1.5
vg12 g12 0 1.2
vb12 b12 0 -0.4999
m13 d13 g13 0 b13 base w=1u l=1u
vd13 d13 0 1.0
vg13 g13 0 1.5
vb13 b13 0 -0.9001
m14 d14 g14 0 b14 base w=1u l=1u
vd14 d14 0 1.0
vg14 g14 0 1.5
vb14 b14 0 -0.9
m15 d15 g15 0 b15 base w=1u l=1u
vd15 d15 0 1.0
vg15 g15 0 1.5
vb15 b15 0 -0.8999
m16 d16 g16 0 b16 base w=1u l=1u
vd16 d16 0 -0.5
vg16 g16 0 0.5
vb16 b16 0 -0.0001
m17 d17 g17 0 b17 base w=1u l=1u
vd17 d17 0 -0.5
vg17 g17 0 0.5
vb17 b17 0 0
m18 d18 g18 0 b18 base w=1u l=1u
vd18 d18 0 -0.5
vg18 g18 0 0.5
vb18 b18 0 0.0001
m19 d19 g19 0 b19 abulk w=1u l=1u
vd19 d19 0 0.3
vg19 g19 0 0.8
vb19 b19 0 -0.0001
m20 d20 g20 0 b20 abulk w=1u l=1u
vd20 d20 0 0.3
vg20 g20 0 0.8
vb20 b20 0 0
m21 d21 g21 0 b21 abulk w=1u l=1u
vd21 d21 0 0.3
vg21 g21 0 0.8
vb21 b21 0 0.0001
m22 d22 g22 0 b22 abulk w=1u l=1u
vd22 d22 0 0.3
vg22 g22 0 0.5
vb22 b22 0 -0.0001
m23 d23 g23 0 b23 abulk w=1u l=1u
vd23 d23 0 0.3
vg23 g23 0 0.5
vb23 b23 0 0
m24 d24 g24 0 b24 abulk w=1u l=1u
vd24 d24 0 0.3
vg24 g24 0 0.5
vb24 b24 0 0.0001
m25 d25 g25 0 b25 abulk w=1u l=1u
vd25 d25 0 0.6
vg25 g25 0 0.8
vb25 b25 0 -0.0001
m26 d26 g26 0 b26 abulk w=1u l=1u
vd26 d26 0 0.6
vg26 g26 0 0.8
vb26 b26 0 0
m27 d27 g27 0 b27 abulk w=1u l=1u
vd27 d27 0 0.6
vg27 g27 0 0.8
vb27 b27 0 0.0001
m28 d28 g28 0 b28 abulk w=1u l=1u
vd28 d28 0 1.5
vg28 g28 0 1.2
vb28 b28 0 -0.5001
m29 d29 g29 0 b29 abulk w=1u l=1u
vd29 d29 0 1.5
vg29 g29 0 1.2
vb29 b29 0 -0.5
m30 d30 g30 0 b30 abulk w=1u l=1u
vd30 d30 0 1.5
vg30 g30 0 1.2
vb30 b30 0 -0.4999
m31 d31 g31 0 b31 abulk w=1u l=1u
vd31 d31 0 1.0
vg31 g31 0 1.5
vb31 b31 0 -0.9001
m32 d32 g32 0 b32 abulk w=1u l=1u
vd32 d32 0 1.0
vg32 g32 0 1.5
vb32 b32 0 -0.9
m33 d33 g33 0 b33 abulk w=1u l=1u
vd33 d33 0 1.0
vg33 g33 0 1.5
vb33 b33 0 -0.8999
m34 d34 g34 0 b34 abulk w=1u l=1u
vd34 d34 0 -0.5
vg34 g34 0 0.5
vb34 b34 0 -0.0001
m35 d35 g35 0 b35 abulk w=1u l=1u
vd35 d35 0 -0.5
vg35 g35 0 0.5
vb35 b35 0 0
m36 d36 g36 0 b36 abulk w=1u l=1u
vd36 d36 0 -0.5
vg36 g36 0 0.5
vb36 b36 0 0.0001
m37 d37 g37 0 b37 x40 w=1u l=1u
vd37 d37 0 0.3
vg37 g37 0 0.8
vb37 b37 0 -0.0001
m38 d38 g38 0 b38 x40 w=1u l=1u
vd38 d38 0 0.3
vg38 g38 0 0.8
vb38 b38 0 0
m39 d39 g39 0 b39 x40 w=1u l=1u
vd39 d39 0 0.3
vg39 g39 0 0.8
vb39 b39 0 0.0001
m40 d40 g40 0 b40 x40 w=1u l=1u
vd40 d40 0 0.3
vg40 g40 0 0.5
vb40 b40 0 -0.0001
m41 d41 g41 0 b41 x40 w=1u l=1u
vd41 d41 0 0.3
vg41 g41 0 0.5
vb41 b41 0 0
m42 d42 g42 0 b42 x40 w=1u l=1u
vd42 d42 0 0.3
vg42 g42 0 0.5
vb42 b42 0 0.0001
m43 d43 g43 0 b43 x40 w=1u l=1u
vd43 d43 0 0.6
vg43 g43 0 0.8
vb43 b43 0 -0.0001
m44 d44 g44 0 b44 x40 w=1u l=1u
vd44 d44 0 0.6
vg44 g44 0 0.8
vb44 b44 0 0
m45 d45 g45 0 b45 x40 w=1u l=1u
vd45 d45 0 0.6
vg45 g45 0 0.8
vb45 b45 0 0.0001
m46 d46 g46 0 b46 x40 w=1u l=1u
vd46 d46 0 1.5
vg46 g46 0 1.2
vb46 b46 0 -0.5001
m47 d47 g47 0 b47 x40 w=1u l=1u
vd47 d47 0 1.5
vg47 g47 0 1.2
vb47 b47 0 -0.5
m48 d48 g48 0 b48 x40 w=1u l=1u
vd48 d48 0 1.5
vg48 g48 0 1.2
vb48 b48 0 -0.4999
m49 d49 g49 0 b49 x40 w=1u l=1u
vd49 d49 0 1.0
vg49 g49 0 1.5
vb49 b49 0 -0.9001
m50 d50 g50 0 b50 x40 w=1u l=1u
vd50 d50 0 1.0
vg50 g50 0 1.5
vb50 b50 0 -0.9
m51 d51 g51 0 b51 x40 w=1u l=1u
vd51 d51 0 1.0
vg51 g51 0 1.5
vb51 b51 0 -0.8999
m52 d52 g52 0 b52 x40 w=1u l=1u
vd52 d52 0 -0.5
vg52 g52 0 0.5
vb52 b52 0 -0.0001
m53 d53 g53 0 b53 x40 w=1u l=1u
vd53 d53 0 -0.5
vg53 g53 0 0.5
vb53 b53 0 0
m54 d54 g54 0 b54 x40 w=1u l=1u
vd54 d54 0 -0.5
vg54 g54 0 0.5
vb54 b54 0 0.0001
.op
.end
