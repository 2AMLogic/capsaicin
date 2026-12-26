* BSIM4 oxide thickness check with omitted toxe. The oracle aborts on toxe.
* refuse: toxe
.model body nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxp=4n dtox=-5n
m1 d g 0 0 body w=1u l=0.15u
vd d 0 1.5
vg g 0 1.5
.op
* observe: @m1[vth] @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
