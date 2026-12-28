* BSIM4 DIBL (2.4.11) at the exponential floor.
.temp -40
* reltol: 2e-4
* Compare the threshold with zero dsub written, inherited or scaled.
* m1 to m10 use nonzero drain bias. At zero drain bias (m11 to m22)
* the shift vanishes even at the floor. m21 and m22 have positive dsub.
* Current at zero dsub is guarded separately in refused/threshold_degenerate.sp.
.model direct nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0
.model inherited nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 drout=0
.model scaled nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.5 ldsub=-0.5
.model unchecked nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dsub=0
.model pfloor pmos level=54 version=4.6 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0
.model lod nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 dsub=0
.model tiny nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=1e-15
.model control nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.56
vd d 0 1.5
vg g 0 1.5
vb b 0 -0.5
vlow low 0 0.05
vhigh high 0 2
vone one 0 1
vmod mod 0 0.3
vneg neg 0 -0.25
vpd pd 0 -1.5
vpg pg 0 -1.5
vpb pb 0 0.5
m1 d g 0 0 direct w=1u l=0.15u
m2 d g 0 0 inherited w=1u l=0.15u
m3 high g 0 0 unchecked w=10u l=1u
m4 low g 0 b scaled w=10u l=1u
m5 neg g 0 b direct w=1u l=0.15u
m6 d g 0 b inherited w=1u l=0.15u
m7 one g 0 0 lod w=10u l=1u nf=2 sa=1u sb=1u sd=1u
m8 pd pg 0 pb pfloor w=1u l=0.15u
m9 high g 0 0 direct w=1u l=0.15u
m10 low mod 0 0 direct w=1u l=0.15u
m11 0 g 0 0 direct w=1u l=0.15u
m12 0 g 0 0 inherited w=1u l=0.15u
m13 0 g 0 0 unchecked w=10u l=1u
m14 0 g 0 b scaled w=10u l=1u
m15 0 mod 0 b direct w=1u l=0.15u
m16 0 g 0 b inherited w=1u l=0.15u
m17 0 g 0 0 lod w=10u l=1u nf=2 sa=1u sb=1u sd=1u
m18 0 pg 0 pb pfloor w=1u l=0.15u
m19 0 0 0 0 direct w=1u l=0.15u
m20 0 g 0 0 direct w=10u l=1u nf=4 m=3
m21 0 g 0 0 tiny w=1u l=0.15u
m22 0 g 0 0 control w=1u l=0.15u
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[vth] @m5[vth] @m6[vth] @m7[vth] @m8[vth] @m9[vth] @m10[vth] @m11[vth] @m12[vth] @m13[vth] @m14[vth] @m15[vth] @m16[vth] @m17[vth] @m18[vth] @m19[vth] @m20[vth] @m21[vth] @m22[vth]
