* BSIM4 velocity overshoot (5.9.1) where it takes the saturation field below zero, on the 4.6
* line: the `ovs` card of ../velocity_overshoot.sp with llambda = -6e-10, which scales lambda
* to -5e-9 on one 10 um x 0.1 um device, at Vds = 1.5 V, Vgs = 1.2 V, Vbs = 0 V. There
* lambda / (Leff ueff) is -1.25 and the bracket of (5.9.3) is 0.971, so that the factor on
* Esat Leff is -0.21. ngspice-47 accepts the card, cannot solve the operating point and
* aborts; the DC core refuses the point at both current entry points. On the 4.5 line the
* oracle solves the same point and prints a negative drain current
* (../refused/velocity_overshoot_reversed_field.sp).
* refuse: lambda
.model ovs nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-6e-10
m1 d g 0 0 ovs w=10u l=0.1u
vg g 0 1.2
vd d 0 1.5
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
