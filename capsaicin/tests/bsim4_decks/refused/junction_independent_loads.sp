* Independent junction loads and body-induced terminal shifts at 27 C.
* m1: unequal forward junction bounds can hide a change in intrinsic Vds.
* m2/m3: a fixed terminal junction moves the opposite terminal through the body network.
* m4: matched junctions at +100 uV drain bias and +0.51 V body bias.
* reltol: 1e-3
.model opposing nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10000 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=10 jsd=15 njs=1 njd=2
m1 d1 g1 0 b1 opposing w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd1 d1 0 0.0001
vg1 g1 0 0.15
vb1 b1 0 0.02
.model body_load nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.001 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rbodymod=1 jss=0.003 jsd=0
m2 d2 g2 0 b2 body_load w=10u l=1u nrs=0 nrd=500 as=10p ad=10p
vd2 d2 0 3.13
vg2 g2 0 0.8
vb2 b2 0 0.5
.model body_mirror nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.001 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rbodymod=1 jss=0 jsd=0.003
m3 d3 g3 0 b3 body_mirror w=10u l=1u nrs=500 nrd=0 as=10p ad=10p
vd3 d3 0 -3.13
vg3 g3 0 -2.33
vb3 b3 0 -2.63
.model matched nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=0 jsd=0
m4 d4 g4 0 b4 matched w=10u l=1u nrs=1 nrd=1 ad=0 as=0 pd=0 ps=0
vd4 d4 0 100u
vg4 g4 0 0.8
vb4 b4 0 0.51
.temp 27
.control
set numdgt=15
op
print @m1[id] @m1[ibs] @m1[ibd]
print @m2[gds] @m2[vds] @m2[ibs]
print @m3[gds] @m3[vds] @m3[ibd]
print @m4[id] @m4[ibs] @m4[ibd]
quit
.endc
.end
