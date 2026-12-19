* BSIM4.5.0 threshold voltage: defaults that tie two parameters, and the Vbc limiter of (2.5.8)
* drout: dsub is omitted, so it takes drout (0.25 here, not its own default of 0.56)
.model drt nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 drout=0.25
* negative k2: Vbc is limited to -3 V; the smoothing of Vbseff starts at Vbs = Vbc
.model k2neg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=-0.1 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
m1 d g 0 0 drt w=1u l=0.15u
m2 d g 0 b2 k2neg w=1u l=1u
m3 d g 0 b3 k2neg w=1u l=1u
m4 d g 0 b4 k2neg w=1u l=1u
m5 d g 0 b5 k2neg w=1u l=1u
m6 d g 0 b6 k2neg w=1u l=1u
vg g 0 1.5
vd d 0 1.5
vb2 b2 0 -2
vb3 b3 0 -2.9
vb4 b4 0 -3
vb5 b5 0 -3.1
vb6 b6 0 -6
* drout at zero passes the oracle's check, which is fatal only below zero.
* gds exercises the exponential floor of the DIBL output-conductance length
* factor (5.7.9) at drout = 0 and near zero (1e-9).
* With dsub fixed, vth is unchanged.
.model drt0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.56 drout=0
.model drts nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.56 drout=1e-9
m7 d g 0 0 drt0 w=1u l=0.15u
m8 d g 0 0 drts w=1u l=0.15u
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[vth] @m5[vth] @m6[vth] @m7[vth] @m7[gds] @m8[vth] @m8[gds]
