* BSIM4.5.0 mobility (5.2.4): the ud term at low gate overdrive, where
* Vgsteff + 2 Vth and Vgsteff + Vth differ by 300 % (at Vgs = 1.5 V by 2e-5,
* under the tolerance). ua, ub and uc are zero, so ud is the only term.
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model ud nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ud=1e14
m1 d g 0 0 base w=10u l=1u
m2 d g 0 0 ud w=10u l=1u
vd d 0 0.05
vg g 0 0.15
.op
* observe: @m1[id] @m1[gm] @m2[id] @m2[gm] @m1[vgsteff] @m2[vgsteff]
