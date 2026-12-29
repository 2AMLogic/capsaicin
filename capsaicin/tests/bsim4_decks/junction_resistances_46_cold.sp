* Junction current solved with the substrate-resistance network (rbodymod 1 and 2) and
* with terminal resistances (rsh, rdsmod = 1), under forward body bias.
* version = 4.62.
* reltol: 2e-4
.model n1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 alpha0=1e-6 beta0=10
.model n1a nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rbodymod=1 rbpb=200 rbps=3000 rbpd=1000 rbsb=2000 rbdb=8000 alpha0=1e-6 beta0=10
.model n2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rbodymod=2 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 alpha0=1e-6 beta0=10
.model rs nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rsh=10
.model rx nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rdsmod=1 rsw=100 rdw=100
.model rb nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 rsh=10
.model rp pmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 bvs=9 xjbvs=1 rsh=20 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5
m1 d1 g1 0 b1 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd1 d1 0 0.1
vg1 g1 0 0
vb1 b1 0 0.5
m2 d2 g2 0 b2 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd2 d2 0 -0.5
vg2 g2 0 -1.5
vb2 b2 0 0
m3 d3 g3 0 b3 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd3 d3 0 -0.9
vg3 g3 0 0.9
vb3 b3 0 -0.4
m4 d4 g4 0 b4 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd4 d4 0 1.0
vg4 g4 0 1.2
vb4 b4 0 0.7
m5 d5 g5 0 b5 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 0.4
m6 d6 g6 0 b6 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd6 d6 0 0.8
vg6 g6 0 0.9
vb6 b6 0 0.85
m7 d7 g7 0 b7 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd7 d7 0 1
vg7 g7 0 1
vb7 b7 0 -1
m8 d8 g8 0 b8 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd8 d8 0 0.1
vg8 g8 0 0
vb8 b8 0 0.5
m9 d9 g9 0 b9 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd9 d9 0 -0.5
vg9 g9 0 -1.5
vb9 b9 0 0
m10 d10 g10 0 b10 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd10 d10 0 -0.9
vg10 g10 0 0.9
vb10 b10 0 -0.4
m11 d11 g11 0 b11 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd11 d11 0 1.0
vg11 g11 0 1.2
vb11 b11 0 0.7
m12 d12 g12 0 b12 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 0.4
m13 d13 g13 0 b13 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd13 d13 0 0.8
vg13 g13 0 0.9
vb13 b13 0 0.85
m14 d14 g14 0 b14 n1a w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd14 d14 0 1
vg14 g14 0 1
vb14 b14 0 -1
m15 d15 g15 0 b15 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd15 d15 0 0.1
vg15 g15 0 0
vb15 b15 0 0.5
m16 d16 g16 0 b16 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd16 d16 0 -0.5
vg16 g16 0 -1.5
vb16 b16 0 0
m17 d17 g17 0 b17 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd17 d17 0 -0.9
vg17 g17 0 0.9
vb17 b17 0 -0.4
m18 d18 g18 0 b18 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd18 d18 0 1.0
vg18 g18 0 1.2
vb18 b18 0 0.7
m19 d19 g19 0 b19 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 0.4
m20 d20 g20 0 b20 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd20 d20 0 0.8
vg20 g20 0 0.9
vb20 b20 0 0.85
m21 d21 g21 0 b21 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd21 d21 0 1
vg21 g21 0 1
vb21 b21 0 -1
m22 d22 g22 0 b22 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd22 d22 0 0.5
vg22 g22 0 1.5
vb22 b22 0 0.5
m23 d23 g23 0 b23 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd23 d23 0 0.5
vg23 g23 0 0.5
vb23 b23 0 0.75
m24 d24 g24 0 b24 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd24 d24 0 0.6
vg24 g24 0 0
vb24 b24 0 0.9
m25 d25 g25 0 b25 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd25 d25 0 -0.6
vg25 g25 0 0.8
vb25 b25 0 0.2
m26 d26 g26 0 b26 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd26 d26 0 2
vg26 g26 0 1
vb26 b26 0 -1
m27 d27 g27 0 b27 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd27 d27 0 0.7
vg27 g27 0 0
vb27 b27 0 0.7
m28 d28 g28 0 b28 rs w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd28 d28 0 0.05
vg28 g28 0 0
vb28 b28 0 -9.4
m29 d29 g29 0 b29 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd29 d29 0 0.5
vg29 g29 0 1.5
vb29 b29 0 0.5
m30 d30 g30 0 b30 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd30 d30 0 0.5
vg30 g30 0 0.5
vb30 b30 0 0.75
m31 d31 g31 0 b31 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd31 d31 0 0.6
vg31 g31 0 0
vb31 b31 0 0.9
m32 d32 g32 0 b32 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd32 d32 0 -0.6
vg32 g32 0 0.8
vb32 b32 0 0.2
m33 d33 g33 0 b33 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd33 d33 0 2
vg33 g33 0 1
vb33 b33 0 -1
m34 d34 g34 0 b34 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd34 d34 0 0.7
vg34 g34 0 0
vb34 b34 0 0.7
m35 d35 g35 0 b35 rx w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd35 d35 0 0.05
vg35 g35 0 0
vb35 b35 0 -9.4
m36 d36 g36 0 b36 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd36 d36 0 0.5
vg36 g36 0 1.5
vb36 b36 0 0.5
m37 d37 g37 0 b37 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd37 d37 0 0.5
vg37 g37 0 0.5
vb37 b37 0 0.75
m38 d38 g38 0 b38 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd38 d38 0 0.6
vg38 g38 0 0
vb38 b38 0 0.9
m39 d39 g39 0 b39 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd39 d39 0 -0.6
vg39 g39 0 0.8
vb39 b39 0 0.2
m40 d40 g40 0 b40 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd40 d40 0 2
vg40 g40 0 1
vb40 b40 0 -1
m41 d41 g41 0 b41 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd41 d41 0 0.7
vg41 g41 0 0
vb41 b41 0 0.7
m42 d42 g42 0 b42 rb w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd42 d42 0 0.05
vg42 g42 0 0
vb42 b42 0 -9.4
m43 d43 g43 0 b43 rp w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd43 d43 0 -0.5
vg43 g43 0 -1.5
vb43 b43 0 -0.5
m44 d44 g44 0 b44 rp w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=5 nrd=5
vd44 d44 0 -0.1
vg44 g44 0 0
vb44 b44 0 -0.85
.temp -40
* observe: @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[ibs] @m4[ibd] @m4[gbs] @m4[gbd] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[ibs] @m5[ibd] @m5[gbs] @m5[gbd] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[ibs] @m7[ibd] @m7[gbs] @m7[gbd] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[ibs] @m8[ibd] @m8[gbs] @m8[gbd] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[ibs] @m9[ibd] @m9[gbs] @m9[gbd] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[ibs] @m10[ibd] @m10[gbs] @m10[gbd] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[ibs] @m11[ibd] @m11[gbs] @m11[gbd] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[ibs] @m12[ibd] @m12[gbs] @m12[gbd] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[ibs] @m13[ibd] @m13[gbs] @m13[gbd] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[ibs] @m14[ibd] @m14[gbs] @m14[gbd] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[ibs] @m15[ibd] @m15[gbs] @m15[gbd] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[ibs] @m16[ibd] @m16[gbs] @m16[gbd] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[ibs] @m17[ibd] @m17[gbs] @m17[gbd] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[ibs] @m18[ibd] @m18[gbs] @m18[gbd] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[ibs] @m19[ibd] @m19[gbs] @m19[gbd] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[ibs] @m20[ibd] @m20[gbs] @m20[gbd] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[ibs] @m21[ibd] @m21[gbs] @m21[gbd] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[ibs] @m22[ibd] @m22[gbs] @m22[gbd] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[ibs] @m23[ibd] @m23[gbs] @m23[gbd] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[ibs] @m24[ibd] @m24[gbs] @m24[gbd] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[ibs] @m25[ibd] @m25[gbs] @m25[gbd] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[ibs] @m26[ibd] @m26[gbs] @m26[gbd] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[ibs] @m27[ibd] @m27[gbs] @m27[gbd] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[ibs] @m28[ibd] @m28[gbs] @m28[gbd] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[ibs] @m29[ibd] @m29[gbs] @m29[gbd] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[ibs] @m30[ibd] @m30[gbs] @m30[gbd] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[ibs] @m31[ibd] @m31[gbs] @m31[gbd] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[ibs] @m32[ibd] @m32[gbs] @m32[gbd] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[ibs] @m33[ibd] @m33[gbs] @m33[gbd] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[ibs] @m34[ibd] @m34[gbs] @m34[gbd] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[ibs] @m35[ibd] @m35[gbs] @m35[gbd] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[ibs] @m36[ibd] @m36[gbs] @m36[gbd] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[ibs] @m37[ibd] @m37[gbs] @m37[gbd] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[ibs] @m38[ibd] @m38[gbs] @m38[gbd] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[ibs] @m39[ibd] @m39[gbs] @m39[gbd] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[ibs] @m40[ibd] @m40[gbs] @m40[gbd] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[ibs] @m41[ibd] @m41[gbs] @m41[gbd] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[ibs] @m42[ibd] @m42[gbs] @m42[gbd] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[ibs] @m43[ibd] @m43[gbs] @m43[gbd] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[ibs] @m44[ibd] @m44[gbs] @m44[gbd] @m44[id] @m44[gm] @m44[gds] @m44[gmbs]
.op
.end
