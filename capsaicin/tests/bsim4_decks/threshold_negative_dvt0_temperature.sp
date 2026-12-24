* BSIM4.5.0 threshold voltage with a negative short-channel coefficient dvt0 at 125 C (12.1): the oracle
.temp 125
* evaluates (2.4.3) and (2.4.7) as written, so that the short-channel effect raises the
* threshold, and its parameter check only warns on a checked card. The cards are the `sce`,
* `nw` and `pbody` cards of threshold_terms.sp with the coefficient negated.
* dvt0 = -2.2 at dvt1 and dvt2 omitted; with dvt1 = 0.5; -0.5 with the default dvt2; -0.1
* at dvt2 = 0.05, which scales the length lt; with the narrow-width term; at another junction
* depth and oxide thickness; on a p-channel card; a length term that crosses zero at 0.2 um;
* on an unchecked card; and with the pocket implant.
.model n22 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-2.2 eta0=0 dvt2=0 keta=0
.model n22d1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-2.2 dvt1=0.5 eta0=0 dvt2=0 keta=0
.model n05 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-0.5 eta0=0 keta=0
.model n01 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-0.1 eta0=0 dvt2=0.05 keta=0
.model n22w nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-2.2 dvt0w=1 eta0=0 dvt2=0 keta=0
.model n22x nmos level=54 version=4.5 vth0=0.3 toxe=6e-9 toxm=6e-9 xj=3e-7 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-2.2 eta0=0 dvt2=0 keta=0
.model n22p pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-2.2 eta0=0 dvt2=0 keta=0
.model sc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0.5 ldvt0=-0.1 eta0=0 dvt2=0 keta=0
.model n22u nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=-2.2 eta0=0 dvt2=0 keta=0 paramchk=0
.model n22b nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=1.74e-7 k3=0 dvt0=-2.2 eta0=0 dvt2=0 keta=0
m1 d g 0 0 n22 w=1u l=0.15u
m2 d g 0 0 n22 w=1u l=0.3u
m3 d g 0 0 n22 w=1u l=1u
m4 d g 0 b1 n22 w=1u l=0.15u
m5 d g 0 0 n22d1 w=1u l=0.15u
m6 d g 0 b1 n05 w=1u l=0.15u
m7 d g 0 b1 n01 w=1u l=0.15u
m8 d g 0 0 n22w w=0.2u l=0.15u
m9 d g 0 0 n22x w=1u l=0.15u
m10 dp gp 0 0 n22p w=1u l=0.15u
m11 dp gp 0 bp2 n22p w=1u l=0.3u
m12 d g 0 0 sc w=1u l=0.15u
m13 d g 0 0 sc w=1u l=0.3u
m14 d g 0 0 n22u w=1u l=0.15u
m15 d g 0 0 n22b w=1u l=0.15u
vd d 0 1.5
vg g 0 1.5
vb1 b1 0 -2
vdp dp 0 -1.5
vgp gp 0 -1.5
vbp2 bp2 0 0.5
.op
* observe: @m1[vth] @m1[id] @m1[vdsat] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m3[vth] @m4[vth] @m4[id] @m4[vdsat] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m6[vth] @m7[vth] @m8[vth] @m8[id] @m8[vdsat] @m9[vth] @m10[vth] @m10[id] @m10[vdsat] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[id] @m12[vth] @m12[id] @m13[vth] @m13[id] @m14[vth] @m15[vth] @m15[id]
