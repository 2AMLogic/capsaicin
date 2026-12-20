* BSIM4 junction geometry behind a terminal resistance: the body-junction current crosses
* the diffusion resistance of its terminal, or the external resistance of an rdsmod = 1 card, and
* moves the intrinsic node by its drop. The DC core does not model the current; it estimates the move
* as the current of the oracle's diode at the solved nodes times the resistance, and refuses the card
* where the move exceeds 1e-4 V or changes an observable by more than half the tolerance
* (docs/bsim4.md, the diffusion resistance). Here the move is below both, and the core, which leaves
* the current out, is held to the oracle.
* m1 to m3 have 10 um² on each junction behind 10 ohm of diffusion resistance, at a forward
* body bias of 0.5 V and 0.3 V, and with the areas and perimeters written as zero, which select the
* oracle's 1e-14 A diode in its 4.5.0 path. m4 has the source area alone. m5 is reverse, with its
* drain junction forward biased by its drain against a body 0.2 V above the source. m6 and m7 put the same geometry behind the external resistances of
* an rdsmod = 1 card, and m8 behind the fixed contacts alone. m9 and m10 are the 4.6 card, where the
* written zeros leave no diode. m11 and m12 are a p-channel card. m13 has four fingers and m14 m = 3.
* m15 and m16 write source leakage coefficients that 4.5 ignores, forward and in reverse;
* m17 and m18 write the source and drain leakage coefficients of the 4.62 pinned pfet_20v0,
* whose leakage is within the guard at those biases. m19 has the perimeters written beside the areas, m20 a low drain bias, m21 a
* subthreshold gate, m22 impact ionisation at a reverse body bias, and m23 the substrate-resistance
* network in series with the diffusion resistance. The deck is held at 27 C, and its _temperature and
* _cold copies at 125 C and -40 C. At -40 C the forward body bias is 0.3 V too: the written zeros conduct more in the cold,
* where the thermal voltage is the smaller.
* Each device has eight observables at 2e-4 relative.

.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1 rsw=50 rdw=50
.model ext0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1
.model v46 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model pdif pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model impact nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model gisl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 agisl=1e-5 bgisl=1e8 cgisl=876 egisl=0.66527
.model g46 nmos level=54 version=4.62 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 agisl=1.3888e-8 bgisl=1.6145e9 cgisl=876 egisl=0.66527 agidl=1.3888e-8 bgidl=1.16e10 cgidl=876 egidl=0.66527
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10 rbodymod=1 rbpb=50 rbpd=50 rbps=50 rbdb=50 rbsb=50
m1 d1 g1 0 b1 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0.3
m2 d2 g2 0 b2 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0.3
m3 d3 g3 0 b3 dif w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd3 d3 0 0.5
vg3 g3 0 1.5
vb3 b3 0 0.3
m4 d4 g4 0 b4 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=0 pd=0
vd4 d4 0 0.5
vg4 g4 0 1.5
vb4 b4 0 0.3
m5 d5 g5 0 b5 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd5 d5 0 -0.3
vg5 g5 0 1.5
vb5 b5 0 0.2
m6 d6 g6 0 b6 ext w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd6 d6 0 0.5
vg6 g6 0 1.5
vb6 b6 0 0.3
m7 d7 g7 0 b7 ext w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd7 d7 0 0.5
vg7 g7 0 1.5
vb7 b7 0 0.3
m8 d8 g8 0 b8 ext0 w=10u l=1u as=10p ad=10p ps=0 pd=0
vd8 d8 0 0.5
vg8 g8 0 1.5
vb8 b8 0 0.3
m9 d9 g9 0 b9 v46 w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd9 d9 0 0.5
vg9 g9 0 1.5
vb9 b9 0 0.3
m10 d10 g10 0 b10 v46 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd10 d10 0 0.5
vg10 g10 0 1.5
vb10 b10 0 0.3
m11 d11 g11 0 b11 pdif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd11 d11 0 -0.5
vg11 g11 0 -1.5
vb11 b11 0 -0.3
m12 d12 g12 0 b12 pdif w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd12 d12 0 -0.5
vg12 g12 0 -1.5
vb12 b12 0 -0.3
m13 d13 g13 0 b13 dif w=10u l=1u w=10u nf=4 nrs=1 nrd=1 as=10p ad=10p
vd13 d13 0 0.5
vg13 g13 0 1.5
vb13 b13 0 0.3
m14 d14 g14 0 b14 dif w=10u l=1u m=3 nrs=1 nrd=1 as=10p ad=10p
vd14 d14 0 0.5
vg14 g14 0 1.5
vb14 b14 0 0.3
m15 d15 g15 0 b15 gisl w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd15 d15 0 2.5
vg15 g15 0 0.5
vb15 b15 0 -0.5
m16 d16 g16 0 b16 gisl w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd16 d16 0 -0.1
vg16 g16 0 -2.0
vb16 b16 0 -0.5
m17 d17 g17 0 b17 g46 w=10u l=1u nrs=2 nrd=2 as=0 ad=0 ps=0 pd=0
vd17 d17 0 0.25
vg17 g17 0 0.0
vb17 b17 0 0.0
m18 d18 g18 0 b18 g46 w=10u l=1u nrs=2 nrd=2 as=10p ad=10p
vd18 d18 0 0.5
vg18 g18 0 1.5
vb18 b18 0 0.0
m19 d19 g19 0 b19 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=30u pd=30u
vd19 d19 0 0.5
vg19 g19 0 1.5
vb19 b19 0 0.3
m20 d20 g20 0 b20 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd20 d20 0 0.01
vg20 g20 0 1.5
vb20 b20 0 0.3
m21 d21 g21 0 b21 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd21 d21 0 0.5
vg21 g21 0 0.2
vb21 b21 0 0.3
m22 d22 g22 0 b22 impact w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd22 d22 0 5.0
vg22 g22 0 1.5
vb22 b22 0 -1.0
m23 d23 g23 0 b23 net w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd23 d23 0 3.0
vg23 g23 0 1.5
vb23 b23 0 0.3
.temp -40
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs]
* reltol: 2e-4
