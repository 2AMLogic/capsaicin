* BSIM4.5.0 stress effect (chapter 13) at 127 C: the velocity factor of (13.1.5) multiplies
* the saturation velocity after its temperature mapping. The same instances as
* `stress_effect.sp` at a temperature 100 K above `tnom`, with two more `at` values on the
* one-micrometre distances.
* reltol: 2e-4
.temp 127
.model plain nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5
.model lod nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodat0 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 at=0
.model lodatk nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 at=1e5
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs]
m1 d1 g1 0 b1 plain w=10u l=1u
vd1 d1 0 1.0
vg1 g1 0 1.5
vb1 b1 0 0.0
m2 d2 g2 0 b2 lod w=10u l=1u sa=3u sb=3u
vd2 d2 0 1.0
vg2 g2 0 1.5
vb2 b2 0 0.0
m3 d3 g3 0 b3 lod w=10u l=1u sa=1u sb=1u
vd3 d3 0 1.0
vg3 g3 0 1.5
vb3 b3 0 0.0
m4 d4 g4 0 b4 lod w=10u l=1u sa=0.5u sb=0.5u
vd4 d4 0 1.0
vg4 g4 0 1.5
vb4 b4 0 0.0
m5 d5 g5 0 b5 lod w=10u l=1u sa=10u sb=10u
vd5 d5 0 1.0
vg5 g5 0 1.5
vb5 b5 0 0.0
m6 d6 g6 0 b6 lod w=10u l=1u sa=0.3u sb=0.6u
vd6 d6 0 0.05
vg6 g6 0 1.8
vb6 b6 0 0.0
m7 d7 g7 0 b7 lod w=10u l=1u sa=1u
vd7 d7 0 1.0
vg7 g7 0 1.5
vb7 b7 0 0.0
m8 d8 g8 0 b8 lod w=10u l=1u nf=2 sa=1u sb=1u
vd8 d8 0 1.0
vg8 g8 0 1.5
vb8 b8 0 0.0
m9 d9 g9 0 b9 lod w=10u l=1u nf=2 sa=1u sb=1u sd=1u
vd9 d9 0 1.0
vg9 g9 0 1.5
vb9 b9 0 0.0
m10 d10 g10 0 b10 lod w=10u l=1u nf=4 sa=1u sb=1u sd=1u
vd10 d10 0 1.0
vg10 g10 0 1.5
vb10 b10 0 0.0
m11 d11 g11 0 b11 lod w=10u l=1u nf=2 sa=3u sb=3u sd=1u
vd11 d11 0 1.0
vg11 g11 0 1.5
vb11 b11 0 0.0
m12 d12 g12 0 b12 lod w=1u l=1u sa=1u sb=1u
vd12 d12 0 1.0
vg12 g12 0 1.5
vb12 b12 0 0.0
m13 d13 g13 0 b13 lod w=10u l=1u sa=1u sb=1u
vd13 d13 0 1.0
vg13 g13 0 1.5
vb13 b13 0 -1.0
m14 d14 g14 0 b14 lod w=10u l=1u sa=1u sb=1u
vd14 d14 0 -1.0
vg14 g14 0 0.5
vb14 b14 0 0.0
m17 d17 g17 0 b17 lod w=10u l=1u sa=1u sb=1u
vd17 d17 0 0.02
vg17 g17 0 0.6
vb17 b17 0 0.0
m21 d21 g21 0 b21 lod w=10u l=1u sa=1u sb=1u
vd21 d21 0 0.02
vg21 g21 0 0.18
vb21 b21 0 0.0
m22 d22 g22 0 b22 lodat0 w=10u l=1u sa=10u sb=10u
vd22 d22 0 1.0
vg22 g22 0 1.5
vb22 b22 0 0.0
m23 d23 g23 0 b23 lodatk w=10u l=1u sa=1u sb=1u
vd23 d23 0 1.0
vg23 g23 0 1.5
vb23 b23 0 0.0
m24 d24 g24 0 b24 lodatk w=10u l=1u sa=10u sb=10u
vd24 d24 0 1.0
vg24 g24 0 1.5
vb24 b24 0 0.0
.op
.end
