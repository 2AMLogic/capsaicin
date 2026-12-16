* Geometry units, mobility unit selection and the order of threshold defaults.
* At 10 um x 1 um each metre-based threshold term adds a distinct voltage.
* The mobility cards cross the unit boundary in opposite directions.
* The omitted dsub inherits the card's drout before either parameter is binned.
.temp 125
.model microns nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 binunit=1 lvth0=1e-7 wvth0=2e-6 pvth0=3e-12
.model metres nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 binunit=0 lvth0=1e-7 wvth0=2e-6 pvth0=3e-12
.model metres2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 binunit=2 lvth0=1e-7 wvth0=2e-6 pvth0=3e-12
.model mob nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 lu0=0.4 wu0=4 pu0=4
.model raw nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=2 lpe0=0 k3=0 dvt0=0 eta0=0.1 lu0=-1.96
.model inherited nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 ldrout=-0.55
.model explicit nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 drout=0.01
.model scaled_dsub nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 ldrout=-0.55 ldsub=-0.5
.model width_dsub nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 wdrout=-5.5
.model cross_dsub nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 pdrout=-5.5
.model a2scaled nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0.1 la2=-0.4
m1 d1 g1 0 b1 microns w=10u l=1u
vd1 d1 0 1
vg1 g1 0 0.9
vb1 b1 0 0
m2 d2 g2 0 b2 metres w=10u l=1u
vd2 d2 0 1
vg2 g2 0 0.9
vb2 b2 0 0
m3 d3 g3 0 b3 metres2 w=10u l=1u
vd3 d3 0 1
vg3 g3 0 0.9
vb3 b3 0 0
m4 d4 g4 0 b4 mob w=10u l=1u
vd4 d4 0 1
vg4 g4 0 0.9
vb4 b4 0 0
m5 d5 g5 0 b5 raw w=10u l=1u
vd5 d5 0 1
vg5 g5 0 0.9
vb5 b5 0 0
m6 d6 g6 0 b6 inherited w=10u l=1u
vd6 d6 0 1
vg6 g6 0 0.9
vb6 b6 0 0
m7 d7 g7 0 b7 explicit w=10u l=1u
vd7 d7 0 1
vg7 g7 0 0.9
vb7 b7 0 0
m8 d8 g8 0 b8 scaled_dsub w=10u l=1u
vd8 d8 0 1
vg8 g8 0 0.9
vb8 b8 0 0
m9 d9 g9 0 b9 width_dsub w=10u l=1u
vd9 d9 0 1
vg9 g9 0 0.9
vb9 b9 0 0
m10 d10 g10 0 b10 cross_dsub w=10u l=1u
vd10 d10 0 1
vg10 g10 0 0.9
vb10 b10 0 0
m11 d11 g11 0 b11 a2scaled w=10u l=1u
vd11 d11 0 1
vg11 g11 0 0.9
vb11 b11 0 0
.op
* observe: @m1[vth] @m2[vth] @m3[vth] @m4[id] @m4[gm] @m5[id] @m5[gm] @m6[vth] @m7[vth] @m8[vth] @m9[vth] @m10[vth] @m11[vdsat]
.end
