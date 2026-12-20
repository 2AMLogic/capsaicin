* Junction current beyond the DC approximation at 27 C.
* x1/x2: the layout supplies the omitted area behind a terminal resistance.
* m3/m4: breakdown across the body network, with zero resistance on the affected terminal.
* m5/m6: trap-assisted tunnelling across the same body network.
* m7/m8: the default junction gmin shunt behind 100 megohms, with and without areas.
* reltol: 1e-3
.include "junction_omitted_area.lib"
.model breakdown nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rbodymod=1 diomod=2
.model tunnel_drain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rbodymod=1 jtsd=2e4
.model tunnel_source nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10.0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rbodymod=1 jtss=2e4 jtsd=0
.model shunt nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=1e8 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
x1 d1 g1 0 b1 omitted_source
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0.5
x2 d2 g2 0 b2 omitted_drain
vd2 d2 0 -0.5
vg2 g2 0 1.0
vb2 b2 0 0.0
m3 d3 g3 0 b3 breakdown w=10u l=1u nrs=1 nrd=0 as=0 ps=30u ad=10p
vd3 d3 0 11
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 breakdown w=10u l=1u nrs=0 nrd=1 ad=0 pd=30u as=10p
vd4 d4 0 -11
vg4 g4 0 -9.5
vb4 b4 0 -11
m5 d5 g5 0 b5 tunnel_drain w=10u l=1u nrs=1 nrd=0 as=0 ps=30u ad=10p
vd5 d5 0 0.5
vg5 g5 0 1.5
vb5 b5 0 -8
m6 d6 g6 0 b6 tunnel_source w=10u l=1u nrs=0 nrd=1 ad=0 pd=30u as=10p
vd6 d6 0 -0.5
vg6 g6 0 1.0
vb6 b6 0 -8.5
m7 d7 g7 0 b7 shunt w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd7 d7 0 0.5
vg7 g7 0 0.05
vb7 b7 0 -1
m8 d8 g8 0 b8 shunt w=10u l=1u nrs=1 nrd=1
vd8 d8 0 0.5
vg8 g8 0 0.05
vb8 b8 0 -1
.temp 27
.control
set numdgt=15
op
print @m.x1.m1[id] @m.x1.m1[ibs]
print @m.x2.m1[id] @m.x2.m1[ibd]
print @m3[vth] @m3[ibd]
print @m4[vth] @m4[ibs]
print @m5[gds] @m5[ibd]
print @m6[gds] @m6[ibs]
print @m7[id] @m7[ibs]
print @m8[id] @m8[ibs]
quit
.endc
.end
