* Junction capacitance at the voltages rsh and the substrate network leave the junctions, 125 C.
* version = 4.5.
* reltol: 2e-4
* observe: @m1[capbs] @m1[capbd] @m2[capbs] @m2[capbd] @m3[capbs] @m3[capbd] @m4[capbs] @m4[capbd] @m5[capbs] @m5[capbd] @m6[capbs] @m6[capbd] @m7[capbs] @m7[capbd] @m8[capbs] @m8[capbd]
.model r nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 rsh=100 jss=5e-2 jsd=5e-2
.model n1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 rbodymod=1 jss=5e-2 jsd=5e-2
.model n2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 cjs=1e-3 mjs=0.4 pbs=0.9 cjsws=2e-10 mjsws=0.2 pbsws=0.8 cjswgs=3e-10 mjswgs=0.25 pbswgs=0.7 cjd=2e-3 mjd=0.3 pbd=0.75 cjswd=4e-10 mjswd=0.35 pbswd=0.85 cjswgd=1e-10 mjswgd=0.45 pbswgd=0.95 rbodymod=2 jss=5e-2 jsd=5e-2
.temp 125
m1 d1 g1 0 b1 r w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=2 nrd=3
vd1 d1 0 1
vg1 g1 0 0
vb1 b1 0 -1
m2 d2 g2 0 b2 r w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=2 nrd=3
vd2 d2 0 0.1
vg2 g2 0 0
vb2 b2 0 0.75
m3 d3 g3 0 b3 r w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=2 nrd=3
vd3 d3 0 -0.2
vg3 g3 0 0
vb3 b3 0 0.7
m4 d4 g4 0 b4 r w=10u l=1u ad=20p as=30p pd=40u ps=50u nrs=2 nrd=3
vd4 d4 0 1
vg4 g4 0 0
vb4 b4 0 0
m5 d5 g5 0 b5 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd5 d5 0 1
vg5 g5 0 0
vb5 b5 0 -1
m6 d6 g6 0 b6 n1 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd6 d6 0 0.1
vg6 g6 0 0
vb6 b6 0 0.75
m7 d7 g7 0 b7 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd7 d7 0 1
vg7 g7 0 0
vb7 b7 0 -1
m8 d8 g8 0 b8 n2 w=10u l=1u ad=20p as=30p pd=40u ps=50u
vd8 d8 0 0.1
vg8 g8 0 0
vb8 b8 0 0.75
.op
