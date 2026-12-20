* Clamped breakdown contribution at zero junction bias behind a terminal resistance.
* x1/x2: source junction active (jss=1 xjbvs=1e15 bvs=10), drain inactive, on 4.5 and 4.62.
* x3/x4: the drain mirror (jsd=1 xjbvd=1e15 bvd=10, jss=0).
* At (Vds,Vgs,Vbs) = (0,0.8,0) the oracle's id exceeds the 1 pA floor, so the core refuses.
* reltol: 1e-3
.model z1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15
m1 d1 g1 0 b1 z1 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd1 d1 0 0
vg1 g1 0 0.8
vb1 b1 0 0
.model z2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=1 jsd=0 bvs=10 xjbvs=1e15
m2 d2 g2 0 b2 z2 w=10u l=1u nrs=1 nrd=0 as=10p ad=10p
vd2 d2 0 0
vg2 g2 0 0.8
vb2 b2 0 0
.model z3 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15
m3 d3 g3 0 b3 z3 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd3 d3 0 0
vg3 g3 0 0.8
vb3 b3 0 0
.model z4 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 diomod=0 jss=0 jsd=1 bvd=10 xjbvd=1e15
m4 d4 g4 0 b4 z4 w=10u l=1u nrs=0 nrd=1 as=10p ad=10p
vd4 d4 0 0
vg4 g4 0 0.8
vb4 b4 0 0
* observe: @m1[id] @m1[ibs] @m2[id] @m2[ibs] @m3[id] @m3[ibd] @m4[id] @m4[ibd]
.temp 27
.op
