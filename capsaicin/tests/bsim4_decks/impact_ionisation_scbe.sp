* BSIM4.5.0 impact ionisation with and without SCBE at the same bias.
* SCBE changes the channel current while the substrate current stays fixed.
.model plain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=0
.model scbe nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-2
m1 d g 0 0 plain w=10u l=1u
m2 d g 0 0 scbe w=10u l=1u
vd d 0 5
vg g 0 1.5
.temp 27
.op
* observe: @m1[id] @m1[isub] @m2[id] @m2[isub]
.end
