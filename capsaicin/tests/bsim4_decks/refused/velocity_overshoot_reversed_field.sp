* BSIM4.5.0 velocity overshoot (5.9.1) where it takes the saturation field below zero: the
* oracle solves the operating point and prints a drain current no device carries. The cards
* are `ovs` of ../velocity_overshoot.sp with a negative llambda, on one 10 um x 0.1 um device
* at Vds = 1.5 V, Vgs = 1.2 V, Vbs = 0 V. There the bracket of (5.9.3) is 0.971, and
* lambda / (Leff ueff) is -1.25 on m1 (lambda scaled to -5e-9) and -1.5 on m2 (-6e-9), so
* that the factor on Esat Leff is -0.21 and -0.46. ngspice-47 prints
* @m1[id] = -7.15001481514381e-03 A, @m1[gm] = -5.47574427824779e-03 S and
* @m1[gds] = -4.27740080277318e-03 S, with @m1[vdsat] = 2.777103835391405e-01 V and
* @m1[vdseff] = 2.754608769956515e-01 V those of the card without the coefficient, and
* @m2[id] = -3.47030251776086e-02 A and @m2[gds] = -2.24788111631488e-02 S. The DC core
* refuses each point at both current entry points. At Vds = 0.05 V, where the factor is above
* zero, m1's card is held to the oracle in ../velocity_overshoot.sp. On the 4.6 line the
* oracle cannot solve the point of m1 (../aborted/velocity_overshoot_reversed_field.sp).
.temp 27
.model rev5 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-6e-10
.model rev6 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-7e-10
m1 d g 0 0 rev5 w=10u l=0.1u
m2 d g 0 0 rev6 w=10u l=0.1u
vd d 0 1.5
vg g 0 1.2
.control
set numdgt=15
op
print @m1[id] @m1[gm] @m1[gds] @m1[vdsat] @m1[vdseff] @m2[id] @m2[gds]
quit
.endc
.end
