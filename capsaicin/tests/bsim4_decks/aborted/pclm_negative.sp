* BSIM4.5.0 drain current on a degenerate card: pclm = -0.5, a negative channel-length
* modulation coefficient (5.7.5), on the `base` card of ../current_terms.sp with a2 = 1 and
* paramchk = 0, one 10 um x 1 um device at Vds = 2 V, Vgs = 1.5 V, Vbs = 0 V. ngspice-47's parameter
* check is fatal on a checked and an unchecked card alike and the operating point aborts; the DC core
* refuses the card at both current entry points. A zero pclm is `pclm_zero.sp`.
* refuse: pclm
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pdiblc1=0 pdiblc2=0 alpha0=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 rdsw=0 a1=0 a2=1 pclm=-0.5 paramchk=0
m1 d g 0 0 base w=10u l=1u
vg g 0 1.5
vd d 0 2
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
