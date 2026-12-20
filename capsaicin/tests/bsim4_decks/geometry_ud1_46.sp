* BSIM4.6 version of m10 from geometry_scaling_residual.sp.
* The effective ud1 is 4e16. It contributes zero to mobility at tnom.
* On m2, T/Tnom = 1.25 and the scaled ud1 is -4e16, cancelling ud = 1e16.
* reltol: 2e-4
.temp 27
.model udt nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dsub=0.1 ud1=0 lud1=1e16 wud1=1e17 pud1=2e17
.model cancel nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=1e16 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dsub=0.1 ud1=-8e16 lud1=1e16 wud1=1e17 pud1=2e17 tnom=-33.03
m1 d g 0 b udt w=10u l=1u
m2 d g 0 b cancel w=10u l=1u
vd d 0 0.1
vg g 0 1.5
vb b 0 -1
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs]
