* Zero-area control for refused/junction_reverse_leakage.sp: the same card, drain and bias at 125 C,
* with the source area written as zero. The reverse leakage of the 4.5 zero-area diode is 0.31 pA,
* which leaves gmbs within the deck tolerance of the estimate that omits it.
* reltol: 2e-4
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 njs=1 jss=0.1 jsd=0
m1 d1 g1 0 b1 net w=10u l=1u ad=1e-11 as=0 pd=0 ps=0
vd1 d1 0 -0.9
vg1 g1 0 0.9
vb1 b1 0 -0.3
.temp 125
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[isub] @m1[id] @m1[gm] @m1[gds] @m1[gmbs]
.op
.end
