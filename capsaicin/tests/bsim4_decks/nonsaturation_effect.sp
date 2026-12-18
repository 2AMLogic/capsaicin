* BSIM4.5.0 non-saturation effect (5.6.2) on the base card of current_terms.sp: Vdsat from the
* quadratic with lambda = a1 Vgsteff + a2 at a1 = 0, without and with the series resistance, on
* cards of both polarity. The oracle departs from (5.6.2e) once a1 is nonzero (docs/bsim4.md).
.model ns96 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.96
.model ns99 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.99
.model ns50 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.5
.model ns110 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=1.1
.model nsr96 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 vsat=8e4 a2=0.96
.model nsr50 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 vsat=8e4 a2=0.5
.model nsr110 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 vsat=8e4 a2=1.1
.model nsp96 pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.96 vth0=-0.3
.model nspr96 pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 vsat=8e4 a2=0.96 vth0=-0.3
m1 d1 g1 0 b1 ns96 l=1u w=10u
vd1 d1 0 0.05
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 ns96 l=1u w=10u
vd2 d2 0 0.05
vg2 g2 0 1.5
vb2 b2 0 -1.5
m3 d3 g3 0 b3 ns96 l=1u w=10u
vd3 d3 0 0.05
vg3 g3 0 0.5
vb3 b3 0 0
m4 d4 g4 0 b4 ns96 l=1u w=10u
vd4 d4 0 0.05
vg4 g4 0 3.0
vb4 b4 0 0
m5 d5 g5 0 b5 ns96 l=1u w=10u
vd5 d5 0 3.0
vg5 g5 0 1.5
vb5 b5 0 0
m6 d6 g6 0 b6 ns96 l=1u w=10u
vd6 d6 0 3.0
vg6 g6 0 1.5
vb6 b6 0 -1.5
m7 d7 g7 0 b7 ns96 l=0.15u w=10u
vd7 d7 0 3.0
vg7 g7 0 1.5
vb7 b7 0 0
m8 d8 g8 0 b8 ns99 l=1u w=10u
vd8 d8 0 0.05
vg8 g8 0 1.5
vb8 b8 0 0
m9 d9 g9 0 b9 ns99 l=1u w=10u
vd9 d9 0 3.0
vg9 g9 0 1.5
vb9 b9 0 0
m10 d10 g10 0 b10 ns50 l=1u w=10u
vd10 d10 0 0.05
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 ns50 l=1u w=10u
vd11 d11 0 0.05
vg11 g11 0 0.5
vb11 b11 0 0
m12 d12 g12 0 b12 ns50 l=1u w=10u
vd12 d12 0 3.0
vg12 g12 0 1.5
vb12 b12 0 0
m13 d13 g13 0 b13 ns50 l=0.15u w=10u
vd13 d13 0 3.0
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 ns110 l=1u w=10u
vd14 d14 0 0.05
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 ns110 l=1u w=10u
vd15 d15 0 3.0
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 nsr96 l=0.15u w=10u
vd16 d16 0 0.05
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 nsr96 l=0.15u w=10u
vd17 d17 0 0.05
vg17 g17 0 1.5
vb17 b17 0 -1.5
m18 d18 g18 0 b18 nsr96 l=0.15u w=10u
vd18 d18 0 0.05
vg18 g18 0 0.5
vb18 b18 0 0
m19 d19 g19 0 b19 nsr96 l=0.15u w=10u
vd19 d19 0 3.0
vg19 g19 0 1.5
vb19 b19 0 0
m20 d20 g20 0 b20 nsr96 l=0.15u w=10u
vd20 d20 0 3.0
vg20 g20 0 1.5
vb20 b20 0 -1.5
m21 d21 g21 0 b21 nsr96 l=1u w=10u
vd21 d21 0 0.05
vg21 g21 0 1.5
vb21 b21 0 0
m22 d22 g22 0 b22 nsr50 l=0.15u w=10u
vd22 d22 0 0.05
vg22 g22 0 1.5
vb22 b22 0 0
m23 d23 g23 0 b23 nsr50 l=0.15u w=10u
vd23 d23 0 3.0
vg23 g23 0 1.5
vb23 b23 0 0
m24 d24 g24 0 b24 nsr110 l=0.15u w=10u
vd24 d24 0 0.05
vg24 g24 0 1.5
vb24 b24 0 0
m25 d25 g25 0 b25 nsr110 l=0.15u w=10u
vd25 d25 0 3.0
vg25 g25 0 1.5
vb25 b25 0 0
m26 d26 g26 0 b26 nsp96 l=1u w=10u
vd26 d26 0 -0.05
vg26 g26 0 -1.5
vb26 b26 0 0
m27 d27 g27 0 b27 nsp96 l=1u w=10u
vd27 d27 0 -3.0
vg27 g27 0 -1.5
vb27 b27 0 1.5
m28 d28 g28 0 b28 nspr96 l=0.15u w=10u
vd28 d28 0 -0.05
vg28 g28 0 -1.5
vb28 b28 0 0
m29 d29 g29 0 b29 nspr96 l=0.15u w=10u
vd29 d29 0 -3.0
vg29 g29 0 -1.5
vb29 b29 0 0
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs]
