* Controls for refused/junction_coupled_terminals.sp at 27 C.
* m1/m2: an odd-finger drain and an even-finger source have an outer diffusion.
* m3/m4: unequal resistances in forward and reverse operation with zero junction densities.
* m5: the zero-density control near saturation for m6 of the refusal deck.
* reltol: 1e-3
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs]
.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model no_diode nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0
.model knee nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.001 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0
m1 d1 g1 0 b1 dif w=10u l=1u nf=3 nrs=1 nrd=1 as=10p ad=0
vd1 d1 0 -0.5
vg1 g1 0 1
vb1 b1 0 0.15
m2 d2 g2 0 b2 dif w=10u l=1u nf=2 nrs=1 nrd=1 as=0 ad=10p
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0.65
m3 d3 g3 0 b3 no_diode w=10u l=1u nrs=1 nrd=500 as=10p ad=10p
vd3 d3 0 3
vg3 g3 0 0.8
vb3 b3 0 0.5
m4 d4 g4 0 b4 no_diode w=10u l=1u nrs=500 nrd=1 as=10p ad=10p
vd4 d4 0 -3
vg4 g4 0 -2.2
vb4 b4 0 -2.5
m5 d5 g5 0 b5 knee w=10u l=1u nrs=1 nrd=500 as=10p ad=10p
vd5 d5 0 3.05
vg5 g5 0 0.8
vb5 b5 0 0.5
.temp 27
.op
