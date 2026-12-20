* BSIM4.5.0 p-channel drain current at 125 C: the cards and biases of operating_temperature_high.sp
* mirrored about zero (pmos cards, vth0 negated), for the temperature mapping of the threshold (12.1.1),
* the mobility (12.2), the velocity (12.3.1) and the resistance (12.4.1) on either polarity.
.model base pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model rds pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d g 0 0 base w=10u l=1u
m2 d g 0 0 rds w=10u l=1u
m3 d2 g 0 b base w=10u l=0.15u
vd d 0 -0.5
vd2 d2 0 -3.0
vg g 0 -1.5
vb b 0 1.5
.temp 125
.op
* observe: @m1[vth] @m1[vgsteff] @m1[id] @m1[gm] @m1[gds] @m2[vth] @m2[vdsat] @m2[vdseff] @m2[id] @m3[id] @m3[gm]
