* BSIM4.5.0 p-channel polarity defaults (#179 review): a pmos card that omits vsat or uc takes the oracle's
* default for the parameter, 8e4 m/s and -4.65e-11, the same as an nmos card. Each model omits one of them
* (vth0 and u0 are given); the bias is Vds = -1.2 V, Vgs = -1.5 V, Vbs = 1 V, where the omission moves the current.
* reltol: 2e-4
.model novsat pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 uc=0
.model nouc pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vsat=2e7
.model none pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d g 0 b novsat w=10u l=0.15u
m2 d g 0 b nouc w=10u l=0.15u
m3 d g 0 b none w=10u l=0.15u
vd d 0 -1.2
vg g 0 -1.5
vb b 0 1.0
.op
* observe: @m1[id] @m1[vdsat] @m1[gm] @m1[gds] @m2[id] @m2[gm] @m2[gmbs] @m3[id] @m3[gm]
