* BSIM4.5.0 threshold regressions for oxide scaling, body-bias smoothing and DIBL
.temp 27
.model body2 nmos level=54 version=4.5 vth0=0.3 toxe=4n toxm=2n k1=0.275 k2=0.3 lpe0=0 k3=0 dvt0=0 dvt2=0 eta0=0
.model body3 nmos level=54 version=4.5 vth0=0.3 toxe=4n toxm=3n k1=0.275 k2=0.2 lpe0=0 k3=0 dvt0=0 dvt2=0 eta0=0
.model sce nmos level=54 version=4.5 vth0=0.3 toxe=4n k1=0.275 k2=0 lpe0=0 k3=0 dvt0=5 dvt2=0 eta0=0
.model diblneg nmos level=54 version=4.5 vth0=0.3 toxe=4n k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 etab=-0.07 dsub=0.25
* k3*toxe/(W+w0) = 1, so Vth - vth0 gives the surface potential.
.model phi27 nmos level=54 version=4.5 vth0=0.3 toxe=4n k1=0 k2=0 lpe0=0 k3=250 w0=0 dvt0=0 eta0=0 kt1=0 tnom=27 ndep=1.7e17
.model phi127 nmos level=54 version=4.5 vth0=0.3 toxe=4n k1=0 k2=0 lpe0=0 k3=250 w0=0 dvt0=0 eta0=0 kt1=0 tnom=127 ndep=1e18
m1 d g 0 br body2 w=1u l=1u
m2 d g 0 br body3 w=1u l=1u
* Compare the short-channel shift with and without DIBL at eta0 = 0.
m3 d g 0 0 sce w=1u l=0.1u
m4 0 g 0 0 sce w=1u l=0.1u
m5 d g 0 bf diblneg w=1u l=0.15u
m6 0 g 0 0 phi27 w=1u l=1u
m7 0 g 0 0 phi127 w=1u l=1u
vg g 0 1.5
vd d 0 1.5
vbr br 0 -1
vbf bf 0 0.3
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[vth] @m5[vth] @m6[vth] @m7[vth]
