* BSIM4 substrate-resistance network (8.3.2, `rbodymod = 1`) under a substrate current that lifts the intrinsic body by volts: impact
* ionisation (6.1.1) with `alpha0 = 4e-5` and `beta0 = 37` on a card with a strong body effect and a body-dependent series resistance, at 125 C.
* The substrate current rises as the body rises from a reverse bias, while the threshold falls and the device conducts more, and falls again
* once the body is forward of about half a volt, where the drain bias left over shrinks: so the residual of the body equation, the bias less
* the drop the current leaves, has a stationary point between the unloaded bias and its root, and a Newton step from the unloaded bias
* runs into it (`docs/bsim4.md`). The core brackets the root first, from the drop the unloaded current would give, doubling until the
* residual changes sign, and closes on it by regula falsi. The oracle solves the network at every instance here.
* m1 is the control without the network at the bias of m2. m2 and m3 lift a body 10 V reverse by several volts. m4 to m7 are at the lower gate
* bias of 5 V, where the current lifts the body to forward of the source whatever the applied body bias. m8 to m10 stay on the side of the
* stationary point: at 5 V of reverse body bias, at zero body bias and at a drain bias of 10 V. m11 and m12 mirror m2 and m5 on a p-channel
* card. m13 has four fingers and `m = 3`, m14 the wider network of 100 ohm resistances, m15 the fixed external contacts of `rdsmod = 1` in
* series with the network, m16 the diffusion resistance with `rsh = 10` and two squares, m17 a 4.6 card, and m18 and m19 reverse operation
* at -20 V, on the 5 V and the 10 V gate bias. `Vth`, `Vgsteff`, `Vdsat`, `Vdseff`, `isub`, the current and the three conductances are held.

.model bare nmos level=54 version=4.5 vth0=0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 
.model peak nmos level=54 version=4.5 vth0=0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 gbmin=1e-12
.model wide nmos level=54 version=4.5 vth0=0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 rbodymod=1 rbpb=100 rbps=100 rbpd=100 rbsb=100 rbdb=100 gbmin=1e-12
.model ext nmos level=54 version=4.5 vth0=0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 rdsmod=1 rsw=100 rdw=100 rswmin=0 rdwmin=0 prwb=0 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 gbmin=1e-12
.model dif nmos level=54 version=4.5 vth0=0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 rsh=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 gbmin=1e-12
.model v46 nmos level=54 version=4.6 vth0=0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 gbmin=1e-12
.model ppeak pmos level=54 version=4.5 vth0=-0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 gbmin=1e-12
.model pbare pmos level=54 version=4.5 vth0=-0.8 rdsw=5000 toxe=1e-8 toxm=1e-8 toxp=1e-8 u0=0.07 k1=1.0 k2=-0.05 k3=0 k3b=0.4 lpe0=0 lpeb=-2e-7 eta0=0.04 etab=0 dvt0=0 dvt0w=0 dvt1=0.5 dvt2=-0.2 dsub=0.4 ua=-1e-10 ub=4e-18 uc=7e-11 ud=0 up=0 a0=0.97 ags=0.6 b0=0 b1=0 keta=0.08 prwg=0 prwb=0.6 rdswmin=0 wr=1 a1=0.4 a2=0.55 vsat=1e5 alpha0=4e-5 beta0=37 pclm=0.2 pdiblc1=0.2 pdiblc2=0.0002 pdiblcb=-0.27 drout=0.36 pvag=2 pscbe1=4e9 pscbe2=1.7e-6 delta=0.15 nfactor=0.28 voff=-0.2 cit=-0.001 nsub=6e16 ndep=1.7e17 nsd=1e20 xj=1.5e-7 tnom=30 rsh=0 
.temp 125
m1 d1 g1 0 b1 bare w=30u l=1.5u
vd1 d1 0 20
vg1 g1 0 10
vb1 b1 0 -10
m2 d2 g2 0 b2 peak w=30u l=1.5u
vd2 d2 0 20
vg2 g2 0 10
vb2 b2 0 -10
m3 d3 g3 0 b3 peak w=30u l=1.5u
vd3 d3 0 20
vg3 g3 0 15
vb3 b3 0 -10
m4 d4 g4 0 b4 peak w=30u l=1.5u
vd4 d4 0 20
vg4 g4 0 5
vb4 b4 0 0
m5 d5 g5 0 b5 peak w=30u l=1.5u
vd5 d5 0 20
vg5 g5 0 5
vb5 b5 0 -2
m6 d6 g6 0 b6 peak w=30u l=1.5u
vd6 d6 0 20
vg6 g6 0 5
vb6 b6 0 -5
m7 d7 g7 0 b7 peak w=30u l=1.5u
vd7 d7 0 18
vg7 g7 0 5
vb7 b7 0 -2
m8 d8 g8 0 b8 peak w=30u l=1.5u
vd8 d8 0 20
vg8 g8 0 10
vb8 b8 0 -5
m9 d9 g9 0 b9 peak w=30u l=1.5u
vd9 d9 0 20
vg9 g9 0 10
vb9 b9 0 0
m10 d10 g10 0 b10 peak w=30u l=1.5u
vd10 d10 0 10
vg10 g10 0 10
vb10 b10 0 0
m11 0 g11 d11 b11 ppeak w=30u l=1.5u
vd11 d11 0 -20
vg11 g11 0 -10
vb11 b11 0 10
m12 0 g12 d12 b12 ppeak w=30u l=1.5u
vd12 d12 0 -20
vg12 g12 0 -5
vb12 b12 0 2
m13 d13 g13 0 b13 peak w=30u l=1.5u nf=4 m=3
vd13 d13 0 20
vg13 g13 0 5
vb13 b13 0 -2
m14 d14 g14 0 b14 wide w=30u l=1.5u
vd14 d14 0 20
vg14 g14 0 10
vb14 b14 0 -5
m15 d15 g15 0 b15 ext w=30u l=1.5u
vd15 d15 0 20
vg15 g15 0 5
vb15 b15 0 -2
m16 d16 g16 0 b16 dif w=30u l=1.5u nrd=2 nrs=2
vd16 d16 0 20
vg16 g16 0 10
vb16 b16 0 -10
m17 d17 g17 0 b17 v46 w=30u l=1.5u
vd17 d17 0 20
vg17 g17 0 10
vb17 b17 0 -10
m18 0 g18 d18 0 peak w=30u l=1.5u
vd18 d18 0 -20
vg18 g18 0 5
m19 0 g19 d19 0 peak w=30u l=1.5u
vd19 d19 0 -20
vg19 g19 0 10
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[isub] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[isub] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[isub] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[isub] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[isub] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[isub] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[isub] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[isub] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[isub] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[isub] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[isub] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[isub] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[isub] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[isub] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[isub] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[isub] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[isub] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[isub] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[isub] @m19[id] @m19[gm] @m19[gds] @m19[gmbs]
* reltol: 2e-4
* Tighten convergence, as the external-resistance decks do.
.options reltol=1e-8
.op
.end
