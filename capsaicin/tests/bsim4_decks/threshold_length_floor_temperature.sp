* BSIM4.5.0 threshold voltage where the short-channel length factor of (2.4.5) is at its
.temp 125
* exponential floor: dvt1 = 0 with dvt0 = 2.2, and dvt1w = 0 with dvt0w = 1. The oracle does
* not divide by zero there: it prints the same threshold from dvt1 = 0 up to 1e-15, and
* above dvt1 = 1e-6 a shift that falls with the inverse square of dvt1, a factor of 1e4
* from 1e-6 to 1e-4 and again from 1e-4 to 1e-2. The DC core's floor of exp(-34) is the same.
* dvt1 = 0 at three lengths and at a reverse body bias; dvt1 = 1e-30; dvt1 = 1e-4 at two
* lengths; dvt1w = 0 and 1e-30 at two widths; on a p-channel card and on an unchecked card.
.model z nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 dvt1=0 eta0=0 dvt2=0 keta=0
.model tiny nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 dvt1=1e-30 eta0=0 dvt2=0 keta=0
.model e4 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 dvt1=1e-4 eta0=0 dvt2=0 keta=0
.model wz nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 dvt0w=1 dvt1w=0 eta0=0 dvt2=0 keta=0
.model wt nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 dvt0w=1 dvt1w=1e-30 eta0=0 dvt2=0 keta=0
.model p pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 dvt1=0 eta0=0 dvt2=0 keta=0
.model chk nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 dvt1=0 eta0=0 dvt2=0 keta=0 paramchk=0
m1 d g 0 0 z w=1u l=0.15u
m2 d g 0 0 z w=1u l=1u
m3 d g 0 b1 z w=1u l=0.15u
m4 d g 0 0 tiny w=1u l=0.15u
m5 d g 0 0 e4 w=1u l=0.15u
m6 d g 0 0 e4 w=1u l=1u
m7 d g 0 0 wz w=0.2u l=0.15u
m8 d g 0 0 wz w=1u l=0.15u
m9 d g 0 0 wt w=0.2u l=0.15u
m10 dp gp 0 0 p w=1u l=0.15u
m11 d g 0 0 chk w=1u l=0.15u
vd d 0 1.5
vg g 0 1.5
vb1 b1 0 -2
vdp dp 0 -1.5
vgp gp 0 -1.5
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[vth] @m5[vth] @m6[vth] @m7[vth] @m8[vth] @m9[vth] @m10[vth] @m11[vth]
