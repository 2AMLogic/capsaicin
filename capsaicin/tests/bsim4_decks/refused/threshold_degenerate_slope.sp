* The oracle's own current about Vds = 0 at the DIBL length-factor floor,
* refused/threshold_degenerate.sp. The cards are dsub0 (dsub = 0), tiny
* (1e-15), steep_control (0.01) and control (0.56) of that deck on the
* 0.15 um device, at Vgs = 1.5 V and Vbs = -0.5 V. m1 to m5 are dsub0,
* m6 to m10 tiny, m11 to m15 steep_control and m16 to m20 control, each at
* Vds = 0 and at 0.1 uV and 1 uV either side. m21 (dsub0) and m22
* (control) sit at 1 pV. The oracle prints the
* magnitude of the current in reverse operation.
* reltol: 2e-4
.temp 27
vg g 0 1.5
vb b 0 -0.5
.model dsub0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0
.model tiny nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=1e-15
.model steep_control nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.01
.model control nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0.56
vd1 d1 0 -1e-6
m1 d1 g 0 b dsub0 w=1u l=0.15u
vd2 d2 0 -1e-7
m2 d2 g 0 b dsub0 w=1u l=0.15u
vd3 d3 0 0
m3 d3 g 0 b dsub0 w=1u l=0.15u
vd4 d4 0 1e-7
m4 d4 g 0 b dsub0 w=1u l=0.15u
vd5 d5 0 1e-6
m5 d5 g 0 b dsub0 w=1u l=0.15u
vd6 d6 0 -1e-6
m6 d6 g 0 b tiny w=1u l=0.15u
vd7 d7 0 -1e-7
m7 d7 g 0 b tiny w=1u l=0.15u
vd8 d8 0 0
m8 d8 g 0 b tiny w=1u l=0.15u
vd9 d9 0 1e-7
m9 d9 g 0 b tiny w=1u l=0.15u
vd10 d10 0 1e-6
m10 d10 g 0 b tiny w=1u l=0.15u
vd11 d11 0 -1e-6
m11 d11 g 0 b steep_control w=1u l=0.15u
vd12 d12 0 -1e-7
m12 d12 g 0 b steep_control w=1u l=0.15u
vd13 d13 0 0
m13 d13 g 0 b steep_control w=1u l=0.15u
vd14 d14 0 1e-7
m14 d14 g 0 b steep_control w=1u l=0.15u
vd15 d15 0 1e-6
m15 d15 g 0 b steep_control w=1u l=0.15u
vd16 d16 0 -1e-6
m16 d16 g 0 b control w=1u l=0.15u
vd17 d17 0 -1e-7
m17 d17 g 0 b control w=1u l=0.15u
vd18 d18 0 0
m18 d18 g 0 b control w=1u l=0.15u
vd19 d19 0 1e-7
m19 d19 g 0 b control w=1u l=0.15u
vd20 d20 0 1e-6
m20 d20 g 0 b control w=1u l=0.15u
vd21 d21 0 1e-12
m21 d21 g 0 b dsub0 w=1u l=0.15u
vd22 d22 0 1e-12
m22 d22 g 0 b control w=1u l=0.15u
.op
* observe: @m1[id] @m1[gds] @m1[vth] @m1[vgsteff] @m1[vdsat] @m2[id] @m2[gds] @m2[vth] @m2[vgsteff] @m2[vdsat] @m3[id] @m3[gds] @m3[vth] @m3[vgsteff] @m3[vdsat] @m4[id] @m4[gds] @m4[vth] @m4[vgsteff] @m4[vdsat] @m5[id] @m5[gds] @m5[vth] @m5[vgsteff] @m5[vdsat] @m6[id] @m6[gds] @m6[vth] @m6[vgsteff] @m6[vdsat] @m7[id] @m7[gds] @m7[vth] @m7[vgsteff] @m7[vdsat] @m8[id] @m8[gds] @m8[vth] @m8[vgsteff] @m8[vdsat] @m9[id] @m9[gds] @m9[vth] @m9[vgsteff] @m9[vdsat] @m10[id] @m10[gds] @m10[vth] @m10[vgsteff] @m10[vdsat] @m11[id] @m11[gds] @m11[vth] @m11[vgsteff] @m11[vdsat] @m12[id] @m12[gds] @m12[vth] @m12[vgsteff] @m12[vdsat] @m13[id] @m13[gds] @m13[vth] @m13[vgsteff] @m13[vdsat] @m14[id] @m14[gds] @m14[vth] @m14[vgsteff] @m14[vdsat] @m15[id] @m15[gds] @m15[vth] @m15[vgsteff] @m15[vdsat] @m16[id] @m16[gds] @m16[vth] @m16[vgsteff] @m16[vdsat] @m17[id] @m17[gds] @m17[vth] @m17[vgsteff] @m17[vdsat] @m18[id] @m18[gds] @m18[vth] @m18[vgsteff] @m18[vdsat] @m19[id] @m19[gds] @m19[vth] @m19[vgsteff] @m19[vdsat] @m20[id] @m20[gds] @m20[vth] @m20[vgsteff] @m20[vdsat] @m21[id] @m21[gds] @m21[vth] @m21[vgsteff] @m21[vdsat] @m22[id] @m22[gds] @m22[vth] @m22[vgsteff] @m22[vdsat]
