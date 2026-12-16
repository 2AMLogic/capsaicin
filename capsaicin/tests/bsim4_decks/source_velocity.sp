* BSIM4.5.0 source-end velocity limit (5.9.4 to 5.9.7) and small-signal mobility.
* Changing vtl leaves impact ionisation upstream of the channel current limit.
* The two-finger device exercises bias-dependent width and a separate physical oxide.
* The mob card isolates the UD small-signal threshold factor under body and drain bias.
.model near_limit nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 lvtl=-19999
.model negative_length nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 lvtl=-20001
.model negative_width nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 wvtl=-200010
.model negative_product nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 pvtl=-200010
.model negative_backscatter nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 xn=0.01
.model positive_product nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 lvtl=-20001 xn=0.01
.model threshold_ud nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 lud=1e15
.model threshold_ud1 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 lud1=1e15
.model threshold_prt nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 lprt=1
.model threshold_tvoff nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0 ltvoff=0.01
.model control nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 pscbe2=0
.model slow nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0
.model fast nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=4e4 pscbe2=0
.model wide nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 lc=4e-7 xn=4 dwg=8e-8 dwb=2e-8 toxp=7e-9 epsrox=2.5 pscbe2=0
.model impact nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 alpha0=0.00001 beta0=2 pscbe2=0
.model binned nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 lvtl=3e4 wxn=5 pscbe2=0
.model mob nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0.08 ud=3e15 rdsw=0 dsub=0.1 pscbe2=0
.model inactive nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=0 lvtl=2e4 pscbe2=0
.model omitted nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 lvtl=2e4 pscbe2=0
.model pslow pmos level=54 version=4.5 vth0=-0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 pscbe2=0
m1 d1 g1 0 b1 control w=10u l=1u
vd1 d1 0 2
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 slow w=10u l=1u
vd2 d2 0 2
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 fast w=10u l=1u
vd3 d3 0 2
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 binned w=10u l=1u
vd4 d4 0 2
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 wide w=10u l=0.5u nf=2 m=3
vd5 d5 0 2
vg5 g5 0 1.5
vb5 b5 0 -1
m6 d6 g6 0 b6 impact w=10u l=1u
vd6 d6 0 2
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 slow w=10u l=1u
vd7 d7 0 0.02
vg7 g7 0 0.18
vb7 b7 0 0
m8 d8 g8 0 b8 mob w=10u l=0.3u
vd8 d8 0 0.1
vg8 g8 0 1.5
vb8 b8 0 -1
m9 d9 g9 0 b9 mob w=10u l=1u
vd9 d9 0 2
vg9 g9 0 3.3
vb9 b9 0 0
m10 d10 g10 0 b10 inactive w=10u l=1u
vd10 d10 0 2
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 omitted w=10u l=1u
vd11 d11 0 2
vg11 g11 0 1.5
vb11 b11 0 0
m12 d12 g12 0 b12 pslow w=10u l=1u
vd12 d12 0 -2
vg12 g12 0 -1.5
vb12 b12 0 0
m13 d13 g13 0 b13 slow w=10u l=1u
vd13 d13 0 -2
vg13 g13 0 -0.5
vb13 b13 0 -2
m14 d2 g2 0 b2 near_limit w=10u l=1u
m15 d2 g2 0 b2 negative_length w=10u l=1u
m16 d2 g2 0 b2 negative_width w=10u l=1u
m17 d2 g2 0 b2 negative_product w=10u l=1u
m18 d2 g2 0 b2 negative_backscatter w=10u l=1u
m19 d2 g2 0 b2 positive_product w=10u l=1u
m20 d2 g2 0 b2 threshold_ud w=10u l=1u
m21 d2 g2 0 b2 threshold_ud1 w=10u l=1u
m22 d2 g2 0 b2 threshold_prt w=10u l=1u
m23 d2 g2 0 b2 threshold_tvoff w=10u l=1u
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[isub] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m21[vth] @m22[vth] @m23[vth]
.end
