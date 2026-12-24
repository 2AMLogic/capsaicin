* BSIM4 internal source/drain resistance (5.3.1, rdsmod 0) negative on an unchecked card (`paramchk = 0`), where the oracle solves the
* point with the value as written but its printed conductances are not the slopes of its own current (`docs/bsim4.md`).
* m1 (`rdsw = -50`), m2 (`rdsw = -1000`), m3 (`rdsw = 2000`, `rdswmin = -800`, `prwg = 2`) and m4 (`rdsw = 200`,
* `rdswmin = -80`, at Vgs = 2.5 V) are refused by `rdsw` or `rdswmin` at both current entry points. m3 and m4 are cards
* where the printed `gm` departs although the minimum takes less than half of `rdsw`. One 10 um x 1 um device each at
* Vds = 3 V, Vgs = 1.5 V (m4: 2.5 V), Vbs = 0 V.
* refuse: rdsw
.model nsw nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-50 rdswmin=0 paramchk=0
.model nsw_big nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-1000 rdswmin=0 paramchk=0
.model ndom nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=2000 rdswmin=-800 prwg=2 paramchk=0
.model nmin nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-80 paramchk=0
.temp 27
m1 d1 g1 0 0 nsw w=10u l=1u
m2 d2 g2 0 0 nsw_big w=10u l=1u
m3 d3 g3 0 0 ndom w=10u l=1u
m4 d4 g4 0 0 nmin w=10u l=1u
vd1 d1 0 3
vd2 d2 0 3
vd3 d3 0 3
vd4 d4 0 3
vg1 g1 0 1.5
vg2 g2 0 1.5
vg3 g3 0 1.5
vg4 g4 0 2.5
* observe: @m1[id] @m1[gm] @m2[id] @m2[gm] @m3[id] @m3[gm] @m4[id] @m4[gm]
.op
.end
