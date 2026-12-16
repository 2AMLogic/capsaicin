* The geometry scaling of the temperature coefficients (chapter 12), at 125 C: the `l`, `w` and `p`
* terms of `ute`, `ua1`, `ub1`, `uc1`, `at`, `kt1`, `kt1l` and `kt2` on the intrinsic card with its
* temperature dependences active (docs/bsim4.md, the geometry probe). The oracle scales the nominal
* coefficient first and maps it to the operating temperature after.
.temp 125
.model gtl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 ua=1e-9 ub=1e-18 uc=-4.65e-11 at=3.3e4 kt1=-0.1 kt2=-0.02 lute=0.1 lua1=1e-10 lub1=1e-18 luc1=1e-11 lat=2e4 lkt1=0.05 lkt1l=1e-8 lkt2=0.02
.model gtw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 ua=1e-9 ub=1e-18 uc=-4.65e-11 at=3.3e4 kt1=-0.1 kt2=-0.02 wute=1 wua1=1e-09 wub1=1e-17 wuc1=1e-10 wat=200000 wkt1=0.5 wkt1l=1e-07 wkt2=0.2
.model gtp nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=1e5 dsub=0.56 drout=0.56 pscbe1=1e8 pscbe2=0 paramchk=0 ua=1e-9 ub=1e-18 uc=-4.65e-11 at=3.3e4 kt1=-0.1 kt2=-0.02 pute=1 pua1=1e-09 pub1=1e-17 puc1=1e-10 pat=200000 pkt1=0.5 pkt1l=1e-07 pkt2=0.2
m1 d1 g1 0 b1 gtl w=10u l=1u
vd1 d1 0 0.1
vg1 g1 0 1.5
vb1 b1 0 0.0
m2 d2 g2 0 b2 gtl w=10u l=1u
vd2 d2 0 2.0
vg2 g2 0 1.5
vb2 b2 0 -1.5
m3 d3 g3 0 b3 gtl w=10u l=0.3u
vd3 d3 0 0.1
vg3 g3 0 1.5
vb3 b3 0 0.0
m4 d4 g4 0 b4 gtl w=10u l=0.3u
vd4 d4 0 2.0
vg4 g4 0 1.5
vb4 b4 0 -1.5
m5 d5 g5 0 b5 gtl w=1u l=1u
vd5 d5 0 0.1
vg5 g5 0 1.5
vb5 b5 0 0.0
m6 d6 g6 0 b6 gtl w=1u l=1u
vd6 d6 0 2.0
vg6 g6 0 1.5
vb6 b6 0 -1.5
m7 d7 g7 0 b7 gtw w=10u l=1u
vd7 d7 0 0.1
vg7 g7 0 1.5
vb7 b7 0 0.0
m8 d8 g8 0 b8 gtw w=10u l=1u
vd8 d8 0 2.0
vg8 g8 0 1.5
vb8 b8 0 -1.5
m9 d9 g9 0 b9 gtw w=10u l=0.3u
vd9 d9 0 0.1
vg9 g9 0 1.5
vb9 b9 0 0.0
m10 d10 g10 0 b10 gtw w=10u l=0.3u
vd10 d10 0 2.0
vg10 g10 0 1.5
vb10 b10 0 -1.5
m11 d11 g11 0 b11 gtw w=1u l=1u
vd11 d11 0 0.1
vg11 g11 0 1.5
vb11 b11 0 0.0
m12 d12 g12 0 b12 gtw w=1u l=1u
vd12 d12 0 2.0
vg12 g12 0 1.5
vb12 b12 0 -1.5
m13 d13 g13 0 b13 gtp w=10u l=1u
vd13 d13 0 0.1
vg13 g13 0 1.5
vb13 b13 0 0.0
m14 d14 g14 0 b14 gtp w=10u l=1u
vd14 d14 0 2.0
vg14 g14 0 1.5
vb14 b14 0 -1.5
m15 d15 g15 0 b15 gtp w=10u l=0.3u
vd15 d15 0 0.1
vg15 g15 0 1.5
vb15 b15 0 0.0
m16 d16 g16 0 b16 gtp w=10u l=0.3u
vd16 d16 0 2.0
vg16 g16 0 1.5
vb16 b16 0 -1.5
m17 d17 g17 0 b17 gtp w=1u l=1u
vd17 d17 0 0.1
vg17 g17 0 1.5
vb17 b17 0 0.0
m18 d18 g18 0 b18 gtp w=1u l=1u
vd18 d18 0 2.0
vg18 g18 0 1.5
vb18 b18 0 -1.5
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs]
* reltol: 2e-4
.end
