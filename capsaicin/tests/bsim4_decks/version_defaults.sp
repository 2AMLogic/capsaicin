* The defaults of the two BSIM4 lines (`version = 4.5` and the 4.6 line, which the oracle runs as
* 4.6.5): an omitted `ud` is 1e14 on a 4.5 card and 0 on a 4.6 card, the one default that differs
* between the lines among the parameters the DC core reads (`docs/bsim4.md`, the 4.6 defaults;
* `vfb` differs too but the threshold entry points refuse a card that omits `vth0`). ua, ub and
* uc are zero, so ud is the only mobility term. Each n-channel card is held at Vds = 0.05 V,
* Vgs = 0.2 V (subthreshold), at 0.1 V and 1.5 V (linear), at 2 V and 1.5 V (saturation) and at
* 0.1 V, 1.0 V with Vbs = -1.5 V on a 1 um device; each p-channel card at the mirrored biases of
* the first two. `4.62` is the value the sky130 `pfet_20v0` card writes.
* reltol: 2e-4
.model n45_written nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 ud=1e14
.model n45_omitted nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 
.model n45_zero nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 ud=0
.model n46_omitted nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 
.model n46_zero nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 ud=0
.model n462_omitted nmos level=54 version=4.62 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 
.model p45_written pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 ud=1e14
.model p45_omitted pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 
.model p46_omitted pmos level=54 version=4.6 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 
.model p46_zero pmos level=54 version=4.6 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 ud=0
m1 d1 g1 0 b1 n45_written w=10u l=0.15u
vd1 d1 0 0.05
vg1 g1 0 0.2
vb1 b1 0 0
m2 d2 g2 0 b2 n45_written w=10u l=0.15u
vd2 d2 0 0.1
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 n45_written w=10u l=0.15u
vd3 d3 0 2
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 n45_written w=10u l=0.15u
vd4 d4 0 0.1
vg4 g4 0 1
vb4 b4 0 -1.5
m5 d5 g5 0 b5 n45_omitted w=10u l=0.15u
vd5 d5 0 0.05
vg5 g5 0 0.2
vb5 b5 0 0
m6 d6 g6 0 b6 n45_omitted w=10u l=0.15u
vd6 d6 0 0.1
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 n45_omitted w=10u l=0.15u
vd7 d7 0 2
vg7 g7 0 1.5
vb7 b7 0 0
m8 d8 g8 0 b8 n45_omitted w=10u l=0.15u
vd8 d8 0 0.1
vg8 g8 0 1
vb8 b8 0 -1.5
m9 d9 g9 0 b9 n45_zero w=10u l=0.15u
vd9 d9 0 0.05
vg9 g9 0 0.2
vb9 b9 0 0
m10 d10 g10 0 b10 n45_zero w=10u l=0.15u
vd10 d10 0 0.1
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 n45_zero w=10u l=0.15u
vd11 d11 0 2
vg11 g11 0 1.5
vb11 b11 0 0
m12 d12 g12 0 b12 n45_zero w=10u l=0.15u
vd12 d12 0 0.1
vg12 g12 0 1
vb12 b12 0 -1.5
m13 d13 g13 0 b13 n46_omitted w=10u l=0.15u
vd13 d13 0 0.05
vg13 g13 0 0.2
vb13 b13 0 0
m14 d14 g14 0 b14 n46_omitted w=10u l=0.15u
vd14 d14 0 0.1
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 n46_omitted w=10u l=0.15u
vd15 d15 0 2
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 n46_omitted w=10u l=0.15u
vd16 d16 0 0.1
vg16 g16 0 1
vb16 b16 0 -1.5
m17 d17 g17 0 b17 n46_zero w=10u l=0.15u
vd17 d17 0 0.05
vg17 g17 0 0.2
vb17 b17 0 0
m18 d18 g18 0 b18 n46_zero w=10u l=0.15u
vd18 d18 0 0.1
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 n46_zero w=10u l=0.15u
vd19 d19 0 2
vg19 g19 0 1.5
vb19 b19 0 0
m20 d20 g20 0 b20 n46_zero w=10u l=0.15u
vd20 d20 0 0.1
vg20 g20 0 1
vb20 b20 0 -1.5
m21 d21 g21 0 b21 n462_omitted w=10u l=0.15u
vd21 d21 0 0.05
vg21 g21 0 0.2
vb21 b21 0 0
m22 d22 g22 0 b22 n462_omitted w=10u l=0.15u
vd22 d22 0 0.1
vg22 g22 0 1.5
vb22 b22 0 0
m23 d23 g23 0 b23 n462_omitted w=10u l=0.15u
vd23 d23 0 2
vg23 g23 0 1.5
vb23 b23 0 0
m24 d24 g24 0 b24 n462_omitted w=10u l=0.15u
vd24 d24 0 0.1
vg24 g24 0 1
vb24 b24 0 -1.5
m25 d25 g25 0 b25 p45_written w=10u l=0.15u
vd25 d25 0 -1.2
vg25 g25 0 -1.5
vb25 b25 0 1
m26 d26 g26 0 b26 p45_written w=10u l=0.15u
vd26 d26 0 -0.05
vg26 g26 0 -0.2
vb26 b26 0 0
m27 d27 g27 0 b27 p45_omitted w=10u l=0.15u
vd27 d27 0 -1.2
vg27 g27 0 -1.5
vb27 b27 0 1
m28 d28 g28 0 b28 p45_omitted w=10u l=0.15u
vd28 d28 0 -0.05
vg28 g28 0 -0.2
vb28 b28 0 0
m29 d29 g29 0 b29 p46_omitted w=10u l=0.15u
vd29 d29 0 -1.2
vg29 g29 0 -1.5
vb29 b29 0 1
m30 d30 g30 0 b30 p46_omitted w=10u l=0.15u
vd30 d30 0 -0.05
vg30 g30 0 -0.2
vb30 b30 0 0
m31 d31 g31 0 b31 p46_zero w=10u l=0.15u
vd31 d31 0 -1.2
vg31 g31 0 -1.5
vb31 b31 0 1
m32 d32 g32 0 b32 p46_zero w=10u l=0.15u
vd32 d32 0 -0.05
vg32 g32 0 -0.2
vb32 b32 0 0
.op
* observe: @m1[id] @m1[vdsat] @m1[gm] @m1[gmbs] @m2[id] @m2[vdsat] @m2[gm] @m2[gmbs] @m3[id] @m3[vdsat] @m3[gm] @m3[gmbs] @m4[id] @m4[vdsat] @m4[gm] @m4[gmbs] @m5[id] @m5[vdsat] @m5[gm] @m5[gmbs] @m6[id] @m6[vdsat] @m6[gm] @m6[gmbs] @m7[id] @m7[vdsat] @m7[gm] @m7[gmbs] @m8[id] @m8[vdsat] @m8[gm] @m8[gmbs] @m9[id] @m9[vdsat] @m9[gm] @m9[gmbs] @m10[id] @m10[vdsat] @m10[gm] @m10[gmbs] @m11[id] @m11[vdsat] @m11[gm] @m11[gmbs] @m12[id] @m12[vdsat] @m12[gm] @m12[gmbs] @m13[id] @m13[vdsat] @m13[gm] @m13[gmbs] @m14[id] @m14[vdsat] @m14[gm] @m14[gmbs] @m15[id] @m15[vdsat] @m15[gm] @m15[gmbs] @m16[id] @m16[vdsat] @m16[gm] @m16[gmbs] @m17[id] @m17[vdsat] @m17[gm] @m17[gmbs] @m18[id] @m18[vdsat] @m18[gm] @m18[gmbs] @m19[id] @m19[vdsat] @m19[gm] @m19[gmbs] @m20[id] @m20[vdsat] @m20[gm] @m20[gmbs] @m21[id] @m21[vdsat] @m21[gm] @m21[gmbs] @m22[id] @m22[vdsat] @m22[gm] @m22[gmbs] @m23[id] @m23[vdsat] @m23[gm] @m23[gmbs] @m24[id] @m24[vdsat] @m24[gm] @m24[gmbs] @m25[id] @m25[vdsat] @m25[gm] @m25[gmbs] @m26[id] @m26[vdsat] @m26[gm] @m26[gmbs] @m27[id] @m27[vdsat] @m27[gm] @m27[gmbs] @m28[id] @m28[vdsat] @m28[gm] @m28[gmbs] @m29[id] @m29[vdsat] @m29[gm] @m29[gmbs] @m30[id] @m30[vdsat] @m30[gm] @m30[gmbs] @m31[id] @m31[vdsat] @m31[gm] @m31[gmbs] @m32[id] @m32[vdsat] @m32[gm] @m32[gmbs]
