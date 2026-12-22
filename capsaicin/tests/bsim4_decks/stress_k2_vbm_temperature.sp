* BSIM4.5 stress shift across the sign of k2, and from zero, at a vbm away from its default, at 125 C: xa/m1 of
* stress_effect_k2_eta0.sp at Vbs = -35 V and stk2 = 2e-8, with vbm = -3 V as the control and
* -40 V, which lowers the oracle's body limit below the -30 V the default gives both signs of
* k2. At the reference distances the k2 shift is zero and the vbm limit still acts; a card using
* only the eta0 shift exposes the same body limit.
* ngspice-47 @m1[vth] = 1.732826525040563 V; @m2[vth] = 1.876692177930943 V.
* ngspice-47 @m3[vth] = 2.032756862274354 V; @m4[vth] = 2.226612507628791 V.
* ngspice-47 @m5[vth] = 1.696535451378816 V; @m6[vth] = 1.703855712624940 V.
* reltol: 2e-4
.temp 125
.model cross_control nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=-0.01 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=2e-8 vbm=-3
.model cross_limit nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=-0.01 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=2e-8 vbm=-40
.model zero_control nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=2e-8 vbm=-3
.model zero_limit nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=2e-8 vbm=-40
.model eta_limit nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 steta0=2e-8 vbm=-40
m1 d g 0 b cross_control w=10u l=1u sa=1u sb=1u
m2 d g 0 b cross_limit w=10u l=1u sa=1u sb=1u
m3 d g 0 b zero_control w=10u l=1u sa=1u sb=1u
m4 d g 0 b zero_limit w=10u l=1u sa=1u sb=1u
* At the reference distances the k2 shift is zero; the vbm limit still acts.
m5 d g 0 b zero_limit w=10u l=1u sa=3u sb=3u
* A card using only the eta0 shift also exposes the same body limit.
m6 d g 0 b eta_limit w=10u l=1u sa=1u sb=1u
vd d 0 1
vg g 0 1.5
vb b 0 -35
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs]
