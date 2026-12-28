* BSIM4.5.0 drain slopes near zero. The current limit flattens the
* response of m1, while DIBL makes the response of m2 vary rapidly.
* reltol: 2e-4
.temp 27
.model slow nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=0.01 pscbe2=0
.model twice_vtl nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=0.02 pscbe2=0
.model steep_weak nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.003
m1 d1 g1 0 0 slow w=10u l=1u
vd1 d1 0 4.99u
vg1 g1 0 1.5
m2 d2 g2 0 b2 steep_weak w=1u l=0.15u
vd2 d2 0 110u
vg2 g2 0 0.35
vb2 b2 0 -0.5
* Probe the same operating side below and above the old stencil width.
m3 d3 g1 0 0 twice_vtl w=10u l=1u
vd3 d3 0 10.01u
m4 d4 g1 0 0 slow w=10u l=1u
vd4 d4 0 1n
m5 0 g1 d1 0 slow w=10u l=1u
m6 d6 g2 0 b2 steep_weak w=1u l=0.15u
vd6 d6 0 9.99u
m7 d7 g2 0 b2 steep_weak w=1u l=0.15u
vd7 d7 0 10.01u
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[gm] @m7[gds] @m7[gmbs]
