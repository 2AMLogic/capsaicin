* Junction-current guard controls at 27 C.
* m1: the written source perimeter is zero despite a positive sidewall density.
* m2: both areas and perimeters are written zero with tunnelling enabled
* and permod=0, which uses the written isolation perimeter.
* m3: the written drain tunnelling density is zero and the source has no
* resistance, so the source current cannot move its terminal.
* m4/m5: a written zero area overrides the layout on each terminal.
* reltol: 1e-3
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs]
.model control1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jsws=1e-6 jswd=0
m1 d1 g1 0 b1 control1 w=10u l=1u as=0 ad=10p ps=0 pd=0 nrs=1 nrd=1
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0.5
.model control2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtss=1e3 jtssws=1e-2 permod=0
m2 d2 g2 0 b2 control2 w=10u l=1u as=0 ad=0 ps=0 pd=0 nrs=1 nrd=1
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 -8
.model control3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jtss=1e3 jtsd=0
m3 d3 g3 0 b3 control3 w=10u l=1u as=10p ad=10p nrs=0 nrd=1
vd3 d3 0 0.5
vg3 g3 0 1.5
vb3 b3 0 -8
.model area nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dmcg=1u jss=1
m4 d4 g4 0 b4 area w=10u l=1u nrs=1 nrd=1 as=0 ad=10p pd=0
vd4 d4 0 0.5
vg4 g4 0 1.5
vb4 b4 0 0.5
m5 d5 g5 0 b5 area w=10u l=1u nrs=1 nrd=1 as=10p ps=0 ad=0
vd5 d5 0 -0.5
vg5 g5 0 1
vb5 b5 0 0
.temp 27
.op
