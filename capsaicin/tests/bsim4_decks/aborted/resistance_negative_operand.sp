* BSIM4 unchecked negative resistance at high saturation velocity.
* At Vds = 0.5 V the saturation Early voltage gives a nonpositive
* logarithm argument in (5.8.1). ngspice-47 aborts the operating point.
* refuse: rdsw
.temp 27
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=-100 rdswmin=0 rsh=0 prwg=1 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d g 0 0 base w=10u l=1u
vd d 0 0.5
vg g 0 1.5
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
