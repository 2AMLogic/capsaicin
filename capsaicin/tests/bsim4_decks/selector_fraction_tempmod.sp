* BSIM4 `tempmod` written as a fraction (ngspice-47), at 125 C: the oracle reads the selector as the nearest integer, a half
* taken upward, as it reads `mobmod` and `rdsmod` (`selector_fraction.sp`), and its parameter check resets an integer it has no
* temperature model for to the default of 0 with a warning. The cards carry the coefficients of `temperature_model.sp`: at
* `tempmod = 1` the velocity is `vsat (1 - at (T - Tnom))` and each resistance is multiplied by `1 + prt (T - Tnom)`, where
* `tempmod = 0` adds the coefficient times `T/Tnom - 1`, so `ft1` and `ft0` differ away from `tnom`. `ft0` and `ft1` are the
* controls: `fta` (0.4) and `fte` (-0.6) are read as 0, `ftb` (0.5), `ftc` (1.4) and `ftf` (0.49999999999999994, the double
* next below a half) as 1, and `ftd` (3) and `ftg` (2.5, read as 3) are reset to 0 on the 4.5 line, whichever of `tempmod`
* and `version` the card writes first (`ftg` writes `version` after). `gt0`, `gt1`, `gtb` (0.5) and `gtc` (1.4) are of the
* 4.6 line, where the core holds a zero `ud` alone, and `pt0`, `pt1` and `ptb` (0.5) p-channel. `tempmod = 1.5`, read as 2, is
* a model the oracle keeps and the core refuses (`refused/selector_fraction_junction.sp`). The fraction dropped would make
* `ftb`, `ftf` and `ptb` the cards at 0 and `ftd` and `ftg` the cards at 1. The instances repeat `ftb` beside `ft1` and `ftd`
* beside `ft0` at zero body bias, at a low drain bias, near threshold and at a larger reverse body bias.
* This is the hot corner, 98 K above the `tnom` of the cards, where `tempmod` 0 and 1 differ;
* `selector_fraction_tempmod_cold.sp` repeats the deck below `tnom`.
* reltol: 2e-4
.model ft0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0
.model ft1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1
.model fta nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0.4
.model ftb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0.5
.model ftc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1.4
.model ftd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=3
.model fte nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=-0.6
.model ftf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0.49999999999999994
.model ftg nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=2.5 version=4.5
.model gt0 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0
.model gt1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1
.model gtb nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0.5
.model gtc nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1.4
.model pt0 pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0
.model pt1 pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1
.model ptb pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=0.5
m1 d1 g1 0 b1 ft0 w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 -0.3
m2 d2 g2 0 b2 ft1 w=10u l=1u
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 -0.3
m3 d3 g3 0 b3 fta w=10u l=1u
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 -0.3
m4 d4 g4 0 b4 ftb w=10u l=1u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 -0.3
m5 d5 g5 0 b5 ftc w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 -0.3
m6 d6 g6 0 b6 ftd w=10u l=1u
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 -0.3
m7 d7 g7 0 b7 fte w=10u l=1u
vd7 d7 0 3
vg7 g7 0 1.5
vb7 b7 0 -0.3
m8 d8 g8 0 b8 ftf w=10u l=1u
vd8 d8 0 3
vg8 g8 0 1.5
vb8 b8 0 -0.3
m9 d9 g9 0 b9 ftg w=10u l=1u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 -0.3
m10 d10 g10 0 b10 gt0 w=10u l=1u
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 -0.3
m11 d11 g11 0 b11 gt1 w=10u l=1u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 -0.3
m12 d12 g12 0 b12 gtb w=10u l=1u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 -0.3
m13 d13 g13 0 b13 gtc w=10u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 -0.3
m14 d14 g14 0 b14 pt0 w=10u l=1u
vd14 d14 0 -3
vg14 g14 0 -1.5
vb14 b14 0 0.3
m15 d15 g15 0 b15 pt1 w=10u l=1u
vd15 d15 0 -3
vg15 g15 0 -1.5
vb15 b15 0 0.3
m16 d16 g16 0 b16 ptb w=10u l=1u
vd16 d16 0 -3
vg16 g16 0 -1.5
vb16 b16 0 0.3
m17 d17 g17 0 b17 ft1 w=10u l=1u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 ftb w=10u l=1u
vd18 d18 0 3
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 ft1 w=10u l=1u
vd19 d19 0 0.5
vg19 g19 0 1.5
vb19 b19 0 -0.3
m20 d20 g20 0 b20 ftb w=10u l=1u
vd20 d20 0 0.5
vg20 g20 0 1.5
vb20 b20 0 -0.3
m21 d21 g21 0 b21 ft1 w=10u l=1u
vd21 d21 0 3
vg21 g21 0 0.9
vb21 b21 0 -0.3
m22 d22 g22 0 b22 ftb w=10u l=1u
vd22 d22 0 3
vg22 g22 0 0.9
vb22 b22 0 -0.3
m23 d23 g23 0 b23 ft1 w=10u l=1u
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 -1.5
m24 d24 g24 0 b24 ftb w=10u l=1u
vd24 d24 0 3
vg24 g24 0 1.5
vb24 b24 0 -1.5
m25 d25 g25 0 b25 ft0 w=10u l=1u
vd25 d25 0 3
vg25 g25 0 1.5
vb25 b25 0 0
m26 d26 g26 0 b26 ftd w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 0
m27 d27 g27 0 b27 ft0 w=10u l=1u
vd27 d27 0 0.5
vg27 g27 0 1.5
vb27 b27 0 -0.3
m28 d28 g28 0 b28 ftd w=10u l=1u
vd28 d28 0 0.5
vg28 g28 0 1.5
vb28 b28 0 -0.3
m29 d29 g29 0 b29 ft0 w=10u l=1u
vd29 d29 0 3
vg29 g29 0 0.9
vb29 b29 0 -0.3
m30 d30 g30 0 b30 ftd w=10u l=1u
vd30 d30 0 3
vg30 g30 0 0.9
vb30 b30 0 -0.3
m31 d31 g31 0 b31 ft0 w=10u l=1u
vd31 d31 0 3
vg31 g31 0 1.5
vb31 b31 0 -1.5
m32 d32 g32 0 b32 ftd w=10u l=1u
vd32 d32 0 3
vg32 g32 0 1.5
vb32 b32 0 -1.5
.temp 125
.op
* observe: @m1[id] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[gm] @m11[gds] @m11[gmbs] @m12[id] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[gm] @m12[gds] @m12[gmbs] @m13[id] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[gm] @m13[gds] @m13[gmbs] @m14[id] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[gm] @m14[gds] @m14[gmbs] @m15[id] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[gm] @m15[gds] @m15[gmbs] @m16[id] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[gm] @m16[gds] @m16[gmbs] @m17[id] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[gm] @m17[gds] @m17[gmbs] @m18[id] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[gm] @m18[gds] @m18[gmbs] @m19[id] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[gm] @m19[gds] @m19[gmbs] @m20[id] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[gm] @m20[gds] @m20[gmbs] @m21[id] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[gm] @m21[gds] @m21[gmbs] @m22[id] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[gm] @m22[gds] @m22[gmbs] @m23[id] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[gm] @m23[gds] @m23[gmbs] @m24[id] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[gm] @m24[gds] @m24[gmbs] @m25[id] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[gm] @m25[gds] @m25[gmbs] @m26[id] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[gm] @m26[gds] @m26[gmbs] @m27[id] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[gm] @m27[gds] @m27[gmbs] @m28[id] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[gm] @m28[gds] @m28[gmbs] @m29[id] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[gm] @m29[gds] @m29[gmbs] @m30[id] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[gm] @m30[gds] @m30[gmbs] @m31[id] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[gm] @m31[gds] @m31[gmbs] @m32[id] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[gm] @m32[gds] @m32[gmbs]
