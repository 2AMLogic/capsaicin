* BSIM4.5.0 body-bias limit of (2.5.8) with vbm away from its default of -3 V at 125 C (12.1): the oracle
* keeps Vbc where the default puts it, -30 V for a non-negative k2 and 0.9 (phis - (k1 / 2 k2)^2)
* limited to -3..-30 V for a negative one, and takes vbm in its place when vbm is the lower of
* the two; a vbm above that limit leaves it where it is. The length, width and product terms of
* vbm scale it like every other parameter, in micrometres at the default binunit. The cards are
* the `k2neg` card of threshold_limits.sp at five values of k2, with the body bias around, at and
* beyond each limit: k2 = 0, -0.01, -0.05, -0.1 and 0.3; the three geometry terms; the short-
* channel card of threshold_negative_dvt0.sp, whose body effect reaches the threshold through lt;
* and p-channel cards at the mirrored biases.
* reltol: 2e-4
.temp 125
.model z40 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 vbm=-40
.model z305 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 vbm=-30.5
.model z10 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 vbm=-10
.model zp2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 vbm=2
.model p3z40 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0.3 vbm=-40
.model m01z40 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.01 vbm=-40
.model m01z10 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.01 vbm=-10
.model m05z5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.05 vbm=-5
.model m05z8 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.05 vbm=-8
.model m05z10 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.05 vbm=-10
.model m05z40 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.05 vbm=-40
.model m1z2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.1 vbm=-2
.model m1z5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.1 vbm=-5
.model m1z10 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.1 vbm=-10
.model lv nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 lvbm=-37
.model wv nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 wvbm=-74
.model pv nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 pvbm=-370
.model sc40 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=2.2 eta0=0 dvt2=0 keta=0 k2=0 vbm=-40
.model sc3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=2.2 eta0=0 dvt2=0 keta=0 k2=0
.model pz40 pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=0 vbm=-40
.model pm1z5 pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.1 vbm=-5
.model pm05z8 pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 k1=0.275 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 k2=-0.05 vbm=-8
m1 d g 0 b31 z40 w=10u l=1u
m2 d g 0 b60 z40 w=10u l=1u
m3 d g 0 b200 z40 w=10u l=1u
m4 d g 0 b2 z40 w=10u l=1u
m5 d g 0 b31 z305 w=10u l=1u
m6 d g 0 b60 z305 w=10u l=1u
m7 d g 0 b200 z10 w=10u l=1u
m8 d g 0 b60 zp2 w=10u l=1u
m9 d g 0 b31 p3z40 w=10u l=1u
m10 d g 0 b60 p3z40 w=10u l=1u
m11 d g 0 b31 m01z40 w=10u l=1u
m12 d g 0 b60 m01z40 w=10u l=1u
m13 d g 0 b200 m01z10 w=10u l=1u
m14 d g 0 b14 m05z5 w=10u l=1u
m15 d g 0 b7 m05z8 w=10u l=1u
m16 d g 0 b9 m05z8 w=10u l=1u
m17 d g 0 b11 m05z10 w=10u l=1u
m18 d g 0 b60 m05z40 w=10u l=1u
m19 d g 0 b5 m05z40 w=10u l=1u
m20 d g 0 b3_1 m1z2 w=10u l=1u
m21 d g 0 b4 m1z5 w=10u l=1u
m22 d g 0 b6 m1z5 w=10u l=1u
m23 d g 0 b14 m1z10 w=10u l=1u
m24 d g 0 b31 lv w=10u l=1u
m25 d g 0 b60 lv w=10u l=1u
m26 d g 0 b31 lv w=10u l=2u
m27 d g 0 b60 wv w=2u l=1u
m28 d g 0 b60 pv w=10u l=1u
m29 d g 0 b31 sc40 w=1u l=0.15u
m30 d g 0 b60 sc40 w=1u l=0.15u
m31 d g 0 b60 sc3 w=1u l=0.15u
m32 dp gp 0 bp31 pz40 w=10u l=1u
m33 dp gp 0 bp60 pz40 w=10u l=1u
m34 dp gp 0 bp6 pm1z5 w=10u l=1u
m35 dp gp 0 bp9 pm05z8 w=10u l=1u
vd d 0 1.5
vg g 0 2.5
vdp dp 0 -1.5
vgp gp 0 -2.5
vb200 b200 0 -200
vb60 b60 0 -60
vb31 b31 0 -31
vb14 b14 0 -14
vb11 b11 0 -11
vb9 b9 0 -9
vb7 b7 0 -7
vb6 b6 0 -6
vb5 b5 0 -5
vb4 b4 0 -4
vb3_1 b3_1 0 -3.1
vb2 b2 0 -2
vbp60 bp60 0 60
vbp31 bp31 0 31
vbp9 bp9 0 9
vbp6 bp6 0 6
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs]
