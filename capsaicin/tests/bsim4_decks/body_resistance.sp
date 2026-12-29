* BSIM4 substrate-resistance network (8.3.2, rdsmod-independent): `rbodymod = 1` beside impact
* ionisation (6.1.1). The oracle lifts the intrinsic body by the drop the substrate current of one
* device leaves across three parallel paths from the intrinsic body to the external bulk node:
* `rbpb`, `rbsb + rbps` and `rbdb + rbpd`, each resistance with `gbmin` in parallel and floored at
* 1 mOhm, and reports every observable of the card without the network at that lifted body bias.
* m1 is the control without the network. m2 is the network of five 50 Ohm resistances, 25 Ohm in
* all. m3 and m4 take it to a reverse body bias and a forward one of 0.5 V; m4, m10 and m29
* write `ad`, `as`, `pd` and `ps` as zero, so that their body diodes conduct through the network
* (`docs/bsim4.md`); m5 takes a low drain bias and m6 cuts the gate, so the substrate
* current dies. m7 is short and narrow; m8 has four fingers and m9
* `m = 3`, which puts three networks in parallel and leaves the lift per device. m10 is reverse
* operation at -0.5 V, where the drain terminal is the operating source and its junction
* conducts. m11 to m15 lower one resistance
* at a time: the bulk one, and the two in series on the source side and on the drain side. m16
* opens the two side paths, m17 writes zeros and m20 a negative value: the floor takes them.
* m18 shunts 1 MOhm with `gbmin = 1e-3` and m19 leaves `gbmin` at its default. m21 switches the
* network off. m22 to m24 have a stronger impact ionisation and a wider network, a lift of about
* 0.1 V, in saturation, at a reverse body bias and near threshold. m25 has no impact ionisation.
* m26 to m30 mirror m2, m9, m3, m4 and m5 on a p-channel card. m31 to m33 add the external
* resistances of `rdsmod = 1`, m34 and m35 the diffusion resistances, m36 and m37 the internal
* `rdsw`, in series. m38 is a 4.6 card. m39 and m40 take the drain bias to 5 V.
* m41 to m43 put the external resistances of `rdsmod = 1` on the card of m22, with a body term
* and with a gate term: the oracle forms the body term of each external resistance with the
* voltage of the intrinsic body node, lifted by the network. m44 and m45 do the same with the
* internal `rdsw`. m46 mirrors m41 on a p-channel card.
* `Vth`, `Vgsteff`, `Vdsat`, `Vdseff`, `isub`, the current, the three conductances, `ibs`,
* `ibd`, `gbs` and `gbd` are held.

.model plain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model bulk nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=10 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model side nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=10 rbpd=50 rbsb=50 rbdb=50
.model contact nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=10 rbdb=50
.model drain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=10 rbsb=50 rbdb=50
.model drainc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=10
.model one nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=1e9 rbpd=1e9 rbsb=1e9 rbdb=1e9
.model floor nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=0 rbps=0 rbpd=0 rbsb=0 rbdb=0
.model shunt nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=1e6 rbps=1e6 rbpd=1e6 rbsb=1e6 rbdb=1e6 gbmin=1e-3
.model gzero nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbps=1e6 rbpd=1e6 rbsb=1e6 rbdb=1e6
.model negative nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=-50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model inert nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=0 rbps=10 rbpb=10
.model strong nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5
.model noii nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=0 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model pnet pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50 rdsmod=1 rsw=100 rdw=100
.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model rds nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model v46 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.model sxtb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 rdsmod=1 rsw=100 rdw=100 prwb=0.3
.model sxtg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 rdsmod=1 rsw=100 rdw=100 prwg=0.5 prwb=0.3
.model srds nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 rdsw=200 prwg=0.5 prwb=0.3
.model psxtb pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 rdsmod=1 rsw=100 rdw=100 prwb=0.3
* reltol: 2e-4
m1 d1 g1 0 b1 plain w=10u l=1u
vd1 d1 0 3.0
vg1 g1 0 1.5
vb1 b1 0 0.0
m2 d2 g2 0 b2 net w=10u l=1u
vd2 d2 0 3.0
vg2 g2 0 1.5
vb2 b2 0 0.0
m3 d3 g3 0 b3 net w=10u l=1u
vd3 d3 0 3.0
vg3 g3 0 1.5
vb3 b3 0 -1.0
m4 d4 g4 0 b4 net w=10u l=1u ad=0 as=0 pd=0 ps=0
vd4 d4 0 3.0
vg4 g4 0 1.5
vb4 b4 0 0.5
m5 d5 g5 0 b5 net w=10u l=1u
vd5 d5 0 0.1
vg5 g5 0 1.5
vb5 b5 0 0.0
m6 d6 g6 0 b6 net w=10u l=1u
vd6 d6 0 3.0
vg6 g6 0 0.0
vb6 b6 0 0.0
m7 d7 g7 0 b7 net w=1u l=0.15u
vd7 d7 0 3.0
vg7 g7 0 1.5
vb7 b7 0 0.0
m8 d8 g8 0 b8 net w=8u l=1u nf=4
vd8 d8 0 3.0
vg8 g8 0 1.5
vb8 b8 0 0.0
m9 d9 g9 0 b9 net w=10u l=1u m=3
vd9 d9 0 3.0
vg9 g9 0 1.5
vb9 b9 0 0.0
m10 0 g10 d10 b10 net w=10u l=1u ad=0 as=0 pd=0 ps=0
vd10 d10 0 -0.5
vg10 g10 0 1.5
vb10 b10 0 0.0
m11 d11 g11 0 b11 bulk w=10u l=1u
vd11 d11 0 3.0
vg11 g11 0 1.5
vb11 b11 0 0.0
m12 d12 g12 0 b12 side w=10u l=1u
vd12 d12 0 3.0
vg12 g12 0 1.5
vb12 b12 0 0.0
m13 d13 g13 0 b13 contact w=10u l=1u
vd13 d13 0 3.0
vg13 g13 0 1.5
vb13 b13 0 0.0
m14 d14 g14 0 b14 drain w=10u l=1u
vd14 d14 0 3.0
vg14 g14 0 1.5
vb14 b14 0 0.0
m15 d15 g15 0 b15 drainc w=10u l=1u
vd15 d15 0 3.0
vg15 g15 0 1.5
vb15 b15 0 0.0
m16 d16 g16 0 b16 one w=10u l=1u
vd16 d16 0 3.0
vg16 g16 0 1.5
vb16 b16 0 0.0
m17 d17 g17 0 b17 floor w=10u l=1u
vd17 d17 0 3.0
vg17 g17 0 1.5
vb17 b17 0 0.0
m18 d18 g18 0 b18 shunt w=10u l=1u
vd18 d18 0 3.0
vg18 g18 0 1.5
vb18 b18 0 0.0
m19 d19 g19 0 b19 gzero w=10u l=1u
vd19 d19 0 3.0
vg19 g19 0 1.5
vb19 b19 0 0.0
m20 d20 g20 0 b20 negative w=10u l=1u
vd20 d20 0 3.0
vg20 g20 0 1.5
vb20 b20 0 0.0
m21 d21 g21 0 b21 inert w=10u l=1u
vd21 d21 0 3.0
vg21 g21 0 1.5
vb21 b21 0 0.0
m22 d22 g22 0 b22 strong w=10u l=1u
vd22 d22 0 3.0
vg22 g22 0 1.5
vb22 b22 0 0.0
m23 d23 g23 0 b23 strong w=10u l=1u
vd23 d23 0 3.0
vg23 g23 0 1.5
vb23 b23 0 -1.0
m24 d24 g24 0 b24 strong w=10u l=1u
vd24 d24 0 1.0
vg24 g24 0 0.4
vb24 b24 0 0.0
m25 d25 g25 0 b25 noii w=10u l=1u
vd25 d25 0 3.0
vg25 g25 0 1.5
vb25 b25 0 0.0
m26 d26 g26 0 b26 pnet w=10u l=1u
vd26 d26 0 -3.0
vg26 g26 0 -1.5
vb26 b26 0 0.0
m27 d27 g27 0 b27 pnet w=10u l=1u m=2
vd27 d27 0 -3.0
vg27 g27 0 -1.5
vb27 b27 0 0.0
m28 d28 g28 0 b28 pnet w=10u l=1u
vd28 d28 0 -3.0
vg28 g28 0 -1.5
vb28 b28 0 1.0
m29 d29 g29 0 b29 pnet w=10u l=1u ad=0 as=0 pd=0 ps=0
vd29 d29 0 -3.0
vg29 g29 0 -1.5
vb29 b29 0 -0.5
m30 d30 g30 0 b30 pnet w=10u l=1u
vd30 d30 0 -0.1
vg30 g30 0 -1.5
vb30 b30 0 0.0
m31 d31 g31 0 b31 ext w=10u l=1u
vd31 d31 0 3.0
vg31 g31 0 1.5
vb31 b31 0 0.0
m32 d32 g32 0 b32 ext w=10u l=1u m=2
vd32 d32 0 3.0
vg32 g32 0 1.5
vb32 b32 0 0.0
m33 d33 g33 0 b33 ext w=10u l=1u
vd33 d33 0 3.0
vg33 g33 0 1.5
vb33 b33 0 -1.0
m34 d34 g34 0 b34 dif w=10u l=1u nrs=1 nrd=1
vd34 d34 0 3.0
vg34 g34 0 1.5
vb34 b34 0 0.0
m35 d35 g35 0 b35 dif w=10u l=1u nrs=1 nrd=1
vd35 d35 0 3.0
vg35 g35 0 1.5
vb35 b35 0 -1.0
m36 d36 g36 0 b36 rds w=10u l=1u
vd36 d36 0 3.0
vg36 g36 0 1.5
vb36 b36 0 0.0
m37 d37 g37 0 b37 rds w=10u l=1u
vd37 d37 0 3.0
vg37 g37 0 1.5
vb37 b37 0 -1.0
m38 d38 g38 0 b38 v46 w=10u l=1u
vd38 d38 0 3.0
vg38 g38 0 1.5
vb38 b38 0 0.0
m39 d39 g39 0 b39 net w=10u l=1u
vd39 d39 0 5.0
vg39 g39 0 1.5
vb39 b39 0 0.0
m40 d40 g40 0 b40 net w=10u l=1u
vd40 d40 0 5.0
vg40 g40 0 0.9
vb40 b40 0 0.0
m41 d41 g41 0 b41 sxtb w=10u l=1u
vd41 d41 0 3.0
vg41 g41 0 1.5
vb41 b41 0 0.0
m42 d42 g42 0 b42 sxtb w=10u l=1u
vd42 d42 0 3.0
vg42 g42 0 1.5
vb42 b42 0 -1.0
m43 d43 g43 0 b43 sxtg w=10u l=1u
vd43 d43 0 3.0
vg43 g43 0 1.5
vb43 b43 0 0.0
m44 d44 g44 0 b44 srds w=10u l=1u
vd44 d44 0 3.0
vg44 g44 0 1.5
vb44 b44 0 0.0
m45 d45 g45 0 b45 srds w=10u l=1u
vd45 d45 0 3.0
vg45 g45 0 1.5
vb45 b45 0 -1.0
m46 d46 g46 0 b46 psxtb w=10u l=1u
vd46 d46 0 -3.0
vg46 g46 0 -1.5
vb46 b46 0 0.0
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[isub] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[isub] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[isub] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[isub] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[isub] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[isub] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[isub] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[isub] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[isub] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[isub] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[isub] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[isub] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[isub] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[isub] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[isub] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[isub] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[isub] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[isub] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[isub] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[isub] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[isub] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[isub] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[isub] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[isub] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[isub] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[isub] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[isub] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[isub] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[isub] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[isub] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[isub] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[isub] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[isub] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[isub] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[isub] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[isub] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[isub] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[isub] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[isub] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[isub] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[isub] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[isub] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[isub] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[isub] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[isub] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[isub] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m4[ibs] @m4[ibd] @m4[gbs] @m4[gbd] @m5[ibs] @m5[ibd] @m5[gbs] @m5[gbd] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd] @m7[ibs] @m7[ibd] @m7[gbs] @m7[gbd] @m8[ibs] @m8[ibd] @m8[gbs] @m8[gbd] @m9[ibs] @m9[ibd] @m9[gbs] @m9[gbd] @m10[ibs] @m10[ibd] @m10[gbs] @m10[gbd] @m11[ibs] @m11[ibd] @m11[gbs] @m11[gbd] @m12[ibs] @m12[ibd] @m12[gbs] @m12[gbd] @m13[ibs] @m13[ibd] @m13[gbs] @m13[gbd] @m14[ibs] @m14[ibd] @m14[gbs] @m14[gbd] @m15[ibs] @m15[ibd] @m15[gbs] @m15[gbd] @m16[ibs] @m16[ibd] @m16[gbs] @m16[gbd] @m17[ibs] @m17[ibd] @m17[gbs] @m17[gbd] @m18[ibs] @m18[ibd] @m18[gbs] @m18[gbd] @m19[ibs] @m19[ibd] @m19[gbs] @m19[gbd] @m20[ibs] @m20[ibd] @m20[gbs] @m20[gbd] @m21[ibs] @m21[ibd] @m21[gbs] @m21[gbd] @m22[ibs] @m22[ibd] @m22[gbs] @m22[gbd] @m23[ibs] @m23[ibd] @m23[gbs] @m23[gbd] @m24[ibs] @m24[ibd] @m24[gbs] @m24[gbd] @m25[ibs] @m25[ibd] @m25[gbs] @m25[gbd] @m26[ibs] @m26[ibd] @m26[gbs] @m26[gbd] @m27[ibs] @m27[ibd] @m27[gbs] @m27[gbd] @m28[ibs] @m28[ibd] @m28[gbs] @m28[gbd] @m29[ibs] @m29[ibd] @m29[gbs] @m29[gbd] @m30[ibs] @m30[ibd] @m30[gbs] @m30[gbd] @m31[ibs] @m31[ibd] @m31[gbs] @m31[gbd] @m32[ibs] @m32[ibd] @m32[gbs] @m32[gbd] @m33[ibs] @m33[ibd] @m33[gbs] @m33[gbd] @m34[ibs] @m34[ibd] @m34[gbs] @m34[gbd] @m35[ibs] @m35[ibd] @m35[gbs] @m35[gbd] @m36[ibs] @m36[ibd] @m36[gbs] @m36[gbd] @m37[ibs] @m37[ibd] @m37[gbs] @m37[gbd] @m38[ibs] @m38[ibd] @m38[gbs] @m38[gbd] @m39[ibs] @m39[ibd] @m39[gbs] @m39[gbd] @m40[ibs] @m40[ibd] @m40[gbs] @m40[gbd] @m41[ibs] @m41[ibd] @m41[gbs] @m41[gbd] @m42[ibs] @m42[ibd] @m42[gbs] @m42[gbd] @m43[ibs] @m43[ibd] @m43[gbs] @m43[gbd] @m44[ibs] @m44[ibd] @m44[gbs] @m44[gbd] @m45[ibs] @m45[ibd] @m45[gbs] @m45[gbd] @m46[ibs] @m46[ibd] @m46[gbs] @m46[gbd]
.temp 27
.op
