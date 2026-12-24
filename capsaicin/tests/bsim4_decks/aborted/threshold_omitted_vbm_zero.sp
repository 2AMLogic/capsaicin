* BSIM4.5.0 threshold voltage on a degenerate card: a card that omits k1 and k2 at vbm = 0, where the
* pair (2.2.8) to (2.2.12) divides by zero, the denominator being the negative square of the overdrive
* of vbm below the surface potential. One 1 um x 1 um device at Vds = 1.5 V, Vgs = 1.5 V, Vbs = 0 V, on
* the `body` card of ../threshold_terms.sp. ngspice-47 accepts the card and fails to solve its operating
* point; the DC core refuses the card at its three entry points.
* refuse: vbm
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 vbm=0
m1 d g 0 0 base w=1u l=1u
vg g 0 1.5
vd d 0 1.5
.op
* observe: @m1[vth] @m1[id]
