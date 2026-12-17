* BSIM4.5.0 substrate-current-induced body effect on the output conductance (5.7.7 to
* 5.7.14): `pscbe1`, `pscbe2` with the term active. The current carries
* `(Vds - Vdseff) pscbe2 exp(-pscbe1 litl / (Vds - Vdseff)) / Leff` as a factor on the channel
* current, with the exponential flushed where its argument passes -34; `docs/bsim4.md`
* records the probes. `pscbe1` and `pscbe2` are those of the pinned gf180mcu 3.3 V card.
* At four strengths from 1e-5 to 1e-2, from 1.5 V to 6 V, at three lengths, in strong
* inversion, near threshold and in subthreshold, at reverse body bias, on fingers, with DIBL
* output conductance, with the gate-dependent series resistance and on a p-channel card with
* mirrored biases. The current and all three conductances are held.
* The same instances at 125 C.
.model plain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=0
.model weak nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-4
.model mid nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1.638e-5
.model strong nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-3
.model heavy nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-2
.model dibl nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-3 pdiblc1=0.39 pdiblc2=0.0086
.model gate nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-3 rdsw=200 prwg=0.5
.model p_strong pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=-0.3 vth0=-0.3 pscbe2=1e-3
.model sub nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-3
m0 d0 g0  0 0 plain w=10u l=1u
vd0 d0 0 3.0
vg0 g0 0 1.5
m1 d1 g1  0 0 plain w=10u l=1u
vd1 d1 0 6.0
vg1 g1 0 1.5
m2 d2 g2  0 0 mid w=10u l=1u
vd2 d2 0 3.3
vg2 g2 0 3.3
m3 d3 g3  0 0 mid w=10u l=1u
vd3 d3 0 3.3
vg3 g3 0 0.5
m4 d4 g4  0 0 mid w=10u l=0.28u
vd4 d4 0 3.3
vg4 g4 0 3.3
m5 d5 g5  0 0 weak w=10u l=1u
vd5 d5 0 3.0
vg5 g5 0 1.5
m6 d6 g6  0 0 weak w=10u l=1u
vd6 d6 0 5.0
vg6 g6 0 1.5
m7 d7 g7  0 0 strong w=10u l=1u
vd7 d7 0 1.5
vg7 g7 0 1.5
m8 d8 g8  0 0 strong w=10u l=1u
vd8 d8 0 2.0
vg8 g8 0 1.5
m9 d9 g9  0 0 strong w=10u l=1u
vd9 d9 0 3.0
vg9 g9 0 1.5
m10 d10 g10  0 0 strong w=10u l=1u
vd10 d10 0 5.0
vg10 g10 0 1.5
m11 d11 g11  0 0 strong w=10u l=0.15u
vd11 d11 0 3.0
vg11 g11 0 1.5
m12 d12 g12  0 0 strong w=10u l=10u
vd12 d12 0 3.0
vg12 g12 0 1.5
m13 d13 g13  0 0 strong w=10u l=1u
vd13 d13 0 3.0
vg13 g13 0 0.6
m14 d14 g14  0 0 strong w=10u l=1u
vd14 d14 0 3.0
vg14 g14 0 0.4
m15 d15 g15  b15 0 strong w=10u l=1u
vb15 b15 0 -1.5
vd15 d15 0 3.0
vg15 g15 0 1.5
m16 d16 g16  0 0 strong w=40u l=1u nf=4
vd16 d16 0 3.0
vg16 g16 0 1.5
m17 d17 g17  0 0 heavy w=10u l=1u
vd17 d17 0 3.0
vg17 g17 0 1.5
m18 d18 g18  0 0 heavy w=10u l=1u
vd18 d18 0 5.0
vg18 g18 0 1.5
m19 d19 g19  0 0 heavy w=10u l=0.15u
vd19 d19 0 3.0
vg19 g19 0 1.5
m20 d20 g20  0 0 dibl w=10u l=1u
vd20 d20 0 3.0
vg20 g20 0 1.5
m21 d21 g21  0 0 dibl w=10u l=1u
vd21 d21 0 5.0
vg21 g21 0 1.5
m22 d22 g22  0 0 gate w=10u l=1u
vd22 d22 0 3.0
vg22 g22 0 1.5
m23 d23 g23  0 0 p_strong w=10u l=1u
vd23 d23 0 -3.0
vg23 g23 0 -1.5
m24 d24 g24  0 0 p_strong w=10u l=1u
vd24 d24 0 -5.0
vg24 g24 0 -1.5
m25 d25 g25  0 0 sub w=10u l=1u
vd25 d25 0 2.0
vg25 g25 0 0.25
m26 d26 g26  0 0 sub w=10u l=1u
vd26 d26 0 2.0
vg26 g26 0 0.1
.temp 125
.op
* observe: @m0[vgsteff] @m0[vdsat] @m0[vdseff] @m0[id] @m0[gm] @m0[gds] @m0[gmbs] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs]
.end
