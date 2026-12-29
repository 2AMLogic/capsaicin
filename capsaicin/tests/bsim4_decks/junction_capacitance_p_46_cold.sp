* Junction capacitance (10.2, 12.6) at -40 C on pmos cards: each component, omissions, clamps, permod and layout.
* version = 4.6.
* reltol: 2e-4
* observe: @m1[capbs] @m1[capbd] @m2[capbs] @m2[capbd] @m3[capbs] @m3[capbd] @m4[capbs] @m4[capbd] @m5[capbs] @m5[capbd] @m6[capbs] @m6[capbd] @m7[capbs] @m7[capbd] @m8[capbs] @m8[capbd] @m9[capbs] @m9[capbd] @m10[capbs] @m10[capbd] @m11[capbs] @m11[capbd] @m12[capbs] @m12[capbd] @m13[capbs] @m13[capbd] @m14[capbs] @m14[capbd] @m15[capbs] @m15[capbd] @m16[capbs] @m16[capbd] @m17[capbs] @m17[capbd] @m18[capbs] @m18[capbd] @m19[capbs] @m19[capbd] @m20[capbs] @m20[capbd] @m21[capbs] @m21[capbd] @m22[capbs] @m22[capbd] @m23[capbs] @m23[capbd] @m24[capbs] @m24[capbd] @m25[capbs] @m25[capbd] @m26[capbs] @m26[capbd] @m27[capbs] @m27[capbd] @m28[capbs] @m28[capbd] @m29[capbs] @m29[capbd] @m30[capbs] @m30[capbd] @m31[capbs] @m31[capbd] @m32[capbs] @m32[capbd] @m33[capbs] @m33[capbd] @m34[capbs] @m34[capbd] @m35[capbs] @m35[capbd] @m36[capbs] @m36[capbd] @m37[capbs] @m37[capbd] @m38[capbs] @m38[capbd] @m39[capbs] @m39[capbd] @m40[capbs] @m40[capbd] @m41[capbs] @m41[capbd] @m42[capbs] @m42[capbd] @m43[capbs] @m43[capbd] @m44[capbs] @m44[capbd] @m45[capbs] @m45[capbd] @m46[capbs] @m46[capbd] @m47[capbs] @m47[capbd] @m48[capbs] @m48[capbd] @m49[capbs] @m49[capbd] @m50[capbs] @m50[capbd] @m51[capbs] @m51[capbd] @m52[capbs] @m52[capbd] @m53[capbs] @m53[capbd] @m54[capbs] @m54[capbd] @m55[capbs] @m55[capbd] @m56[capbs] @m56[capbd] @m57[capbs] @m57[capbd] @m58[capbs] @m58[capbd] @m59[capbs] @m59[capbd] @m60[capbs] @m60[capbd] @m61[capbs] @m61[capbd] @m62[capbs] @m62[capbd] @m63[capbs] @m63[capbd] @m64[capbs] @m64[capbd] @m65[capbs] @m65[capbd] @m66[capbs] @m66[capbd] @m67[capbs] @m67[capbd] @m68[capbs] @m68[capbd] @m69[capbs] @m69[capbd] @m70[capbs] @m70[capbd]
.model def pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6
.model all pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95
.model temp pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 tcj=1e-3 tcjsw=7e-4 tcjswg=2e-3 tpb=2e-3 tpbsw=1e-3 tpbswg=3e-3
.model bot pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 cjsws=0 cjswgs=0 mjs=0.6
.model sw pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=0 cjsws=2e-10 cjswgs=0
.model gate pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=0 cjsws=0 cjswgs=3e-10
.model inh pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjsws=2e-10 mjsws=0.2 pbsws=0.7 tcjsw=1e-3 tpbsw=1e-3
.model drinh pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 mjs=0.4 pbs=0.9 cjswd=5e-10 mjswd=0.6 pbswd=0.5
.model mjlim pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 mjs=0.995 mjsws=2 mjswgs=1
.model mjneg pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 mjs=-0.5 mjsws=0 mjswgs=0
.model pblo pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 pbs=0.05 pbsws=0.099 pbswgs=-1 tpb=-1e-3 tpbsw=5e-4
.model pbhot pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 pbs=1 pbsws=1 pbswgs=1 tpb=0.02 tpbsw=0.00995 tpbswg=0.0095
.model cneg pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=-1e-3 cjsws=2e-10 cjswgs=-3e-10 cjd=1e-3 cjswd=-2e-10 cjswgd=3e-10
.model tcneg pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 tcj=-0.02 tcjsw=-0.005
.model pm0 pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 permod=0
.model lay pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 dmcg=2e-7 dmcgt=1e-8 dmci=1.5e-7
.model dio pmos level=54 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 diomod=2
.temp -40
m1 d1 g1 0 b1 def w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd1 d1 0 -1
vg1 g1 0 0
vb1 b1 0 1
m2 d2 g2 0 b2 def w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd2 d2 0 -0.2
vg2 g2 0 0
vb2 b2 0 -0
m3 d3 g3 0 b3 def w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd3 d3 0 -0.2
vg3 g3 0 0
vb3 b3 0 -0.4
m4 d4 g4 0 b4 def w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd4 d4 0 -1.5
vg4 g4 0 0
vb4 b4 0 -0.9
m5 d5 g5 0 b5 all w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd5 d5 0 -1
vg5 g5 0 0
vb5 b5 0 1
m6 d6 g6 0 b6 all w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd6 d6 0 -0.2
vg6 g6 0 0
vb6 b6 0 -0
m7 d7 g7 0 b7 all w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd7 d7 0 -0.2
vg7 g7 0 0
vb7 b7 0 -0.4
m8 d8 g8 0 b8 all w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd8 d8 0 -1.5
vg8 g8 0 0
vb8 b8 0 -0.9
m9 d9 g9 0 b9 temp w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd9 d9 0 -1
vg9 g9 0 0
vb9 b9 0 1
m10 d10 g10 0 b10 temp w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd10 d10 0 -0.2
vg10 g10 0 0
vb10 b10 0 -0
m11 d11 g11 0 b11 temp w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd11 d11 0 -0.2
vg11 g11 0 0
vb11 b11 0 -0.4
m12 d12 g12 0 b12 temp w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd12 d12 0 -1.5
vg12 g12 0 0
vb12 b12 0 -0.9
m13 d13 g13 0 b13 bot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd13 d13 0 -1
vg13 g13 0 0
vb13 b13 0 1
m14 d14 g14 0 b14 bot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd14 d14 0 -0.2
vg14 g14 0 0
vb14 b14 0 -0
m15 d15 g15 0 b15 bot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd15 d15 0 -0.2
vg15 g15 0 0
vb15 b15 0 -0.4
m16 d16 g16 0 b16 bot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd16 d16 0 -1.5
vg16 g16 0 0
vb16 b16 0 -0.9
m17 d17 g17 0 b17 sw w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd17 d17 0 -1
vg17 g17 0 0
vb17 b17 0 1
m18 d18 g18 0 b18 sw w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd18 d18 0 -0.2
vg18 g18 0 0
vb18 b18 0 -0
m19 d19 g19 0 b19 sw w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd19 d19 0 -0.2
vg19 g19 0 0
vb19 b19 0 -0.4
m20 d20 g20 0 b20 sw w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd20 d20 0 -1.5
vg20 g20 0 0
vb20 b20 0 -0.9
m21 d21 g21 0 b21 gate w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd21 d21 0 -1
vg21 g21 0 0
vb21 b21 0 1
m22 d22 g22 0 b22 gate w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd22 d22 0 -0.2
vg22 g22 0 0
vb22 b22 0 -0
m23 d23 g23 0 b23 gate w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd23 d23 0 -0.2
vg23 g23 0 0
vb23 b23 0 -0.4
m24 d24 g24 0 b24 gate w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd24 d24 0 -1.5
vg24 g24 0 0
vb24 b24 0 -0.9
m25 d25 g25 0 b25 inh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd25 d25 0 -1
vg25 g25 0 0
vb25 b25 0 1
m26 d26 g26 0 b26 inh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd26 d26 0 -0.2
vg26 g26 0 0
vb26 b26 0 -0
m27 d27 g27 0 b27 inh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd27 d27 0 -0.2
vg27 g27 0 0
vb27 b27 0 -0.4
m28 d28 g28 0 b28 inh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd28 d28 0 -1.5
vg28 g28 0 0
vb28 b28 0 -0.9
m29 d29 g29 0 b29 drinh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd29 d29 0 -1
vg29 g29 0 0
vb29 b29 0 1
m30 d30 g30 0 b30 drinh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd30 d30 0 -0.2
vg30 g30 0 0
vb30 b30 0 -0
m31 d31 g31 0 b31 drinh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd31 d31 0 -0.2
vg31 g31 0 0
vb31 b31 0 -0.4
m32 d32 g32 0 b32 drinh w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd32 d32 0 -1.5
vg32 g32 0 0
vb32 b32 0 -0.9
m33 d33 g33 0 b33 mjlim w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd33 d33 0 -1
vg33 g33 0 0
vb33 b33 0 1
m34 d34 g34 0 b34 mjlim w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd34 d34 0 -0.2
vg34 g34 0 0
vb34 b34 0 -0
m35 d35 g35 0 b35 mjlim w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd35 d35 0 -0.2
vg35 g35 0 0
vb35 b35 0 -0.4
m36 d36 g36 0 b36 mjlim w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd36 d36 0 -1.5
vg36 g36 0 0
vb36 b36 0 -0.9
m37 d37 g37 0 b37 mjneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd37 d37 0 -1
vg37 g37 0 0
vb37 b37 0 1
m38 d38 g38 0 b38 mjneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd38 d38 0 -0.2
vg38 g38 0 0
vb38 b38 0 -0
m39 d39 g39 0 b39 mjneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd39 d39 0 -0.2
vg39 g39 0 0
vb39 b39 0 -0.4
m40 d40 g40 0 b40 mjneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd40 d40 0 -1.5
vg40 g40 0 0
vb40 b40 0 -0.9
m41 d41 g41 0 b41 pblo w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd41 d41 0 -1
vg41 g41 0 0
vb41 b41 0 1
m42 d42 g42 0 b42 pblo w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd42 d42 0 -0.2
vg42 g42 0 0
vb42 b42 0 -0
m43 d43 g43 0 b43 pblo w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd43 d43 0 -0.2
vg43 g43 0 0
vb43 b43 0 -0.4
m44 d44 g44 0 b44 pblo w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd44 d44 0 -1.5
vg44 g44 0 0
vb44 b44 0 -0.9
m45 d45 g45 0 b45 pbhot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd45 d45 0 -1
vg45 g45 0 0
vb45 b45 0 1
m46 d46 g46 0 b46 pbhot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd46 d46 0 -0.2
vg46 g46 0 0
vb46 b46 0 -0
m47 d47 g47 0 b47 pbhot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd47 d47 0 -0.2
vg47 g47 0 0
vb47 b47 0 -0.4
m48 d48 g48 0 b48 pbhot w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd48 d48 0 -1.5
vg48 g48 0 0
vb48 b48 0 -0.9
m49 d49 g49 0 b49 cneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd49 d49 0 -1
vg49 g49 0 0
vb49 b49 0 1
m50 d50 g50 0 b50 cneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd50 d50 0 -0.2
vg50 g50 0 0
vb50 b50 0 -0
m51 d51 g51 0 b51 cneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd51 d51 0 -0.2
vg51 g51 0 0
vb51 b51 0 -0.4
m52 d52 g52 0 b52 cneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd52 d52 0 -1.5
vg52 g52 0 0
vb52 b52 0 -0.9
m53 d53 g53 0 b53 tcneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd53 d53 0 -1
vg53 g53 0 0
vb53 b53 0 1
m54 d54 g54 0 b54 tcneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd54 d54 0 -0.2
vg54 g54 0 0
vb54 b54 0 -0
m55 d55 g55 0 b55 tcneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd55 d55 0 -0.2
vg55 g55 0 0
vb55 b55 0 -0.4
m56 d56 g56 0 b56 tcneg w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd56 d56 0 -1.5
vg56 g56 0 0
vb56 b56 0 -0.9
m57 d57 g57 0 b57 pm0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd57 d57 0 -1
vg57 g57 0 0
vb57 b57 0 1
m58 d58 g58 0 b58 pm0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd58 d58 0 -0.2
vg58 g58 0 0
vb58 b58 0 -0
m59 d59 g59 0 b59 pm0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd59 d59 0 -0.2
vg59 g59 0 0
vb59 b59 0 -0.4
m60 d60 g60 0 b60 pm0 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd60 d60 0 -1.5
vg60 g60 0 0
vb60 b60 0 -0.9
m61 d61 g61 0 b61 lay w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd61 d61 0 -1
vg61 g61 0 0
vb61 b61 0 1
m62 d62 g62 0 b62 lay w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd62 d62 0 -0.2
vg62 g62 0 0
vb62 b62 0 -0
m63 d63 g63 0 b63 lay w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd63 d63 0 -0.2
vg63 g63 0 0
vb63 b63 0 -0.4
m64 d64 g64 0 b64 lay w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd64 d64 0 -1.5
vg64 g64 0 0
vb64 b64 0 -0.9
m65 d65 g65 0 b65 dio w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd65 d65 0 -1
vg65 g65 0 0
vb65 b65 0 1
m66 d66 g66 0 b66 dio w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd66 d66 0 -0.2
vg66 g66 0 0
vb66 b66 0 -0
m67 d67 g67 0 b67 dio w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd67 d67 0 -0.2
vg67 g67 0 0
vb67 b67 0 -0.4
m68 d68 g68 0 b68 dio w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd68 d68 0 -1.5
vg68 g68 0 0
vb68 b68 0 -0.9
m69 d69 g69 0 b69 all w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd69 d69 0 0.3
vg69 g69 0 0
vb69 b69 0 2
m70 d70 g70 0 b70 all w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd70 d70 0 -5
vg70 g70 0 0
vb70 b70 0 5
.op
