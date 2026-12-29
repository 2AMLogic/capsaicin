* Unequal BSIM4.5 sidewall currents behind two 10 ohm resistances.
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* The odd probes use unlike perimeters, at zero and finite drain bias.
* The controls use equal perimeters on 4.5 or keep the geometry on 4.62.
* m9 uses a nonzero short perimeter that only partly offsets the bottom current.
vb b 0 0.2
vg g 0 0.8
vd100 d100 0 100u
.model sidewall45 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.5 jss=1 jsd=1 jsws=1e-5 jswd=1e-5 diomod=1
.model sidewall46 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0.0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.62 jss=1 jsd=1 jsws=1e-5 jswd=1e-5 diomod=1
m1 0 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=0 pd=10u
m2 0 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=10u pd=10u
m3 0 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=10u pd=0
m4 0 g 0 b sidewall46 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=10u pd=0
m5 d100 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=0 pd=10u
m6 d100 g 0 b sidewall46 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=0 pd=10u
m7 d100 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=10u pd=0
m8 d100 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=10p ad=10p ps=10u pd=10u
m9 d100 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=200p ad=200p ps=5u pd=10u
m10 d100 g 0 b sidewall45 w=10u l=1u nrs=1 nrd=1 as=200p ad=200p ps=10u pd=10u
.temp 27
* reltol: 2e-4
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[ibs] @m4[ibd] @m4[gbs] @m4[gbd] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[ibs] @m5[ibd] @m5[gbs] @m5[gbd] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[ibs] @m7[ibd] @m7[gbs] @m7[gbd] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[ibs] @m8[ibd] @m8[gbs] @m8[gbd] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[ibs] @m9[ibd] @m9[gbs] @m9[gbd] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[ibs] @m10[ibd] @m10[gbs] @m10[gbd]
.op
.end
