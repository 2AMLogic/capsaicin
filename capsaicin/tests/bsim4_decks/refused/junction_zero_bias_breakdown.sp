* Clamped breakdown contribution at zero junction bias behind a terminal resistance.
* m1-m4: explicit active junction area on source and drain, on 4.5 and 4.62.
* m5-m8: layout-derived active area; x9/m10/x11/m12: also write its perimeter.
* x13/m14/x15/m16: explicit areas with nonzero active tunnelling density.
* m17-m20: diomod=1 controls with omitted active area and tunnelling density.
* m21-m24: explicit-area controls with zero breakdown fitting coefficient.
* The active breakdown probes give id above the 1 pA floor at (0,0.8,0) V.
* reltol: 1e-3
.include "junction_zero_bias_breakdown.lib"
.model z1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15
m1 d1 g1 0 b1 z1 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd1 d1 0 0
vg1 g1 0 0.8
vb1 b1 0 0
.model z2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15
m2 d2 g2 0 b2 z2 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd2 d2 0 0
vg2 g2 0 0.8
vb2 b2 0 0
.model z3 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15
m3 d3 g3 0 b3 z3 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd3 d3 0 0
vg3 g3 0 0.8
vb3 b3 0 0
.model z4 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15
m4 d4 g4 0 b4 z4 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd4 d4 0 0
vg4 g4 0 0.8
vb4 b4 0 0
.model z5 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15 dmcg=1u
m5 d5 g5 0 b5 z5 w=10u l=1u nrs=1 nrd=0 ad=10p
vd5 d5 0 0
vg5 g5 0 0.8
vb5 b5 0 0
.model z6 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15 dmcg=1u
m6 d6 g6 0 b6 z6 w=10u l=1u nrs=1 nrd=0 ad=10p
vd6 d6 0 0
vg6 g6 0 0.8
vb6 b6 0 0
.model z7 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15 dmcg=1u
m7 d7 g7 0 b7 z7 w=10u l=1u nrs=0 nrd=1 as=10p
vd7 d7 0 0
vg7 g7 0 0.8
vb7 b7 0 0
.model z8 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15 dmcg=1u
m8 d8 g8 0 b8 z8 w=10u l=1u nrs=0 nrd=1 as=10p
vd8 d8 0 0
vg8 g8 0 0.8
vb8 b8 0 0
x9 d9 g9 0 b9 layout_source
vd9 d9 0 0
vg9 g9 0 0.8
vb9 b9 0 0
.model z10 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15 dmcg=1u
m10 d10 g10 0 b10 z10 w=10u l=1u nrs=1 nrd=0 ad=10p ps=20u
vd10 d10 0 0
vg10 g10 0 0.8
vb10 b10 0 0
x11 d11 g11 0 b11 layout_drain
vd11 d11 0 0
vg11 g11 0 0.8
vb11 b11 0 0
.model z12 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15 dmcg=1u
m12 d12 g12 0 b12 z12 w=10u l=1u nrs=0 nrd=1 as=10p pd=20u
vd12 d12 0 0
vg12 g12 0 0.8
vb12 b12 0 0
x13 d13 g13 0 b13 tunnelling_source
vd13 d13 0 0
vg13 g13 0 0.8
vb13 b13 0 0
.model z14 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15 jtss=1e-10
m14 d14 g14 0 b14 z14 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd14 d14 0 0
vg14 g14 0 0.8
vb14 b14 0 0
x15 d15 g15 0 b15 tunnelling_drain
vd15 d15 0 0
vg15 g15 0 0.8
vb15 b15 0 0
.model z16 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15 jtsd=1e-10
m16 d16 g16 0 b16 z16 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd16 d16 0 0
vg16 g16 0 0.8
vb16 b16 0 0
.model z17 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=1 jss=1 jsd=0 bvs=10 xjbvs=1e15 dmcg=1u jtss=1e-10
m17 d17 g17 0 b17 z17 w=10u l=1u nrs=1 nrd=0 ad=10p
vd17 d17 0 0
vg17 g17 0 0.8
vb17 b17 0 0
.model z18 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=1 jss=1 jsd=0 bvs=10 xjbvs=1e15 dmcg=1u jtss=1e-10
m18 d18 g18 0 b18 z18 w=10u l=1u nrs=1 nrd=0 ad=10p
vd18 d18 0 0
vg18 g18 0 0.8
vb18 b18 0 0
.model z19 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=1 jss=0 jsd=1 bvd=10 xjbvd=1e15 dmcg=1u jtsd=1e-10
m19 d19 g19 0 b19 z19 w=10u l=1u nrs=0 nrd=1 as=10p
vd19 d19 0 0
vg19 g19 0 0.8
vb19 b19 0 0
.model z20 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=1 jss=0 jsd=1 bvd=10 xjbvd=1e15 dmcg=1u jtsd=1e-10
m20 d20 g20 0 b20 z20 w=10u l=1u nrs=0 nrd=1 as=10p
vd20 d20 0 0
vg20 g20 0 0.8
vb20 b20 0 0
.model z21 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=0
m21 d21 g21 0 b21 z21 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd21 d21 0 0
vg21 g21 0 0.8
vb21 b21 0 0
.model z22 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=0
m22 d22 g22 0 b22 z22 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd22 d22 0 0
vg22 g22 0 0.8
vb22 b22 0 0
.model z23 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=0
m23 d23 g23 0 b23 z23 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd23 d23 0 0
vg23 g23 0 0.8
vb23 b23 0 0
.model z24 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=0
m24 d24 g24 0 b24 z24 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd24 d24 0 0
vg24 g24 0 0.8
vb24 b24 0 0
* observe: @m1[id] @m1[ibs] @m2[id] @m2[ibs] @m3[id] @m3[ibd] @m4[id] @m4[ibd] @m5[id] @m5[ibs] @m6[id] @m6[ibs] @m7[id] @m7[ibd] @m8[id] @m8[ibd] @m.x9.m1[id] @m.x9.m1[ibs] @m10[id] @m10[ibs] @m.x11.m1[id] @m.x11.m1[ibd] @m12[id] @m12[ibd] @m.x13.m1[id] @m.x13.m1[ibs] @m14[id] @m14[ibs] @m.x15.m1[id] @m.x15.m1[ibd] @m16[id] @m16[ibd] @m17[id] @m17[ibs] @m18[id] @m18[ibs] @m19[id] @m19[ibd] @m20[id] @m20[ibd] @m21[id] @m21[ibs] @m22[id] @m22[ibs] @m23[id] @m23[ibd] @m24[id] @m24[ibd]
.temp 27
.op
