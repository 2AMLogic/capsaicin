* BSIM4.5.0 temperature coefficient of the source/drain resistance `prt` (12.4.1 to 12.4.6, tempmod 0)
* at 27 C, 2 C above the `tnom` of 25 C the cards write: `rdsw` and `rdswmin` of an rdsmod 0 card, and
* `rsw`, `rdw`, `rswmin` and `rdwmin` of an rdsmod 1 card, each gain `prt (T/Tnom - 1)` in its own unit.
* `vsat = 8e4 m/s` on the internal cards makes `Vdsat` sensitive to the resistance; `Vdsat`, `Vdseff`, the
* current and all three conductances are held. `resistance_prt_temperature.sp` and `resistance_prt_cold.sp`
* repeat the instances at 125 C and -40 C.
* m1 to m6 are the base card at two drain biases, in moderate inversion, near threshold, and at a reverse
* and a forward body bias. m7 to m11 hold the gate dependence, the body dependence and the width exponent.
* m12 to m17 change the width, the fingers, the multiplicity and the length; m18 is reverse operation.
* m19 is a negative coefficient, m20 and m21 a card whose `tnom` is -40 C and 125 C, m22 the minimum
* dominant, m23 the base card unchecked, m24 and m25 p-channel cards, m26 impact ionisation through the
* resistance and m27 the 4.6 line. m28 to m36 are the external resistances: default, on a short and narrow
* device, gate and body dependent, in reverse, with multiplicity, a card whose four resistances all turn
* negative at -40 C, a p-channel card, on fingers and at a low drain bias.

.model base nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=1 
.model plain nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=0 
.model gated nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0.5 rdswmin=100 tnom=25 prt=454 paramchk=1 
.model body nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 prwb=0.3 rdswmin=100 tnom=25 prt=454 paramchk=1 
.model wr_half nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=1 wr=0.5
.model wr_two nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=1 wr=2
.model minus nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=-100 paramchk=0 
.model cold_tnom nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=-40 prt=454 paramchk=0 
.model hot_tnom nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=300 tnom=125 prt=454 paramchk=1 
.model min_heavy nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=100 prwg=0 rdswmin=300 tnom=25 prt=454 paramchk=1 
.model p_base pmos vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=1 
.model p_gated pmos vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0.5 prwb=0.3 rdswmin=100 tnom=25 prt=454 paramchk=1 
.model ion nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=1 alpha0=1e-6 beta0=10
.model v46 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.6 vsat=8e4 rdsw=200 prwg=0 rdswmin=100 tnom=25 prt=454 paramchk=1 
.model ext nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=2e7 rdsw=0 rdswmin=0 tnom=25 prt=454 paramchk=1 rdsmod=1 prwg=0 prwb=0 rsw=100 rdw=300 rswmin=100 rdwmin=150
.model ext_gated nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=2e7 rdsw=0 rdswmin=0 tnom=25 prt=454 paramchk=1 rdsmod=1 prwg=0.5 prwb=0.2 rsw=100 rdw=300 rswmin=100 rdwmin=150
.model ext_clamp nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=2e7 rdsw=0 rdswmin=0 tnom=25 prt=454 paramchk=0 rdsmod=1 prwg=0 prwb=0 rsw=50 rdw=50 rswmin=50 rdwmin=50
.model p_ext pmos vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=2e7 rdsw=0 rdswmin=0 tnom=25 prt=454 paramchk=1 rdsmod=1 prwg=0.5 prwb=0.2 rsw=100 rdw=300 rswmin=100 rdwmin=150
* observe: @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m26[isub] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs]
* reltol: 2e-4
m1 d1 g1 0 b1 base w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 base w=10u l=1u
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 base w=10u l=1u
vd3 d3 0 3
vg3 g3 0 0.9
vb3 b3 0 0
m4 d4 g4 0 b4 base w=10u l=1u
vd4 d4 0 0.5
vg4 g4 0 0.3
vb4 b4 0 0
m5 d5 g5 0 b5 base w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 -0.6
m6 d6 g6 0 b6 base w=10u l=1u
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 0.6
m7 d7 g7 0 b7 gated w=10u l=1u
vd7 d7 0 3
vg7 g7 0 1.5
vb7 b7 0 0
m8 d8 g8 0 b8 body w=10u l=1u
vd8 d8 0 3
vg8 g8 0 1.5
vb8 b8 0 -0.6
m9 d9 g9 0 b9 gated w=10u l=1u
vd9 d9 0 3
vg9 g9 0 2.5
vb9 b9 0 0
m10 d10 g10 0 b10 wr_half w=10u l=1u
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 wr_two w=10u l=1u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 0
m12 d12 g12 0 b12 base w=1u l=1u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 0
m13 d13 g13 0 b13 base w=100u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 base w=40u l=1u nf=4
vd14 d14 0 3
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 base w=10u l=1u m=3
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 base w=10u l=0.5u
vd16 d16 0 3
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 base w=10u l=10u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 base w=10u l=1u
vd18 d18 0 -3
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 minus w=10u l=1u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 0
m20 d20 g20 0 b20 cold_tnom w=10u l=1u
vd20 d20 0 3
vg20 g20 0 1.5
vb20 b20 0 0
m21 d21 g21 0 b21 hot_tnom w=10u l=1u
vd21 d21 0 3
vg21 g21 0 1.5
vb21 b21 0 0
m22 d22 g22 0 b22 min_heavy w=10u l=1u
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 0
m23 d23 g23 0 b23 plain w=10u l=1u
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 0
m24 d24 g24 0 b24 p_base w=10u l=1u
vd24 d24 0 -3
vg24 g24 0 -1.5
vb24 b24 0 0
m25 d25 g25 0 b25 p_gated w=10u l=1u
vd25 d25 0 -0.5
vg25 g25 0 -1.5
vb25 b25 0 0.6
m26 d26 g26 0 b26 ion w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 0
m27 d27 g27 0 b27 v46 w=10u l=1u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 0
m28 d28 g28 0 b28 ext w=10u l=1u
vd28 d28 0 0.5
vg28 g28 0 1.5
vb28 b28 0 0
m29 d29 g29 0 b29 ext w=1u l=0.15u
vd29 d29 0 0.5
vg29 g29 0 1.5
vb29 b29 0 0
m30 d30 g30 0 b30 ext_gated w=10u l=1u
vd30 d30 0 0.5
vg30 g30 0 1.5
vb30 b30 0 -1
m31 0 g31 d31 0 ext_gated w=1u l=0.15u
vd31 d31 0 -0.5
vg31 g31 0 1.5
m32 d32 g32 0 b32 ext w=1u l=0.15u m=3
vd32 d32 0 0.5
vg32 g32 0 1.5
vb32 b32 0 0
m33 d33 g33 0 b33 ext_clamp w=10u l=1u
vd33 d33 0 0.5
vg33 g33 0 1.5
vb33 b33 0 0
m34 d34 g34 0 b34 p_ext w=1u l=0.15u
vd34 d34 0 -0.5
vg34 g34 0 -1.5
vb34 b34 0 1
m35 d35 g35 0 b35 ext_gated w=2u l=0.15u nf=4
vd35 d35 0 0.5
vg35 g35 0 1.5
vb35 b35 0 0
m36 d36 g36 0 b36 ext w=1u l=0.15u
vd36 d36 0 0.05
vg36 g36 0 1.5
vb36 b36 0 0
.temp 27
* Tighten convergence, as the external-resistance decks do.
.options reltol=1e-8
.op
.end
