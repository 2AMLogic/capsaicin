* BSIM4.5.0 temperature coefficient of the subthreshold offset (12.1.3): `tvoff`, as
* the oracle applies it. The manual adds `tvoff (T/Tnom - 1)` to `voff`; the oracle scales
* the offset instead, `voff (1 + tvoff (T - Tnom))`, the difference from the card's `tnom`
* in kelvin. The scaling is a pure shift of the offset that the card with the scaled `voff`
* reproduces at every gate bias; `docs/bsim4.md` records the probes. At the nominal
* temperature nothing changes; below it and above it, linearly in `tvoff`. In subthreshold,
* near threshold, at moderate inversion and in saturation, for a positive offset and a
* large negative one, with the length term of `tvoff`, with `voffl`, with a nondefault
* swing factor, on a p-channel card with mirrored biases, at another `tnom`, at reverse
* body bias and at three lengths and two widths. The threshold does not move; the gate
* overdrive, the current and all three conductances are held.
* At -40 C, 67 K below nominal, m20 and m21 drive the overdrive
* denominator exponential into saturation. m22 approaches the limit from below.
.model plain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0
.model scaled nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.01
.model stronger nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.05
.model positive nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=0.1 tvoff=0.01
.model large nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.4 tvoff=0.01
.model geom nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.01 ltvoff=0.01
.model offl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 voffl=1e-8 tvoff=0.01
.model swing nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.01 nfactor=0.5 minv=0.3
.model p_scaled pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 voff=-0.08 tvoff=0.01
.model tnom30 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.01 tnom=30
.model cold_sat_a nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.2
.model cold_sat_b nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.2 tvoff=0.1
.model cold_near_sat nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 voff=-0.08 tvoff=0.138
m0 d0 g0  0 0 plain w=10u l=1u
vd0 d0 0 0.05
vg0 g0 0 0.1
m1 d1 g1  0 0 scaled w=10u l=1u
vd1 d1 0 0.05
vg1 g1 0 0.1
m2 d2 g2  0 0 scaled w=10u l=1u
vd2 d2 0 0.05
vg2 g2 0 0.25
m3 d3 g3  0 0 scaled w=10u l=1u
vd3 d3 0 0.05
vg3 g3 0 0.6
m4 d4 g4  0 0 scaled w=10u l=1u
vd4 d4 0 1.2
vg4 g4 0 1.5
m5 d5 g5  0 0 stronger w=10u l=1u
vd5 d5 0 0.05
vg5 g5 0 0.1
m6 d6 g6  0 0 stronger w=10u l=1u
vd6 d6 0 0.05
vg6 g6 0 0.3
m7 d7 g7  0 0 positive w=10u l=1u
vd7 d7 0 0.05
vg7 g7 0 0.1
m8 d8 g8  0 0 large w=10u l=1u
vd8 d8 0 0.05
vg8 g8 0 0.1
m9 d9 g9  0 0 geom w=10u l=1u
vd9 d9 0 0.05
vg9 g9 0 0.1
m10 d10 g10  0 0 geom w=10u l=0.5u
vd10 d10 0 0.05
vg10 g10 0 0.3
m11 d11 g11  0 0 offl w=10u l=1u
vd11 d11 0 0.05
vg11 g11 0 0.1
m12 d12 g12  0 0 swing w=10u l=1u
vd12 d12 0 0.05
vg12 g12 0 0.1
m13 d13 g13  0 0 p_scaled w=10u l=1u
vd13 d13 0 -0.05
vg13 g13 0 -0.1
m14 d14 g14  0 0 p_scaled w=10u l=1u
vd14 d14 0 -1.2
vg14 g14 0 -1.5
m15 d15 g15  0 0 tnom30 w=10u l=1u
vd15 d15 0 0.05
vg15 g15 0 0.1
m16 d16 g16  b16 0 scaled w=10u l=1u
vb16 b16 0 -1.5
vd16 d16 0 0.05
vg16 g16 0 0.6
m17 d17 g17  0 0 scaled w=10u l=0.15u
vd17 d17 0 0.05
vg17 g17 0 0.1
m18 d18 g18  0 0 scaled w=10u l=10u
vd18 d18 0 0.05
vg18 g18 0 0.1
m19 d19 g19  0 0 scaled w=1u l=1u
vd19 d19 0 0.05
vg19 g19 0 0.1
m20 d0 g0 0 0 cold_sat_a w=10u l=1u
m21 d0 g0 0 0 cold_sat_b w=10u l=1u
m22 d0 g0 0 0 cold_near_sat w=10u l=1u
.temp -40
.op
* observe: @m0[vth] @m0[vgsteff] @m0[id] @m0[gm] @m0[gds] @m0[gmbs] @m1[vth] @m1[vgsteff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vgsteff] @m21[vgsteff] @m22[vgsteff]
.end
