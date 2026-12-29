* The m1 and m3 of junction_terminal_resistance.sp at 125 C with 10 um² on each junction. In ngspice-47
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* the source junction of m1 carries 3.221959135420598e-4 A, and its drop across the 10 ohm of the
* source diffusion resistance moves the intrinsic source: `id` falls from 9.861282967370481e-4 A to
* 9.780667195038171e-4 A, `vth` rises from 1.770032708937488e-1 V to 1.777214311659651e-1 V and
* `vgsteff` falls from 1.313134827134548 V to 1.309275307226978 V. m2 is the same at Vgs = 0.5 V, where
* `id` falls from 9.791895737794798e-5 A to 9.491819261099134e-5 A. m3 puts the areas behind the external
* resistances of an rdsmod = 1 card, 50 ohm beside the diffusion ones, where the junction carries
* 2.745918110297520e-4 A and `id` is 9.568999941400317e-4 A. The current is not in the DC core: it
* refuses each device.
.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsmod=1 rsw=50 rdw=50
m1 d1 g1 0 b1 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd1 d1 0 0.5
vg1 g1 0 1.5
vb1 b1 0 0.5
m2 d2 g2 0 b2 dif w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd2 d2 0 0.5
vg2 g2 0 0.5
vb2 b2 0 0.5
m3 d3 g3 0 b3 ext w=10u l=1u nrs=1 nrd=1 as=10p ad=10p
vd3 d3 0 0.5
vg3 g3 0 1.5
vb3 b3 0 0.5
.temp 125
* reltol: 2e-4
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd]
.op
.end
