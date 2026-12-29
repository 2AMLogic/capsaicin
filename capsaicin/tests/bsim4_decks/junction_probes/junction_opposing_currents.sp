* Opposing junction currents on the hot reverse-leakage probe, with both junctions active.
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* At 125 C ngspice-47 gives gmbs = 4.786113692e-5 S, against 4.910746586e-5 S with
* the junctions omitted (2.60% relative error). The unloaded current estimates
* almost cancel. The loaded currents in ngspice are about -11.03 uA and +9.75 uA.
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 njs=1 jss=5 jsd=1.27e-7
m3 d3 g3 0 b3 net w=10u l=1u ad=1e-11 as=1e-11 pd=0 ps=0
vd3 d3 0 -0.9
vg3 g3 0 0.9
vb3 b3 0 -0.3
.temp 125
* reltol: 2e-4
* observe: @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd]
.op
.end
