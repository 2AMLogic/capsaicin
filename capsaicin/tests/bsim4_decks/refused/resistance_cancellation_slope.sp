* The centred slopes of the oracle's own id about the cancellation of the
* two terms in (5.3.1), refused/resistance_cancellation.sp. The cards are
* c1 to c5 and c8 of that deck, at Vds = 3 V and Vbs = 0, each at Vgs = 1.5 V
* and at 1 mV and 10 mV either side. m1 to m5 are c1 (rdswmin = -471.01999),
* m6 to m10 c2 (-471.0199), m11 to m15 c3 (-471.01), m16 to m20 c4 (-471.03),
* m21 to m25 c5 (rdsw = 0.1, rdswmin = -0.0459975) and m26 to m30 c8 (no
* resistance). m3, m8, m13, m18, m23 and m28 sit at 1.5 V.
* reltol: 2e-4
.temp 27
.model c1 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.01999 paramchk=0 prwg=1
.model c2 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.0199 paramchk=0 prwg=1
.model c3 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.01 paramchk=0 prwg=1
.model c4 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.03 paramchk=0 prwg=1
.model c5 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0.1 rdswmin=-0.0459975 paramchk=0 prwg=1
.model c8 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=0 paramchk=0 prwg=1
vd1 d1 0 3
vg1 g1 0 1.49
m1 d1 g1 0 0 c1 w=1u l=1u
vd2 d2 0 3
vg2 g2 0 1.499
m2 d2 g2 0 0 c1 w=1u l=1u
vd3 d3 0 3
vg3 g3 0 1.5
m3 d3 g3 0 0 c1 w=1u l=1u
vd4 d4 0 3
vg4 g4 0 1.501
m4 d4 g4 0 0 c1 w=1u l=1u
vd5 d5 0 3
vg5 g5 0 1.51
m5 d5 g5 0 0 c1 w=1u l=1u
vd6 d6 0 3
vg6 g6 0 1.49
m6 d6 g6 0 0 c2 w=1u l=1u
vd7 d7 0 3
vg7 g7 0 1.499
m7 d7 g7 0 0 c2 w=1u l=1u
vd8 d8 0 3
vg8 g8 0 1.5
m8 d8 g8 0 0 c2 w=1u l=1u
vd9 d9 0 3
vg9 g9 0 1.501
m9 d9 g9 0 0 c2 w=1u l=1u
vd10 d10 0 3
vg10 g10 0 1.51
m10 d10 g10 0 0 c2 w=1u l=1u
vd11 d11 0 3
vg11 g11 0 1.49
m11 d11 g11 0 0 c3 w=1u l=1u
vd12 d12 0 3
vg12 g12 0 1.499
m12 d12 g12 0 0 c3 w=1u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
m13 d13 g13 0 0 c3 w=1u l=1u
vd14 d14 0 3
vg14 g14 0 1.501
m14 d14 g14 0 0 c3 w=1u l=1u
vd15 d15 0 3
vg15 g15 0 1.51
m15 d15 g15 0 0 c3 w=1u l=1u
vd16 d16 0 3
vg16 g16 0 1.49
m16 d16 g16 0 0 c4 w=1u l=1u
vd17 d17 0 3
vg17 g17 0 1.499
m17 d17 g17 0 0 c4 w=1u l=1u
vd18 d18 0 3
vg18 g18 0 1.5
m18 d18 g18 0 0 c4 w=1u l=1u
vd19 d19 0 3
vg19 g19 0 1.501
m19 d19 g19 0 0 c4 w=1u l=1u
vd20 d20 0 3
vg20 g20 0 1.51
m20 d20 g20 0 0 c4 w=1u l=1u
vd21 d21 0 3
vg21 g21 0 1.49
m21 d21 g21 0 0 c5 w=1u l=1u
vd22 d22 0 3
vg22 g22 0 1.499
m22 d22 g22 0 0 c5 w=1u l=1u
vd23 d23 0 3
vg23 g23 0 1.5
m23 d23 g23 0 0 c5 w=1u l=1u
vd24 d24 0 3
vg24 g24 0 1.501
m24 d24 g24 0 0 c5 w=1u l=1u
vd25 d25 0 3
vg25 g25 0 1.51
m25 d25 g25 0 0 c5 w=1u l=1u
vd26 d26 0 3
vg26 g26 0 1.49
m26 d26 g26 0 0 c8 w=1u l=1u
vd27 d27 0 3
vg27 g27 0 1.499
m27 d27 g27 0 0 c8 w=1u l=1u
vd28 d28 0 3
vg28 g28 0 1.5
m28 d28 g28 0 0 c8 w=1u l=1u
vd29 d29 0 3
vg29 g29 0 1.501
m29 d29 g29 0 0 c8 w=1u l=1u
vd30 d30 0 3
vg30 g30 0 1.51
m30 d30 g30 0 0 c8 w=1u l=1u
.op
* observe: @m1[id] @m2[id] @m3[id] @m4[id] @m5[id] @m6[id] @m7[id] @m8[id] @m9[id] @m10[id] @m11[id] @m12[id] @m13[id] @m14[id] @m15[id] @m16[id] @m17[id] @m18[id] @m19[id] @m20[id] @m21[id] @m22[id] @m23[id] @m24[id] @m25[id] @m26[id] @m27[id] @m28[id] @m29[id] @m30[id] @m3[gm] @m3[gds] @m3[vdsat] @m8[gm] @m8[gds] @m8[vdsat] @m13[gm] @m13[gds] @m13[vdsat] @m18[gm] @m18[gds] @m18[vdsat] @m23[gm] @m23[gds] @m23[vdsat] @m28[gm] @m28[gds] @m28[vdsat]
