* BSIM4.5.0 drain current on a degenerate card: a2 = -0.005, a non-saturation coefficient (5.6.2)
* just below zero, on the card of `a2_zero.sp` (rdsw = 200, pclm = 0.5, paramchk = 0), one
* 10 um x 1 um device at Vds = 2 V, Vgs = 1.5 V, Vbs = 0 V. The coefficient turns the saturation Early
* voltage (5.8.4) negative and small, and the operand of the channel-length modulation is not positive:
* ngspice-47 accepts the card and fails to solve the operating point, as at zero. At a2 = -0.5 the Early
* voltage is large and the oracle solves the point with the value as written
* (`../nonsaturation_negative.sp`, `na0`), and on a checked card its parameter check sets each to 0.01
* (`../nonsaturation_zero.sp`). The DC core refuses the card at both current entry points.
* refuse: a2
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pdiblc1=0 pdiblc2=0 alpha0=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 rdsw=200 a1=0 a2=-0.005 pclm=0.5 paramchk=0
m1 d g 0 0 base w=10u l=1u
vg g 0 1.5
vd d 0 2
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
