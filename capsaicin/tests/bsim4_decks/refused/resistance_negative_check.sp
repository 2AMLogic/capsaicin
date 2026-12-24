* BSIM4 internal source/drain resistance (5.3.1, rdsmod 0) written negative on a checked card (`paramchk = 1`) whose model the
* deck sets up at two geometries: the oracle's parameter check sets the negative value to zero at the one geometry of the model
* it checks and keeps it at the other, and the comparison cannot tell which is which, so the DC core refuses both at the two
* current entry points and gives the threshold (`docs/bsim4.md`). A model the deck sets up at one geometry alone is held
* (`resistance_negative.sp`). One 10 um x 1 um device and one 1 um x 0.15 um device at Vds = 3 V, Vgs = 1.5 V, Vbs = 0 V.
* refuse: rdsw
.model ck nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-50 rdswmin=0 paramchk=1
.temp 27
m1 d1 g1 0 0 ck w=10u l=1u
m2 d2 g2 0 0 ck w=1u l=0.15u
vd1 d1 0 3
vd2 d2 0 3
vg1 g1 0 1.5
vg2 g2 0 1.5
* observe: @m1[id] @m1[gm] @m2[id] @m2[gm]
.op
.end
