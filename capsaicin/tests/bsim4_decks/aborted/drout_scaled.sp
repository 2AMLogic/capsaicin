* BSIM4.5.0 drain current on a degenerate card: drout = 0.56 with ldrout = -0.1,
* which the geometry scaling takes to drout = -0.107 at L = 0.15 um, on the `base`
* card of ../current_terms.sp with pclm = 0.5 and paramchk = 0, one 10 um x 0.15 um
* device at Vds = 2 V, Vgs = 1.5 V, Vbs = 0 V. ngspice-47's parameter check is
* fatal on a checked and an unchecked card alike, with dsub given or omitted, and
* the operating point aborts; the DC core refuses the card at both current entry
* points.
* refuse: drout
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 drout=0.56 ldrout=-0.1
m1 d g 0 0 base w=10u l=0.15u
vg g 0 1.5
vd d 0 2
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
