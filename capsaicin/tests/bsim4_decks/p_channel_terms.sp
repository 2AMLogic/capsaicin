* BSIM4.5.0 p-channel drain current: the cards of current_terms.sp, mobility_terms.sp, resistance_terms.sp,
* output_conductance.sp, impact_ionisation.sp and dc_edge_cases.sp as pmos (vth0 negated, every other
* value as on the nmos card), at the biases mirrored about zero: a p-channel card conducts in forward
* operation with the gate and the drain below the source and the body above it. The oracle prints the
* same vth, vgsteff, vdsat, vdseff, id, gm, gds, gmbs and isub as on the nmos card at the mirrored bias;
* id and isub are positive there for either polarity. The last group gives vfb, a value of the equivalent
* n-channel device on a card of either polarity, beside its n-channel control.
.model base pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* n-factor, minimum-inversion and interface-trap terms of the swing (3.1.6b, 3.2.3)
.model swing pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 nfactor=2 minv=0.5 cit=1e-4
* the bulk charge factor with every term of (5.1.1) and (5.1.2) active
.model abulk pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a0=0.8 ags=0.3 keta=-0.1 b0=1e-7 b1=5e-8 lpeb=1e-7 k2=0.2 k3=40 k3b=0.3
* the width at bias (1.3.2a)
.model weff pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 wint=1e-8 dwg=-2e-9 dwb=2e-9
* every mobility term at once (5.2.4, 5.2.7)
.model mob pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=1e-9 ub=1e-18 uc=-4.65e-11 ud=1e14 up=0.05 lp=1e-7 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* series resistance with a low saturation velocity, for Vdsat (5.6.2) and the current (5.4.5)
.model rds pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=8e4 pscbe1=1e8 pscbe2=0 paramchk=0
* channel-length modulation without and with series resistance
.model clm pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model mid pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-3 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* the DIBL output conductance (5.7.9), with and without its body dependence
.model dibl pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0.39 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model dibl_body pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0.39 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pdiblcb=0.1
.model diblb pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0.39 pdiblc2=0.0086 pdiblcb=0.1 pvag=0.5 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* gate-bias dependence of the output conductance (5.7.7) and impact ionisation (6.1.1)
.model pvag pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pvag=3
.model impact pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=10 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* every threshold term of chapter 2 at once: body (k2), pocket, narrow width, short channel and DIBL
.model full pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.2 lpe0=1.74e-7 lpeb=1e-7 k3=80 k3b=0.3 eta0=0.08 etab=0 dvt0=2.2 dvt0w=1 dsub=0.56 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* vfb given with vth0 (3.1.3 to 3.1.5): the same value on an nmos card, which is the control, and on a
* pmos card, where the offset vth0 - vfb - phis is active at -0.9 V and clamped at 0.9 V
.model vfbn nmos level=54 version=4.5 vth0=0.3 vfb=-0.9 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model vfbp pmos level=54 version=4.5 vth0=-0.3 vfb=-0.9 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model vfbp_pos pmos level=54 version=4.5 vth0=-0.3 vfb=0.9 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
* forward operation: linear and saturated, with the body at the source and reverse-biased
m1 d1 g1 0 0 base w=10u l=1u
m2 d2 g2 0 0 base w=10u l=1u
m3 d3 g3 0 b3 base w=10u l=1u
m4 d4 g4 0 0 base w=10u l=0.15u
* below threshold
m5 d5 g5 0 0 base w=10u l=1u
* reverse operation: the drain 1 V above the source, so the external drain is the
* operating source, with the body at the external source and then at the operating source
m6 dr gr 0 0 base w=10u l=1u
m7 dr gr 0 dr base w=10u l=1u
* zero drain bias, parallel multiplicity, and four fingers beside the one-finger control
m8 d8 g8 0 0 base w=10u l=1u
m9 d9 g9 0 0 base w=10u l=1u m=2
m10 d10 g10 0 0 mid w=40u l=1u nf=4
m11 d10 g10 0 0 mid w=10u l=1u
* the swing factor, the bulk charge factor and the width at bias
m12 d12 g12 0 0 swing w=10u l=1u
m13 d13 g13 0 b13 abulk w=10u l=1u
m14 d14 g14 0 0 weff w=10u l=1u
* the mobility at a long and a short channel
m15 d15 g15 0 b15 mob w=10u l=1u
m16 d16 g16 0 b16 mob w=10u l=0.15u
* the series resistance at 0.5 V and at zero drain bias
m17 d17 g17 0 0 rds w=10u l=0.15u
m18 d18 g18 0 0 rds w=10u l=0.15u
* channel-length modulation without and with series resistance, and the DIBL output conductance
m19 d19 g19 0 0 clm w=10u l=1u
m20 d20 g20 0 0 clm w=10u l=1u
m21 d21 g21 0 b21 diblb w=10u l=1u
m22 d22 g22 0 0 dibl w=10u l=0.15u
m23 d23 g23 0 b23 dibl_body w=10u l=0.15u
m24 d24 g24 0 0 pvag w=10u l=1u
* impact ionisation, forward at two drain biases and multiplicities, and reverse
m25 d25 g25 0 0 impact w=10u l=1u
m26 d26 g26 0 0 impact w=10u l=0.15u
m27 dr gr 0 dr impact w=10u l=1u
m28 d25 g25 0 0 impact w=10u l=1u m=2
* every threshold term at once, at a short and narrow channel
m29 d29 g29 0 b29 full w=0.3u l=0.15u
* vfb given: the n-channel control beside the two p-channel cards
m30 dn gn 0 0 vfbn w=10u l=1u
m31 dp gp 0 0 vfbp w=10u l=1u
m32 dp2 gp2 0 0 vfbp_pos w=10u l=1u
vd1 d1 0 -0.5
vg1 g1 0 -1.5
vd2 d2 0 -3
vg2 g2 0 -1.5
vd3 d3 0 -0.5
vg3 g3 0 -1.5
vb3 b3 0 1.5
vd4 d4 0 -0.5
vg4 g4 0 -1.5
vd5 d5 0 -0.05
vg5 g5 0 -0.1
vdr dr 0 1
vgr gr 0 -0.5
vd8 d8 0 0
vg8 g8 0 -1.5
vd9 d9 0 -0.5
vg9 g9 0 -1.5
vd10 d10 0 -1.2
vg10 g10 0 -1.5
vd12 d12 0 -0.5
vg12 g12 0 -1.5
vd13 d13 0 -0.5
vg13 g13 0 -1.5
vb13 b13 0 1.5
vd14 d14 0 -0.5
vg14 g14 0 -1.5
vd15 d15 0 -0.2
vg15 g15 0 -1.5
vb15 b15 0 1.5
vd16 d16 0 -0.2
vg16 g16 0 -1.5
vb16 b16 0 1.5
vd17 d17 0 -0.5
vg17 g17 0 -1.5
vd18 d18 0 0
vg18 g18 0 -1.5
vd19 d19 0 -1.2
vg19 g19 0 -1.5
vd20 d20 0 -3
vg20 g20 0 -1.5
vd21 d21 0 -3
vg21 g21 0 -1.5
vb21 b21 0 1.5
vd22 d22 0 -0.5
vg22 g22 0 -1.5
vd23 d23 0 -0.5
vg23 g23 0 -1.5
vb23 b23 0 1.5
vd24 d24 0 -3
vg24 g24 0 -1.5
vd25 d25 0 -3
vg25 g25 0 -1.5
vd26 d26 0 -5
vg26 g26 0 -1.5
vd29 d29 0 -0.5
vg29 g29 0 -1.5
vb29 b29 0 1.5
vdn dn 0 0.5
vgn gn 0 1.5
vdp dp 0 -0.5
vgp gp 0 -1.5
vdp2 dp2 0 -0.5
vgp2 gp2 0 -1.5
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m15[id] @m15[gm] @m16[id] @m16[gm] @m17[vth] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[id] @m20[gds] @m21[id] @m21[gds] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[id] @m25[isub] @m26[id] @m26[isub] @m27[id] @m27[isub] @m28[id] @m28[isub] @m29[vth] @m29[vgsteff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[id] @m30[gm] @m31[id] @m31[gm] @m32[id] @m32[gm]
