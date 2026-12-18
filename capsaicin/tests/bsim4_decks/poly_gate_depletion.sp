* BSIM4.5.0 poly-gate depletion (1.2.4 to 1.2.6) on the base card of current_terms.sp: the gate
* overdrive of (3.1.6a) less the bandgap-limited drop. m26 and m27 check gds through saturation.
* m28 to m31 extend the gate bias toward the bandgap limit. The other cases cover doping units,
* physical oxide thickness, a given vfb and mirrored p-channel biases.
.model gate_lbelow nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 lngate=0.9999e23
.model gate_labove nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 lngate=1.0001e23
.model gate_wbelow nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 wngate=0.9999e23
.model gate_wabove nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 wngate=1.0001e23
.model gate_pbelow nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 pngate=0.9999e23
.model gate_pabove nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 pngate=1.0001e23
.model pd21 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e21
.model pd20 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e20
.model pd18 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e18
.model pdm nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e30
.model pdp nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e21 toxp=5e-9
.model pdv nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e21 vfb=-0.9
.model pdk nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e21 k1=0.6
.model pdn pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=1e21 vth0=-0.3
.model pd2e20 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=2e20
.model pd5e18 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18
m1 d1 g1 0 b1 pd21 l=1u w=10u
vd1 d1 0 0.05
vg1 g1 0 0.2
vb1 b1 0 0
m2 d2 g2 0 b2 pd21 l=1u w=10u
vd2 d2 0 0.05
vg2 g2 0 0.3
vb2 b2 0 0
m3 d3 g3 0 b3 pd21 l=1u w=10u
vd3 d3 0 0.05
vg3 g3 0 0.5
vb3 b3 0 0
m4 d4 g4 0 b4 pd21 l=1u w=10u
vd4 d4 0 0.05
vg4 g4 0 1.0
vb4 b4 0 0
m5 d5 g5 0 b5 pd21 l=1u w=10u
vd5 d5 0 0.05
vg5 g5 0 1.5
vb5 b5 0 0
m6 d6 g6 0 b6 pd21 l=1u w=10u
vd6 d6 0 0.05
vg6 g6 0 2.0
vb6 b6 0 0
m7 d7 g7 0 b7 pd21 l=1u w=10u
vd7 d7 0 0.05
vg7 g7 0 3.0
vb7 b7 0 0
m8 d8 g8 0 b8 pd21 l=1u w=10u
vd8 d8 0 0.05
vg8 g8 0 4.0
vb8 b8 0 0
m9 d9 g9 0 b9 pd21 l=1u w=10u
vd9 d9 0 0.05
vg9 g9 0 6.0
vb9 b9 0 0
m10 d10 g10 0 b10 pd21 l=1u w=10u
vd10 d10 0 0.05
vg10 g10 0 4.0
vb10 b10 0 -1.5
m11 d11 g11 0 b11 pd21 l=1u w=10u
vd11 d11 0 3.0
vg11 g11 0 4.0
vb11 b11 0 0
m12 d12 g12 0 b12 pd21 l=1u w=10u
vd12 d12 0 3.0
vg12 g12 0 4.0
vb12 b12 0 -1.5
m13 d13 g13 0 b13 pd21 l=0.15u w=10u
vd13 d13 0 3.0
vg13 g13 0 2.0
vb13 b13 0 0
m14 d14 g14 0 b14 pd20 l=1u w=10u
vd14 d14 0 0.05
vg14 g14 0 0.5
vb14 b14 0 0
m15 d15 g15 0 b15 pd20 l=1u w=10u
vd15 d15 0 0.05
vg15 g15 0 0.8
vb15 b15 0 0
m16 d16 g16 0 b16 pd20 l=1u w=10u
vd16 d16 0 0.05
vg16 g16 0 1.0
vb16 b16 0 0
m17 d17 g17 0 b17 pd20 l=1u w=10u
vd17 d17 0 3.0
vg17 g17 0 1.0
vb17 b17 0 0
m18 d18 g18 0 b18 pd18 l=1u w=10u
vd18 d18 0 0.05
vg18 g18 0 3.0
vb18 b18 0 0
m19 d19 g19 0 b19 pdm l=1u w=10u
vd19 d19 0 0.05
vg19 g19 0 3.0
vb19 b19 0 0
m20 d20 g20 0 b20 pdp l=1u w=10u
vd20 d20 0 0.05
vg20 g20 0 3.0
vb20 b20 0 0
m21 d21 g21 0 b21 pdv l=1u w=10u
vd21 d21 0 0.05
vg21 g21 0 3.0
vb21 b21 0 0
m22 d22 g22 0 b22 pdk l=1u w=10u
vd22 d22 0 0.05
vg22 g22 0 3.0
vb22 b22 0 0
m23 d23 g23 0 b23 pdn l=1u w=10u
vd23 d23 0 -0.05
vg23 g23 0 -3.0
vb23 b23 0 0
m24 d24 g24 0 b24 pdn l=1u w=10u
vd24 d24 0 -0.05
vg24 g24 0 -3.0
vb24 b24 0 1.5
m25 d25 g25 0 b25 pdn l=1u w=10u
vd25 d25 0 -3.0
vg25 g25 0 -4.0
vb25 b25 0 0
m26 d26 g26 0 b26 pd20 l=1u w=10u
vd26 d26 0 1
vg26 g26 0 1
vb26 b26 0 0
m27 d27 g27 0 b27 pd2e20 l=1u w=10u
vd27 d27 0 2
vg27 g27 0 2.4
vb27 b27 0 -1
m28 d28 g28 0 b28 pd20 l=1u w=10u
vd28 d28 0 0.05
vg28 g28 0 6
vb28 b28 0 0
m29 d29 g29 0 b29 pd5e18 l=1u w=10u
vd29 d29 0 1
vg29 g29 0 2.4
vb29 b29 0 0
m30 d30 g30 0 b30 pd5e18 l=1u w=10u
vd30 d30 0 1
vg30 g30 0 4
vb30 b30 0 0
m31 d31 g31 0 b31 pd5e18 l=1u w=10u
vd31 d31 0 1
vg31 g31 0 12
vb31 b31 0 0
* Geometry doping terms straddle the 1e23 unit threshold.
vdg dg 0 2
vgg gg 0 1.5
m101 dg gg 0 0 gate_lbelow l=1u w=10u
m102 dg gg 0 0 gate_labove l=1u w=10u
m103 dg gg 0 0 gate_wbelow l=1u w=10u
m104 dg gg 0 0 gate_wabove l=1u w=10u
m105 dg gg 0 0 gate_pbelow l=1u w=10u
m106 dg gg 0 0 gate_pabove l=1u w=10u
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m101[id] @m102[id] @m103[id] @m104[id] @m105[id] @m106[id]
