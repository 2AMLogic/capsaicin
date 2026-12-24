* BSIM4.5.0 non-saturation coefficient a2 (5.6.2) below zero on an unchecked card (paramchk = 0): the
* oracle's parameter check does not limit it, and at a2 = -0.5 the oracle solves the operating point
* with the value as written. m1 is `zzF` of ../nonsaturation_zero.sp with a2 = -0.5 and m2 the same
* card with a2 = 1, each one 10 um x 1 um device at Vds = 3 V, Vgs = 1.5 V, Vbs = 0 V. ngspice-47
* prints @m1[id] = 1.504204317112289e-03 A, @m1[vdsat] = 1.114685387009403e+00 V and
* @m1[gds] = 1.094853913825067e-05 S, against @m2[id] = 1.507536807537699e-03 A,
* @m2[vdsat] = 1.112198468471841e+00 V and @m2[gds] = 1.150879797180370e-05 S. The saturation Early
* voltage the DC core forms from a negative a2 is not held to m1's values, so the core refuses the
* card by a2 at both current entry points; m2 it evaluates. Each model is set up at one geometry,
* which the comparison confirms as it does for a checked card: the confirmation does not stand in
* for the parameter check, which these cards switch off. On a checked card the check sets a negative
* a2 to 0.01 (../nonsaturation_zero.sp). At a2 = -0.005 and at zero the unchecked card fails its
* operating point (../aborted/a2_negative.sp, ../aborted/a2_zero.sp).
.temp 27
.model neg5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=-0.5 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model unit nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d g 0 0 neg5 w=10u l=1u
m2 d g 0 0 unit w=10u l=1u
vd d 0 3
vg g 0 1.5
.control
set numdgt=15
op
print @m1[id] @m1[vdsat] @m1[gds] @m2[id] @m2[vdsat] @m2[gds]
quit
.endc
.end
