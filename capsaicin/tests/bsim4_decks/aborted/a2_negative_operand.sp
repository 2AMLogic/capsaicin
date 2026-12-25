* BSIM4.5.0 drain current on a card the oracle does not solve at every bias: a2 = -0.1, a non-saturation coefficient
* (5.6.2) below zero, without a series resistance (rdsw = 0, pclm = 0.5, paramchk = 0), one 10 um x 1 um device at
* Vds = 3 V, Vgs = 1.5 V, Vbs = 0 V. The coefficient turns the saturation Early voltage (5.8.4) negative, and in
* saturation the operand of the channel-length modulation is not positive: ngspice-47 prints Vdsat and NaN for the
* current, as at -0.005 with the resistance (`a2_negative.sp`). In the linear region the operand is positive and the
* oracle solves the same card (`../nonsaturation_negative.sp`, `na8`). The DC core refuses the point at both current
* entry points and holds the linear ones.
* refuse: a2
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=-0.1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d g 0 0 base w=10u l=1u
vg g 0 1.5
vd d 0 3
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
