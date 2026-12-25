* BSIM4 temperature models `tempmod = 2` and `tempmod = 3`, of the later manuals (BSIM4.7.0 and BSIM4.8.0:
* (2.21) and chapter 13), as the oracle computes them, at 125 C.
* `tempmod = 2`, on either line, is `tempmod = 1` with one change: the pocket-implant DITS shift of the
* threshold (2.3.3) sits at the thermal voltage of `tnom`, with no temperature dependence ((2.21) of the
* 4.8.0 manual). Every `u` card is a card of `temperature_model.sp` at `tempmod = 2`, beside the same card
* at `tempmod = 1`; the oracle prints the two alike to the last digit, the DITS term being off on both.
* `tempmod = 3` on the 4.5 line is the reset to 0 with a warning: every `w` card is a `tempmod = 0` card
* of the deck with the 3 written, beside that card. On the 4.6 line `tempmod = 3` is `tempmod = 2` with the
* mobility coefficients `ua`, `ub`, `uc` and `ud` under a power law, `x (T/Tnom)^x1` ((13.20) to (13.23)),
* the velocity and the resistances keeping the factor of `tempmod = 1`: every `v` card is a card of the
* deck moved to the 4.6 line with `ud = 0` (a nonzero `ud` on a 4.6 card is not held), beside the `q`
* control, the card at `tempmod = 2` whose `ua`, `ub` and `uc` carry the power at this temperature; the
* oracle prints the two alike to the last digit, `vu` and `qu` with the pocket implant included. `za`, `zb`
* and `zc` are the `ta` card with the pocket implant (`dvtp0 = 5e-8`, `dvtp1 = 0.5`, `nfactor = 1.5`) at
* `tempmod` 1, 2 and 3, from subthreshold to
* strong inversion, at drain biases of 0.05, 0.5 and 3 V, at body biases of 0, -1 and +0.5 V and on a
* 0.15 um channel: the shift at `tempmod` 2 and 3 stands to its value at `tempmod = 1` as the thermal
* voltage of `tnom` to that of the evaluation, `(zb - za) / (za - ta)` being `Tnom/T - 1` on every bias.
* `xa` and `xv` write `tempmod = 4`, the reset to 0 on both lines, beside `ca` and `cv`.
* The deck is `temperature_model_later.sp` at 125 C, 98 K above the `tnom` of the cards: the power is
* `(T/Tnom)^x1` at `T/Tnom` of 1.32634, and the DITS shift at `tempmod` 2 and 3, at the thermal voltage of
* `tnom`, sits `24.6 %` below the one at the temperature of evaluation.
.temp 125
.model ta nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0
.model ca nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model tb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 mobmod=1
.model cb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 mobmod=1 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model te nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model ce nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 prwg=0.5 prwb=0.2 rdsmod=1 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=0.0 rdswmin=0.0 rsw=119.6 rdw=358.8 rswmin=119.6 rdwmin=179.4 prt=0.0
.model tp pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model cp pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model tv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model cv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model ts nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model cs nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model tr nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model cr nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model tn nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 tnom=25.0
.model cn nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 tnom=25.0 ua=1.0000000001000001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.0000000002e-11 uc1=0.0 ud=2.00000000000006e-15 ud1=0.0 vsat=72000.0 at=0.0 rdsw=240.0 rdswmin=120.0 prt=0.0
.model tu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=2e-08 k3=1.0 eta0=0.1 etab=0 dvt0=1.5 dvt0w=0 up=0 rsh=0 a0=0.8 ags=0.3 b0=1e-07 b1=2e-07 keta=-0.1 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pscbe1=200000.0 pscbe2=1e-09 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pvag=0.1 lpeb=1e-08 dvt1=0.5 dvt2=0.5 dsub=0.5 k3b=2.0 w0=1e-06
.model cu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=2e-08 k3=1.0 eta0=0.1 etab=0 dvt0=1.5 dvt0w=0 up=0 rsh=0 a0=0.8 ags=0.3 b0=1e-07 b1=2e-07 keta=-0.1 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pscbe1=200000.0 pscbe2=1e-09 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pvag=0.1 lpeb=1e-08 dvt1=0.5 dvt2=0.5 dsub=0.5 k3b=2.0 w0=1e-06
.model to nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.12 tvoff=0.01 nfactor=1.5 minv=0.3
.model co nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.23759999999999998 tvoff=0.0 nfactor=1.5 minv=0.3
.model tg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=-1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=-0.001 rdsw=200.0 rdswmin=100.0 prt=-0.002
.model cg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=9.99999999902e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=87840.0 at=0.0 rdsw=160.8 rdswmin=80.4 prt=0.0
.model tq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tw nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cw nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tx nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cx nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model ty nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cy nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.002
.model cj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model tk nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model ck nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 prwg=0.5 prwb=0.2 rdsmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 rsw=119.6 rdw=358.8 rswmin=119.6 rdwmin=179.4 prt=0.0
.model ua nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0
.model wa nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model ub nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 mobmod=1
.model wb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 mobmod=1 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model ue nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model we nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 prwg=0.5 prwb=0.2 rdsmod=1 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=0.0 rdswmin=0.0 rsw=119.6 rdw=358.8 rswmin=119.6 rdwmin=179.4 prt=0.0
.model up pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model wp pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model uv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model wv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model us nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model ws nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model ur nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model wr nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model un nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 tnom=25.0
.model wn nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 tnom=25.0 ua=1.0000000001000001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.0000000002e-11 uc1=0.0 ud=2.00000000000006e-15 ud1=0.0 vsat=72000.0 at=0.0 rdsw=240.0 rdswmin=120.0 prt=0.0
.model uu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=2e-08 k3=1.0 eta0=0.1 etab=0 dvt0=1.5 dvt0w=0 up=0 rsh=0 a0=0.8 ags=0.3 b0=1e-07 b1=2e-07 keta=-0.1 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pscbe1=200000.0 pscbe2=1e-09 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pvag=0.1 lpeb=1e-08 dvt1=0.5 dvt2=0.5 dsub=0.5 k3b=2.0 w0=1e-06
.model wu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=2e-08 k3=1.0 eta0=0.1 etab=0 dvt0=1.5 dvt0w=0 up=0 rsh=0 a0=0.8 ags=0.3 b0=1e-07 b1=2e-07 keta=-0.1 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pscbe1=200000.0 pscbe2=1e-09 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pvag=0.1 lpeb=1e-08 dvt1=0.5 dvt2=0.5 dsub=0.5 k3b=2.0 w0=1e-06
.model uo nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.12 tvoff=0.01 nfactor=1.5 minv=0.3
.model wo nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.23759999999999998 tvoff=0.0 nfactor=1.5 minv=0.3
.model ug nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=-1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=-0.001 rdsw=200.0 rdswmin=100.0 prt=-0.002
.model wg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=9.99999999902e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=87840.0 at=0.0 rdsw=160.8 rdswmin=80.4 prt=0.0
.model uq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model wq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model uw nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model ww nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model ux nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model wx nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model uy nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model wy nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model uz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.0
.model wz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model uj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.002
.model wj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model uk nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model wk nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 prwg=0.5 prwb=0.2 rdsmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 rsw=119.6 rdw=358.8 rswmin=119.6 rdwmin=179.4 prt=0.0
.model va nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0
.model qa nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002824e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 ud=0.0
.model vb nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 mobmod=1
.model qb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002824e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 mobmod=1 ud=0.0
.model ve nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model qe nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002824e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=0.001 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0 ud=0.0
.model vp pmos vth0=-0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model qp pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002824e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 ud=0.0
.model vv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model qv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002824e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 ud=0.0
.model vn nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 tnom=25.0
.model qn nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002894e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005786e-11 uc1=1e-12 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 tnom=25.0 ud=0.0
.model vg nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=-1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=-0.001 rdsw=200.0 rdswmin=100.0 prt=-0.002
.model qg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=9.999999999997175e-11 ua1=-1e-12 ub=5e-19 ub1=1e-20 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=-0.001 rdsw=200.0 rdswmin=100.0 prt=-0.002 ud=0.0
.model vo nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.12 tvoff=0.01 nfactor=1.5 minv=0.3
.model qo nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.12 tvoff=0.01 nfactor=1.5 minv=0.3 ud=0.0
.model vq nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model qq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1.0000000000002824e-10 ua1=1e-12 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ud=0.0
.model vw nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model qw nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ud=0.0
.model vx nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model qx nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.0000000000005647e-11 uc1=1e-12 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ud=0.0
.model vz nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.0
.model qz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.0 ud=0.0
.model vj nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.002
.model qj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.002 ud=0.0
.model vk nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model qk nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0 ud=0.0
.model vu nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=2e-08 k3=1.0 eta0=0.1 etab=0 dvt0=1.5 dvt0w=0 up=0 rsh=0 a0=0.8 ags=0.3 b0=1e-07 b1=2e-07 keta=-0.1 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pscbe1=200000.0 pscbe2=1e-09 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pvag=0.1 lpeb=1e-08 dvt1=0.5 dvt2=0.5 dsub=0.5 k3b=2.0 w0=1e-06
.model qu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=2e-08 k3=1.0 eta0=0.1 etab=0 dvt0=1.5 dvt0w=0 up=0 rsh=0 a0=0.8 ags=0.3 b0=1e-07 b1=2e-07 keta=-0.1 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pscbe1=200000.0 pscbe2=1e-09 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pvag=0.1 lpeb=1e-08 dvt1=0.5 dvt2=0.5 dsub=0.5 k3b=2.0 w0=1e-06 ud=0.0
.model za nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 dvtp0=5e-08 dvtp1=0.5 nfactor=1.5
.model zb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=2 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 dvtp0=5e-08 dvtp1=0.5 nfactor=1.5
.model zc nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=3 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 dvtp0=5e-08 dvtp1=0.5 nfactor=1.5
.model xa nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=4 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=2.000000000000059e-15 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
.model xv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=4 ua=1.0000000000980001e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2.000000000196e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=72160.0 at=0.0 rdsw=239.2 rdswmin=119.6 prt=0.0
m1 nd1 ng1 0 nb1 ua w=10u l=1u 
vd1 nd1 0 3
vg1 ng1 0 1.5
vb1 nb1 0 0
m2 nd2 ng2 0 nb2 ta w=10u l=1u 
vd2 nd2 0 3
vg2 ng2 0 1.5
vb2 nb2 0 0
m3 nd3 ng3 0 nb3 ua w=10u l=1u 
vd3 nd3 0 0.5
vg3 ng3 0 1.5
vb3 nb3 0 0
m4 nd4 ng4 0 nb4 ta w=10u l=1u 
vd4 nd4 0 0.5
vg4 ng4 0 1.5
vb4 nb4 0 0
m5 nd5 ng5 0 nb5 ua w=10u l=1u 
vd5 nd5 0 0.5
vg5 ng5 0 1.5
vb5 nb5 0 -1
m6 nd6 ng6 0 nb6 ta w=10u l=1u 
vd6 nd6 0 0.5
vg6 ng6 0 1.5
vb6 nb6 0 -1
m7 nd7 ng7 0 nb7 ua w=10u l=1u 
vd7 nd7 0 0.5
vg7 ng7 0 1.5
vb7 nb7 0 0.5
m8 nd8 ng8 0 nb8 ta w=10u l=1u 
vd8 nd8 0 0.5
vg8 ng8 0 1.5
vb8 nb8 0 0.5
m9 nd9 ng9 0 nb9 ua w=3u l=0.3u 
vd9 nd9 0 3
vg9 ng9 0 2.5
vb9 nb9 0 -1.5
m10 nd10 ng10 0 nb10 ta w=3u l=0.3u 
vd10 nd10 0 3
vg10 ng10 0 2.5
vb10 nb10 0 -1.5
m11 nd11 ng11 0 nb11 ua w=10u l=1u 
vd11 nd11 0 -1
vg11 ng11 0 1.5
vb11 nb11 0 0
m12 nd12 ng12 0 nb12 ta w=10u l=1u 
vd12 nd12 0 -1
vg12 ng12 0 1.5
vb12 nb12 0 0
m13 nd13 ng13 0 nb13 ua w=20u l=1u nf=2 m=3
vd13 nd13 0 3
vg13 ng13 0 1.5
vb13 nb13 0 0
m14 nd14 ng14 0 nb14 ta w=20u l=1u nf=2 m=3
vd14 nd14 0 3
vg14 ng14 0 1.5
vb14 nb14 0 0
m15 nd15 ng15 0 nb15 wa w=10u l=1u 
vd15 nd15 0 3
vg15 ng15 0 1.5
vb15 nb15 0 0
m16 nd16 ng16 0 nb16 ca w=10u l=1u 
vd16 nd16 0 3
vg16 ng16 0 1.5
vb16 nb16 0 0
m17 nd17 ng17 0 nb17 wa w=10u l=1u 
vd17 nd17 0 0.5
vg17 ng17 0 1.5
vb17 nb17 0 -1
m18 nd18 ng18 0 nb18 ca w=10u l=1u 
vd18 nd18 0 0.5
vg18 ng18 0 1.5
vb18 nb18 0 -1
m19 nd19 ng19 0 nb19 wa w=10u l=1u 
vd19 nd19 0 0.5
vg19 ng19 0 1.5
vb19 nb19 0 0.5
m20 nd20 ng20 0 nb20 ca w=10u l=1u 
vd20 nd20 0 0.5
vg20 ng20 0 1.5
vb20 nb20 0 0.5
m21 nd21 ng21 0 nb21 ub w=10u l=1u 
vd21 nd21 0 3
vg21 ng21 0 1.5
vb21 nb21 0 0
m22 nd22 ng22 0 nb22 tb w=10u l=1u 
vd22 nd22 0 3
vg22 ng22 0 1.5
vb22 nb22 0 0
m23 nd23 ng23 0 nb23 ub w=10u l=1u 
vd23 nd23 0 0.5
vg23 ng23 0 1.5
vb23 nb23 0 -1
m24 nd24 ng24 0 nb24 tb w=10u l=1u 
vd24 nd24 0 0.5
vg24 ng24 0 1.5
vb24 nb24 0 -1
m25 nd25 ng25 0 nb25 wb w=10u l=1u 
vd25 nd25 0 3
vg25 ng25 0 1.5
vb25 nb25 0 0
m26 nd26 ng26 0 nb26 cb w=10u l=1u 
vd26 nd26 0 3
vg26 ng26 0 1.5
vb26 nb26 0 0
m27 nd27 ng27 0 nb27 wb w=10u l=1u 
vd27 nd27 0 0.5
vg27 ng27 0 1.5
vb27 nb27 0 -1
m28 nd28 ng28 0 nb28 cb w=10u l=1u 
vd28 nd28 0 0.5
vg28 ng28 0 1.5
vb28 nb28 0 -1
m29 nd29 ng29 0 nb29 ue w=10u l=1u 
vd29 nd29 0 3
vg29 ng29 0 1.5
vb29 nb29 0 0
m30 nd30 ng30 0 nb30 te w=10u l=1u 
vd30 nd30 0 3
vg30 ng30 0 1.5
vb30 nb30 0 0
m31 nd31 ng31 0 nb31 ue w=10u l=1u 
vd31 nd31 0 0.5
vg31 ng31 0 1.5
vb31 nb31 0 0.5
m32 nd32 ng32 0 nb32 te w=10u l=1u 
vd32 nd32 0 0.5
vg32 ng32 0 1.5
vb32 nb32 0 0.5
m33 nd33 ng33 0 nb33 we w=10u l=1u 
vd33 nd33 0 3
vg33 ng33 0 1.5
vb33 nb33 0 0
m34 nd34 ng34 0 nb34 ce w=10u l=1u 
vd34 nd34 0 3
vg34 ng34 0 1.5
vb34 nb34 0 0
m35 nd35 ng35 0 nb35 we w=10u l=1u 
vd35 nd35 0 0.5
vg35 ng35 0 1.5
vb35 nb35 0 0.5
m36 nd36 ng36 0 nb36 ce w=10u l=1u 
vd36 nd36 0 0.5
vg36 ng36 0 1.5
vb36 nb36 0 0.5
m37 nd37 ng37 0 nb37 up w=10u l=1u 
vd37 nd37 0 -3
vg37 ng37 0 -1.5
vb37 nb37 0 0
m38 nd38 ng38 0 nb38 tp w=10u l=1u 
vd38 nd38 0 -3
vg38 ng38 0 -1.5
vb38 nb38 0 0
m39 nd39 ng39 0 nb39 up w=10u l=1u 
vd39 nd39 0 -0.5
vg39 ng39 0 -1.5
vb39 nb39 0 1
m40 nd40 ng40 0 nb40 tp w=10u l=1u 
vd40 nd40 0 -0.5
vg40 ng40 0 -1.5
vb40 nb40 0 1
m41 nd41 ng41 0 nb41 wp w=10u l=1u 
vd41 nd41 0 -3
vg41 ng41 0 -1.5
vb41 nb41 0 0
m42 nd42 ng42 0 nb42 cp w=10u l=1u 
vd42 nd42 0 -3
vg42 ng42 0 -1.5
vb42 nb42 0 0
m43 nd43 ng43 0 nb43 wp w=10u l=1u 
vd43 nd43 0 -0.5
vg43 ng43 0 -1.5
vb43 nb43 0 1
m44 nd44 ng44 0 nb44 cp w=10u l=1u 
vd44 nd44 0 -0.5
vg44 ng44 0 -1.5
vb44 nb44 0 1
m45 nd45 ng45 0 nb45 uv w=10u l=1u 
vd45 nd45 0 3
vg45 ng45 0 1.5
vb45 nb45 0 0
m46 nd46 ng46 0 nb46 tv w=10u l=1u 
vd46 nd46 0 3
vg46 ng46 0 1.5
vb46 nb46 0 0
m47 nd47 ng47 0 nb47 wv w=10u l=1u 
vd47 nd47 0 3
vg47 ng47 0 1.5
vb47 nb47 0 0
m48 nd48 ng48 0 nb48 cv w=10u l=1u 
vd48 nd48 0 3
vg48 ng48 0 1.5
vb48 nb48 0 0
m49 nd49 ng49 0 nb49 uv w=10u l=1u 
vd49 nd49 0 0.5
vg49 ng49 0 1.5
vb49 nb49 0 -1
m50 nd50 ng50 0 nb50 tv w=10u l=1u 
vd50 nd50 0 0.5
vg50 ng50 0 1.5
vb50 nb50 0 -1
m51 nd51 ng51 0 nb51 wv w=10u l=1u 
vd51 nd51 0 0.5
vg51 ng51 0 1.5
vb51 nb51 0 -1
m52 nd52 ng52 0 nb52 cv w=10u l=1u 
vd52 nd52 0 0.5
vg52 ng52 0 1.5
vb52 nb52 0 -1
m53 nd53 ng53 0 nb53 us w=2u l=0.5u sa=0.3u sb=0.9u
vd53 nd53 0 3
vg53 ng53 0 1.5
vb53 nb53 0 0
m54 nd54 ng54 0 nb54 ts w=2u l=0.5u sa=0.3u sb=0.9u
vd54 nd54 0 3
vg54 ng54 0 1.5
vb54 nb54 0 0
m55 nd55 ng55 0 nb55 ws w=2u l=0.5u sa=0.3u sb=0.9u
vd55 nd55 0 3
vg55 ng55 0 1.5
vb55 nb55 0 0
m56 nd56 ng56 0 nb56 cs w=2u l=0.5u sa=0.3u sb=0.9u
vd56 nd56 0 3
vg56 ng56 0 1.5
vb56 nb56 0 0
m57 nd57 ng57 0 nb57 us w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd57 nd57 0 0.5
vg57 ng57 0 1.5
vb57 nb57 0 -1
m58 nd58 ng58 0 nb58 ts w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd58 nd58 0 0.5
vg58 ng58 0 1.5
vb58 nb58 0 -1
m59 nd59 ng59 0 nb59 ws w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd59 nd59 0 0.5
vg59 ng59 0 1.5
vb59 nb59 0 -1
m60 nd60 ng60 0 nb60 cs w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd60 nd60 0 0.5
vg60 ng60 0 1.5
vb60 nb60 0 -1
m61 nd61 ng61 0 nb61 ur w=2u l=0.5u sa=0.3u sb=0.9u
vd61 nd61 0 3
vg61 ng61 0 1.5
vb61 nb61 0 0
m62 nd62 ng62 0 nb62 tr w=2u l=0.5u sa=0.3u sb=0.9u
vd62 nd62 0 3
vg62 ng62 0 1.5
vb62 nb62 0 0
m63 nd63 ng63 0 nb63 wr w=2u l=0.5u sa=0.3u sb=0.9u
vd63 nd63 0 3
vg63 ng63 0 1.5
vb63 nb63 0 0
m64 nd64 ng64 0 nb64 cr w=2u l=0.5u sa=0.3u sb=0.9u
vd64 nd64 0 3
vg64 ng64 0 1.5
vb64 nb64 0 0
m65 nd65 ng65 0 nb65 ur w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd65 nd65 0 0.5
vg65 ng65 0 1.5
vb65 nb65 0 -1
m66 nd66 ng66 0 nb66 tr w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd66 nd66 0 0.5
vg66 ng66 0 1.5
vb66 nb66 0 -1
m67 nd67 ng67 0 nb67 wr w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd67 nd67 0 0.5
vg67 ng67 0 1.5
vb67 nb67 0 -1
m68 nd68 ng68 0 nb68 cr w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd68 nd68 0 0.5
vg68 ng68 0 1.5
vb68 nb68 0 -1
m69 nd69 ng69 0 nb69 un w=10u l=1u 
vd69 nd69 0 3
vg69 ng69 0 1.5
vb69 nb69 0 0
m70 nd70 ng70 0 nb70 tn w=10u l=1u 
vd70 nd70 0 3
vg70 ng70 0 1.5
vb70 nb70 0 0
m71 nd71 ng71 0 nb71 wn w=10u l=1u 
vd71 nd71 0 3
vg71 ng71 0 1.5
vb71 nb71 0 0
m72 nd72 ng72 0 nb72 cn w=10u l=1u 
vd72 nd72 0 3
vg72 ng72 0 1.5
vb72 nb72 0 0
m73 nd73 ng73 0 nb73 un w=10u l=1u 
vd73 nd73 0 0.5
vg73 ng73 0 1.5
vb73 nb73 0 0.5
m74 nd74 ng74 0 nb74 tn w=10u l=1u 
vd74 nd74 0 0.5
vg74 ng74 0 1.5
vb74 nb74 0 0.5
m75 nd75 ng75 0 nb75 wn w=10u l=1u 
vd75 nd75 0 0.5
vg75 ng75 0 1.5
vb75 nb75 0 0.5
m76 nd76 ng76 0 nb76 cn w=10u l=1u 
vd76 nd76 0 0.5
vg76 ng76 0 1.5
vb76 nb76 0 0.5
m77 nd77 ng77 0 nb77 uu w=3u l=0.3u 
vd77 nd77 0 0.5
vg77 ng77 0 1.5
vb77 nb77 0 0
m78 nd78 ng78 0 nb78 tu w=3u l=0.3u 
vd78 nd78 0 0.5
vg78 ng78 0 1.5
vb78 nb78 0 0
m79 nd79 ng79 0 nb79 wu w=3u l=0.3u 
vd79 nd79 0 0.5
vg79 ng79 0 1.5
vb79 nb79 0 0
m80 nd80 ng80 0 nb80 cu w=3u l=0.3u 
vd80 nd80 0 0.5
vg80 ng80 0 1.5
vb80 nb80 0 0
m81 nd81 ng81 0 nb81 uu w=3u l=0.3u 
vd81 nd81 0 3
vg81 ng81 0 2.5
vb81 nb81 0 -1.5
m82 nd82 ng82 0 nb82 tu w=3u l=0.3u 
vd82 nd82 0 3
vg82 ng82 0 2.5
vb82 nb82 0 -1.5
m83 nd83 ng83 0 nb83 wu w=3u l=0.3u 
vd83 nd83 0 3
vg83 ng83 0 2.5
vb83 nb83 0 -1.5
m84 nd84 ng84 0 nb84 cu w=3u l=0.3u 
vd84 nd84 0 3
vg84 ng84 0 2.5
vb84 nb84 0 -1.5
m85 nd85 ng85 0 nb85 uu w=3u l=0.3u 
vd85 nd85 0 0.05
vg85 ng85 0 0.4
vb85 nb85 0 0
m86 nd86 ng86 0 nb86 tu w=3u l=0.3u 
vd86 nd86 0 0.05
vg86 ng86 0 0.4
vb86 nb86 0 0
m87 nd87 ng87 0 nb87 wu w=3u l=0.3u 
vd87 nd87 0 0.05
vg87 ng87 0 0.4
vb87 nb87 0 0
m88 nd88 ng88 0 nb88 cu w=3u l=0.3u 
vd88 nd88 0 0.05
vg88 ng88 0 0.4
vb88 nb88 0 0
m89 nd89 ng89 0 nb89 uo w=10u l=1u 
vd89 nd89 0 0.5
vg89 ng89 0 0.3
vb89 nb89 0 0
m90 nd90 ng90 0 nb90 to w=10u l=1u 
vd90 nd90 0 0.5
vg90 ng90 0 0.3
vb90 nb90 0 0
m91 nd91 ng91 0 nb91 wo w=10u l=1u 
vd91 nd91 0 0.5
vg91 ng91 0 0.3
vb91 nb91 0 0
m92 nd92 ng92 0 nb92 co w=10u l=1u 
vd92 nd92 0 0.5
vg92 ng92 0 0.3
vb92 nb92 0 0
m93 nd93 ng93 0 nb93 uo w=10u l=1u 
vd93 nd93 0 0.5
vg93 ng93 0 1.5
vb93 nb93 0 0
m94 nd94 ng94 0 nb94 to w=10u l=1u 
vd94 nd94 0 0.5
vg94 ng94 0 1.5
vb94 nb94 0 0
m95 nd95 ng95 0 nb95 wo w=10u l=1u 
vd95 nd95 0 0.5
vg95 ng95 0 1.5
vb95 nb95 0 0
m96 nd96 ng96 0 nb96 co w=10u l=1u 
vd96 nd96 0 0.5
vg96 ng96 0 1.5
vb96 nb96 0 0
m97 nd97 ng97 0 nb97 ug w=10u l=1u 
vd97 nd97 0 3
vg97 ng97 0 1.5
vb97 nb97 0 0
m98 nd98 ng98 0 nb98 tg w=10u l=1u 
vd98 nd98 0 3
vg98 ng98 0 1.5
vb98 nb98 0 0
m99 nd99 ng99 0 nb99 wg w=10u l=1u 
vd99 nd99 0 3
vg99 ng99 0 1.5
vb99 nb99 0 0
m100 nd100 ng100 0 nb100 cg w=10u l=1u 
vd100 nd100 0 3
vg100 ng100 0 1.5
vb100 nb100 0 0
m101 nd101 ng101 0 nb101 ug w=10u l=1u 
vd101 nd101 0 0.5
vg101 ng101 0 1.5
vb101 nb101 0 -1
m102 nd102 ng102 0 nb102 tg w=10u l=1u 
vd102 nd102 0 0.5
vg102 ng102 0 1.5
vb102 nb102 0 -1
m103 nd103 ng103 0 nb103 wg w=10u l=1u 
vd103 nd103 0 0.5
vg103 ng103 0 1.5
vb103 nb103 0 -1
m104 nd104 ng104 0 nb104 cg w=10u l=1u 
vd104 nd104 0 0.5
vg104 ng104 0 1.5
vb104 nb104 0 -1
m105 nd105 ng105 0 nb105 uq w=10u l=1u 
vd105 nd105 0 3
vg105 ng105 0 1.5
vb105 nb105 0 0
m106 nd106 ng106 0 nb106 tq w=10u l=1u 
vd106 nd106 0 3
vg106 ng106 0 1.5
vb106 nb106 0 0
m107 nd107 ng107 0 nb107 wq w=10u l=1u 
vd107 nd107 0 3
vg107 ng107 0 1.5
vb107 nb107 0 0
m108 nd108 ng108 0 nb108 cq w=10u l=1u 
vd108 nd108 0 3
vg108 ng108 0 1.5
vb108 nb108 0 0
m109 nd109 ng109 0 nb109 uq w=10u l=1u 
vd109 nd109 0 0.5
vg109 ng109 0 1.5
vb109 nb109 0 -1
m110 nd110 ng110 0 nb110 tq w=10u l=1u 
vd110 nd110 0 0.5
vg110 ng110 0 1.5
vb110 nb110 0 -1
m111 nd111 ng111 0 nb111 wq w=10u l=1u 
vd111 nd111 0 0.5
vg111 ng111 0 1.5
vb111 nb111 0 -1
m112 nd112 ng112 0 nb112 cq w=10u l=1u 
vd112 nd112 0 0.5
vg112 ng112 0 1.5
vb112 nb112 0 -1
m113 nd113 ng113 0 nb113 uw w=10u l=1u 
vd113 nd113 0 3
vg113 ng113 0 1.5
vb113 nb113 0 0
m114 nd114 ng114 0 nb114 tw w=10u l=1u 
vd114 nd114 0 3
vg114 ng114 0 1.5
vb114 nb114 0 0
m115 nd115 ng115 0 nb115 ww w=10u l=1u 
vd115 nd115 0 3
vg115 ng115 0 1.5
vb115 nb115 0 0
m116 nd116 ng116 0 nb116 cw w=10u l=1u 
vd116 nd116 0 3
vg116 ng116 0 1.5
vb116 nb116 0 0
m117 nd117 ng117 0 nb117 ux w=10u l=1u 
vd117 nd117 0 0.5
vg117 ng117 0 1.5
vb117 nb117 0 -1
m118 nd118 ng118 0 nb118 tx w=10u l=1u 
vd118 nd118 0 0.5
vg118 ng118 0 1.5
vb118 nb118 0 -1
m119 nd119 ng119 0 nb119 wx w=10u l=1u 
vd119 nd119 0 0.5
vg119 ng119 0 1.5
vb119 nb119 0 -1
m120 nd120 ng120 0 nb120 cx w=10u l=1u 
vd120 nd120 0 0.5
vg120 ng120 0 1.5
vb120 nb120 0 -1
m121 nd121 ng121 0 nb121 uy w=10u l=1u 
vd121 nd121 0 3
vg121 ng121 0 1.5
vb121 nb121 0 0
m122 nd122 ng122 0 nb122 ty w=10u l=1u 
vd122 nd122 0 3
vg122 ng122 0 1.5
vb122 nb122 0 0
m123 nd123 ng123 0 nb123 wy w=10u l=1u 
vd123 nd123 0 3
vg123 ng123 0 1.5
vb123 nb123 0 0
m124 nd124 ng124 0 nb124 cy w=10u l=1u 
vd124 nd124 0 3
vg124 ng124 0 1.5
vb124 nb124 0 0
m125 nd125 ng125 0 nb125 uz w=10u l=1u 
vd125 nd125 0 3
vg125 ng125 0 1.5
vb125 nb125 0 0
m126 nd126 ng126 0 nb126 tz w=10u l=1u 
vd126 nd126 0 3
vg126 ng126 0 1.5
vb126 nb126 0 0
m127 nd127 ng127 0 nb127 wz w=10u l=1u 
vd127 nd127 0 3
vg127 ng127 0 1.5
vb127 nb127 0 0
m128 nd128 ng128 0 nb128 cz w=10u l=1u 
vd128 nd128 0 3
vg128 ng128 0 1.5
vb128 nb128 0 0
m129 nd129 ng129 0 nb129 uz w=3u l=0.3u 
vd129 nd129 0 3
vg129 ng129 0 2.5
vb129 nb129 0 -1.5
m130 nd130 ng130 0 nb130 tz w=3u l=0.3u 
vd130 nd130 0 3
vg130 ng130 0 2.5
vb130 nb130 0 -1.5
m131 nd131 ng131 0 nb131 wz w=3u l=0.3u 
vd131 nd131 0 3
vg131 ng131 0 2.5
vb131 nb131 0 -1.5
m132 nd132 ng132 0 nb132 cz w=3u l=0.3u 
vd132 nd132 0 3
vg132 ng132 0 2.5
vb132 nb132 0 -1.5
m133 nd133 ng133 0 nb133 uj w=10u l=1u 
vd133 nd133 0 3
vg133 ng133 0 1.5
vb133 nb133 0 0
m134 nd134 ng134 0 nb134 tj w=10u l=1u 
vd134 nd134 0 3
vg134 ng134 0 1.5
vb134 nb134 0 0
m135 nd135 ng135 0 nb135 wj w=10u l=1u 
vd135 nd135 0 3
vg135 ng135 0 1.5
vb135 nb135 0 0
m136 nd136 ng136 0 nb136 cj w=10u l=1u 
vd136 nd136 0 3
vg136 ng136 0 1.5
vb136 nb136 0 0
m137 nd137 ng137 0 nb137 uk w=10u l=1u 
vd137 nd137 0 3
vg137 ng137 0 1.5
vb137 nb137 0 0
m138 nd138 ng138 0 nb138 tk w=10u l=1u 
vd138 nd138 0 3
vg138 ng138 0 1.5
vb138 nb138 0 0
m139 nd139 ng139 0 nb139 wk w=10u l=1u 
vd139 nd139 0 3
vg139 ng139 0 1.5
vb139 nb139 0 0
m140 nd140 ng140 0 nb140 ck w=10u l=1u 
vd140 nd140 0 3
vg140 ng140 0 1.5
vb140 nb140 0 0
m141 nd141 ng141 0 nb141 va w=10u l=1u 
vd141 nd141 0 3
vg141 ng141 0 1.5
vb141 nb141 0 0
m142 nd142 ng142 0 nb142 qa w=10u l=1u 
vd142 nd142 0 3
vg142 ng142 0 1.5
vb142 nb142 0 0
m143 nd143 ng143 0 nb143 va w=10u l=1u 
vd143 nd143 0 0.5
vg143 ng143 0 1.5
vb143 nb143 0 0
m144 nd144 ng144 0 nb144 qa w=10u l=1u 
vd144 nd144 0 0.5
vg144 ng144 0 1.5
vb144 nb144 0 0
m145 nd145 ng145 0 nb145 va w=10u l=1u 
vd145 nd145 0 0.5
vg145 ng145 0 1.5
vb145 nb145 0 -1
m146 nd146 ng146 0 nb146 qa w=10u l=1u 
vd146 nd146 0 0.5
vg146 ng146 0 1.5
vb146 nb146 0 -1
m147 nd147 ng147 0 nb147 va w=10u l=1u 
vd147 nd147 0 0.5
vg147 ng147 0 1.5
vb147 nb147 0 0.5
m148 nd148 ng148 0 nb148 qa w=10u l=1u 
vd148 nd148 0 0.5
vg148 ng148 0 1.5
vb148 nb148 0 0.5
m149 nd149 ng149 0 nb149 va w=3u l=0.3u 
vd149 nd149 0 3
vg149 ng149 0 2.5
vb149 nb149 0 -1.5
m150 nd150 ng150 0 nb150 qa w=3u l=0.3u 
vd150 nd150 0 3
vg150 ng150 0 2.5
vb150 nb150 0 -1.5
m151 nd151 ng151 0 nb151 va w=10u l=1u 
vd151 nd151 0 -1
vg151 ng151 0 1.5
vb151 nb151 0 0
m152 nd152 ng152 0 nb152 qa w=10u l=1u 
vd152 nd152 0 -1
vg152 ng152 0 1.5
vb152 nb152 0 0
m153 nd153 ng153 0 nb153 va w=20u l=1u nf=2 m=3
vd153 nd153 0 3
vg153 ng153 0 1.5
vb153 nb153 0 0
m154 nd154 ng154 0 nb154 qa w=20u l=1u nf=2 m=3
vd154 nd154 0 3
vg154 ng154 0 1.5
vb154 nb154 0 0
m155 nd155 ng155 0 nb155 vb w=10u l=1u 
vd155 nd155 0 3
vg155 ng155 0 1.5
vb155 nb155 0 0
m156 nd156 ng156 0 nb156 qb w=10u l=1u 
vd156 nd156 0 3
vg156 ng156 0 1.5
vb156 nb156 0 0
m157 nd157 ng157 0 nb157 vb w=10u l=1u 
vd157 nd157 0 0.5
vg157 ng157 0 1.5
vb157 nb157 0 -1
m158 nd158 ng158 0 nb158 qb w=10u l=1u 
vd158 nd158 0 0.5
vg158 ng158 0 1.5
vb158 nb158 0 -1
m159 nd159 ng159 0 nb159 ve w=10u l=1u 
vd159 nd159 0 3
vg159 ng159 0 1.5
vb159 nb159 0 0
m160 nd160 ng160 0 nb160 qe w=10u l=1u 
vd160 nd160 0 3
vg160 ng160 0 1.5
vb160 nb160 0 0
m161 nd161 ng161 0 nb161 ve w=10u l=1u 
vd161 nd161 0 0.5
vg161 ng161 0 1.5
vb161 nb161 0 0.5
m162 nd162 ng162 0 nb162 qe w=10u l=1u 
vd162 nd162 0 0.5
vg162 ng162 0 1.5
vb162 nb162 0 0.5
m163 nd163 ng163 0 nb163 vp w=10u l=1u 
vd163 nd163 0 -3
vg163 ng163 0 -1.5
vb163 nb163 0 0
m164 nd164 ng164 0 nb164 qp w=10u l=1u 
vd164 nd164 0 -3
vg164 ng164 0 -1.5
vb164 nb164 0 0
m165 nd165 ng165 0 nb165 vp w=10u l=1u 
vd165 nd165 0 -0.5
vg165 ng165 0 -1.5
vb165 nb165 0 1
m166 nd166 ng166 0 nb166 qp w=10u l=1u 
vd166 nd166 0 -0.5
vg166 ng166 0 -1.5
vb166 nb166 0 1
m167 nd167 ng167 0 nb167 vv w=10u l=1u 
vd167 nd167 0 3
vg167 ng167 0 1.5
vb167 nb167 0 0
m168 nd168 ng168 0 nb168 qv w=10u l=1u 
vd168 nd168 0 3
vg168 ng168 0 1.5
vb168 nb168 0 0
m169 nd169 ng169 0 nb169 vv w=10u l=1u 
vd169 nd169 0 0.5
vg169 ng169 0 1.5
vb169 nb169 0 -1
m170 nd170 ng170 0 nb170 qv w=10u l=1u 
vd170 nd170 0 0.5
vg170 ng170 0 1.5
vb170 nb170 0 -1
m171 nd171 ng171 0 nb171 vn w=10u l=1u 
vd171 nd171 0 3
vg171 ng171 0 1.5
vb171 nb171 0 0
m172 nd172 ng172 0 nb172 qn w=10u l=1u 
vd172 nd172 0 3
vg172 ng172 0 1.5
vb172 nb172 0 0
m173 nd173 ng173 0 nb173 vn w=10u l=1u 
vd173 nd173 0 0.5
vg173 ng173 0 1.5
vb173 nb173 0 0.5
m174 nd174 ng174 0 nb174 qn w=10u l=1u 
vd174 nd174 0 0.5
vg174 ng174 0 1.5
vb174 nb174 0 0.5
m175 nd175 ng175 0 nb175 vg w=10u l=1u 
vd175 nd175 0 3
vg175 ng175 0 1.5
vb175 nb175 0 0
m176 nd176 ng176 0 nb176 qg w=10u l=1u 
vd176 nd176 0 3
vg176 ng176 0 1.5
vb176 nb176 0 0
m177 nd177 ng177 0 nb177 vg w=10u l=1u 
vd177 nd177 0 0.5
vg177 ng177 0 1.5
vb177 nb177 0 -1
m178 nd178 ng178 0 nb178 qg w=10u l=1u 
vd178 nd178 0 0.5
vg178 ng178 0 1.5
vb178 nb178 0 -1
m179 nd179 ng179 0 nb179 vo w=10u l=1u 
vd179 nd179 0 0.5
vg179 ng179 0 0.3
vb179 nb179 0 0
m180 nd180 ng180 0 nb180 qo w=10u l=1u 
vd180 nd180 0 0.5
vg180 ng180 0 0.3
vb180 nb180 0 0
m181 nd181 ng181 0 nb181 vo w=10u l=1u 
vd181 nd181 0 0.5
vg181 ng181 0 1.5
vb181 nb181 0 0
m182 nd182 ng182 0 nb182 qo w=10u l=1u 
vd182 nd182 0 0.5
vg182 ng182 0 1.5
vb182 nb182 0 0
m183 nd183 ng183 0 nb183 vq w=10u l=1u 
vd183 nd183 0 3
vg183 ng183 0 1.5
vb183 nb183 0 0
m184 nd184 ng184 0 nb184 qq w=10u l=1u 
vd184 nd184 0 3
vg184 ng184 0 1.5
vb184 nb184 0 0
m185 nd185 ng185 0 nb185 vq w=10u l=1u 
vd185 nd185 0 0.5
vg185 ng185 0 1.5
vb185 nb185 0 -1
m186 nd186 ng186 0 nb186 qq w=10u l=1u 
vd186 nd186 0 0.5
vg186 ng186 0 1.5
vb186 nb186 0 -1
m187 nd187 ng187 0 nb187 vw w=10u l=1u 
vd187 nd187 0 3
vg187 ng187 0 1.5
vb187 nb187 0 0
m188 nd188 ng188 0 nb188 qw w=10u l=1u 
vd188 nd188 0 3
vg188 ng188 0 1.5
vb188 nb188 0 0
m189 nd189 ng189 0 nb189 vx w=10u l=1u 
vd189 nd189 0 0.5
vg189 ng189 0 1.5
vb189 nb189 0 -1
m190 nd190 ng190 0 nb190 qx w=10u l=1u 
vd190 nd190 0 0.5
vg190 ng190 0 1.5
vb190 nb190 0 -1
m191 nd191 ng191 0 nb191 vz w=10u l=1u 
vd191 nd191 0 3
vg191 ng191 0 1.5
vb191 nb191 0 0
m192 nd192 ng192 0 nb192 qz w=10u l=1u 
vd192 nd192 0 3
vg192 ng192 0 1.5
vb192 nb192 0 0
m193 nd193 ng193 0 nb193 vz w=3u l=0.3u 
vd193 nd193 0 3
vg193 ng193 0 2.5
vb193 nb193 0 -1.5
m194 nd194 ng194 0 nb194 qz w=3u l=0.3u 
vd194 nd194 0 3
vg194 ng194 0 2.5
vb194 nb194 0 -1.5
m195 nd195 ng195 0 nb195 vj w=10u l=1u 
vd195 nd195 0 3
vg195 ng195 0 1.5
vb195 nb195 0 0
m196 nd196 ng196 0 nb196 qj w=10u l=1u 
vd196 nd196 0 3
vg196 ng196 0 1.5
vb196 nb196 0 0
m197 nd197 ng197 0 nb197 vk w=10u l=1u 
vd197 nd197 0 3
vg197 ng197 0 1.5
vb197 nb197 0 0
m198 nd198 ng198 0 nb198 qk w=10u l=1u 
vd198 nd198 0 3
vg198 ng198 0 1.5
vb198 nb198 0 0
m199 nd199 ng199 0 nb199 vu w=3u l=0.3u 
vd199 nd199 0 0.5
vg199 ng199 0 1.5
vb199 nb199 0 0
m200 nd200 ng200 0 nb200 qu w=3u l=0.3u 
vd200 nd200 0 0.5
vg200 ng200 0 1.5
vb200 nb200 0 0
m201 nd201 ng201 0 nb201 vu w=3u l=0.3u 
vd201 nd201 0 3
vg201 ng201 0 2.5
vb201 nb201 0 -1.5
m202 nd202 ng202 0 nb202 qu w=3u l=0.3u 
vd202 nd202 0 3
vg202 ng202 0 2.5
vb202 nb202 0 -1.5
m203 nd203 ng203 0 nb203 vu w=3u l=0.3u 
vd203 nd203 0 0.05
vg203 ng203 0 0.4
vb203 nb203 0 0
m204 nd204 ng204 0 nb204 qu w=3u l=0.3u 
vd204 nd204 0 0.05
vg204 ng204 0 0.4
vb204 nb204 0 0
m205 nd205 ng205 0 nb205 za w=10u l=1u 
vd205 nd205 0 0.05
vg205 ng205 0 0.3
vb205 nb205 0 0
m206 nd206 ng206 0 nb206 zb w=10u l=1u 
vd206 nd206 0 0.05
vg206 ng206 0 0.3
vb206 nb206 0 0
m207 nd207 ng207 0 nb207 zc w=10u l=1u 
vd207 nd207 0 0.05
vg207 ng207 0 0.3
vb207 nb207 0 0
m208 nd208 ng208 0 nb208 za w=10u l=1u 
vd208 nd208 0 0.5
vg208 ng208 0 0.3
vb208 nb208 0 0
m209 nd209 ng209 0 nb209 zb w=10u l=1u 
vd209 nd209 0 0.5
vg209 ng209 0 0.3
vb209 nb209 0 0
m210 nd210 ng210 0 nb210 zc w=10u l=1u 
vd210 nd210 0 0.5
vg210 ng210 0 0.3
vb210 nb210 0 0
m211 nd211 ng211 0 nb211 za w=10u l=1u 
vd211 nd211 0 3
vg211 ng211 0 0.3
vb211 nb211 0 0
m212 nd212 ng212 0 nb212 zb w=10u l=1u 
vd212 nd212 0 3
vg212 ng212 0 0.3
vb212 nb212 0 0
m213 nd213 ng213 0 nb213 zc w=10u l=1u 
vd213 nd213 0 3
vg213 ng213 0 0.3
vb213 nb213 0 0
m214 nd214 ng214 0 nb214 za w=10u l=1u 
vd214 nd214 0 0.5
vg214 ng214 0 1.5
vb214 nb214 0 0
m215 nd215 ng215 0 nb215 zb w=10u l=1u 
vd215 nd215 0 0.5
vg215 ng215 0 1.5
vb215 nb215 0 0
m216 nd216 ng216 0 nb216 zc w=10u l=1u 
vd216 nd216 0 0.5
vg216 ng216 0 1.5
vb216 nb216 0 0
m217 nd217 ng217 0 nb217 za w=10u l=1u 
vd217 nd217 0 0.5
vg217 ng217 0 1.5
vb217 nb217 0 -1
m218 nd218 ng218 0 nb218 zb w=10u l=1u 
vd218 nd218 0 0.5
vg218 ng218 0 1.5
vb218 nb218 0 -1
m219 nd219 ng219 0 nb219 zc w=10u l=1u 
vd219 nd219 0 0.5
vg219 ng219 0 1.5
vb219 nb219 0 -1
m220 nd220 ng220 0 nb220 za w=10u l=1u 
vd220 nd220 0 3
vg220 ng220 0 1.5
vb220 nb220 0 0.5
m221 nd221 ng221 0 nb221 zb w=10u l=1u 
vd221 nd221 0 3
vg221 ng221 0 1.5
vb221 nb221 0 0.5
m222 nd222 ng222 0 nb222 zc w=10u l=1u 
vd222 nd222 0 3
vg222 ng222 0 1.5
vb222 nb222 0 0.5
m223 nd223 ng223 0 nb223 za w=10u l=0.15u 
vd223 nd223 0 0.5
vg223 ng223 0 1.5
vb223 nb223 0 0
m224 nd224 ng224 0 nb224 zb w=10u l=0.15u 
vd224 nd224 0 0.5
vg224 ng224 0 1.5
vb224 nb224 0 0
m225 nd225 ng225 0 nb225 zc w=10u l=0.15u 
vd225 nd225 0 0.5
vg225 ng225 0 1.5
vb225 nb225 0 0
m226 nd226 ng226 0 nb226 xa w=10u l=1u 
vd226 nd226 0 3
vg226 ng226 0 1.5
vb226 nb226 0 -1
m227 nd227 ng227 0 nb227 ca w=10u l=1u 
vd227 nd227 0 3
vg227 ng227 0 1.5
vb227 nb227 0 -1
m228 nd228 ng228 0 nb228 xv w=10u l=1u 
vd228 nd228 0 3
vg228 ng228 0 1.5
vb228 nb228 0 -1
m229 nd229 ng229 0 nb229 cv w=10u l=1u 
vd229 nd229 0 3
vg229 ng229 0 1.5
vb229 nb229 0 -1
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m115[vth] @m115[vgsteff] @m115[vdsat] @m115[vdseff] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m116[vth] @m116[vgsteff] @m116[vdsat] @m116[vdseff] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m117[vth] @m117[vgsteff] @m117[vdsat] @m117[vdseff] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m118[vth] @m118[vgsteff] @m118[vdsat] @m118[vdseff] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m119[vth] @m119[vgsteff] @m119[vdsat] @m119[vdseff] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m120[vth] @m120[vgsteff] @m120[vdsat] @m120[vdseff] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m121[vth] @m121[vgsteff] @m121[vdsat] @m121[vdseff] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m122[vth] @m122[vgsteff] @m122[vdsat] @m122[vdseff] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m123[vth] @m123[vgsteff] @m123[vdsat] @m123[vdseff] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m124[vth] @m124[vgsteff] @m124[vdsat] @m124[vdseff] @m124[id] @m124[gm] @m124[gds] @m124[gmbs] @m125[vth] @m125[vgsteff] @m125[vdsat] @m125[vdseff] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m126[vth] @m126[vgsteff] @m126[vdsat] @m126[vdseff] @m126[id] @m126[gm] @m126[gds] @m126[gmbs] @m127[vth] @m127[vgsteff] @m127[vdsat] @m127[vdseff] @m127[id] @m127[gm] @m127[gds] @m127[gmbs] @m128[vth] @m128[vgsteff] @m128[vdsat] @m128[vdseff] @m128[id] @m128[gm] @m128[gds] @m128[gmbs] @m129[vth] @m129[vgsteff] @m129[vdsat] @m129[vdseff] @m129[id] @m129[gm] @m129[gds] @m129[gmbs] @m130[vth] @m130[vgsteff] @m130[vdsat] @m130[vdseff] @m130[id] @m130[gm] @m130[gds] @m130[gmbs] @m131[vth] @m131[vgsteff] @m131[vdsat] @m131[vdseff] @m131[id] @m131[gm] @m131[gds] @m131[gmbs] @m132[vth] @m132[vgsteff] @m132[vdsat] @m132[vdseff] @m132[id] @m132[gm] @m132[gds] @m132[gmbs] @m133[vth] @m133[vgsteff] @m133[vdsat] @m133[vdseff] @m133[id] @m133[gm] @m133[gds] @m133[gmbs] @m134[vth] @m134[vgsteff] @m134[vdsat] @m134[vdseff] @m134[id] @m134[gm] @m134[gds] @m134[gmbs] @m135[vth] @m135[vgsteff] @m135[vdsat] @m135[vdseff] @m135[id] @m135[gm] @m135[gds] @m135[gmbs] @m136[vth] @m136[vgsteff] @m136[vdsat] @m136[vdseff] @m136[id] @m136[gm] @m136[gds] @m136[gmbs] @m137[vth] @m137[vgsteff] @m137[vdsat] @m137[vdseff] @m137[id] @m137[gm] @m137[gds] @m137[gmbs] @m138[vth] @m138[vgsteff] @m138[vdsat] @m138[vdseff] @m138[id] @m138[gm] @m138[gds] @m138[gmbs] @m139[vth] @m139[vgsteff] @m139[vdsat] @m139[vdseff] @m139[id] @m139[gm] @m139[gds] @m139[gmbs] @m140[vth] @m140[vgsteff] @m140[vdsat] @m140[vdseff] @m140[id] @m140[gm] @m140[gds] @m140[gmbs] @m141[vth] @m141[vgsteff] @m141[vdsat] @m141[vdseff] @m141[id] @m141[gm] @m141[gds] @m141[gmbs] @m142[vth] @m142[vgsteff] @m142[vdsat] @m142[vdseff] @m142[id] @m142[gm] @m142[gds] @m142[gmbs] @m143[vth] @m143[vgsteff] @m143[vdsat] @m143[vdseff] @m143[id] @m143[gm] @m143[gds] @m143[gmbs] @m144[vth] @m144[vgsteff] @m144[vdsat] @m144[vdseff] @m144[id] @m144[gm] @m144[gds] @m144[gmbs] @m145[vth] @m145[vgsteff] @m145[vdsat] @m145[vdseff] @m145[id] @m145[gm] @m145[gds] @m145[gmbs] @m146[vth] @m146[vgsteff] @m146[vdsat] @m146[vdseff] @m146[id] @m146[gm] @m146[gds] @m146[gmbs] @m147[vth] @m147[vgsteff] @m147[vdsat] @m147[vdseff] @m147[id] @m147[gm] @m147[gds] @m147[gmbs] @m148[vth] @m148[vgsteff] @m148[vdsat] @m148[vdseff] @m148[id] @m148[gm] @m148[gds] @m148[gmbs] @m149[vth] @m149[vgsteff] @m149[vdsat] @m149[vdseff] @m149[id] @m149[gm] @m149[gds] @m149[gmbs] @m150[vth] @m150[vgsteff] @m150[vdsat] @m150[vdseff] @m150[id] @m150[gm] @m150[gds] @m150[gmbs] @m151[vth] @m151[vgsteff] @m151[vdsat] @m151[vdseff] @m151[id] @m151[gm] @m151[gds] @m151[gmbs] @m152[vth] @m152[vgsteff] @m152[vdsat] @m152[vdseff] @m152[id] @m152[gm] @m152[gds] @m152[gmbs] @m153[vth] @m153[vgsteff] @m153[vdsat] @m153[vdseff] @m153[id] @m153[gm] @m153[gds] @m153[gmbs] @m154[vth] @m154[vgsteff] @m154[vdsat] @m154[vdseff] @m154[id] @m154[gm] @m154[gds] @m154[gmbs] @m155[vth] @m155[vgsteff] @m155[vdsat] @m155[vdseff] @m155[id] @m155[gm] @m155[gds] @m155[gmbs] @m156[vth] @m156[vgsteff] @m156[vdsat] @m156[vdseff] @m156[id] @m156[gm] @m156[gds] @m156[gmbs] @m157[vth] @m157[vgsteff] @m157[vdsat] @m157[vdseff] @m157[id] @m157[gm] @m157[gds] @m157[gmbs] @m158[vth] @m158[vgsteff] @m158[vdsat] @m158[vdseff] @m158[id] @m158[gm] @m158[gds] @m158[gmbs] @m159[vth] @m159[vgsteff] @m159[vdsat] @m159[vdseff] @m159[id] @m159[gm] @m159[gds] @m159[gmbs] @m160[vth] @m160[vgsteff] @m160[vdsat] @m160[vdseff] @m160[id] @m160[gm] @m160[gds] @m160[gmbs] @m161[vth] @m161[vgsteff] @m161[vdsat] @m161[vdseff] @m161[id] @m161[gm] @m161[gds] @m161[gmbs] @m162[vth] @m162[vgsteff] @m162[vdsat] @m162[vdseff] @m162[id] @m162[gm] @m162[gds] @m162[gmbs] @m163[vth] @m163[vgsteff] @m163[vdsat] @m163[vdseff] @m163[id] @m163[gm] @m163[gds] @m163[gmbs] @m164[vth] @m164[vgsteff] @m164[vdsat] @m164[vdseff] @m164[id] @m164[gm] @m164[gds] @m164[gmbs] @m165[vth] @m165[vgsteff] @m165[vdsat] @m165[vdseff] @m165[id] @m165[gm] @m165[gds] @m165[gmbs] @m166[vth] @m166[vgsteff] @m166[vdsat] @m166[vdseff] @m166[id] @m166[gm] @m166[gds] @m166[gmbs] @m167[vth] @m167[vgsteff] @m167[vdsat] @m167[vdseff] @m167[id] @m167[gm] @m167[gds] @m167[gmbs] @m168[vth] @m168[vgsteff] @m168[vdsat] @m168[vdseff] @m168[id] @m168[gm] @m168[gds] @m168[gmbs] @m169[vth] @m169[vgsteff] @m169[vdsat] @m169[vdseff] @m169[id] @m169[gm] @m169[gds] @m169[gmbs] @m170[vth] @m170[vgsteff] @m170[vdsat] @m170[vdseff] @m170[id] @m170[gm] @m170[gds] @m170[gmbs] @m171[vth] @m171[vgsteff] @m171[vdsat] @m171[vdseff] @m171[id] @m171[gm] @m171[gds] @m171[gmbs] @m172[vth] @m172[vgsteff] @m172[vdsat] @m172[vdseff] @m172[id] @m172[gm] @m172[gds] @m172[gmbs] @m173[vth] @m173[vgsteff] @m173[vdsat] @m173[vdseff] @m173[id] @m173[gm] @m173[gds] @m173[gmbs] @m174[vth] @m174[vgsteff] @m174[vdsat] @m174[vdseff] @m174[id] @m174[gm] @m174[gds] @m174[gmbs] @m175[vth] @m175[vgsteff] @m175[vdsat] @m175[vdseff] @m175[id] @m175[gm] @m175[gds] @m175[gmbs] @m176[vth] @m176[vgsteff] @m176[vdsat] @m176[vdseff] @m176[id] @m176[gm] @m176[gds] @m176[gmbs] @m177[vth] @m177[vgsteff] @m177[vdsat] @m177[vdseff] @m177[id] @m177[gm] @m177[gds] @m177[gmbs] @m178[vth] @m178[vgsteff] @m178[vdsat] @m178[vdseff] @m178[id] @m178[gm] @m178[gds] @m178[gmbs] @m179[vth] @m179[vgsteff] @m179[vdsat] @m179[vdseff] @m179[id] @m179[gm] @m179[gds] @m179[gmbs] @m180[vth] @m180[vgsteff] @m180[vdsat] @m180[vdseff] @m180[id] @m180[gm] @m180[gds] @m180[gmbs] @m181[vth] @m181[vgsteff] @m181[vdsat] @m181[vdseff] @m181[id] @m181[gm] @m181[gds] @m181[gmbs] @m182[vth] @m182[vgsteff] @m182[vdsat] @m182[vdseff] @m182[id] @m182[gm] @m182[gds] @m182[gmbs] @m183[vth] @m183[vgsteff] @m183[vdsat] @m183[vdseff] @m183[id] @m183[gm] @m183[gds] @m183[gmbs] @m184[vth] @m184[vgsteff] @m184[vdsat] @m184[vdseff] @m184[id] @m184[gm] @m184[gds] @m184[gmbs] @m185[vth] @m185[vgsteff] @m185[vdsat] @m185[vdseff] @m185[id] @m185[gm] @m185[gds] @m185[gmbs] @m186[vth] @m186[vgsteff] @m186[vdsat] @m186[vdseff] @m186[id] @m186[gm] @m186[gds] @m186[gmbs] @m187[vth] @m187[vgsteff] @m187[vdsat] @m187[vdseff] @m187[id] @m187[gm] @m187[gds] @m187[gmbs] @m188[vth] @m188[vgsteff] @m188[vdsat] @m188[vdseff] @m188[id] @m188[gm] @m188[gds] @m188[gmbs] @m189[vth] @m189[vgsteff] @m189[vdsat] @m189[vdseff] @m189[id] @m189[gm] @m189[gds] @m189[gmbs] @m190[vth] @m190[vgsteff] @m190[vdsat] @m190[vdseff] @m190[id] @m190[gm] @m190[gds] @m190[gmbs] @m191[vth] @m191[vgsteff] @m191[vdsat] @m191[vdseff] @m191[id] @m191[gm] @m191[gds] @m191[gmbs] @m192[vth] @m192[vgsteff] @m192[vdsat] @m192[vdseff] @m192[id] @m192[gm] @m192[gds] @m192[gmbs] @m193[vth] @m193[vgsteff] @m193[vdsat] @m193[vdseff] @m193[id] @m193[gm] @m193[gds] @m193[gmbs] @m194[vth] @m194[vgsteff] @m194[vdsat] @m194[vdseff] @m194[id] @m194[gm] @m194[gds] @m194[gmbs] @m195[vth] @m195[vgsteff] @m195[vdsat] @m195[vdseff] @m195[id] @m195[gm] @m195[gds] @m195[gmbs] @m196[vth] @m196[vgsteff] @m196[vdsat] @m196[vdseff] @m196[id] @m196[gm] @m196[gds] @m196[gmbs] @m197[vth] @m197[vgsteff] @m197[vdsat] @m197[vdseff] @m197[id] @m197[gm] @m197[gds] @m197[gmbs] @m198[vth] @m198[vgsteff] @m198[vdsat] @m198[vdseff] @m198[id] @m198[gm] @m198[gds] @m198[gmbs] @m199[vth] @m199[vgsteff] @m199[vdsat] @m199[vdseff] @m199[id] @m199[gm] @m199[gds] @m199[gmbs] @m200[vth] @m200[vgsteff] @m200[vdsat] @m200[vdseff] @m200[id] @m200[gm] @m200[gds] @m200[gmbs] @m201[vth] @m201[vgsteff] @m201[vdsat] @m201[vdseff] @m201[id] @m201[gm] @m201[gds] @m201[gmbs] @m202[vth] @m202[vgsteff] @m202[vdsat] @m202[vdseff] @m202[id] @m202[gm] @m202[gds] @m202[gmbs] @m203[vth] @m203[vgsteff] @m203[vdsat] @m203[vdseff] @m203[id] @m203[gm] @m203[gds] @m203[gmbs] @m204[vth] @m204[vgsteff] @m204[vdsat] @m204[vdseff] @m204[id] @m204[gm] @m204[gds] @m204[gmbs] @m205[vth] @m205[vgsteff] @m205[vdsat] @m205[vdseff] @m205[id] @m205[gm] @m205[gds] @m205[gmbs] @m206[vth] @m206[vgsteff] @m206[vdsat] @m206[vdseff] @m206[id] @m206[gm] @m206[gds] @m206[gmbs] @m207[vth] @m207[vgsteff] @m207[vdsat] @m207[vdseff] @m207[id] @m207[gm] @m207[gds] @m207[gmbs] @m208[vth] @m208[vgsteff] @m208[vdsat] @m208[vdseff] @m208[id] @m208[gm] @m208[gds] @m208[gmbs] @m209[vth] @m209[vgsteff] @m209[vdsat] @m209[vdseff] @m209[id] @m209[gm] @m209[gds] @m209[gmbs] @m210[vth] @m210[vgsteff] @m210[vdsat] @m210[vdseff] @m210[id] @m210[gm] @m210[gds] @m210[gmbs] @m211[vth] @m211[vgsteff] @m211[vdsat] @m211[vdseff] @m211[id] @m211[gm] @m211[gds] @m211[gmbs] @m212[vth] @m212[vgsteff] @m212[vdsat] @m212[vdseff] @m212[id] @m212[gm] @m212[gds] @m212[gmbs] @m213[vth] @m213[vgsteff] @m213[vdsat] @m213[vdseff] @m213[id] @m213[gm] @m213[gds] @m213[gmbs] @m214[vth] @m214[vgsteff] @m214[vdsat] @m214[vdseff] @m214[id] @m214[gm] @m214[gds] @m214[gmbs] @m215[vth] @m215[vgsteff] @m215[vdsat] @m215[vdseff] @m215[id] @m215[gm] @m215[gds] @m215[gmbs] @m216[vth] @m216[vgsteff] @m216[vdsat] @m216[vdseff] @m216[id] @m216[gm] @m216[gds] @m216[gmbs] @m217[vth] @m217[vgsteff] @m217[vdsat] @m217[vdseff] @m217[id] @m217[gm] @m217[gds] @m217[gmbs] @m218[vth] @m218[vgsteff] @m218[vdsat] @m218[vdseff] @m218[id] @m218[gm] @m218[gds] @m218[gmbs] @m219[vth] @m219[vgsteff] @m219[vdsat] @m219[vdseff] @m219[id] @m219[gm] @m219[gds] @m219[gmbs] @m220[vth] @m220[vgsteff] @m220[vdsat] @m220[vdseff] @m220[id] @m220[gm] @m220[gds] @m220[gmbs] @m221[vth] @m221[vgsteff] @m221[vdsat] @m221[vdseff] @m221[id] @m221[gm] @m221[gds] @m221[gmbs] @m222[vth] @m222[vgsteff] @m222[vdsat] @m222[vdseff] @m222[id] @m222[gm] @m222[gds] @m222[gmbs] @m223[vth] @m223[vgsteff] @m223[vdsat] @m223[vdseff] @m223[id] @m223[gm] @m223[gds] @m223[gmbs] @m224[vth] @m224[vgsteff] @m224[vdsat] @m224[vdseff] @m224[id] @m224[gm] @m224[gds] @m224[gmbs] @m225[vth] @m225[vgsteff] @m225[vdsat] @m225[vdseff] @m225[id] @m225[gm] @m225[gds] @m225[gmbs] @m226[vth] @m226[vgsteff] @m226[vdsat] @m226[vdseff] @m226[id] @m226[gm] @m226[gds] @m226[gmbs] @m227[vth] @m227[vgsteff] @m227[vdsat] @m227[vdseff] @m227[id] @m227[gm] @m227[gds] @m227[gmbs] @m228[vth] @m228[vgsteff] @m228[vdsat] @m228[vdseff] @m228[id] @m228[gm] @m228[gds] @m228[gmbs] @m229[vth] @m229[vgsteff] @m229[vdsat] @m229[vdseff] @m229[id] @m229[gm] @m229[gds] @m229[gmbs]
* reltol: 2e-4
.op
.end
