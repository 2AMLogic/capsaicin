* Geometry scaling on the tw0 card of ../geometry_scaling_residual.sp.
* At L = 0.1 um, the length term takes dvt1w from 5.3e6 to -4.7e6.
* refuse: dvt1w
.model tw0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 eta0=0 etab=0 dvt0=2.2 dvt0w=1 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt1w=5.3e6 dvt2w=-0.032 ldvt1w=-1e6
m1 d g 0 b tw0 w=0.15u l=0.1u
vd d 0 0.05
vg g 0 1.5
vb b 0 -1
.op
* observe: @m1[vth] @m1[id]
