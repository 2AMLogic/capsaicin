* Review probes of the junction-current guard at 27 C, all with 10 ohm
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* on each terminal. The oracle's currents move an intrinsic terminal enough
* to change an operating-point observable beyond 1e-3 relative tolerance.
* m1/m2 have an omitted source/drain perimeter and positive sidewall density.
* m3/m4 reverse bias a junction into breakdown (diomod=2/0).
* m5 has trap-assisted tunnelling. m6 has a near-zero threshold.
* m7/m8/m9/m10/m11 vary the drain, isolation-sidewall and gate-edge
* tunnelling densities independently on the two release lines.
* m12: 4.5 permod=1 with written zero perimeters and sidewall tunnelling.
* ngspice-47: m1 and m2 id = 1.490758434862720e-3 A, junction current
* = 9.630439234976048e-4 A. Omitting it gives id = 1.528186068160157e-3 A.
* m3 and m4 gds = 7.159606243023566e-10 S, ibd = -1.88355476716874e-2 A.
* Omitting breakdown gives gds = 6.80597e-10 S.
* m5 gds = 5.092957707401262e-4 S, ibs = -5.40474216017453e-5 A,
* ibd = -7.17352944362749e-5 A. Omitting tunnelling gives gds = 5.07105e-4 S.
* m6 vth = 2.387522187112085e-5 V, ibs = 3.836736618192437e-8 A,
* giving a 0.384 uV source drop. Omitting it gives vth = 2.3793067e-5 V.
* m7/m8/m9/m10/m11 carry respectively -71.7357467 uA (ibd),
* -1074.524343 uA (ibs), -1423.837876 uA (ibd), -538.946436 uA (ibs),
* and -714.766546 uA (ibd). Each drop exceeds 1e-4 V.
* m12 ibs = 5.423721740536393e-4 A, ibd = 7.206062827321612e-4 A:
* the written zeros still permit sidewall tunnelling on the 4.5 path.
.model side nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jsws=1e-6 jswd=0
.model side_d nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jsws=0 jswd=1e-6
.model breakdown nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 diomod=2
.model breakdown0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 diomod=0
.model tunnel nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtss=1e3
.model small nmos level=54 version=4.5 vth0=0.08176 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
m1 d1 g1 0 b1 side w=10u l=1u nrs=1 nrd=1 as=0 ad=10p pd=0
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0.5
m2 d2 g2 0 b2 side_d w=10u l=1u nrs=1 nrd=1 ad=0 as=10p ps=0
vd2 d2 0 -0.5
vg2 g2 0 1.0
vb2 b2 0 0
m3 d3 g3 0 b3 breakdown w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd3 d3 0 11
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 breakdown0 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd4 d4 0 11
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 tunnel w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd5 d5 0 0.5
vg5 g5 0 1.5
vb5 b5 0 -8
m6 d6 g6 0 b6 small w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd6 d6 0 0.5
vg6 g6 0 1.5
vb6 b6 0 0.47
.model tunnel7 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtsd=1e3
m7 d7 g7 0 b7 tunnel7 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=30u pd=30u
vd7 d7 0 0.5
vg7 g7 0 1.5
vb7 b7 0 -8
.model tunnel8 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtssws=1e-2 jtsswd=0
m8 d8 g8 0 b8 tunnel8 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=30u pd=30u
vd8 d8 0 0.5
vg8 g8 0 1.5
vb8 b8 0 -8
.model tunnel9 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtsswd=1e-2
m9 d9 g9 0 b9 tunnel9 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=30u pd=30u
vd9 d9 0 0.5
vg9 g9 0 1.5
vb9 b9 0 -8
.model tunnel10 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtsswgs=1e-2 jtsswgd=0
m10 d10 g10 0 b10 tunnel10 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=30u pd=30u
vd10 d10 0 0.5
vg10 g10 0 1.5
vb10 b10 0 -8
.model tunnel11 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtsswgd=1e-2
m11 d11 g11 0 b11 tunnel11 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=30u pd=30u
vd11 d11 0 0.5
vg11 g11 0 1.5
vb11 b11 0 -8
.model tunnel12 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtssws=1e-2
m12 d12 g12 0 b12 tunnel12 w=10u l=1u nrs=1 nrd=1 as=0 ad=0 ps=0 pd=0
vd12 d12 0 0.5
vg12 g12 0 1.5
vb12 b12 0 -8
.temp 27
* reltol: 2e-4
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[ibs] @m4[ibd] @m4[gbs] @m4[gbd] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[ibs] @m5[ibd] @m5[gbs] @m5[gbd] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[ibs] @m7[ibd] @m7[gbs] @m7[gbd] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[ibs] @m8[ibd] @m8[gbs] @m8[gbd] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[ibs] @m9[ibd] @m9[gbs] @m9[gbd] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[ibs] @m10[ibd] @m10[gbs] @m10[gbd] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m11[ibs] @m11[ibd] @m11[gbs] @m11[gbd] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m12[ibs] @m12[ibd] @m12[gbs] @m12[gbd]
.op
.end
