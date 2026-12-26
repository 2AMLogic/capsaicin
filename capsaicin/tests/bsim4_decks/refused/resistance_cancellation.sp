* BSIM4 unchecked cards near cancellation of the two terms in (5.3.1).
* At Vgs = 1.5 V the gated term is 471.0199996 ohm on this 1 um device.
* m1 and m2 give almost the same current as m3 but disagree on gm.
* m3 and m4 are controls on either side of the sign change.
* reltol: 2e-4
.temp 27
.model c1 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.01999 paramchk=0 prwg=1
m1 d g 0 0 c1 w=1u l=1u
.model c2 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.0199 paramchk=0 prwg=1
m2 d g 0 0 c2 w=1u l=1u
.model c3 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.01 paramchk=0 prwg=1
m3 d g 0 0 c3 w=1u l=1u
.model c4 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1024 rdswmin=-471.03 paramchk=0 prwg=1
m4 d g 0 0 c4 w=1u l=1u
vd d 0 3
vg g 0 1.5
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[id] @m4[gm] @m4[gds] @m4[gmbs]
