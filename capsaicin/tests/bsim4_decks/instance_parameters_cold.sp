* BSIM4 instance parameters as the oracle applies them: `delvto`, `mulu0` and `dtemp`.
* Add `delvto` to the card's signed `vth0`. Add it to a given NMOS `vfb` and subtract it from
* a given PMOS `vfb`. An omitted `vfb` follows from the shifted threshold before stress.
* Poly-gate depletion (1.2.4) uses the shifted `vfb`. The shifts cancel in the difference
* used by the charge thickness (3.1.3 to 3.1.5).
* `mulu0` multiplies the `u0` of the card after its geometry scaling.
* `dtemp` is read on an instance and moves no operating-point quantity. The cards are at -40 C: `instance_parameters.sp` at 27 C.
* m1 to m7 are `delvto` on the base card, whose `vfb` is omitted, in the linear region, in
* saturation, in subthreshold, at a reverse body bias, with a negative shift, and without it. m8 to
* m11 give `vfb`, on the base card and on one with a thinner physical oxide, where the charge
* thickness is active. m12 and m13 add the poly-gate depletion, m14 and m15 the stress effect on
* one and two fingers, m16 and m17 the 4.6 line, m18 to m20 a p-channel card and m21 a p-channel
* card with `vfb`. m22 and m23 take the internal resistance, m24 and m25 the external resistances
* with diffusion squares in forward and in reverse operation, m26 and m27 the substrate-resistance
* network with impact ionisation, at `delvto` 0.01 and 0. m28 and m29 add the pocket-implant shift
* of the threshold, m30 a short channel, m31 two fingers with `m = 3`, m32 reverse operation, m33 a
* checked card and m34 and m35 a card with the short-channel, DIBL and body terms.
* m36 to m53 are `mulu0`: on the base card in saturation, in the linear region at a reverse body
* bias and in subthreshold; after the geometry terms of `u0`, on a long and on a short channel;
* with the stress effect, with `mobmod = 1`, with the pocket-implant factor, with the internal
* and the external resistance, on the 4.6 line, on p-channel cards, on a checked card, on two
* fingers with `m = 3`, in reverse operation and through the substrate-resistance network.
* m54 to m59 are `dtemp` at 20, 300, -40, 100, -100 and 50 C on the base card, the 4.6 line, a
* p-channel card and a checked card; m54 and m55 sit where m7 does and print its values. m60
* takes all three parameters.
* `instance_parameters_temperature.sp` and `instance_parameters_cold.sp` repeat the instances at
* 125 C and -40 C.
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model flat nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vfb=-0.9
.model thin nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=3e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vfb=-0.9
.model gate nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ngate=5e18 vfb=-0.9
.model lod nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model v46 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model pchan pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model pflat pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vfb=-0.9
.model rds nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 rdswmin=50 prwg=0.5 prwb=0.2
.model ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1 rsw=150 rdw=250 rswmin=20 rdwmin=30 prwg=0.5 prwb=0.2
.model body nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 gbmin=1e-3 alpha0=1e-5 beta0=10
.model pocket nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvtp0=1e-7 dvtp1=1
.model real nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 k3=0 etab=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 b0=0 b1=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 eta0=0.08 dvt0=1.2 dvt1=0.4 lpe0=1e-8 keta=-0.1 ags=0.2 a0=1.2
.model geom nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 lu0=1e-9 wu0=1e-8
.model mob1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=1 ua=1e-10 ub=0 ud=0 uc=-0.05
.model pocketmob nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 up=0.2 lp=1e-7
.model checked nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-09 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=1
vd1 d1 0 0.5
vg1 g1 0 1.5
vp1 p1 0 0
m1 d1 g1 0 p1 base w=10u l=1u delvto=0.01

vd2 d2 0 3.0
vg2 g2 0 3.0
vp2 p2 0 0
m2 d2 g2 0 p2 base w=10u l=1u delvto=0.01

vd3 d3 0 0.1
vg3 g3 0 0.25
vp3 p3 0 0
m3 d3 g3 0 p3 base w=10u l=1u delvto=0.01

vd4 d4 0 0.05
vg4 g4 0 0.4
vb4 p4 0 -1.5
m4 d4 g4 0 p4 base w=10u l=1u delvto=0.01

vd5 d5 0 3.0
vg5 g5 0 0.45
vb5 p5 0 -1.5
m5 d5 g5 0 p5 base w=10u l=1u delvto=0.01

vd6 d6 0 0.5
vg6 g6 0 1.5
vp6 p6 0 0
m6 d6 g6 0 p6 base w=10u l=1u delvto=-0.05

vd7 d7 0 3.0
vg7 g7 0 3.0
vp7 p7 0 0
m7 d7 g7 0 p7 base w=10u l=1u

vd8 d8 0 3.0
vg8 g8 0 3.0
vp8 p8 0 0
m8 d8 g8 0 p8 flat w=10u l=1u delvto=0.01

vd9 d9 0 0.05
vg9 g9 0 0.4
vb9 p9 0 -1.5
m9 d9 g9 0 p9 flat w=10u l=1u delvto=0.01

vd10 d10 0 3.0
vg10 g10 0 3.0
vp10 p10 0 0
m10 d10 g10 0 p10 thin w=10u l=1u delvto=0.01

vd11 d11 0 0.1
vg11 g11 0 0.4
vp11 p11 0 0
m11 d11 g11 0 p11 thin w=10u l=1u delvto=-0.05

vd12 d12 0 3.0
vg12 g12 0 3.0
vp12 p12 0 0
m12 d12 g12 0 p12 gate w=10u l=1u delvto=0.01

vd13 d13 0 5.0
vg13 g13 0 4.0
vp13 p13 0 0
m13 d13 g13 0 p13 gate w=10u l=1u delvto=0.01

vd14 d14 0 3.0
vg14 g14 0 3.0
vp14 p14 0 0
m14 d14 g14 0 p14 lod w=10u l=1u sa=1u sb=1u delvto=0.01

vd15 d15 0 3.0
vg15 g15 0 3.0
vp15 p15 0 0
m15 d15 g15 0 p15 lod w=10u l=1u sa=1u sb=1u sd=1u nf=2 delvto=0.01

vd16 d16 0 3.0
vg16 g16 0 3.0
vp16 p16 0 0
m16 d16 g16 0 p16 v46 w=10u l=1u delvto=0.01

vd17 d17 0 0.1
vg17 g17 0 0.25
vb17 p17 0 -1.5
m17 d17 g17 0 p17 v46 w=10u l=1u delvto=-0.02

vd18 d18 0 -3.0
vg18 g18 0 -3.0
vp18 p18 0 0
m18 d18 g18 0 p18 pchan w=10u l=1u delvto=0.01

vd19 d19 0 -0.1
vg19 g19 0 -0.25
vp19 p19 0 0
m19 d19 g19 0 p19 pchan w=10u l=1u delvto=-0.01

vd20 d20 0 -0.5
vg20 g20 0 -1.5
vp20 p20 0 0
m20 d20 g20 0 p20 pchan w=10u l=1u delvto=0.01

vd21 d21 0 -3.0
vg21 g21 0 -3.0
vp21 p21 0 0
m21 d21 g21 0 p21 pflat w=10u l=1u delvto=0.01

vd22 d22 0 0.5
vg22 g22 0 1.5
vp22 p22 0 0
m22 d22 g22 0 p22 rds w=10u l=1u delvto=0.01

vd23 d23 0 3.0
vg23 g23 0 3.0
vb23 p23 0 -1.5
m23 d23 g23 0 p23 rds w=10u l=1u delvto=0.01

vd24 d24 0 3.0
vg24 g24 0 3.0
vp24 p24 0 0
m24 d24 g24 0 p24 ext w=10u l=1u nrd=2 nrs=3 delvto=0.01

vd25 d25 0 -0.5
vg25 g25 0 1.5
vp25 p25 0 0
m25 d25 g25 0 p25 ext w=10u l=1u nrd=2 nrs=3 delvto=0.01

vd26 d26 0 5.0
vg26 g26 0 3.0
vp26 p26 0 0
m26 d26 g26 0 p26 body w=10u l=1u delvto=0.01

vd27 d27 0 5.0
vg27 g27 0 3.0
vp27 p27 0 0
m27 d27 g27 0 p27 body w=10u l=1u

vd28 d28 0 0.05
vg28 g28 0 1.5
vp28 p28 0 0
m28 d28 g28 0 p28 pocket w=10u l=1u delvto=0.01

vd29 d29 0 3.0
vg29 g29 0 3.0
vp29 p29 0 0
m29 d29 g29 0 p29 pocket w=10u l=1u delvto=0.01

vd30 d30 0 3.0
vg30 g30 0 3.0
vp30 p30 0 0
m30 d30 g30 0 p30 base w=10u l=0.15u delvto=0.01

vd31 d31 0 3.0
vg31 g31 0 3.0
vp31 p31 0 0
m31 d31 g31 0 p31 base w=10u l=1u m=3 nf=2 delvto=0.01

vd32 d32 0 -0.5
vg32 g32 0 1.5
vp32 p32 0 0
m32 d32 g32 0 p32 base w=10u l=1u delvto=0.01

vd33 d33 0 3.0
vg33 g33 0 3.0
vp33 p33 0 0
m33 d33 g33 0 p33 checked w=10u l=1u delvto=0.01

vd34 d34 0 3.0
vg34 g34 0 2.0
vb34 p34 0 -1.5
m34 d34 g34 0 p34 real w=10u l=1u delvto=0.01

vd35 d35 0 0.1
vg35 g35 0 0.5
vp35 p35 0 0
m35 d35 g35 0 p35 real w=10u l=0.15u delvto=0.01

vd36 d36 0 3.0
vg36 g36 0 3.0
vp36 p36 0 0
m36 d36 g36 0 p36 base w=10u l=1u mulu0=1.1

vd37 d37 0 0.5
vg37 g37 0 1.5
vb37 p37 0 -1.5
m37 d37 g37 0 p37 base w=10u l=1u mulu0=0.9

vd38 d38 0 0.1
vg38 g38 0 0.25
vp38 p38 0 0
m38 d38 g38 0 p38 base w=10u l=1u mulu0=1.2

vd39 d39 0 3.0
vg39 g39 0 3.0
vp39 p39 0 0
m39 d39 g39 0 p39 geom w=10u l=1u mulu0=1.1

vd40 d40 0 3.0
vg40 g40 0 3.0
vp40 p40 0 0
m40 d40 g40 0 p40 geom w=1u l=0.15u mulu0=0.8

vd41 d41 0 3.0
vg41 g41 0 3.0
vp41 p41 0 0
m41 d41 g41 0 p41 lod w=10u l=1u sa=1u sb=1u mulu0=1.1

vd42 d42 0 0.5
vg42 g42 0 1.5
vb42 p42 0 -1.5
m42 d42 g42 0 p42 mob1 w=10u l=1u mulu0=1.1

vd43 d43 0 3.0
vg43 g43 0 3.0
vp43 p43 0 0
m43 d43 g43 0 p43 mob1 w=10u l=1u mulu0=0.9

vd44 d44 0 3.0
vg44 g44 0 3.0
vp44 p44 0 0
m44 d44 g44 0 p44 pocketmob w=10u l=1u mulu0=1.1

vd45 d45 0 0.5
vg45 g45 0 1.5
vp45 p45 0 0
m45 d45 g45 0 p45 rds w=10u l=1u mulu0=1.1

vd46 d46 0 3.0
vg46 g46 0 3.0
vp46 p46 0 0
m46 d46 g46 0 p46 ext w=10u l=1u nrd=2 nrs=3 mulu0=1.1

vd47 d47 0 3.0
vg47 g47 0 3.0
vp47 p47 0 0
m47 d47 g47 0 p47 v46 w=10u l=1u mulu0=1.1

vd48 d48 0 -3.0
vg48 g48 0 -3.0
vp48 p48 0 0
m48 d48 g48 0 p48 pchan w=10u l=1u mulu0=1.1

vd49 d49 0 -0.1
vg49 g49 0 -0.3
vp49 p49 0 0
m49 d49 g49 0 p49 pchan w=10u l=1u mulu0=0.9

vd50 d50 0 3.0
vg50 g50 0 3.0
vp50 p50 0 0
m50 d50 g50 0 p50 checked w=10u l=1u mulu0=1.1

vd51 d51 0 3.0
vg51 g51 0 3.0
vp51 p51 0 0
m51 d51 g51 0 p51 base w=10u l=1u m=3 nf=2 mulu0=0.9

vd52 d52 0 -0.5
vg52 g52 0 1.5
vp52 p52 0 0
m52 d52 g52 0 p52 base w=10u l=1u mulu0=1.1

vd53 d53 0 5.0
vg53 g53 0 3.0
vp53 p53 0 0
m53 d53 g53 0 p53 body w=10u l=1u mulu0=1.1

vd54 d54 0 3.0
vg54 g54 0 3.0
vp54 p54 0 0
m54 d54 g54 0 p54 base w=10u l=1u dtemp=20

vd55 d55 0 3.0
vg55 g55 0 3.0
vp55 p55 0 0
m55 d55 g55 0 p55 base w=10u l=1u dtemp=300

vd56 d56 0 0.1
vg56 g56 0 0.25
vb56 p56 0 -1.5
m56 d56 g56 0 p56 base w=10u l=1u dtemp=-40

vd57 d57 0 3.0
vg57 g57 0 3.0
vp57 p57 0 0
m57 d57 g57 0 p57 v46 w=10u l=1u dtemp=100

vd58 d58 0 -3.0
vg58 g58 0 -3.0
vp58 p58 0 0
m58 d58 g58 0 p58 pchan w=10u l=1u dtemp=-100

vd59 d59 0 3.0
vg59 g59 0 3.0
vp59 p59 0 0
m59 d59 g59 0 p59 checked w=10u l=1u dtemp=50

vd60 d60 0 3.0
vg60 g60 0 3.0
vp60 p60 0 0
m60 d60 g60 0 p60 base w=10u l=1u delvto=0.01 mulu0=1.1 dtemp=20

.temp -40
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m26[isub] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m27[isub] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m53[isub] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs]
