* BSIM4.5.0 series resistance with a negative `prwg`: the oracle's parameter check sets a negative gate
* dependence of the resistance to zero on a checked card (paramchk = 1), with a warning, and leaves it on an
* unchecked one. Each card is the `ctl` card of synthetic_cards.sp at vsat = 8e4 m/s, with the internal
* resistance `rdsw = 200` or the external resistances `rsw = 100` and `rdw = 300` of rdsmod = 1. The checked
* cards print the operating point of the card with `prwg = 0` at every bias, to all digits: `gateneg`
* (`prwg = -0.26`) against `plain` on the 10 um by 1 um device, linear and saturated, at a reverse body
* bias, at a higher overdrive, in reverse operation and with `m = 3`; `narrow` against `plain` on the
* 1 um by 0.15 um device; `fingered` against `plain` on four fingers with `m = 3`; `gateone` (`prwg = -1`)
* against `plain`; `eneg` (`prwg = -0.5`) against `eplain` through the external resistances, forward, at a
* reverse body bias and in reverse; and `pneg` against `pplain` on p-channel cards at mirrored biases.
* `unchecked` keeps `prwg = -0.26` on an unchecked card. Each negative card is instantiated at one
* geometry, and no model name is a prefix of another: the oracle's check reaches one geometry of a
* model, the one set up last, and can leave a model out of the check altogether
* (docs/bsim4.md, the source/drain resistance). Seven observables each.

.temp 27
.model plain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=0 paramchk=1
.model gateneg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
.model narrow nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
.model fingered nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
.model gateone nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-1 paramchk=1
.model unchecked nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=0
.model eplain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=0 prwg=0 paramchk=1 rdsmod=1 rsw=100 rdw=300
.model eneg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=0 prwg=-0.5 paramchk=1 rdsmod=1 rsw=100 rdw=300
.model pplain pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=0 paramchk=1
.model pneg pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
m1 d1 g1 0 b1 plain w=10u l=1u
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 gateneg w=10u l=1u
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 plain w=10u l=1u
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 gateneg w=10u l=1u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 gateone w=10u l=1u
vd5 d5 0 0.5
vg5 g5 0 1.5
vb5 b5 0 0
m6 d6 g6 0 b6 plain w=10u l=1u
vd6 d6 0 0.5
vg6 g6 0 1.5
vb6 b6 0 -0.6
m7 d7 g7 0 b7 gateneg w=10u l=1u
vd7 d7 0 0.5
vg7 g7 0 1.5
vb7 b7 0 -0.6
m8 d8 g8 0 b8 unchecked w=10u l=1u
vd8 d8 0 0.5
vg8 g8 0 1.5
vb8 b8 0 0
m9 d9 g9 0 b9 unchecked w=10u l=1u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 -0.6
m10 d10 g10 0 b10 plain w=10u l=1u
vd10 d10 0 1.5
vg10 g10 0 2.5
vb10 b10 0 0
m11 d11 g11 0 b11 gateneg w=10u l=1u
vd11 d11 0 1.5
vg11 g11 0 2.5
vb11 b11 0 0
m12 d12 g12 0 b12 plain w=10u l=1u
vd12 d12 0 -0.5
vg12 g12 0 1.5
vb12 b12 0 0
m13 d13 g13 0 b13 gateneg w=10u l=1u
vd13 d13 0 -0.5
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 plain w=10u l=1u m=3
vd14 d14 0 0.5
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 gateneg w=10u l=1u m=3
vd15 d15 0 0.5
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 plain w=1u l=0.15u
vd16 d16 0 0.5
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 narrow w=1u l=0.15u
vd17 d17 0 0.5
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 plain w=1u l=0.15u
vd18 d18 0 3
vg18 g18 0 1.5
vb18 b18 0 -0.6
m19 d19 g19 0 b19 narrow w=1u l=0.15u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 -0.6
m20 d20 g20 0 b20 plain w=10u l=1u nf=4 m=3
vd20 d20 0 0.5
vg20 g20 0 1.5
vb20 b20 0 0
m21 d21 g21 0 b21 fingered w=10u l=1u nf=4 m=3
vd21 d21 0 0.5
vg21 g21 0 1.5
vb21 b21 0 0
m22 d22 g22 0 b22 plain w=10u l=1u nf=4 m=3
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 -0.6
m23 d23 g23 0 b23 fingered w=10u l=1u nf=4 m=3
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 -0.6
m24 d24 g24 0 b24 eplain w=10u l=1u
vd24 d24 0 0.5
vg24 g24 0 1.5
vb24 b24 0 0
m25 d25 g25 0 b25 eneg w=10u l=1u
vd25 d25 0 0.5
vg25 g25 0 1.5
vb25 b25 0 0
m26 d26 g26 0 b26 eplain w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 -0.6
m27 d27 g27 0 b27 eneg w=10u l=1u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 -0.6
m28 d28 g28 0 b28 eplain w=10u l=1u
vd28 d28 0 -0.5
vg28 g28 0 1.5
vb28 b28 0 0
m29 d29 g29 0 b29 eneg w=10u l=1u
vd29 d29 0 -0.5
vg29 g29 0 1.5
vb29 b29 0 0
m30 d30 g30 0 b30 pplain w=10u l=1u
vd30 d30 0 -0.5
vg30 g30 0 -1.5
vb30 b30 0 0
m31 d31 g31 0 b31 pneg w=10u l=1u
vd31 d31 0 -0.5
vg31 g31 0 -1.5
vb31 b31 0 0
* observe: @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs]
