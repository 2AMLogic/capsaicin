* BSIM4.5.0 drain current on a degenerate card: a2 = 0, a zero non-saturation coefficient (5.6.2),
* on the card of `a2_zero.sp` (rdsw = 200, pclm = 0.5) with paramchk = 1.5, one 10 um x 1 um device
* at Vds = 2 V, Vgs = 1.5 V, Vbs = 0 V. ngspice-47 reads the selector as the nearest integer, a half
* taken upward (`../selector_fraction.sp`): 1.5 is 2, which is no parameter check
* (`a2_zero_paramchk_2.sp`), and not the 1 the fraction dropped would give. The oracle accepts the
* card and fails to solve the operating point; on a checked card its parameter check sets a2 to 0.01
* instead (`../nonsaturation_zero.sp`). The DC core refuses the card at both current entry points.
* refuse: a2
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pdiblc1=0 pdiblc2=0 alpha0=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 rdsw=200 a1=0 a2=0 pclm=0.5 paramchk=1.5
m1 d g 0 0 base w=10u l=1u
vg g 0 1.5
vd d 0 2
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
