* BSIM4.5 a2 above 1 at one size of two checked cards (paramchk = 1) whose names share a prefix, from
* la2 = 0.06 on a2 = 0.9 on the `kr110` card of a2_clm_limits.sp. The oracle skips its parameter check
* on `kr110`, declared before `kr110ext`, so m1 keeps the scaled a2 of 1.3 at L = 0.15 um, and checks
* `kr110ext`, where it sets a2 to 1 and a1 to 0. Vds = 3 V, Vgs = 1.5 V, Vbs = 0.
* reltol: 2e-4
.temp 27
vd d 0 3.0
vg g 0 1.5
.model kr110 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1.3 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=1 rdsw=200 vsat=8e4 a2=0.9 la2=0.06
.model kr110ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1.3 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=1 rdsw=200 vsat=8e4 a2=0.9 la2=0.06
m1 d g 0 0 kr110 l=0.15u w=10u
m2 d g 0 0 kr110ext l=0.15u w=10u
* observe: @m1[id] @m1[vdsat] @m2[id] @m2[vdsat]
.op
