* Junction geometry and coupled terminal voltages, ngspice-47 at 27 C.
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* m1: the shared drain diffusion has zero perimeter and selects the fixed diode.
* m2/m3: current in the 10 ohm terminal also changes the channel drop across 5 kohm.
* m4/m5: a shared end selected by geomod on a one-finger drain or source.
* m6: both nodes move less than 100 uV but gds exceeds its tolerance.
.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model source_diode nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0.004 jsd=0
.model drain_diode nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0.004
m1 d1 g1 0 b1 dif w=10u l=1u nf=2 nrs=1 nrd=1 as=10p ad=0
vd1 d1 0 -0.5
vg1 g1 0 1
vb1 b1 0 0.15
m2 d2 g2 0 b2 source_diode w=10u l=1u nrs=1 nrd=500 as=10p ad=10p
vd2 d2 0 3
vg2 g2 0 0.8
vb2 b2 0 0.5
m3 d3 g3 0 b3 drain_diode w=10u l=1u nrs=500 nrd=1 as=10p ad=10p
vd3 d3 0 -3
vg3 g3 0 -2.2
vb3 b3 0 -2.5
.model shared_d nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 geomod=1
m4 d4 g4 0 b4 shared_d w=10u l=1u nrs=1 nrd=1 as=10p ad=0
vd4 d4 0 -0.5
vg4 g4 0 1
vb4 b4 0 0.15
.model shared_s nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 geomod=2
m5 d5 g5 0 b5 shared_s w=10u l=1u nrs=1 nrd=1 as=0 ad=10p
vd5 d5 0 0.5
vg5 g5 0 1.5
vb5 b5 0 0.65
.model knee nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.001 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0.0005 jsd=0
m6 d6 g6 0 b6 knee w=10u l=1u nrs=1 nrd=500 as=10p ad=10p
vd6 d6 0 3.05
vg6 g6 0 0.8
vb6 b6 0 0.5
.temp 27
* reltol: 2e-4
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd]
.op
.end
