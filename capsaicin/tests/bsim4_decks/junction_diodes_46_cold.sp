* The source and drain junction diodes (10.1) for diomod 0, 1 and 2 on both polarities:
* zero bias, reverse leakage, forward below and above ijth*fwd, and breakdown past bvs/bvd.
* version = 4.62. Every junction density and limit differs between source and drain.
* reltol: 2e-4
.model n0 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 xtis=3 bvs=9 xjbvs=1 jsd=4e-4 jswd=3e-11 jswgd=1e-11 njd=1.1 xtid=2.5 bvd=10 xjbvd=0.5 ijthsfwd=1e-4 ijthdfwd=3e-4 ijthsrev=2e-4 ijthdrev=1e-4
.model n1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=1 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 xtis=3 bvs=9 xjbvs=1 jsd=4e-4 jswd=3e-11 jswgd=1e-11 njd=1.1 xtid=2.5 bvd=10 xjbvd=0.5 ijthsfwd=1e-4 ijthdfwd=3e-4 ijthsrev=2e-4 ijthdrev=1e-4
.model n2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=2 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 xtis=3 bvs=9 xjbvs=1 jsd=4e-4 jswd=3e-11 jswgd=1e-11 njd=1.1 xtid=2.5 bvd=10 xjbvd=0.5 ijthsfwd=1e-4 ijthdfwd=3e-4 ijthsrev=2e-4 ijthdrev=1e-4
.model p0 pmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 xtis=3 bvs=9 xjbvs=1 jsd=4e-4 jswd=3e-11 jswgd=1e-11 njd=1.1 xtid=2.5 bvd=10 xjbvd=0.5 ijthsfwd=1e-4 ijthdfwd=3e-4 ijthsrev=2e-4 ijthdrev=1e-4
.model p1 pmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=1 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 xtis=3 bvs=9 xjbvs=1 jsd=4e-4 jswd=3e-11 jswgd=1e-11 njd=1.1 xtid=2.5 bvd=10 xjbvd=0.5 ijthsfwd=1e-4 ijthdfwd=3e-4 ijthsrev=2e-4 ijthdrev=1e-4
.model p2 pmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=2 jss=5e-4 jsws=2e-11 jswgs=3e-11 njs=1.05 xtis=3 bvs=9 xjbvs=1 jsd=4e-4 jswd=3e-11 jswgd=1e-11 njd=1.1 xtid=2.5 bvd=10 xjbvd=0.5 ijthsfwd=1e-4 ijthdfwd=3e-4 ijthsrev=2e-4 ijthdrev=1e-4
m1 d1 g1 0 b1 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd1 d1 0 0
vg1 g1 0 0
vb1 b1 0 0
m2 d2 g2 0 b2 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd2 d2 0 1.5
vg2 g2 0 0
vb2 b2 0 -1
m3 d3 g3 0 b3 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd3 d3 0 3
vg3 g3 0 0
vb3 b3 0 -3
m4 d4 g4 0 b4 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd4 d4 0 0.3
vg4 g4 0 0
vb4 b4 0 0.3
m5 d5 g5 0 b5 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd5 d5 0 0.2
vg5 g5 0 0
vb5 b5 0 0.55
m6 d6 g6 0 b6 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd6 d6 0 0.1
vg6 g6 0 0
vb6 b6 0 0.75
m7 d7 g7 0 b7 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd7 d7 0 0
vg7 g7 0 0
vb7 b7 0 0.9
m8 d8 g8 0 b8 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd8 d8 0 0.5
vg8 g8 0 0
vb8 b8 0 1.0
m9 d9 g9 0 b9 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd9 d9 0 8
vg9 g9 0 0
vb9 b9 0 0
m10 d10 g10 0 b10 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd10 d10 0 10.5
vg10 g10 0 0
vb10 b10 0 0
m11 d11 g11 0 b11 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd11 d11 0 0
vg11 g11 0 0
vb11 b11 0 -9.3
m12 d12 g12 0 b12 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd12 d12 0 0
vg12 g12 0 0
vb12 b12 0 -10.4
m13 d13 g13 0 b13 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd13 d13 0 0
vg13 g13 0 0
vb13 b13 0 -12
m14 d14 g14 0 b14 n0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd14 d14 0 -0.7
vg14 g14 0 0
vb14 b14 0 0.0
m15 d15 g15 0 b15 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd15 d15 0 0
vg15 g15 0 0
vb15 b15 0 0
m16 d16 g16 0 b16 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd16 d16 0 1.5
vg16 g16 0 0
vb16 b16 0 -1
m17 d17 g17 0 b17 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd17 d17 0 3
vg17 g17 0 0
vb17 b17 0 -3
m18 d18 g18 0 b18 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd18 d18 0 0.3
vg18 g18 0 0
vb18 b18 0 0.3
m19 d19 g19 0 b19 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd19 d19 0 0.2
vg19 g19 0 0
vb19 b19 0 0.55
m20 d20 g20 0 b20 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd20 d20 0 0.1
vg20 g20 0 0
vb20 b20 0 0.75
m21 d21 g21 0 b21 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd21 d21 0 0
vg21 g21 0 0
vb21 b21 0 0.9
m22 d22 g22 0 b22 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd22 d22 0 0.5
vg22 g22 0 0
vb22 b22 0 1.0
m23 d23 g23 0 b23 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd23 d23 0 8
vg23 g23 0 0
vb23 b23 0 0
m24 d24 g24 0 b24 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd24 d24 0 10.5
vg24 g24 0 0
vb24 b24 0 0
m25 d25 g25 0 b25 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd25 d25 0 0
vg25 g25 0 0
vb25 b25 0 -9.3
m26 d26 g26 0 b26 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd26 d26 0 0
vg26 g26 0 0
vb26 b26 0 -10.4
m27 d27 g27 0 b27 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd27 d27 0 0
vg27 g27 0 0
vb27 b27 0 -12
m28 d28 g28 0 b28 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd28 d28 0 -0.7
vg28 g28 0 0
vb28 b28 0 0.0
m29 d29 g29 0 b29 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd29 d29 0 0
vg29 g29 0 0
vb29 b29 0 0
m30 d30 g30 0 b30 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd30 d30 0 1.5
vg30 g30 0 0
vb30 b30 0 -1
m31 d31 g31 0 b31 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd31 d31 0 3
vg31 g31 0 0
vb31 b31 0 -3
m32 d32 g32 0 b32 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd32 d32 0 0.3
vg32 g32 0 0
vb32 b32 0 0.3
m33 d33 g33 0 b33 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd33 d33 0 0.2
vg33 g33 0 0
vb33 b33 0 0.55
m34 d34 g34 0 b34 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd34 d34 0 0.1
vg34 g34 0 0
vb34 b34 0 0.75
m35 d35 g35 0 b35 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd35 d35 0 0
vg35 g35 0 0
vb35 b35 0 0.9
m36 d36 g36 0 b36 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd36 d36 0 0.5
vg36 g36 0 0
vb36 b36 0 1.0
m37 d37 g37 0 b37 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd37 d37 0 8
vg37 g37 0 0
vb37 b37 0 0
m38 d38 g38 0 b38 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd38 d38 0 10.5
vg38 g38 0 0
vb38 b38 0 0
m39 d39 g39 0 b39 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd39 d39 0 0
vg39 g39 0 0
vb39 b39 0 -9.3
m40 d40 g40 0 b40 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd40 d40 0 0
vg40 g40 0 0
vb40 b40 0 -10.4
m41 d41 g41 0 b41 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd41 d41 0 0
vg41 g41 0 0
vb41 b41 0 -12
m42 d42 g42 0 b42 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd42 d42 0 -0.7
vg42 g42 0 0
vb42 b42 0 0.0
m43 d43 g43 0 b43 p0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd43 d43 0 0
vg43 g43 0 0
vb43 b43 0 0
m44 d44 g44 0 b44 p0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd44 d44 0 -3
vg44 g44 0 0
vb44 b44 0 3
m45 d45 g45 0 b45 p0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd45 d45 0 -0.2
vg45 g45 0 0
vb45 b45 0 -0.55
m46 d46 g46 0 b46 p0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd46 d46 0 0
vg46 g46 0 0
vb46 b46 0 -0.9
m47 d47 g47 0 b47 p0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd47 d47 0 -8
vg47 g47 0 0
vb47 b47 0 0
m48 d48 g48 0 b48 p0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd48 d48 0 0
vg48 g48 0 0
vb48 b48 0 10.4
m49 d49 g49 0 b49 p1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd49 d49 0 0
vg49 g49 0 0
vb49 b49 0 0
m50 d50 g50 0 b50 p1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd50 d50 0 -3
vg50 g50 0 0
vb50 b50 0 3
m51 d51 g51 0 b51 p1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd51 d51 0 -0.2
vg51 g51 0 0
vb51 b51 0 -0.55
m52 d52 g52 0 b52 p1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd52 d52 0 0
vg52 g52 0 0
vb52 b52 0 -0.9
m53 d53 g53 0 b53 p1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd53 d53 0 -8
vg53 g53 0 0
vb53 b53 0 0
m54 d54 g54 0 b54 p1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd54 d54 0 0
vg54 g54 0 0
vb54 b54 0 10.4
m55 d55 g55 0 b55 p2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd55 d55 0 0
vg55 g55 0 0
vb55 b55 0 0
m56 d56 g56 0 b56 p2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd56 d56 0 -3
vg56 g56 0 0
vb56 b56 0 3
m57 d57 g57 0 b57 p2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd57 d57 0 -0.2
vg57 g57 0 0
vb57 b57 0 -0.55
m58 d58 g58 0 b58 p2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd58 d58 0 0
vg58 g58 0 0
vb58 b58 0 -0.9
m59 d59 g59 0 b59 p2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd59 d59 0 -8
vg59 g59 0 0
vb59 b59 0 0
m60 d60 g60 0 b60 p2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd60 d60 0 0
vg60 g60 0 0
vb60 b60 0 10.4
.temp -40
* observe: @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m4[ibs] @m4[ibd] @m4[gbs] @m4[gbd] @m5[ibs] @m5[ibd] @m5[gbs] @m5[gbd] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd] @m7[ibs] @m7[ibd] @m7[gbs] @m7[gbd] @m8[ibs] @m8[ibd] @m8[gbs] @m8[gbd] @m9[ibs] @m9[ibd] @m9[gbs] @m9[gbd] @m10[ibs] @m10[ibd] @m10[gbs] @m10[gbd] @m11[ibs] @m11[ibd] @m11[gbs] @m11[gbd] @m12[ibs] @m12[ibd] @m12[gbs] @m12[gbd] @m13[ibs] @m13[ibd] @m13[gbs] @m13[gbd] @m14[ibs] @m14[ibd] @m14[gbs] @m14[gbd] @m15[ibs] @m15[ibd] @m15[gbs] @m15[gbd] @m16[ibs] @m16[ibd] @m16[gbs] @m16[gbd] @m17[ibs] @m17[ibd] @m17[gbs] @m17[gbd] @m18[ibs] @m18[ibd] @m18[gbs] @m18[gbd] @m19[ibs] @m19[ibd] @m19[gbs] @m19[gbd] @m20[ibs] @m20[ibd] @m20[gbs] @m20[gbd] @m21[ibs] @m21[ibd] @m21[gbs] @m21[gbd] @m22[ibs] @m22[ibd] @m22[gbs] @m22[gbd] @m23[ibs] @m23[ibd] @m23[gbs] @m23[gbd] @m24[ibs] @m24[ibd] @m24[gbs] @m24[gbd] @m25[ibs] @m25[ibd] @m25[gbs] @m25[gbd] @m26[ibs] @m26[ibd] @m26[gbs] @m26[gbd] @m27[ibs] @m27[ibd] @m27[gbs] @m27[gbd] @m28[ibs] @m28[ibd] @m28[gbs] @m28[gbd] @m29[ibs] @m29[ibd] @m29[gbs] @m29[gbd] @m30[ibs] @m30[ibd] @m30[gbs] @m30[gbd] @m31[ibs] @m31[ibd] @m31[gbs] @m31[gbd] @m32[ibs] @m32[ibd] @m32[gbs] @m32[gbd] @m33[ibs] @m33[ibd] @m33[gbs] @m33[gbd] @m34[ibs] @m34[ibd] @m34[gbs] @m34[gbd] @m35[ibs] @m35[ibd] @m35[gbs] @m35[gbd] @m36[ibs] @m36[ibd] @m36[gbs] @m36[gbd] @m37[ibs] @m37[ibd] @m37[gbs] @m37[gbd] @m38[ibs] @m38[ibd] @m38[gbs] @m38[gbd] @m39[ibs] @m39[ibd] @m39[gbs] @m39[gbd] @m40[ibs] @m40[ibd] @m40[gbs] @m40[gbd] @m41[ibs] @m41[ibd] @m41[gbs] @m41[gbd] @m42[ibs] @m42[ibd] @m42[gbs] @m42[gbd] @m43[ibs] @m43[ibd] @m43[gbs] @m43[gbd] @m44[ibs] @m44[ibd] @m44[gbs] @m44[gbd] @m45[ibs] @m45[ibd] @m45[gbs] @m45[gbd] @m46[ibs] @m46[ibd] @m46[gbs] @m46[gbd] @m47[ibs] @m47[ibd] @m47[gbs] @m47[gbd] @m48[ibs] @m48[ibd] @m48[gbs] @m48[gbd] @m49[ibs] @m49[ibd] @m49[gbs] @m49[gbd] @m50[ibs] @m50[ibd] @m50[gbs] @m50[gbd] @m51[ibs] @m51[ibd] @m51[gbs] @m51[gbd] @m52[ibs] @m52[ibd] @m52[gbs] @m52[gbd] @m53[ibs] @m53[ibd] @m53[gbs] @m53[gbd] @m54[ibs] @m54[ibd] @m54[gbs] @m54[gbd] @m55[ibs] @m55[ibd] @m55[gbs] @m55[gbd] @m56[ibs] @m56[ibd] @m56[gbs] @m56[gbd] @m57[ibs] @m57[ibd] @m57[gbs] @m57[gbd] @m58[ibs] @m58[ibd] @m58[gbs] @m58[gbd] @m59[ibs] @m59[ibd] @m59[gbs] @m59[gbd] @m60[ibs] @m60[ibd] @m60[gbs] @m60[gbd]
.op
.end
