* Gate-induced leakage through a terminal resistance at 27 C.
* Each adjacent pair is a leakage probe and its zero-leakage control.
* m1/m3: omitted source coefficients on 4.5/4.62; m5: 4.5 ignores written agisl=0.
* m7/m9: sub-microvolt drain/source drops at a sensitive linear-region point.
* x11-x22: each drain geometry term, on both physical terminals (source inherits it).
* x23/x25/x27: each explicitly supplied source geometry term.
* m29/m30: a small drain leakage raises the intrinsic body through the substrate network.
* m31-m38: poly-gate depletion enables leakage, with zero-prefactor and undoped-gate controls.
* m39/m40: equal leakage currents shift the common body at zero drain voltage.
* reltol: 1e-3
.include "gate_induced_leakage.lib"
.model c1 nmos version=4.5 rsh=1e7 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0
m1 d1 g1 0 b1 c1 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd1 d1 0 -0.1
vg1 g1 0 -0.1
vb1 b1 0 -0.5
.model c2 nmos version=4.5 rsh=1e7 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=0 bgidl=1e6 cgidl=0.1 egidl=0
m2 d2 g2 0 b2 c2 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd2 d2 0 -0.1
vg2 g2 0 -0.1
vb2 b2 0 -0.5
.model c3 nmos version=4.62 rsh=1e7 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0
m3 d3 g3 0 b3 c3 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd3 d3 0 -0.1
vg3 g3 0 -0.1
vb3 b3 0 -0.5
.model c4 nmos version=4.62 rsh=1e7 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0 agisl=0
m4 d4 g4 0 b4 c4 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd4 d4 0 -0.1
vg4 g4 0 -0.1
vb4 b4 0 -0.5
.model c5 nmos version=4.5 rsh=1e7 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0 agisl=0
m5 d5 g5 0 b5 c5 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd5 d5 0 -0.1
vg5 g5 0 -0.1
vb5 b5 0 -0.5
.model c6 nmos version=4.5 rsh=1e7 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=0 bgidl=1e6 cgidl=0.1 egidl=0 agisl=0
m6 d6 g6 0 b6 c6 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd6 d6 0 -0.1
vg6 g6 0 -0.1
vb6 b6 0 -0.5
.model c7 nmos version=4.62 rsh=1000 vth0=-0.7 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=5e-12 bgidl=1e6 cgidl=0.1 egidl=0 agisl=0
m7 d7 g7 0 b7 c7 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd7 d7 0 0.0001
vg7 g7 0 -0.3
vb7 b7 0 -0.4
.model c8 nmos version=4.62 rsh=1000 vth0=-0.7 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=0 bgidl=1e6 cgidl=0.1 egidl=0 agisl=0
m8 d8 g8 0 b8 c8 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd8 d8 0 0.0001
vg8 g8 0 -0.3
vb8 b8 0 -0.4
.model c9 nmos version=4.62 rsh=1000 vth0=-0.7 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=0 agisl=5e-12 bgisl=1e6 cgisl=0.1 egisl=0
m9 d9 g9 0 b9 c9 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd9 d9 0 -0.0001
vg9 g9 0 -0.3
vb9 b9 0 -0.4
.model c10 nmos version=4.62 rsh=1000 vth0=-0.7 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=0 agisl=0 bgisl=1e6 cgisl=0.1 egisl=0
m10 d10 g10 0 b10 c10 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd10 d10 0 -0.0001
vg10 g10 0 -0.3
vb10 b10 0 -0.4
x11 d11 g11 0 b11 drain_geom rd=1 rs=0 length_a=1e-7
vd11 d11 0 0.1
vg11 g11 0 0
vb11 b11 0 -0.4
x12 d12 g12 0 b12 drain_geom rd=1 rs=0 length_a=0
vd12 d12 0 0.1
vg12 g12 0 0
vb12 b12 0 -0.4
x13 d13 g13 0 b13 drain_geom rd=1 rs=0 width_a=1e-6
vd13 d13 0 0.1
vg13 g13 0 0
vb13 b13 0 -0.4
x14 d14 g14 0 b14 drain_geom rd=1 rs=0 width_a=0
vd14 d14 0 0.1
vg14 g14 0 0
vb14 b14 0 -0.4
x15 d15 g15 0 b15 drain_geom rd=1 rs=0 product_a=1e-6
vd15 d15 0 0.1
vg15 g15 0 0
vb15 b15 0 -0.4
x16 d16 g16 0 b16 drain_geom rd=1 rs=0 product_a=0
vd16 d16 0 0.1
vg16 g16 0 0
vb16 b16 0 -0.4
x17 d17 g17 0 b17 drain_geom rd=0 rs=1 length_a=1e-7
vd17 d17 0 -0.1
vg17 g17 0 -0.1
vb17 b17 0 -0.5
x18 d18 g18 0 b18 drain_geom rd=0 rs=1 length_a=0
vd18 d18 0 -0.1
vg18 g18 0 -0.1
vb18 b18 0 -0.5
x19 d19 g19 0 b19 drain_geom rd=0 rs=1 width_a=1e-6
vd19 d19 0 -0.1
vg19 g19 0 -0.1
vb19 b19 0 -0.5
x20 d20 g20 0 b20 drain_geom rd=0 rs=1 width_a=0
vd20 d20 0 -0.1
vg20 g20 0 -0.1
vb20 b20 0 -0.5
x21 d21 g21 0 b21 drain_geom rd=0 rs=1 product_a=1e-6
vd21 d21 0 -0.1
vg21 g21 0 -0.1
vb21 b21 0 -0.5
x22 d22 g22 0 b22 drain_geom rd=0 rs=1 product_a=0
vd22 d22 0 -0.1
vg22 g22 0 -0.1
vb22 b22 0 -0.5
x23 d23 g23 0 b23 source_geom length_a=1e-7
vd23 d23 0 -0.1
vg23 g23 0 -0.1
vb23 b23 0 -0.5
x24 d24 g24 0 b24 source_geom length_a=0
vd24 d24 0 -0.1
vg24 g24 0 -0.1
vb24 b24 0 -0.5
x25 d25 g25 0 b25 source_geom width_a=1e-6
vd25 d25 0 -0.1
vg25 g25 0 -0.1
vb25 b25 0 -0.5
x26 d26 g26 0 b26 source_geom width_a=0
vd26 d26 0 -0.1
vg26 g26 0 -0.1
vb26 b26 0 -0.5
x27 d27 g27 0 b27 source_geom product_a=1e-6
vd27 d27 0 -0.1
vg27 g27 0 -0.1
vb27 b27 0 -0.5
x28 d28 g28 0 b28 source_geom product_a=0
vd28 d28 0 -0.1
vg28 g28 0 -0.1
vb28 b28 0 -0.5
.model c29 nmos version=4.5 rsh=10 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0 rbodymod=1 rbpb=1e7 rbps=1e7 rbpd=1e7 rbdb=1e3 rbsb=1e3
m29 d29 g29 0 b29 c29 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd29 d29 0 0.1
vg29 g29 0 0
vb29 b29 0 -0.4
.model c30 nmos version=4.5 rsh=10 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 agidl=0 bgidl=1e6 cgidl=0.1 egidl=0 rbodymod=1 rbpb=1e7 rbps=1e7 rbpd=1e7 rbdb=1e3 rbsb=1e3
m30 d30 g30 0 b30 c30 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd30 d30 0 0.1
vg30 g30 0 0
vb30 b30 0 -0.4
.model c31 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=5e+18 vfb=-1.2 agidl=1e-7 bgidl=1e6 cgidl=0.1 egidl=0.1 agisl=0
m31 d31 g31 0 b31 c31 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd31 d31 0 0.1
vg31 g31 0 0
vb31 b31 0 -0.4
.model c32 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=5e+18 vfb=-1.2 agidl=0 bgidl=1e6 cgidl=0.1 egidl=0.1 agisl=0
m32 d32 g32 0 b32 c32 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd32 d32 0 0.1
vg32 g32 0 0
vb32 b32 0 -0.4
.model c33 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=5e+18 vfb=-1.2 agidl=0 agisl=1e-7 bgisl=1e6 cgisl=0.1 egisl=0.1
m33 d33 g33 0 b33 c33 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd33 d33 0 -0.1
vg33 g33 0 -0.1
vb33 b33 0 -0.5
.model c34 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=5e+18 vfb=-1.2 agidl=0 agisl=0 bgisl=1e6 cgisl=0.1 egisl=0.1
m34 d34 g34 0 b34 c34 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd34 d34 0 -0.1
vg34 g34 0 -0.1
vb34 b34 0 -0.5
.model c35 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=5e+18 vfb=-1.2 agidl=1e-7 bgidl=1e6 cgidl=0.1 egidl=0.1 agisl=0
m35 d35 g35 0 b35 c35 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd35 d35 0 0.1
vg35 g35 0 0
vb35 b35 0 -0.4
.model c36 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=0 vfb=-1.2 agidl=1e-7 bgidl=1e6 cgidl=0.1 egidl=0.1 agisl=0
m36 d36 g36 0 b36 c36 w=10u l=1u nrd=1 nrs=0 as=10p ad=10p
vd36 d36 0 0.1
vg36 g36 0 0
vb36 b36 0 -0.4
.model c37 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=5e+18 vfb=-1.2 agidl=0 agisl=1e-7 bgisl=1e6 cgisl=0.1 egisl=0.1
m37 d37 g37 0 b37 c37 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd37 d37 0 -0.1
vg37 g37 0 -0.1
vb37 b37 0 -0.5
.model c38 nmos version=4.62 rsh=1000 vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 ngate=0 vfb=-1.2 agidl=0 agisl=1e-7 bgisl=1e6 cgisl=0.1 egisl=0.1
m38 d38 g38 0 b38 c38 w=10u l=1u nrd=0 nrs=1 as=10p ad=10p
vd38 d38 0 -0.1
vg38 g38 0 -0.1
vb38 b38 0 -0.5
.model c39 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=0 jsd=0 agidl=1e-11 bgidl=1e6 cgidl=0.1 egidl=0 rbodymod=1 rbpb=5meg rbdb=5meg rbpd=5meg rbsb=5meg rbps=5meg
m39 d39 g39 0 b39 c39 w=10u l=1u nrs=1 nrd=1
vd39 d39 0 0
vg39 g39 0 -0.1
vb39 b39 0 -0.5
.model c40 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=0 jsd=0 agidl=0 bgidl=1e6 cgidl=0.1 egidl=0 rbodymod=1 rbpb=5meg rbdb=5meg rbpd=5meg rbsb=5meg rbps=5meg
m40 d40 g40 0 b40 c40 w=10u l=1u nrs=1 nrd=1
vd40 d40 0 0
vg40 g40 0 -0.1
vb40 b40 0 -0.5
.temp 27
.control
set numdgt=15
op
print @m1[gds] @m1[igidl] @m1[igisl]
print @m2[gds] @m2[igidl] @m2[igisl]
print @m3[gds] @m3[igidl] @m3[igisl]
print @m4[gds] @m4[igidl] @m4[igisl]
print @m5[gds] @m5[igidl] @m5[igisl]
print @m6[gds] @m6[igidl] @m6[igisl]
print @m7[id] @m7[igidl] @m7[igisl]
print @m8[id] @m8[igidl] @m8[igisl]
print @m9[id] @m9[igidl] @m9[igisl]
print @m10[id] @m10[igidl] @m10[igisl]
print @m.x11.m1[gds] @m.x11.m1[igidl] @m.x11.m1[igisl]
print @m.x12.m1[gds] @m.x12.m1[igidl] @m.x12.m1[igisl]
print @m.x13.m1[gds] @m.x13.m1[igidl] @m.x13.m1[igisl]
print @m.x14.m1[gds] @m.x14.m1[igidl] @m.x14.m1[igisl]
print @m.x15.m1[gds] @m.x15.m1[igidl] @m.x15.m1[igisl]
print @m.x16.m1[gds] @m.x16.m1[igidl] @m.x16.m1[igisl]
print @m.x17.m1[gds] @m.x17.m1[igidl] @m.x17.m1[igisl]
print @m.x18.m1[gds] @m.x18.m1[igidl] @m.x18.m1[igisl]
print @m.x19.m1[gds] @m.x19.m1[igidl] @m.x19.m1[igisl]
print @m.x20.m1[gds] @m.x20.m1[igidl] @m.x20.m1[igisl]
print @m.x21.m1[gds] @m.x21.m1[igidl] @m.x21.m1[igisl]
print @m.x22.m1[gds] @m.x22.m1[igidl] @m.x22.m1[igisl]
print @m.x23.m1[gds] @m.x23.m1[igidl] @m.x23.m1[igisl]
print @m.x24.m1[gds] @m.x24.m1[igidl] @m.x24.m1[igisl]
print @m.x25.m1[gds] @m.x25.m1[igidl] @m.x25.m1[igisl]
print @m.x26.m1[gds] @m.x26.m1[igidl] @m.x26.m1[igisl]
print @m.x27.m1[gds] @m.x27.m1[igidl] @m.x27.m1[igisl]
print @m.x28.m1[gds] @m.x28.m1[igidl] @m.x28.m1[igisl]
print @m29[gds] @m29[igidl] @m29[igisl]
print @m30[gds] @m30[igidl] @m30[igisl]
print @m31[gds] @m31[igidl] @m31[igisl]
print @m32[gds] @m32[igidl] @m32[igisl]
print @m33[gds] @m33[igidl] @m33[igisl]
print @m34[gds] @m34[igidl] @m34[igisl]
print @m35[gds] @m35[igidl] @m35[igisl]
print @m36[gds] @m36[igidl] @m36[igisl]
print @m37[gds] @m37[igidl] @m37[igisl]
print @m38[gds] @m38[igidl] @m38[igisl]
print @m39[gds] @m39[igidl] @m39[igisl]
print @m40[gds] @m40[igidl] @m40[igisl]
quit
.endc
.end
