* BSIM4.5.0 drain current on a card the oracle does not solve at every bias: a1 = 0.5 and a2 = -0.5, a gate-dependent
* non-saturation coefficient (5.6.2) that is negative below an overdrive of 1 V and positive above it, without a series
* resistance (rdsw = 0, pclm = 0.5, paramchk = 0), one 10 um x 1 um device at Vds = 3 V, Vgs = 1.3 V, Vbs = 0 V, at the
* overdrive that zeros the linear expression. Across it the coefficient changes sign through a band where the saturation
* Early voltage (5.8.4) is small and its sign leaves the operand of the channel-length modulation not positive: ngspice-47
* prints Vdsat and NaN for the current from Vgs = 1.0 V to 1.30 V, and solves the card below and above
* (`../nonsaturation_negative.sp`, `nb2`). The DC core refuses the point at both current entry points.
* refuse: a2
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0.5 a2=-0.5 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d g 0 0 base w=10u l=1u
vg g 0 1.3
vd d 0 3
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
