* BSIM4.5.0 stress effect (chapter 13), as the oracle applies it on a card whose `vfb` is omitted.
* The `lod` card carries the stress coefficients of the pinned sky130 `nfet_01v8` card; `plain`
* carries none. The effect is on when the instance gives `sa` and `sb` (and `sd` for several
* fingers): it shifts `vth` by (13.1.6), leaves the mobility unchanged and scales the saturation
* velocity by (13.1.5). The reference distances give no shift; several fingers average the effect
* over the fingers; the stress factor sees the width of one finger. The p-channel card takes the
* shift on its own `vth0`. The oracle limits `kvsat` to [-1, 1]: `lodkvsat2` matches `lodkvsat1` and `lodkvsatm2` matches `lodkvsatm1`. The
* `lodw05` and `lodw11` cards vary the width reference, `lodl` the length term, `lodp` the product
* term and `lodku` the width coefficient of the mobility's stress factor.
.model plain nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5
.model lod nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodref nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=1.04e-6 sbref=1.04e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodk0 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0 wlodku0=1
.model lodkvsat1 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=1 wlodku0=1
.model lodkvsat2 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=2 wlodku0=1
.model lodkvsatm1 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=-1 wlodku0=1
.model lodkvsatm2 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=-2 wlodku0=1
.model plod pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodw05 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-8 wkvth0=2e-3 wlodvth=0.5 ku0=0 kvsat=0 wlodku0=1
.model lodw11 nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1.1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodwneg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 wlod=-0.8e-6
.model lodl nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 lkvth0=1e-7 llodvth=1 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodp nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 pkvth0=1e-12 llodvth=1 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model lodku nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 wku0=1e-7 kvsat=0.2 wlodku0=1
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs]
* reltol: 2e-4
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
m15 d15 g15 0 b15 plod w=10u l=1u sa=1u sb=1u
vd15 d15 0 -1.0
vg15 g15 0 -1.5
vb15 b15 0 0.0
m16 d16 g16 0 b16 lodref w=10u l=1u sa=3u sb=3u
vd16 d16 0 1.0
vg16 g16 0 1.5
vb16 b16 0 0.0
m17 d17 g17 0 b17 lod w=10u l=1u sa=1u sb=1u
vd17 d17 0 0.02
vg17 g17 0 0.6
vb17 b17 0 0.0
m18 d18 g18 0 b18 lodkvsat2 w=10u l=1u sa=1u sb=1u
vd18 d18 0 1.0
vg18 g18 0 1.5
vb18 b18 0 0.0
m19 d19 g19 0 b19 lodkvsat1 w=10u l=1u sa=1u sb=1u
vd19 d19 0 1.0
vg19 g19 0 1.5
vb19 b19 0 0.0
m20 d20 g20 0 b20 lodk0 w=10u l=1u sa=1u sb=1u
vd20 d20 0 1.0
vg20 g20 0 1.5
vb20 b20 0 0.0
m21 d21 g21 0 b21 lod w=10u l=1u sa=1u sb=1u
vd21 d21 0 0.02
vg21 g21 0 0.18
vb21 b21 0 0.0
m22 d22 g22 0 b22 lodw05 w=10u l=1u sa=1u sb=1u
vd22 d22 0 1.0
vg22 g22 0 1.5
vb22 b22 0 0.0
m23 d23 g23 0 b23 lodw11 w=10u l=1u sa=1u sb=1u
vd23 d23 0 1.0
vg23 g23 0 1.5
vb23 b23 0 0.0
m24 d24 g24 0 b24 lodl w=10u l=1u sa=1u sb=1u
vd24 d24 0 1.0
vg24 g24 0 1.5
vb24 b24 0 0.0
m25 d25 g25 0 b25 lodl w=10u l=2u sa=1u sb=1u
vd25 d25 0 1.0
vg25 g25 0 1.5
vb25 b25 0 0.0
m26 d26 g26 0 b26 lodp w=10u l=1u sa=1u sb=1u
vd26 d26 0 1.0
vg26 g26 0 1.5
vb26 b26 0 0.0
m27 d27 g27 0 b27 lodp w=5u l=2u sa=1u sb=1u
vd27 d27 0 1.0
vg27 g27 0 1.5
vb27 b27 0 0.0
m28 d28 g28 0 b28 lodku w=10u l=1u sa=1u sb=1u
vd28 d28 0 1.0
vg28 g28 0 1.5
vb28 b28 0 0.0
m29 d29 g29 0 b29 lodku w=1u l=1u sa=1u sb=1u
vd29 d29 0 1.0
vg29 g29 0 1.5
vb29 b29 0 0.0
* Compare with m22 at 10 um to distinguish the width exponent at fixed length and bias.
m30 d30 g30 0 b30 lodw05 w=1u l=1u sa=1u sb=1u
vd30 d30 0 1.0
vg30 g30 0 1.5
vb30 b30 0 0.0
* The oracle limits kvsat to [-1, 1]: m31 (-2) matches m32 (-1).
m31 d31 g31 0 b31 lodkvsatm2 w=10u l=1u sa=1u sb=1u
vd31 d31 0 1.0
vg31 g31 0 1.5
vb31 b31 0 0.0
m32 d32 g32 0 b32 lodkvsatm1 w=10u l=1u sa=1u sb=1u
vd32 d32 0 1.0
vg32 g32 0 1.5
vb32 b32 0 0.0
* A negative wlod is taken as zero: m33 matches m12 (wlod = 0) at the same size.
m33 d33 g33 0 b33 lodwneg w=1u l=1u sa=1u sb=1u
vd33 d33 0 1.0
vg33 g33 0 1.5
vb33 b33 0 0.0
.op
.end
