* Matched terminal currents behind equal diffusion resistances.
* m1-m3 carry gmin alone. m4-m6 have written zero geometry at reverse and forward body bias.
* m7/m8 have equal gate-induced leakage on the physical source and drain on 4.5/4.62.
* m9 reverses the small drain bias of m5. m10/m11 exercise leakage at +1/-1 uV.
* m12 has equal forward diode currents at zero drain bias.
* reltol: 1e-3
.model s1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=0 jsd=0
m1 d1 g1 0 b1 s1 w=10u l=1u nrs=1 nrd=1
vd1 d1 0 0
vg1 g1 0 0.8
vb1 b1 0 -0.5
.model s2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=0 jsd=0
m2 d2 g2 0 b2 s2 w=10u l=1u nrs=1 nrd=1
vd2 d2 0 0
vg2 g2 0 0.8
vb2 b2 0 -0.5
.model s3 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=0 jsd=0
m3 d3 g3 0 b3 s3 w=10u l=1u nrs=1 nrd=1
vd3 d3 0 1n
vg3 g3 0 0.8
vb3 b3 0 -0.5
m4 d4 g4 0 b4 s1 w=10u l=1u nrs=1 nrd=1 ad=0 as=0 pd=0 ps=0
vd4 d4 0 0
vg4 g4 0 0.8
vb4 b4 0 -0.5
m5 d5 g5 0 b5 s1 w=10u l=1u nrs=1 nrd=1 ad=0 as=0 pd=0 ps=0
vd5 d5 0 100u
vg5 g5 0 0.8
vb5 b5 0 0.4
m6 d6 g6 0 b6 s2 w=10u l=1u nrs=1 nrd=1 ad=0 as=0 pd=0 ps=0
vd6 d6 0 0
vg6 g6 0 0.8
vb6 b6 0 -0.5
.model leak45 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0
m7 d7 g7 0 b7 leak45 w=10u l=1u nrs=1 nrd=1
vd7 d7 0 0
vg7 g7 0 -0.1
vb7 b7 0 -0.5
.model leak46 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0
m8 d8 g8 0 b8 leak46 w=10u l=1u nrs=1 nrd=1
vd8 d8 0 0
vg8 g8 0 -0.1
vb8 b8 0 -0.5
m9 d9 g9 0 b9 s1 w=10u l=1u nrs=1 nrd=1 ad=0 as=0 pd=0 ps=0
vd9 d9 0 -100u
vg9 g9 0 0.8
vb9 b9 0 0.4
m10 d10 g10 0 b10 leak46 w=10u l=1u nrs=1 nrd=1
vd10 d10 0 1u
vg10 g10 0 -0.1
vb10 b10 0 -0.5
m11 d11 g11 0 b11 leak45 w=10u l=1u nrs=1 nrd=1
vd11 d11 0 -1u
vg11 g11 0 -0.1
vb11 b11 0 -0.5
m12 d12 g12 0 b12 s1 w=10u l=1u nrs=1 nrd=1 ad=0 as=0 pd=0 ps=0
vd12 d12 0 0
vg12 g12 0 0.8
vb12 b12 0 0.4
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[isub] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[isub] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[isub] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[isub] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[isub] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[isub] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[isub] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m11[isub] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m12[isub]
.temp 27
.op
