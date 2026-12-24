* BSIM4 internal source/drain resistance that the temperature coefficient `prt` turns negative (12.4.1, 12.4.2, tempmod 0) on a checked card whose model the
* deck sets up at one geometry: at 125 C, 65 C below the `tnom` of 190 C the cards write, the shift is -63.72 ohm um on every card with `prt = 454` (every card takes the default `wr` of 1),
* so a minimum of 50 ohm um turns negative and, on `ckboth`, the 50 ohm um of `rdsw` itself. The oracle sets an internal resistance the shift makes negative to
* zero at the one geometry it sets the model up at, and prints the operating point of the control that writes the sum with the negative value at zero
* (`docs/bsim4.md`). Every model here is set up at one geometry alone, width, length and fingers, which is what the comparison needs to confirm the check; an
* unchecked card keeps the negative value and is refused, as is a model the deck sets up at more than one geometry (`docs/bsim4.md`).
* m1, m3, m5 and m7 are the clamped cards, at 10 um by 1 um: the minimum alone, the minimum and `rdsw` together, with a negative `prwg` that the check sets to
* zero too, and on a p-channel card. m2, m4, m6 and m8 are their controls. m9 to m12 repeat them at other biases: a reverse body bias, the linear region,
* saturation on the p-channel card and reverse operation. m13 and m14 are the minimum on a 1 um by 0.15 um device and its control, m15 and m16 the pair on
* four fingers with `m = 3`. `Vdsat`, `Vdseff`, the current and the three conductances are held.

.model ckmin nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=50 prt=454 tnom=190 paramchk=1
.model ctmin nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=136.2841412069524 prwg=0 rdswmin=0 prt=0 tnom=190 paramchk=1
.model ckboth nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=50 prwg=0 rdswmin=50 prt=454 tnom=190 paramchk=1
.model ctboth nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 prwg=0 rdswmin=0 prt=0 tnom=190 paramchk=1
.model ckgate nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=-0.5 rdswmin=50 prt=454 tnom=190 paramchk=1
.model ctgate nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=136.2841412069524 prwg=0 rdswmin=0 prt=0 tnom=190 paramchk=1
.model pkmin pmos vth0=-0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=50 prt=454 tnom=190 paramchk=1
.model ptmin pmos vth0=-0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=136.2841412069524 prwg=0 rdswmin=0 prt=0 tnom=190 paramchk=1
.model cknarrow nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=50 prt=454 tnom=190 paramchk=1
.model ctnarrow nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=136.2841412069524 prwg=0 rdswmin=0 prt=0 tnom=190 paramchk=1
.model ckfingers nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 prwg=0 rdswmin=50 prt=454 tnom=190 paramchk=1
.model ctfingers nmos vth0=0.3 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=136.2841412069524 prwg=0 rdswmin=0 prt=0 tnom=190 paramchk=1
.temp 125
m1 d1 g1 0 b1 ckmin w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 ctmin w=10u l=1u
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 ckboth w=10u l=1u
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 ctboth w=10u l=1u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 ckgate w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 0
m6 d6 g6 0 b6 ctgate w=10u l=1u
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 pkmin w=10u l=1u
vd7 d7 0 -3
vg7 g7 0 -1.5
vb7 b7 0 0
m8 d8 g8 0 b8 ptmin w=10u l=1u
vd8 d8 0 -3
vg8 g8 0 -1.5
vb8 b8 0 0
m9 d9 g9 0 b9 ckmin w=10u l=1u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 -1
m10 d10 g10 0 b10 ckboth w=10u l=1u
vd10 d10 0 0.5
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 pkmin w=10u l=1u
vd11 d11 0 -0.5
vg11 g11 0 -1.5
vb11 b11 0 0
m12 0 g12 d12 0 ckmin w=10u l=1u
vd12 d12 0 -0.5
vg12 g12 0 1.5
m13 d13 g13 0 b13 cknarrow w=1u l=0.15u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 ctnarrow w=1u l=0.15u
vd14 d14 0 3
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 ckfingers w=2u l=0.15u nf=4 m=3
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 ctfingers w=2u l=0.15u nf=4 m=3
vd16 d16 0 3
vg16 g16 0 1.5
vb16 b16 0 0
* observe: @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs]
* reltol: 2e-4
* Tighten convergence, as the external-resistance decks do.
.options reltol=1e-8
.op
.end
