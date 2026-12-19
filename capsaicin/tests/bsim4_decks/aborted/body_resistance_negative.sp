* BSIM4.5.0 substrate-resistance network on a scalable card: rbpby0 = -100 on the `net` card of
* ../body_resistance.sp at rbodymod = 2, one 10 um x 1 um device at Vds = 3 V, Vgs = 1.5 V,
* Vbs = 0 V. ngspice-47 accepts the card, and its gmin and source stepping fail on the negative
* resistance of the second path of `rbpb`; the operating point aborts. The DC core refuses the
* card at both current entry points.
* refuse: rbodymod
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbpby0=-100
m1 d g 0 b net w=10u l=1u
vd d 0 3
vg g 0 1.5
vb b 0 0
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
