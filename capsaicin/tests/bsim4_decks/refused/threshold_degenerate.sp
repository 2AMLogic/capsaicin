* BSIM4.5.0 DIBL at the exponential floor. The threshold is held by
* threshold_dibl_floor.sp. The controls m4, m8 and m10–m12 support current.
* m3, m4 and m6 differ only in dsub. At Vds = 0 the exact gds is independent
* of dsub, but the oracle prints different values outside the tolerance.
* reltol: 2e-4
.temp 27
.model dsub0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0
.model drout0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 drout=0
.model control nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.56
.model tiny nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=1e-15
.model unchecked nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dsub=0
m1 d g 0 0 dsub0 w=1u l=0.15u
m2 d g 0 0 drout0 w=1u l=0.15u
m3 0 g 0 b dsub0 w=1u l=0.15u
m4 0 g 0 b control w=1u l=0.15u
m5 high g 0 0 unchecked w=10u l=1u
m6 0 g 0 b tiny w=1u l=0.15u
vd d 0 1.5
vg g 0 1.5
vb b 0 -0.5
vhigh high 0 2
* Positive dsub with toxe derived from toxp, at zero and nonzero drain bias.
vlinear linear 0 0.05
.model tiny_physical nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=2e-8
m7 0 g 0 b tiny_physical w=1u l=0.15u
.model steep_control nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.01
m8 0 g 0 b steep_control w=1u l=0.15u
.model tiny_physical_linear nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=2e-8
m9 linear g 0 b tiny_physical_linear w=1u l=0.15u
.model steep_weak nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.001
m10 0 weak 0 b steep_weak w=1u l=0.15u
vweak weak 0 0.25
* The m8 card on each side of the zero-bias branch.
m11 near g 0 b steep_control w=1u l=0.15u
m12 reverse g 0 b steep_control w=1u l=0.15u
vnear near 0 1e-6
vreverse reverse 0 -1e-6
.op
* observe: @m1[vth] @m1[id] @m1[vdsat] @m2[vth] @m3[vth] @m3[gds] @m4[vth] @m4[id] @m4[gds] @m5[vth] @m5[id] @m5[gm] @m6[vth] @m6[gds] @m7[vth] @m7[id] @m7[gds] @m8[vth] @m8[id] @m8[gds] @m9[vth] @m9[id] @m9[gds] @m10[vth] @m10[id] @m10[gds] @m11[vth] @m11[id] @m11[gds] @m12[vth] @m12[id] @m12[gds]
