* BSIM4.5.0 threshold-voltage terms, one card per term of (2.5.5)
.model body nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model pocket nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=1.74e-7 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model narrow nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 dvt0=0 eta0=0 dvt2=0 keta=0
.model sce nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=2.2 eta0=0 dvt2=0 keta=0
.model pbody pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model k2pos nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0.2 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model toxm nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=3e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model nw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 dvt0w=1 eta0=0 dvt2=0 keta=0
.model pdlc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=1.74e-7 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 dlc=3e-8
.model plint nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=1.74e-7 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 lint=3e-8
.model dibl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.56
* geometry reductions: every length and width term, with default and non-default exponents
.model dvt1z nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 dvt0=0 dvt1=0 dvt0w=0 dvt1w=0 eta0=0 dvt2=0 keta=0
.model gred nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 dvt0=2.2 dvt0w=1 eta0=0 dvt2=0 keta=0 ll=1e-15 lw=1e-15 lwl=1e-22 wl=1e-15 ww=-2e-15 wwl=1e-22
.model gexp nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 dvt0=2.2 dvt0w=1 eta0=0 dvt2=0 keta=0 ll=1e-15 lw=1e-15 lwl=1e-22 wl=1e-16 ww=-2e-15 wwl=1e-22 lln=1.1 lwn=0.9 wln=1.2 wwn=0.8
m1 d g 0 0 pocket w=1u l=1u
m2 d g 0 0 pocket w=1u l=0.15u
m3 d g 0 0 narrow w=1u l=1u
m4 d g 0 0 sce w=1u l=0.15u
m5 d g 0 0 sce w=1u l=0.3u
m6 d g 0 0 dibl w=1u l=0.15u
m7 d g 0 0 dibl w=1u l=0.3u
m8 d g 0 b8 body w=1u l=1u
m9 d g 0 b9 body w=1u l=1u
m10 d10 g10 0 b10 pbody w=1u l=1u
m11 d g 0 0 k2pos w=1u l=1u
m12 d g 0 0 toxm w=1u l=1u
m13 d g 0 0 nw w=0.2u l=0.15u
m14 d g 0 0 pdlc w=1u l=0.15u
m15 d g 0 0 plint w=1u l=0.15u
m16 d16 0 0 b16 body w=1u l=1u
m17 d g 0 0 gred w=0.3u l=0.15u
m18 d g 0 0 gexp w=0.3u l=0.15u
m19 d g 0 0 dvt1z w=0.3u l=0.8u
vg g 0 1.5
vg10 g10 0 -1.5
vd10 d10 0 -1.5
vb10 b10 0 -0.5
vd16 d16 0 -1.5
vb16 b16 0 -1.5
vd d 0 1.5
vb8 b8 0 -0.5
vb9 b9 0 -1
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[vth] @m5[vth] @m6[vth] @m7[vth] @m8[vth] @m9[vth] @m10[vth] @m11[vth] @m12[vth] @m13[vth] @m14[vth] @m15[vth] @m16[vth] @m17[vth] @m18[vth] @m19[vth]
