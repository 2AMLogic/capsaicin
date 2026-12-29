* BSIM4 scalable substrate-resistance network (8.3.2, `rbodymod = 2`) beside impact ionisation
* (6.1.1). The oracle scales each resistance of the network as its prefactor times `Leff`, the
* effective width of one finger and the number of fingers, each relative to 1 um and to one
* finger, to its own exponent, and keeps the resistances whose prefactor the card writes: one
* (`rbpb`) when `rbps0` or `rbpd0` is omitted, three, with the two contacts at `gbmin`, when
* neither prefactor of `rbsb` or neither of `rbdb` is written, and five when at least one of each
* is (the other takes its default). `rbpb`, `rbsb` and `rbdb` are
* two paths in parallel. The substrate current of one device lifts the intrinsic body across the
* network, and every observable is that of the card without the network at the lifted body bias.
* m1 to m3 are the control without the network. `one` is the one-resistance network at its
* defaults, `onex` and `oney` put one of the two paths of `rbpb` at 300 Ohm, at a reverse and a
* forward body bias of 0.5 V, at which and at -0.5 V of drain bias the instances write `ad`,
* `as`, `pd` and `ps` as zero, so that their body diodes conduct through the network; `one` is also taken to a low drain bias, with the gate off, short
* and narrow, on four fingers, at `m = 3` and in reverse operation, and `oneg` shunts it with
* `gbmin = 1e-3`. `three` is the three-resistance network with equal `rbps` and `rbpd` and
* `threew` with unequal ones, `threeg` and `threewg` the same with `gbmin = 1e-3`, and `onepair`
* writes the prefactors of the source contact alone, which leaves it at three; `halfx`, `halfy`
* and `halfxy` write one prefactor per contact (both x, both y, and x of the source with y of the
* drain), which makes five, and `halfd` writes the drain contact alone, three, all at
* `alpha0 = 1e-5`. `five` writes all 26
* parameters, and one resistance pair or exponent is moved at a time on `sb`, `db`, `sbx`, `ps`,
* `pd`, `ps0`, `psw`, `pswneg`, `psnf`, `pdl`, `pbxw`, `pbyl`, `pbxnf`, `pbynf`, `sbxnf`, `sbynf`,
* `sbxl`, `sbxw` and `sbyw`, each at a narrow, a long and a two-finger device. `geometry` moves
* six exponents together on a card with `lint`, `wint`, `xl` and `xw`; `inert` writes the classic
* five resistances, which the oracle leaves out; `v46` is a 4.6 card. `strong` lifts the body by
* a few hundredths of a volt with the five resistances, and with the external resistances of
* `rdsmod = 1` (`strongext`) and with the internal `rdsw` (`strongrds`), in reverse operation at
* -0.1 V only, where the body junction leaves it alone at -40 C; `ext`, `dif` and `rds` put the
* same in series with the network at its defaults and with fingers in its exponents.
* `pone`, `pthree` and `pfive` mirror the three networks on a p-channel card.
* `Vth`, `Vgsteff`, `Vdsat`, `Vdseff`, `isub`, the current, the three conductances, `ibs`,
* `ibd`, `gbs` and `gbd` are held.
.model control nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10
.model one nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2
.model onex nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbpbx0=300
.model oney nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbpby0=300
.model oneg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 gbmin=1e-3
.model three nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpd0=50
.model threew nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpd0=200
.model threeg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpd0=50 gbmin=1e-3
.model threewg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpd0=200 gbmin=1e-3
.model onepair nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpd0=50 rbsbx0=100 rbsby0=100
.model halfx nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=50 rbpd0=50 rbsbx0=100 rbdbx0=100
.model halfy nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=50 rbpd0=50 rbsby0=100 rbdby0=100
.model halfxy nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=50 rbpd0=50 rbsbx0=100 rbdby0=100
.model halfd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=50 rbpd0=50 rbdbx0=100 rbdby0=100
.model five nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model fiveg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 gbmin=1e-3
.model sb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=300 rbsby0=300 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model db nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=300 rbdby0=300 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model sbx nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=300 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model ps nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=300 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=300 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model ps0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=0 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model psw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=1 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pswneg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=-1 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model psnf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=1 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pdl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=1 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pbxw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=1 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pbyl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=1 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pbxnf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=1 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model pbynf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=1 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model sbxnf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=1 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model sbynf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=1
.model sbxl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=1 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model sbxw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=1 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model sbyw nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=1 rbsdbynf=0
.model geometry nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=1 rbpsnf=0 rbpd0=50 rbpdl=1 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=1 rbpbxnf=0 rbpby0=100 rbpbyl=1 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=1 rbsdbxnf=0 rbsdbyl=1 rbsdbyw=0 rbsdbynf=0 lint=0.05u wint=0.05u xl=0.02u xw=0.02u
.model inert nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 rbpb=10 rbps=10 rbpd=10 rbsb=10 rbdb=10
.model v46 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 ud=0 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=1 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model strong nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=500 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=500 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=1000 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=1000 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100000 rbsby0=100000 rbdbx0=100000 rbdby0=100000 rbsdbxl=0 rbsdbxw=1 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model strongext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=500 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=500 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=1000 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=1000 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100000 rbsby0=100000 rbdbx0=100000 rbdby0=100000 rbsdbxl=0 rbsdbxw=1 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 rdsmod=1 rsw=100 rdw=100 prwb=0.3
.model strongrds nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-5 beta0=10 rbodymod=2 rbps0=500 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=500 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=1000 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=1000 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100000 rbsby0=100000 rbdbx0=100000 rbdby0=100000 rbsdbxl=0 rbsdbxw=1 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 rdsw=200 prwg=0.5 prwb=0.3
.model pone pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2
.model pthree pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpd0=50
.model pfive pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=1 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0
.model ext nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=1 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=1 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 rdsmod=1 rsw=100 rdw=100
.model dif nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=0 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 rsh=10
.model rds nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=2 rbps0=50 rbpsl=0 rbpsw=0 rbpsnf=0 rbpd0=50 rbpdl=0 rbpdw=0 rbpdnf=0 rbpbx0=100 rbpbxl=0 rbpbxw=1 rbpbxnf=0 rbpby0=100 rbpbyl=0 rbpbyw=0 rbpbynf=0 rbsbx0=100 rbsby0=100 rbdbx0=100 rbdby0=100 rbsdbxl=0 rbsdbxw=0 rbsdbxnf=0 rbsdbyl=0 rbsdbyw=0 rbsdbynf=0 rdsw=200 prwg=0.5 prwb=0.3
m1 d1 g1 0 b1 control w=1e-05 l=1e-06
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 control w=1e-05 l=1e-06
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 -1
m3 d3 g3 0 b3 control w=1e-06 l=1.5e-07
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 one w=1e-05 l=1e-06
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 0
m5 d5 g5 0 b5 onex w=1e-05 l=1e-06
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 0
m6 d6 g6 0 b6 oney w=1e-05 l=1e-06
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 one w=1e-05 l=1e-06
vd7 d7 0 3
vg7 g7 0 1.5
vb7 b7 0 -1
m8 d8 g8 0 b8 onex w=1e-05 l=1e-06
vd8 d8 0 3
vg8 g8 0 1.5
vb8 b8 0 -1
m9 d9 g9 0 b9 oney w=1e-05 l=1e-06
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 -1
m10 d10 g10 0 b10 one w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 0.5
m11 d11 g11 0 b11 onex w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 0.5
m12 d12 g12 0 b12 oney w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 0.5
m13 d13 g13 0 b13 one w=1e-05 l=1e-06
vd13 d13 0 0.1
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 one w=1e-05 l=1e-06
vd14 d14 0 3
vg14 g14 0 0
vb14 b14 0 0
m15 d15 g15 0 b15 one w=1e-06 l=1.5e-07
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 one w=8e-06 l=1e-06 nf=4
vd16 d16 0 3
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 one w=1e-05 l=1e-06 m=3
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 0 g18 d18 b18 one w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd18 d18 0 -0.5
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 oneg w=1e-05 l=1e-06
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 0
m20 d20 g20 0 b20 oneg w=1e-05 l=1e-06
vd20 d20 0 5
vg20 g20 0 1.5
vb20 b20 0 0
m21 d21 g21 0 b21 three w=1e-05 l=1e-06
vd21 d21 0 3
vg21 g21 0 1.5
vb21 b21 0 0
m22 d22 g22 0 b22 threew w=1e-05 l=1e-06
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 0
m23 d23 g23 0 b23 three w=1e-05 l=1e-06
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 -1
m24 d24 g24 0 b24 threew w=1e-05 l=1e-06
vd24 d24 0 3
vg24 g24 0 1.5
vb24 b24 0 -1
m25 d25 g25 0 b25 three w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd25 d25 0 3
vg25 g25 0 1.5
vb25 b25 0 0.5
m26 d26 g26 0 b26 threew w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 0.5
m27 d27 g27 0 b27 three w=1e-05 l=1e-06
vd27 d27 0 0.1
vg27 g27 0 1.5
vb27 b27 0 0
m28 d28 g28 0 b28 three w=1e-05 l=1e-06
vd28 d28 0 3
vg28 g28 0 0
vb28 b28 0 0
m29 d29 g29 0 b29 three w=1e-06 l=1.5e-07
vd29 d29 0 3
vg29 g29 0 1.5
vb29 b29 0 0
m30 d30 g30 0 b30 three w=1e-05 l=1e-06 nf=4
vd30 d30 0 3
vg30 g30 0 1.5
vb30 b30 0 0
m31 d31 g31 0 b31 three w=1e-05 l=1e-06 m=3
vd31 d31 0 3
vg31 g31 0 1.5
vb31 b31 0 0
m32 0 g32 d32 b32 three w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd32 d32 0 -0.5
vg32 g32 0 1.5
vb32 b32 0 0
m33 d33 g33 0 b33 threeg w=1e-05 l=1e-06
vd33 d33 0 3
vg33 g33 0 1.5
vb33 b33 0 0
m34 d34 g34 0 b34 threewg w=1e-05 l=1e-06
vd34 d34 0 3
vg34 g34 0 1.5
vb34 b34 0 0
m35 d35 g35 0 b35 threewg w=1e-05 l=1e-06
vd35 d35 0 3
vg35 g35 0 1.5
vb35 b35 0 -1
m36 d36 g36 0 b36 onepair w=1e-05 l=1e-06
vd36 d36 0 3
vg36 g36 0 1.5
vb36 b36 0 0
m37 d37 g37 0 b37 onepair w=1e-05 l=1e-06
vd37 d37 0 5
vg37 g37 0 1.5
vb37 b37 0 0
m38 d38 g38 0 b38 five w=1e-05 l=1e-06
vd38 d38 0 3
vg38 g38 0 1.5
vb38 b38 0 0
m39 d39 g39 0 b39 five w=1e-05 l=1e-06
vd39 d39 0 3
vg39 g39 0 1.5
vb39 b39 0 -1
m40 d40 g40 0 b40 five w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd40 d40 0 3
vg40 g40 0 1.5
vb40 b40 0 0.5
m41 d41 g41 0 b41 five w=1e-05 l=1e-06
vd41 d41 0 0.1
vg41 g41 0 1.5
vb41 b41 0 0
m42 d42 g42 0 b42 five w=1e-05 l=1e-06
vd42 d42 0 3
vg42 g42 0 0
vb42 b42 0 0
m43 d43 g43 0 b43 five w=1e-06 l=1.5e-07
vd43 d43 0 3
vg43 g43 0 1.5
vb43 b43 0 0
m44 d44 g44 0 b44 five w=1e-05 l=5e-06
vd44 d44 0 3
vg44 g44 0 1.5
vb44 b44 0 0
m45 d45 g45 0 b45 five w=1e-05 l=1e-06 nf=4
vd45 d45 0 3
vg45 g45 0 1.5
vb45 b45 0 0
m46 d46 g46 0 b46 five w=1e-05 l=1e-06 m=3
vd46 d46 0 3
vg46 g46 0 1.5
vb46 b46 0 0
m47 0 g47 d47 b47 five w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd47 d47 0 -0.5
vg47 g47 0 1.5
vb47 b47 0 0
m48 d48 g48 0 b48 five w=1e-05 l=1e-06
vd48 d48 0 5
vg48 g48 0 1.5
vb48 b48 0 0
m49 d49 g49 0 b49 fiveg w=1e-05 l=1e-06
vd49 d49 0 3
vg49 g49 0 1.5
vb49 b49 0 0
m50 d50 g50 0 b50 fiveg w=1e-05 l=1e-06
vd50 d50 0 3
vg50 g50 0 1.5
vb50 b50 0 -1
m51 d51 g51 0 b51 sb w=1e-06 l=1e-06
vd51 d51 0 3
vg51 g51 0 1.5
vb51 b51 0 0
m52 d52 g52 0 b52 sb w=1e-05 l=5e-06
vd52 d52 0 3
vg52 g52 0 1.5
vb52 b52 0 0
m53 d53 g53 0 b53 sb w=1e-05 l=1e-06 nf=2
vd53 d53 0 3
vg53 g53 0 1.5
vb53 b53 0 0
m54 d54 g54 0 b54 sb w=1e-06 l=5e-06 nf=2
vd54 d54 0 3
vg54 g54 0 1.5
vb54 b54 0 0
m55 d55 g55 0 b55 db w=1e-06 l=1e-06
vd55 d55 0 3
vg55 g55 0 1.5
vb55 b55 0 0
m56 d56 g56 0 b56 db w=1e-05 l=5e-06
vd56 d56 0 3
vg56 g56 0 1.5
vb56 b56 0 0
m57 d57 g57 0 b57 db w=1e-05 l=1e-06 nf=2
vd57 d57 0 3
vg57 g57 0 1.5
vb57 b57 0 0
m58 d58 g58 0 b58 db w=1e-06 l=5e-06 nf=2
vd58 d58 0 3
vg58 g58 0 1.5
vb58 b58 0 0
m59 d59 g59 0 b59 sbx w=1e-06 l=1e-06
vd59 d59 0 3
vg59 g59 0 1.5
vb59 b59 0 0
m60 d60 g60 0 b60 sbx w=1e-05 l=5e-06
vd60 d60 0 3
vg60 g60 0 1.5
vb60 b60 0 0
m61 d61 g61 0 b61 sbx w=1e-05 l=1e-06 nf=2
vd61 d61 0 3
vg61 g61 0 1.5
vb61 b61 0 0
m62 d62 g62 0 b62 sbx w=1e-06 l=5e-06 nf=2
vd62 d62 0 3
vg62 g62 0 1.5
vb62 b62 0 0
m63 d63 g63 0 b63 ps w=1e-06 l=1e-06
vd63 d63 0 3
vg63 g63 0 1.5
vb63 b63 0 0
m64 d64 g64 0 b64 ps w=1e-05 l=5e-06
vd64 d64 0 3
vg64 g64 0 1.5
vb64 b64 0 0
m65 d65 g65 0 b65 ps w=1e-05 l=1e-06 nf=2
vd65 d65 0 3
vg65 g65 0 1.5
vb65 b65 0 0
m66 d66 g66 0 b66 ps w=1e-06 l=5e-06 nf=2
vd66 d66 0 3
vg66 g66 0 1.5
vb66 b66 0 0
m67 d67 g67 0 b67 pd w=1e-06 l=1e-06
vd67 d67 0 3
vg67 g67 0 1.5
vb67 b67 0 0
m68 d68 g68 0 b68 pd w=1e-05 l=5e-06
vd68 d68 0 3
vg68 g68 0 1.5
vb68 b68 0 0
m69 d69 g69 0 b69 pd w=1e-05 l=1e-06 nf=2
vd69 d69 0 3
vg69 g69 0 1.5
vb69 b69 0 0
m70 d70 g70 0 b70 pd w=1e-06 l=5e-06 nf=2
vd70 d70 0 3
vg70 g70 0 1.5
vb70 b70 0 0
m71 d71 g71 0 b71 ps0 w=1e-06 l=1e-06
vd71 d71 0 3
vg71 g71 0 1.5
vb71 b71 0 0
m72 d72 g72 0 b72 ps0 w=1e-05 l=5e-06
vd72 d72 0 3
vg72 g72 0 1.5
vb72 b72 0 0
m73 d73 g73 0 b73 ps0 w=1e-05 l=1e-06 nf=2
vd73 d73 0 3
vg73 g73 0 1.5
vb73 b73 0 0
m74 d74 g74 0 b74 ps0 w=1e-06 l=5e-06 nf=2
vd74 d74 0 3
vg74 g74 0 1.5
vb74 b74 0 0
m75 d75 g75 0 b75 psw w=1e-06 l=1e-06
vd75 d75 0 3
vg75 g75 0 1.5
vb75 b75 0 0
m76 d76 g76 0 b76 psw w=1e-05 l=5e-06
vd76 d76 0 3
vg76 g76 0 1.5
vb76 b76 0 0
m77 d77 g77 0 b77 psw w=1e-05 l=1e-06 nf=2
vd77 d77 0 3
vg77 g77 0 1.5
vb77 b77 0 0
m78 d78 g78 0 b78 psw w=1e-06 l=5e-06 nf=2
vd78 d78 0 3
vg78 g78 0 1.5
vb78 b78 0 0
m79 d79 g79 0 b79 pswneg w=1e-06 l=1e-06
vd79 d79 0 3
vg79 g79 0 1.5
vb79 b79 0 0
m80 d80 g80 0 b80 pswneg w=1e-05 l=5e-06
vd80 d80 0 3
vg80 g80 0 1.5
vb80 b80 0 0
m81 d81 g81 0 b81 pswneg w=1e-05 l=1e-06 nf=2
vd81 d81 0 3
vg81 g81 0 1.5
vb81 b81 0 0
m82 d82 g82 0 b82 pswneg w=1e-06 l=5e-06 nf=2
vd82 d82 0 3
vg82 g82 0 1.5
vb82 b82 0 0
m83 d83 g83 0 b83 psnf w=1e-06 l=1e-06
vd83 d83 0 3
vg83 g83 0 1.5
vb83 b83 0 0
m84 d84 g84 0 b84 psnf w=1e-05 l=5e-06
vd84 d84 0 3
vg84 g84 0 1.5
vb84 b84 0 0
m85 d85 g85 0 b85 psnf w=1e-05 l=1e-06 nf=2
vd85 d85 0 3
vg85 g85 0 1.5
vb85 b85 0 0
m86 d86 g86 0 b86 psnf w=1e-06 l=5e-06 nf=2
vd86 d86 0 3
vg86 g86 0 1.5
vb86 b86 0 0
m87 d87 g87 0 b87 pdl w=1e-06 l=1e-06
vd87 d87 0 3
vg87 g87 0 1.5
vb87 b87 0 0
m88 d88 g88 0 b88 pdl w=1e-05 l=5e-06
vd88 d88 0 3
vg88 g88 0 1.5
vb88 b88 0 0
m89 d89 g89 0 b89 pdl w=1e-05 l=1e-06 nf=2
vd89 d89 0 3
vg89 g89 0 1.5
vb89 b89 0 0
m90 d90 g90 0 b90 pdl w=1e-06 l=5e-06 nf=2
vd90 d90 0 3
vg90 g90 0 1.5
vb90 b90 0 0
m91 d91 g91 0 b91 pbxw w=1e-06 l=1e-06
vd91 d91 0 3
vg91 g91 0 1.5
vb91 b91 0 0
m92 d92 g92 0 b92 pbxw w=1e-05 l=5e-06
vd92 d92 0 3
vg92 g92 0 1.5
vb92 b92 0 0
m93 d93 g93 0 b93 pbxw w=1e-05 l=1e-06 nf=2
vd93 d93 0 3
vg93 g93 0 1.5
vb93 b93 0 0
m94 d94 g94 0 b94 pbxw w=1e-06 l=5e-06 nf=2
vd94 d94 0 3
vg94 g94 0 1.5
vb94 b94 0 0
m95 d95 g95 0 b95 pbyl w=1e-06 l=1e-06
vd95 d95 0 3
vg95 g95 0 1.5
vb95 b95 0 0
m96 d96 g96 0 b96 pbyl w=1e-05 l=5e-06
vd96 d96 0 3
vg96 g96 0 1.5
vb96 b96 0 0
m97 d97 g97 0 b97 pbyl w=1e-05 l=1e-06 nf=2
vd97 d97 0 3
vg97 g97 0 1.5
vb97 b97 0 0
m98 d98 g98 0 b98 pbyl w=1e-06 l=5e-06 nf=2
vd98 d98 0 3
vg98 g98 0 1.5
vb98 b98 0 0
m99 d99 g99 0 b99 pbxnf w=1e-06 l=1e-06
vd99 d99 0 3
vg99 g99 0 1.5
vb99 b99 0 0
m100 d100 g100 0 b100 pbxnf w=1e-05 l=5e-06
vd100 d100 0 3
vg100 g100 0 1.5
vb100 b100 0 0
m101 d101 g101 0 b101 pbxnf w=1e-05 l=1e-06 nf=2
vd101 d101 0 3
vg101 g101 0 1.5
vb101 b101 0 0
m102 d102 g102 0 b102 pbxnf w=1e-06 l=5e-06 nf=2
vd102 d102 0 3
vg102 g102 0 1.5
vb102 b102 0 0
m103 d103 g103 0 b103 pbynf w=1e-06 l=1e-06
vd103 d103 0 3
vg103 g103 0 1.5
vb103 b103 0 0
m104 d104 g104 0 b104 pbynf w=1e-05 l=5e-06
vd104 d104 0 3
vg104 g104 0 1.5
vb104 b104 0 0
m105 d105 g105 0 b105 pbynf w=1e-05 l=1e-06 nf=2
vd105 d105 0 3
vg105 g105 0 1.5
vb105 b105 0 0
m106 d106 g106 0 b106 pbynf w=1e-06 l=5e-06 nf=2
vd106 d106 0 3
vg106 g106 0 1.5
vb106 b106 0 0
m107 d107 g107 0 b107 sbxnf w=1e-06 l=1e-06
vd107 d107 0 3
vg107 g107 0 1.5
vb107 b107 0 0
m108 d108 g108 0 b108 sbxnf w=1e-05 l=5e-06
vd108 d108 0 3
vg108 g108 0 1.5
vb108 b108 0 0
m109 d109 g109 0 b109 sbxnf w=1e-05 l=1e-06 nf=2
vd109 d109 0 3
vg109 g109 0 1.5
vb109 b109 0 0
m110 d110 g110 0 b110 sbxnf w=1e-06 l=5e-06 nf=2
vd110 d110 0 3
vg110 g110 0 1.5
vb110 b110 0 0
m111 d111 g111 0 b111 sbynf w=1e-06 l=1e-06
vd111 d111 0 3
vg111 g111 0 1.5
vb111 b111 0 0
m112 d112 g112 0 b112 sbynf w=1e-05 l=5e-06
vd112 d112 0 3
vg112 g112 0 1.5
vb112 b112 0 0
m113 d113 g113 0 b113 sbynf w=1e-05 l=1e-06 nf=2
vd113 d113 0 3
vg113 g113 0 1.5
vb113 b113 0 0
m114 d114 g114 0 b114 sbynf w=1e-06 l=5e-06 nf=2
vd114 d114 0 3
vg114 g114 0 1.5
vb114 b114 0 0
m115 d115 g115 0 b115 sbxl w=1e-06 l=1e-06
vd115 d115 0 3
vg115 g115 0 1.5
vb115 b115 0 0
m116 d116 g116 0 b116 sbxl w=1e-05 l=5e-06
vd116 d116 0 3
vg116 g116 0 1.5
vb116 b116 0 0
m117 d117 g117 0 b117 sbxl w=1e-05 l=1e-06 nf=2
vd117 d117 0 3
vg117 g117 0 1.5
vb117 b117 0 0
m118 d118 g118 0 b118 sbxl w=1e-06 l=5e-06 nf=2
vd118 d118 0 3
vg118 g118 0 1.5
vb118 b118 0 0
m119 d119 g119 0 b119 sbxw w=1e-06 l=1e-06
vd119 d119 0 3
vg119 g119 0 1.5
vb119 b119 0 0
m120 d120 g120 0 b120 sbxw w=1e-05 l=5e-06
vd120 d120 0 3
vg120 g120 0 1.5
vb120 b120 0 0
m121 d121 g121 0 b121 sbxw w=1e-05 l=1e-06 nf=2
vd121 d121 0 3
vg121 g121 0 1.5
vb121 b121 0 0
m122 d122 g122 0 b122 sbxw w=1e-06 l=5e-06 nf=2
vd122 d122 0 3
vg122 g122 0 1.5
vb122 b122 0 0
m123 d123 g123 0 b123 sbyw w=1e-06 l=1e-06
vd123 d123 0 3
vg123 g123 0 1.5
vb123 b123 0 0
m124 d124 g124 0 b124 sbyw w=1e-05 l=5e-06
vd124 d124 0 3
vg124 g124 0 1.5
vb124 b124 0 0
m125 d125 g125 0 b125 sbyw w=1e-05 l=1e-06 nf=2
vd125 d125 0 3
vg125 g125 0 1.5
vb125 b125 0 0
m126 d126 g126 0 b126 sbyw w=1e-06 l=5e-06 nf=2
vd126 d126 0 3
vg126 g126 0 1.5
vb126 b126 0 0
m127 d127 g127 0 b127 geometry w=1e-05 l=1e-06
vd127 d127 0 3
vg127 g127 0 1.5
vb127 b127 0 0
m128 d128 g128 0 b128 geometry w=1e-06 l=5e-06 nf=2
vd128 d128 0 3
vg128 g128 0 1.5
vb128 b128 0 0
m129 d129 g129 0 b129 geometry w=1e-05 l=1e-06
vd129 d129 0 3
vg129 g129 0 1.5
vb129 b129 0 -1
m130 d130 g130 0 b130 inert w=1e-05 l=1e-06
vd130 d130 0 3
vg130 g130 0 1.5
vb130 b130 0 0
m131 d131 g131 0 b131 inert w=1e-05 l=5e-06 nf=2
vd131 d131 0 3
vg131 g131 0 1.5
vb131 b131 0 0
m132 d132 g132 0 b132 v46 w=1e-05 l=1e-06
vd132 d132 0 3
vg132 g132 0 1.5
vb132 b132 0 0
m133 d133 g133 0 b133 v46 w=1e-05 l=5e-06
vd133 d133 0 3
vg133 g133 0 1.5
vb133 b133 0 -1
m134 d134 g134 0 b134 strong w=1e-05 l=1e-06
vd134 d134 0 3
vg134 g134 0 1.5
vb134 b134 0 0
m135 d135 g135 0 b135 strong w=1e-05 l=1e-06
vd135 d135 0 3
vg135 g135 0 1.5
vb135 b135 0 -1
m136 d136 g136 0 b136 strong w=1e-05 l=1e-06
vd136 d136 0 0.1
vg136 g136 0 1.5
vb136 b136 0 0
m137 0 g137 d137 b137 strong w=1e-05 l=1e-06
vd137 d137 0 -0.1
vg137 g137 0 1.5
vb137 b137 0 0
m138 d138 g138 0 b138 strongext w=1e-05 l=1e-06
vd138 d138 0 3
vg138 g138 0 1.5
vb138 b138 0 0
m139 d139 g139 0 b139 strongext w=1e-05 l=1e-06
vd139 d139 0 3
vg139 g139 0 1.5
vb139 b139 0 -1
m140 d140 g140 0 b140 strongext w=1e-05 l=1e-06
vd140 d140 0 0.1
vg140 g140 0 1.5
vb140 b140 0 0
m141 0 g141 d141 b141 strongext w=1e-05 l=1e-06
vd141 d141 0 -0.1
vg141 g141 0 1.5
vb141 b141 0 0
m142 d142 g142 0 b142 strongrds w=1e-05 l=1e-06
vd142 d142 0 3
vg142 g142 0 1.5
vb142 b142 0 0
m143 d143 g143 0 b143 strongrds w=1e-05 l=1e-06
vd143 d143 0 3
vg143 g143 0 1.5
vb143 b143 0 -1
m144 d144 g144 0 b144 strongrds w=1e-05 l=1e-06
vd144 d144 0 0.1
vg144 g144 0 1.5
vb144 b144 0 0
m145 0 g145 d145 b145 strongrds w=1e-05 l=1e-06
vd145 d145 0 -0.1
vg145 g145 0 1.5
vb145 b145 0 0
m146 d146 g146 0 b146 strongext w=1e-05 l=1e-06
vd146 d146 0 0.1
vg146 g146 0 1.5
vb146 b146 0 -1
m147 d147 g147 0 b147 strongrds w=1e-06 l=1.5e-07
vd147 d147 0 3
vg147 g147 0 1.5
vb147 b147 0 -1
m148 d148 g148 0 b148 ext w=1e-05 l=1e-06
vd148 d148 0 3
vg148 g148 0 1.5
vb148 b148 0 0
m149 d149 g149 0 b149 ext w=1e-05 l=1e-06
vd149 d149 0 3
vg149 g149 0 1.5
vb149 b149 0 -1
m150 d150 g150 0 b150 ext w=1e-05 l=1e-06 m=3
vd150 d150 0 3
vg150 g150 0 1.5
vb150 b150 0 0
m151 0 g151 d151 b151 ext w=1e-05 l=1e-06
vd151 d151 0 -0.1
vg151 g151 0 1.5
vb151 b151 0 0
m152 d152 g152 0 b152 dif w=1e-05 l=1e-06 nrs=2 nrd=2
vd152 d152 0 3
vg152 g152 0 1.5
vb152 b152 0 0
m153 d153 g153 0 b153 dif w=1e-05 l=1e-06 nrs=2
vd153 d153 0 3
vg153 g153 0 1.5
vb153 b153 0 -1
m154 d154 g154 0 b154 dif w=1e-05 l=1e-06 m=3
vd154 d154 0 3
vg154 g154 0 1.5
vb154 b154 0 0
m155 d155 g155 0 b155 rds w=1e-05 l=1e-06
vd155 d155 0 3
vg155 g155 0 1.5
vb155 b155 0 0
m156 d156 g156 0 b156 rds w=1e-05 l=5e-06
vd156 d156 0 3
vg156 g156 0 1.5
vb156 b156 0 0
m157 d157 g157 0 b157 rds w=1e-05 l=1e-06
vd157 d157 0 3
vg157 g157 0 1.5
vb157 b157 0 -1
m158 d158 g158 0 b158 pone w=1e-05 l=1e-06
vd158 d158 0 -3
vg158 g158 0 -1.5
vb158 b158 0 0
m159 d159 g159 0 b159 pone w=1e-05 l=1e-06
vd159 d159 0 -3
vg159 g159 0 -1.5
vb159 b159 0 1
m160 d160 g160 0 b160 pone w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd160 d160 0 -3
vg160 g160 0 -1.5
vb160 b160 0 -0.5
m161 d161 g161 0 b161 pthree w=1e-05 l=1e-06
vd161 d161 0 -3
vg161 g161 0 -1.5
vb161 b161 0 0
m162 d162 g162 0 b162 pthree w=1e-05 l=1e-06
vd162 d162 0 -0.1
vg162 g162 0 -1.5
vb162 b162 0 0
m163 d163 g163 0 b163 pthree w=1e-05 l=1e-06 m=3
vd163 d163 0 -3
vg163 g163 0 -1.5
vb163 b163 0 0
m164 d164 g164 0 b164 pfive w=1e-05 l=1e-06
vd164 d164 0 -3
vg164 g164 0 -1.5
vb164 b164 0 0
m165 d165 g165 0 b165 pfive w=1e-05 l=1e-06
vd165 d165 0 -3
vg165 g165 0 -1.5
vb165 b165 0 1
m166 d166 g166 0 b166 pfive w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd166 d166 0 -3
vg166 g166 0 -1.5
vb166 b166 0 -0.5
m167 d167 g167 0 b167 pfive w=1e-05 l=1e-06 nf=4
vd167 d167 0 -3
vg167 g167 0 -1.5
vb167 b167 0 0
m168 d168 g168 0 b168 pfive w=1e-05 l=5e-06
vd168 d168 0 -3
vg168 g168 0 -1.5
vb168 b168 0 0
m169 0 g169 d169 b169 pfive w=1e-05 l=1e-06 ad=0 as=0 pd=0 ps=0
vd169 d169 0 0.5
vg169 g169 0 -1.5
vb169 b169 0 0
m170 d170 g170 0 b170 pfive w=1e-05 l=1e-06
vd170 d170 0 -5
vg170 g170 0 -1.5
vb170 b170 0 0
m171 d171 g171 0 b171 halfx w=1e-05 l=1e-06
vd171 d171 0 3
vg171 g171 0 1.5
vb171 b171 0 0
m172 d172 g172 0 b172 halfy w=1e-05 l=1e-06
vd172 d172 0 3
vg172 g172 0 1.5
vb172 b172 0 0
m173 d173 g173 0 b173 halfxy w=1e-05 l=1e-06
vd173 d173 0 3
vg173 g173 0 1.5
vb173 b173 0 0
m174 d174 g174 0 b174 halfd w=1e-05 l=1e-06
vd174 d174 0 3
vg174 g174 0 1.5
vb174 b174 0 0
* reltol: 2e-4
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[isub] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[isub] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[isub] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[isub] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[isub] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[isub] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[isub] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[isub] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[isub] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[isub] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[isub] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[isub] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[isub] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[isub] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[isub] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[isub] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[isub] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[isub] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[isub] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[isub] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[isub] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[isub] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[isub] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[isub] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[isub] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[isub] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[isub] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[isub] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[isub] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[isub] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[isub] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[isub] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[isub] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[isub] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[isub] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[isub] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[isub] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[isub] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[isub] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[isub] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[isub] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[isub] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[isub] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[isub] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[isub] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[isub] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[isub] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[isub] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[isub] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[isub] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[isub] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[isub] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[isub] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[isub] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[isub] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[isub] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[isub] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[isub] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[isub] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[isub] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[isub] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[isub] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[isub] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[isub] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[isub] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[isub] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[isub] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[isub] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[isub] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[isub] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[isub] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[isub] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[isub] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[isub] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[isub] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[isub] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[isub] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[isub] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[isub] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[isub] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[isub] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[isub] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[isub] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[isub] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[isub] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[isub] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[isub] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[isub] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[isub] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[isub] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[isub] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[isub] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[isub] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[isub] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[isub] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[isub] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[isub] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[isub] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[isub] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[isub] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[isub] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[isub] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[isub] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[isub] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[isub] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[isub] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[isub] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[isub] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[isub] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[isub] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[isub] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[isub] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[isub] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[isub] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m115[vth] @m115[vgsteff] @m115[vdsat] @m115[vdseff] @m115[isub] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m116[vth] @m116[vgsteff] @m116[vdsat] @m116[vdseff] @m116[isub] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m117[vth] @m117[vgsteff] @m117[vdsat] @m117[vdseff] @m117[isub] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m118[vth] @m118[vgsteff] @m118[vdsat] @m118[vdseff] @m118[isub] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m119[vth] @m119[vgsteff] @m119[vdsat] @m119[vdseff] @m119[isub] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m120[vth] @m120[vgsteff] @m120[vdsat] @m120[vdseff] @m120[isub] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m121[vth] @m121[vgsteff] @m121[vdsat] @m121[vdseff] @m121[isub] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m122[vth] @m122[vgsteff] @m122[vdsat] @m122[vdseff] @m122[isub] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m123[vth] @m123[vgsteff] @m123[vdsat] @m123[vdseff] @m123[isub] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m124[vth] @m124[vgsteff] @m124[vdsat] @m124[vdseff] @m124[isub] @m124[id] @m124[gm] @m124[gds] @m124[gmbs] @m125[vth] @m125[vgsteff] @m125[vdsat] @m125[vdseff] @m125[isub] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m126[vth] @m126[vgsteff] @m126[vdsat] @m126[vdseff] @m126[isub] @m126[id] @m126[gm] @m126[gds] @m126[gmbs] @m127[vth] @m127[vgsteff] @m127[vdsat] @m127[vdseff] @m127[isub] @m127[id] @m127[gm] @m127[gds] @m127[gmbs] @m128[vth] @m128[vgsteff] @m128[vdsat] @m128[vdseff] @m128[isub] @m128[id] @m128[gm] @m128[gds] @m128[gmbs] @m129[vth] @m129[vgsteff] @m129[vdsat] @m129[vdseff] @m129[isub] @m129[id] @m129[gm] @m129[gds] @m129[gmbs] @m130[vth] @m130[vgsteff] @m130[vdsat] @m130[vdseff] @m130[isub] @m130[id] @m130[gm] @m130[gds] @m130[gmbs] @m131[vth] @m131[vgsteff] @m131[vdsat] @m131[vdseff] @m131[isub] @m131[id] @m131[gm] @m131[gds] @m131[gmbs] @m132[vth] @m132[vgsteff] @m132[vdsat] @m132[vdseff] @m132[isub] @m132[id] @m132[gm] @m132[gds] @m132[gmbs] @m133[vth] @m133[vgsteff] @m133[vdsat] @m133[vdseff] @m133[isub] @m133[id] @m133[gm] @m133[gds] @m133[gmbs] @m134[vth] @m134[vgsteff] @m134[vdsat] @m134[vdseff] @m134[isub] @m134[id] @m134[gm] @m134[gds] @m134[gmbs] @m135[vth] @m135[vgsteff] @m135[vdsat] @m135[vdseff] @m135[isub] @m135[id] @m135[gm] @m135[gds] @m135[gmbs] @m136[vth] @m136[vgsteff] @m136[vdsat] @m136[vdseff] @m136[isub] @m136[id] @m136[gm] @m136[gds] @m136[gmbs] @m137[vth] @m137[vgsteff] @m137[vdsat] @m137[vdseff] @m137[isub] @m137[id] @m137[gm] @m137[gds] @m137[gmbs] @m138[vth] @m138[vgsteff] @m138[vdsat] @m138[vdseff] @m138[isub] @m138[id] @m138[gm] @m138[gds] @m138[gmbs] @m139[vth] @m139[vgsteff] @m139[vdsat] @m139[vdseff] @m139[isub] @m139[id] @m139[gm] @m139[gds] @m139[gmbs] @m140[vth] @m140[vgsteff] @m140[vdsat] @m140[vdseff] @m140[isub] @m140[id] @m140[gm] @m140[gds] @m140[gmbs] @m141[vth] @m141[vgsteff] @m141[vdsat] @m141[vdseff] @m141[isub] @m141[id] @m141[gm] @m141[gds] @m141[gmbs] @m142[vth] @m142[vgsteff] @m142[vdsat] @m142[vdseff] @m142[isub] @m142[id] @m142[gm] @m142[gds] @m142[gmbs] @m143[vth] @m143[vgsteff] @m143[vdsat] @m143[vdseff] @m143[isub] @m143[id] @m143[gm] @m143[gds] @m143[gmbs] @m144[vth] @m144[vgsteff] @m144[vdsat] @m144[vdseff] @m144[isub] @m144[id] @m144[gm] @m144[gds] @m144[gmbs] @m145[vth] @m145[vgsteff] @m145[vdsat] @m145[vdseff] @m145[isub] @m145[id] @m145[gm] @m145[gds] @m145[gmbs] @m146[vth] @m146[vgsteff] @m146[vdsat] @m146[vdseff] @m146[isub] @m146[id] @m146[gm] @m146[gds] @m146[gmbs] @m147[vth] @m147[vgsteff] @m147[vdsat] @m147[vdseff] @m147[isub] @m147[id] @m147[gm] @m147[gds] @m147[gmbs] @m148[vth] @m148[vgsteff] @m148[vdsat] @m148[vdseff] @m148[isub] @m148[id] @m148[gm] @m148[gds] @m148[gmbs] @m149[vth] @m149[vgsteff] @m149[vdsat] @m149[vdseff] @m149[isub] @m149[id] @m149[gm] @m149[gds] @m149[gmbs] @m150[vth] @m150[vgsteff] @m150[vdsat] @m150[vdseff] @m150[isub] @m150[id] @m150[gm] @m150[gds] @m150[gmbs] @m151[vth] @m151[vgsteff] @m151[vdsat] @m151[vdseff] @m151[isub] @m151[id] @m151[gm] @m151[gds] @m151[gmbs] @m152[vth] @m152[vgsteff] @m152[vdsat] @m152[vdseff] @m152[isub] @m152[id] @m152[gm] @m152[gds] @m152[gmbs] @m153[vth] @m153[vgsteff] @m153[vdsat] @m153[vdseff] @m153[isub] @m153[id] @m153[gm] @m153[gds] @m153[gmbs] @m154[vth] @m154[vgsteff] @m154[vdsat] @m154[vdseff] @m154[isub] @m154[id] @m154[gm] @m154[gds] @m154[gmbs] @m155[vth] @m155[vgsteff] @m155[vdsat] @m155[vdseff] @m155[isub] @m155[id] @m155[gm] @m155[gds] @m155[gmbs] @m156[vth] @m156[vgsteff] @m156[vdsat] @m156[vdseff] @m156[isub] @m156[id] @m156[gm] @m156[gds] @m156[gmbs] @m157[vth] @m157[vgsteff] @m157[vdsat] @m157[vdseff] @m157[isub] @m157[id] @m157[gm] @m157[gds] @m157[gmbs] @m158[vth] @m158[vgsteff] @m158[vdsat] @m158[vdseff] @m158[isub] @m158[id] @m158[gm] @m158[gds] @m158[gmbs] @m159[vth] @m159[vgsteff] @m159[vdsat] @m159[vdseff] @m159[isub] @m159[id] @m159[gm] @m159[gds] @m159[gmbs] @m160[vth] @m160[vgsteff] @m160[vdsat] @m160[vdseff] @m160[isub] @m160[id] @m160[gm] @m160[gds] @m160[gmbs] @m161[vth] @m161[vgsteff] @m161[vdsat] @m161[vdseff] @m161[isub] @m161[id] @m161[gm] @m161[gds] @m161[gmbs] @m162[vth] @m162[vgsteff] @m162[vdsat] @m162[vdseff] @m162[isub] @m162[id] @m162[gm] @m162[gds] @m162[gmbs] @m163[vth] @m163[vgsteff] @m163[vdsat] @m163[vdseff] @m163[isub] @m163[id] @m163[gm] @m163[gds] @m163[gmbs] @m164[vth] @m164[vgsteff] @m164[vdsat] @m164[vdseff] @m164[isub] @m164[id] @m164[gm] @m164[gds] @m164[gmbs] @m165[vth] @m165[vgsteff] @m165[vdsat] @m165[vdseff] @m165[isub] @m165[id] @m165[gm] @m165[gds] @m165[gmbs] @m166[vth] @m166[vgsteff] @m166[vdsat] @m166[vdseff] @m166[isub] @m166[id] @m166[gm] @m166[gds] @m166[gmbs] @m167[vth] @m167[vgsteff] @m167[vdsat] @m167[vdseff] @m167[isub] @m167[id] @m167[gm] @m167[gds] @m167[gmbs] @m168[vth] @m168[vgsteff] @m168[vdsat] @m168[vdseff] @m168[isub] @m168[id] @m168[gm] @m168[gds] @m168[gmbs] @m169[vth] @m169[vgsteff] @m169[vdsat] @m169[vdseff] @m169[isub] @m169[id] @m169[gm] @m169[gds] @m169[gmbs] @m170[vth] @m170[vgsteff] @m170[vdsat] @m170[vdseff] @m170[isub] @m170[id] @m170[gm] @m170[gds] @m170[gmbs] @m171[vth] @m171[vgsteff] @m171[vdsat] @m171[vdseff] @m171[isub] @m171[id] @m171[gm] @m171[gds] @m171[gmbs] @m172[vth] @m172[vgsteff] @m172[vdsat] @m172[vdseff] @m172[isub] @m172[id] @m172[gm] @m172[gds] @m172[gmbs] @m173[vth] @m173[vgsteff] @m173[vdsat] @m173[vdseff] @m173[isub] @m173[id] @m173[gm] @m173[gds] @m173[gmbs] @m174[vth] @m174[vgsteff] @m174[vdsat] @m174[vdseff] @m174[isub] @m174[id] @m174[gm] @m174[gds] @m174[gmbs] @m1[ibs] @m1[ibd] @m1[gbs] @m1[gbd] @m2[ibs] @m2[ibd] @m2[gbs] @m2[gbd] @m3[ibs] @m3[ibd] @m3[gbs] @m3[gbd] @m4[ibs] @m4[ibd] @m4[gbs] @m4[gbd] @m5[ibs] @m5[ibd] @m5[gbs] @m5[gbd] @m6[ibs] @m6[ibd] @m6[gbs] @m6[gbd] @m7[ibs] @m7[ibd] @m7[gbs] @m7[gbd] @m8[ibs] @m8[ibd] @m8[gbs] @m8[gbd] @m9[ibs] @m9[ibd] @m9[gbs] @m9[gbd] @m10[ibs] @m10[ibd] @m10[gbs] @m10[gbd] @m11[ibs] @m11[ibd] @m11[gbs] @m11[gbd] @m12[ibs] @m12[ibd] @m12[gbs] @m12[gbd] @m13[ibs] @m13[ibd] @m13[gbs] @m13[gbd] @m14[ibs] @m14[ibd] @m14[gbs] @m14[gbd] @m15[ibs] @m15[ibd] @m15[gbs] @m15[gbd] @m16[ibs] @m16[ibd] @m16[gbs] @m16[gbd] @m17[ibs] @m17[ibd] @m17[gbs] @m17[gbd] @m18[ibs] @m18[ibd] @m18[gbs] @m18[gbd] @m19[ibs] @m19[ibd] @m19[gbs] @m19[gbd] @m20[ibs] @m20[ibd] @m20[gbs] @m20[gbd] @m21[ibs] @m21[ibd] @m21[gbs] @m21[gbd] @m22[ibs] @m22[ibd] @m22[gbs] @m22[gbd] @m23[ibs] @m23[ibd] @m23[gbs] @m23[gbd] @m24[ibs] @m24[ibd] @m24[gbs] @m24[gbd] @m25[ibs] @m25[ibd] @m25[gbs] @m25[gbd] @m26[ibs] @m26[ibd] @m26[gbs] @m26[gbd] @m27[ibs] @m27[ibd] @m27[gbs] @m27[gbd] @m28[ibs] @m28[ibd] @m28[gbs] @m28[gbd] @m29[ibs] @m29[ibd] @m29[gbs] @m29[gbd] @m30[ibs] @m30[ibd] @m30[gbs] @m30[gbd] @m31[ibs] @m31[ibd] @m31[gbs] @m31[gbd] @m32[ibs] @m32[ibd] @m32[gbs] @m32[gbd] @m33[ibs] @m33[ibd] @m33[gbs] @m33[gbd] @m34[ibs] @m34[ibd] @m34[gbs] @m34[gbd] @m35[ibs] @m35[ibd] @m35[gbs] @m35[gbd] @m36[ibs] @m36[ibd] @m36[gbs] @m36[gbd] @m37[ibs] @m37[ibd] @m37[gbs] @m37[gbd] @m38[ibs] @m38[ibd] @m38[gbs] @m38[gbd] @m39[ibs] @m39[ibd] @m39[gbs] @m39[gbd] @m40[ibs] @m40[ibd] @m40[gbs] @m40[gbd] @m41[ibs] @m41[ibd] @m41[gbs] @m41[gbd] @m42[ibs] @m42[ibd] @m42[gbs] @m42[gbd] @m43[ibs] @m43[ibd] @m43[gbs] @m43[gbd] @m44[ibs] @m44[ibd] @m44[gbs] @m44[gbd] @m45[ibs] @m45[ibd] @m45[gbs] @m45[gbd] @m46[ibs] @m46[ibd] @m46[gbs] @m46[gbd] @m47[ibs] @m47[ibd] @m47[gbs] @m47[gbd] @m48[ibs] @m48[ibd] @m48[gbs] @m48[gbd] @m49[ibs] @m49[ibd] @m49[gbs] @m49[gbd] @m50[ibs] @m50[ibd] @m50[gbs] @m50[gbd] @m51[ibs] @m51[ibd] @m51[gbs] @m51[gbd] @m52[ibs] @m52[ibd] @m52[gbs] @m52[gbd] @m53[ibs] @m53[ibd] @m53[gbs] @m53[gbd] @m54[ibs] @m54[ibd] @m54[gbs] @m54[gbd] @m55[ibs] @m55[ibd] @m55[gbs] @m55[gbd] @m56[ibs] @m56[ibd] @m56[gbs] @m56[gbd] @m57[ibs] @m57[ibd] @m57[gbs] @m57[gbd] @m58[ibs] @m58[ibd] @m58[gbs] @m58[gbd] @m59[ibs] @m59[ibd] @m59[gbs] @m59[gbd] @m60[ibs] @m60[ibd] @m60[gbs] @m60[gbd] @m61[ibs] @m61[ibd] @m61[gbs] @m61[gbd] @m62[ibs] @m62[ibd] @m62[gbs] @m62[gbd] @m63[ibs] @m63[ibd] @m63[gbs] @m63[gbd] @m64[ibs] @m64[ibd] @m64[gbs] @m64[gbd] @m65[ibs] @m65[ibd] @m65[gbs] @m65[gbd] @m66[ibs] @m66[ibd] @m66[gbs] @m66[gbd] @m67[ibs] @m67[ibd] @m67[gbs] @m67[gbd] @m68[ibs] @m68[ibd] @m68[gbs] @m68[gbd] @m69[ibs] @m69[ibd] @m69[gbs] @m69[gbd] @m70[ibs] @m70[ibd] @m70[gbs] @m70[gbd] @m71[ibs] @m71[ibd] @m71[gbs] @m71[gbd] @m72[ibs] @m72[ibd] @m72[gbs] @m72[gbd] @m73[ibs] @m73[ibd] @m73[gbs] @m73[gbd] @m74[ibs] @m74[ibd] @m74[gbs] @m74[gbd] @m75[ibs] @m75[ibd] @m75[gbs] @m75[gbd] @m76[ibs] @m76[ibd] @m76[gbs] @m76[gbd] @m77[ibs] @m77[ibd] @m77[gbs] @m77[gbd] @m78[ibs] @m78[ibd] @m78[gbs] @m78[gbd] @m79[ibs] @m79[ibd] @m79[gbs] @m79[gbd] @m80[ibs] @m80[ibd] @m80[gbs] @m80[gbd] @m81[ibs] @m81[ibd] @m81[gbs] @m81[gbd] @m82[ibs] @m82[ibd] @m82[gbs] @m82[gbd] @m83[ibs] @m83[ibd] @m83[gbs] @m83[gbd] @m84[ibs] @m84[ibd] @m84[gbs] @m84[gbd] @m85[ibs] @m85[ibd] @m85[gbs] @m85[gbd] @m86[ibs] @m86[ibd] @m86[gbs] @m86[gbd] @m87[ibs] @m87[ibd] @m87[gbs] @m87[gbd] @m88[ibs] @m88[ibd] @m88[gbs] @m88[gbd] @m89[ibs] @m89[ibd] @m89[gbs] @m89[gbd] @m90[ibs] @m90[ibd] @m90[gbs] @m90[gbd] @m91[ibs] @m91[ibd] @m91[gbs] @m91[gbd] @m92[ibs] @m92[ibd] @m92[gbs] @m92[gbd] @m93[ibs] @m93[ibd] @m93[gbs] @m93[gbd] @m94[ibs] @m94[ibd] @m94[gbs] @m94[gbd] @m95[ibs] @m95[ibd] @m95[gbs] @m95[gbd] @m96[ibs] @m96[ibd] @m96[gbs] @m96[gbd] @m97[ibs] @m97[ibd] @m97[gbs] @m97[gbd] @m98[ibs] @m98[ibd] @m98[gbs] @m98[gbd] @m99[ibs] @m99[ibd] @m99[gbs] @m99[gbd] @m100[ibs] @m100[ibd] @m100[gbs] @m100[gbd] @m101[ibs] @m101[ibd] @m101[gbs] @m101[gbd] @m102[ibs] @m102[ibd] @m102[gbs] @m102[gbd] @m103[ibs] @m103[ibd] @m103[gbs] @m103[gbd] @m104[ibs] @m104[ibd] @m104[gbs] @m104[gbd] @m105[ibs] @m105[ibd] @m105[gbs] @m105[gbd] @m106[ibs] @m106[ibd] @m106[gbs] @m106[gbd] @m107[ibs] @m107[ibd] @m107[gbs] @m107[gbd] @m108[ibs] @m108[ibd] @m108[gbs] @m108[gbd] @m109[ibs] @m109[ibd] @m109[gbs] @m109[gbd] @m110[ibs] @m110[ibd] @m110[gbs] @m110[gbd] @m111[ibs] @m111[ibd] @m111[gbs] @m111[gbd] @m112[ibs] @m112[ibd] @m112[gbs] @m112[gbd] @m113[ibs] @m113[ibd] @m113[gbs] @m113[gbd] @m114[ibs] @m114[ibd] @m114[gbs] @m114[gbd] @m115[ibs] @m115[ibd] @m115[gbs] @m115[gbd] @m116[ibs] @m116[ibd] @m116[gbs] @m116[gbd] @m117[ibs] @m117[ibd] @m117[gbs] @m117[gbd] @m118[ibs] @m118[ibd] @m118[gbs] @m118[gbd] @m119[ibs] @m119[ibd] @m119[gbs] @m119[gbd] @m120[ibs] @m120[ibd] @m120[gbs] @m120[gbd] @m121[ibs] @m121[ibd] @m121[gbs] @m121[gbd] @m122[ibs] @m122[ibd] @m122[gbs] @m122[gbd] @m123[ibs] @m123[ibd] @m123[gbs] @m123[gbd] @m124[ibs] @m124[ibd] @m124[gbs] @m124[gbd] @m125[ibs] @m125[ibd] @m125[gbs] @m125[gbd] @m126[ibs] @m126[ibd] @m126[gbs] @m126[gbd] @m127[ibs] @m127[ibd] @m127[gbs] @m127[gbd] @m128[ibs] @m128[ibd] @m128[gbs] @m128[gbd] @m129[ibs] @m129[ibd] @m129[gbs] @m129[gbd] @m130[ibs] @m130[ibd] @m130[gbs] @m130[gbd] @m131[ibs] @m131[ibd] @m131[gbs] @m131[gbd] @m132[ibs] @m132[ibd] @m132[gbs] @m132[gbd] @m133[ibs] @m133[ibd] @m133[gbs] @m133[gbd] @m134[ibs] @m134[ibd] @m134[gbs] @m134[gbd] @m135[ibs] @m135[ibd] @m135[gbs] @m135[gbd] @m136[ibs] @m136[ibd] @m136[gbs] @m136[gbd] @m137[ibs] @m137[ibd] @m137[gbs] @m137[gbd] @m138[ibs] @m138[ibd] @m138[gbs] @m138[gbd] @m139[ibs] @m139[ibd] @m139[gbs] @m139[gbd] @m140[ibs] @m140[ibd] @m140[gbs] @m140[gbd] @m141[ibs] @m141[ibd] @m141[gbs] @m141[gbd] @m142[ibs] @m142[ibd] @m142[gbs] @m142[gbd] @m143[ibs] @m143[ibd] @m143[gbs] @m143[gbd] @m144[ibs] @m144[ibd] @m144[gbs] @m144[gbd] @m145[ibs] @m145[ibd] @m145[gbs] @m145[gbd] @m146[ibs] @m146[ibd] @m146[gbs] @m146[gbd] @m147[ibs] @m147[ibd] @m147[gbs] @m147[gbd] @m148[ibs] @m148[ibd] @m148[gbs] @m148[gbd] @m149[ibs] @m149[ibd] @m149[gbs] @m149[gbd] @m150[ibs] @m150[ibd] @m150[gbs] @m150[gbd] @m151[ibs] @m151[ibd] @m151[gbs] @m151[gbd] @m152[ibs] @m152[ibd] @m152[gbs] @m152[gbd] @m153[ibs] @m153[ibd] @m153[gbs] @m153[gbd] @m154[ibs] @m154[ibd] @m154[gbs] @m154[gbd] @m155[ibs] @m155[ibd] @m155[gbs] @m155[gbd] @m156[ibs] @m156[ibd] @m156[gbs] @m156[gbd] @m157[ibs] @m157[ibd] @m157[gbs] @m157[gbd] @m158[ibs] @m158[ibd] @m158[gbs] @m158[gbd] @m159[ibs] @m159[ibd] @m159[gbs] @m159[gbd] @m160[ibs] @m160[ibd] @m160[gbs] @m160[gbd] @m161[ibs] @m161[ibd] @m161[gbs] @m161[gbd] @m162[ibs] @m162[ibd] @m162[gbs] @m162[gbd] @m163[ibs] @m163[ibd] @m163[gbs] @m163[gbd] @m164[ibs] @m164[ibd] @m164[gbs] @m164[gbd] @m165[ibs] @m165[ibd] @m165[gbs] @m165[gbd] @m166[ibs] @m166[ibd] @m166[gbs] @m166[gbd] @m167[ibs] @m167[ibd] @m167[gbs] @m167[gbd] @m168[ibs] @m168[ibd] @m168[gbs] @m168[gbd] @m169[ibs] @m169[ibd] @m169[gbs] @m169[gbd] @m170[ibs] @m170[ibd] @m170[gbs] @m170[gbd] @m171[ibs] @m171[ibd] @m171[gbs] @m171[gbd] @m172[ibs] @m172[ibd] @m172[gbs] @m172[gbd] @m173[ibs] @m173[ibd] @m173[gbs] @m173[gbd] @m174[ibs] @m174[ibd] @m174[gbs] @m174[gbd]
.temp 27
.op
