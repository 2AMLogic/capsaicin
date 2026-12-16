* BSIM4.5.0 drain current on accepted synthetic cards (review of #177): impact-ionisation activation, bulk-charge,
* mobility and series-resistance limits, width at bias, card units, diffusion-width defaults and output conductance.
* Synthetic cards, each one change to the `base` card of current_terms.sp; the card is accepted by ngspice's parameter check as written.
.model ctl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model ia0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-7
.model ia1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-7 beta0=10
.model ia2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-7 beta0=-10
.model keta nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 keta=0.8
.model ua nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ua=-3e-9
.model dwg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dwg=6e-8
.model u0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 u0=400
.model dwc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 dwc=7e-8
.model dwcj nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 dwc=7e-8 dwj=7e-8
.model wint nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 wint=7e-8
.model prwg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=1
.model prwgn nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=-1
.model clm nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pclm=0.5
.model rdsc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200
.model clm4 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200
.model pvag nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pclm=0.5 vsat=8e4 pvag=3
.model pvag5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pclm=0.5 vsat=8e4 pvag=3
.model pvag0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pclm=0.5 vsat=8e4 pvag=0
.model ndep nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ndep=1.7e23
.model nsd1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt0=2.2 nsd=1e20
.model nsd2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt0=2.2 nsd=1e26
m1 d1 g1 0 b1 ctl w=1e-05 l=1e-06
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 ia0 w=1e-05 l=1e-06
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 ia1 w=1e-05 l=1e-06
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 ia2 w=1e-05 l=1e-06
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 keta w=1e-05 l=1e-06
vd5 d5 0 0.5
vg5 g5 0 1.5
vb5 b5 0 -1.5
m6 d6 g6 0 b6 ua w=1e-05 l=1e-06
vd6 d6 0 0.5
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 dwg w=1e-07 l=1e-06
vd7 d7 0 0.5
vg7 g7 0 1.5
vb7 b7 0 0
m8 d8 g8 0 b8 u0 w=1e-05 l=1e-06
vd8 d8 0 0.5
vg8 g8 0 1.5
vb8 b8 0 0
m9 d9 g9 0 b9 dwc w=5e-07 l=1e-06
vd9 d9 0 0.5
vg9 g9 0 1.5
vb9 b9 0 0
m10 d10 g10 0 b10 dwcj w=5e-07 l=1e-06
vd10 d10 0 0.5
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 wint w=5e-07 l=1e-06
vd11 d11 0 0.5
vg11 g11 0 1.5
vb11 b11 0 0
m12 d12 g12 0 b12 prwg w=1e-05 l=1e-06
vd12 d12 0 0.5
vg12 g12 0 1.5
vb12 b12 0 0
m13 d13 g13 0 b13 prwgn w=1e-05 l=1e-06
vd13 d13 0 0.5
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 clm w=1e-05 l=1e-06
vd14 d14 0 1.2
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 rdsc w=1e-05 l=1e-06
vd15 d15 0 1.2
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 clm4 w=4e-05 l=1e-06 nf=4
vd16 d16 0 1.2
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 pvag w=1e-05 l=1e-06
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 pvag5 w=1e-05 l=1e-06
vd18 d18 0 0.5
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 pvag0 w=1e-05 l=1e-06
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 0
m20 d20 g20 0 b20 ndep w=1e-05 l=1e-06
vd20 d20 0 0.5
vg20 g20 0 1.5
vb20 b20 0 0
m21 d21 g21 0 b21 nsd1 w=1e-05 l=1.5e-07
vd21 d21 0 0.5
vg21 g21 0 1.5
vb21 b21 0 0
m22 d22 g22 0 b22 nsd2 w=1e-05 l=1.5e-07
vd22 d22 0 0.5
vg22 g22 0 1.5
vb22 b22 0 0
mthin d1 g1 0 0 ctl w=0.5n l=1u
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m2[id] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[isub] @m2[gds] @m3[id] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[isub] @m3[gds] @m4[id] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[isub] @m4[gds] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @mthin[id] @mthin[gds]
