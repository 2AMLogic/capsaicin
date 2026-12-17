* BSIM4 diffusion source/drain resistance: rsh with the squares nrs and nrd.
* The oracle puts a fixed resistance of rsh times the squares in series with each terminal,
* in ohms per device, and reports the intrinsic device behind it.
* m1 is the control. m2 has both resistances; m3 the source one and m4 the drain one.
* m5 has unequal and fractional squares. m6 has four fingers and m7 m = 3: neither divides them.
* m8 is short and narrow. m9 is reverse and m10 has a body bias.
* m11 has a low drain bias and m12 is a p-channel device.
* m13 to m15 add impact ionisation, forward, in reverse and with the drain resistance alone;
* m16 mirrors m13 on a p-channel card.
* m17 to m19 add the external resistances of rdsmod 1: default, zero and minimum values.
* m20 has both the diffusion and the internal (rdsw) resistance.
* m21 is a 4.6 card. m22 writes negative squares and m23 none: neither has a resistance.
* m24 to m28 hold impact ionisation with the external resistances of rdsmod 1: at the contacts
* alone, with the default external resistances, with the diffusion ones too, in reverse, and on
* the 10 um by 1 um device. m29 and m30 add a gate- and body-dependent external resistance.
* The substrate current crosses the resistance at the operating drain.
.temp 125
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model impact nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10
.model pdif pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model pimpact pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10
.model ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1
.model zero nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1 rsw=0 rdw=0
.model mins nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0.5 prwb=0.2 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1 rswmin=50 rdwmin=150
.model internal nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model v46 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model neg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=-10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model hitzero nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10 rdsmod=1 rsw=0 rdw=0
.model hitext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10 rdsmod=1
.model hitboth nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10 rdsmod=1
.model hitgated nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0.5 prwb=0.2 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10 rdsmod=1
m1 d g 0 0 base w=10u l=1u
m2 d g 0 0 dif w=10u l=1u nrs=1 nrd=1
m3 d g 0 0 dif w=10u l=1u nrs=1 nrd=0
m4 d g 0 0 dif w=10u l=1u nrs=0 nrd=1
m5 d g 0 0 dif w=10u l=1u nrs=3 nrd=0.5
m6 d g 0 0 dif w=10u l=1u nrs=1 nrd=1 nf=4
m7 d g 0 0 dif w=10u l=1u nrs=1 nrd=1 m=3
m8 d g 0 0 dif w=1u l=0.15u nrs=1 nrd=1
m9 0 g d 0 dif w=10u l=1u nrs=1 nrd=1
m10 d g 0 b dif w=10u l=1u nrs=1 nrd=1
m11 dl g 0 0 dif w=10u l=1u nrs=1 nrd=1
m12 dp gp 0 0 pdif w=1u l=0.15u nrs=1 nrd=1
m13 d3 g 0 0 impact w=1u l=0.15u nrs=1 nrd=1
m14 0 g d3 0 impact w=1u l=0.15u nrs=1 nrd=1
m15 d3 g 0 0 impact w=1u l=0.15u nrs=0 nrd=1
m16 dp3 gp 0 0 pimpact w=1u l=0.15u nrs=1 nrd=1
m17 d g 0 0 ext w=10u l=1u nrs=1 nrd=1
m18 d g 0 0 zero w=10u l=1u nrs=1 nrd=1
m19 d g 0 0 mins w=10u l=1u nrs=2 nrd=0.5
m20 d g 0 0 internal w=10u l=1u nrs=1 nrd=1
m21 d g 0 0 v46 w=10u l=1u nrs=1 nrd=1
m22 d g 0 0 neg w=10u l=1u nrs=1 nrd=1
m23 d g 0 0 dif w=10u l=1u
m24 d3 g 0 0 hitzero w=1u l=0.15u
m25 d3 g 0 0 hitext w=1u l=0.15u
m26 d3 g 0 0 hitboth w=1u l=0.15u nrs=1 nrd=1
m27 0 g d3 0 hitext w=1u l=0.15u
m28 d3 g 0 0 hitext w=10u l=1u
m29 d3 g 0 0 hitgated w=1u l=0.15u
m30 d3 g 0 b hitgated w=1u l=0.15u
vd d 0 0.5
vg g 0 1.5
vb b 0 -1.0
vdl dl 0 0.05
vdp dp 0 -0.5
vgp gp 0 -1.5
vd3 d3 0 3
vdp3 dp3 0 -3
.op
* observe: @m1[id] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[gm] @m11[gds] @m11[gmbs] @m12[id] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[gm] @m12[gds] @m12[gmbs] @m13[id] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[gm] @m13[gds] @m13[gmbs] @m13[isub] @m14[id] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[gm] @m14[gds] @m14[gmbs] @m14[isub] @m15[id] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[gm] @m15[gds] @m15[gmbs] @m15[isub] @m16[id] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[gm] @m16[gds] @m16[gmbs] @m16[isub] @m17[id] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[gm] @m17[gds] @m17[gmbs] @m18[id] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[gm] @m18[gds] @m18[gmbs] @m19[id] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[gm] @m19[gds] @m19[gmbs] @m20[id] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[gm] @m20[gds] @m20[gmbs] @m21[id] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[gm] @m21[gds] @m21[gmbs] @m22[id] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[gm] @m22[gds] @m22[gmbs] @m23[id] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[gm] @m23[gds] @m23[gmbs] @m24[id] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[gm] @m24[gds] @m24[gmbs] @m24[isub] @m25[id] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[gm] @m25[gds] @m25[gmbs] @m25[isub] @m26[id] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[gm] @m26[gds] @m26[gmbs] @m26[isub] @m27[id] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[gm] @m27[gds] @m27[gmbs] @m27[isub] @m28[id] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[gm] @m28[gds] @m28[gmbs] @m28[isub] @m29[id] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[gm] @m29[gds] @m29[gmbs] @m29[isub] @m30[id] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[gm] @m30[gds] @m30[gmbs] @m30[isub]
