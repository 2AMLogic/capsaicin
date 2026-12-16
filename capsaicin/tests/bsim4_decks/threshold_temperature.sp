* BSIM4.5.0 threshold voltage at 127 C (12.1), at zero and at negative body bias
.temp 127
.model sce nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 eta0=0 dvt2=0 keta=0
.model nw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 dvt0w=1 eta0=0 dvt2=0 keta=0
.model body nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
m1 d g 0 0 body w=1u l=1u
m3 d g 0 0 sce w=1u l=0.15u
m4 d g 0 0 nw w=0.2u l=0.15u
m2 d g 0 b2 body w=1u l=1u
vg g 0 1.5
vd d 0 1.5
vb2 b2 0 -0.5
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[vth]
