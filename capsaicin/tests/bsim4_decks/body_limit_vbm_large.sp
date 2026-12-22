* BSIM4.5 body conductance at Vbs = -2 V with a distant lower limit.
* In metre-based binning, pvbm / (Leff Weff') contributes about -1e6 V.
* The explicit card puts the limit farther away to exercise cancellation.
* reltol: 2e-4
.temp 27
.model product nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.1 binunit=2 pvbm=-1e-5
.model explicit nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.1 vbm=-1e8
m1 d g 0 b product w=10u l=1u
m2 d g 0 b explicit w=10u l=1u
vd d 0 1
vg g 0 1.5
vb b 0 -2
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs]
