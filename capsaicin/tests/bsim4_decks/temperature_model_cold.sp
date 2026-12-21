* BSIM4.5.0 temperature model `tempmod = 1` (12.2.6 to 12.2.10, 12.3.2, 12.4.7 to 12.4.12) at -40 C.
* Each law the selector changes is a factor on the card's value, `1 + x1 (T - Tnom)` for `ua`, `ub`, `uc`,
* `ud` and each series resistance and `1 - at (T - Tnom)` for the velocity, with the difference from the
* card's `tnom` in kelvin; `tempmod = 0` adds the coefficient times `T/Tnom - 1`. Every `t` card writes
* `tempmod = 1`, and its `c` card is the `tempmod = 0` card the laws predict: each value carries its factor
* and each coefficient is zero. The oracle prints the two alike to the last digit. `ta`: every coefficient
* at once on the internal resistances, with the gate, body and width dependence and impact ionisation;
* `tb`: `mobmod = 1`; `te`: the external resistances of `rdsmod = 1`; `tp`: a p-channel card at the mirrored
* biases; `tv`: the 4.6 line; `ts`: the stress effect, whose own laws the selector leaves alone, beside
* the control the temperature laws predict; `tn`: a card whose `tnom` is 25 C; `tg`: negative coefficients;
* `tq`, `tw`, `tx`, `ty`, `tz`, `tj` and `tk`: `ua1`, `ub1`, `uc1`, `ud1`, `at`, `prt` on the internal and
* `prt` on the external resistances alone. `tr` and `cr`, `tu` and `cu` are the same card at both settings
* of the selector, the stress card and a card with the users of the thermal voltage, with every
* coefficient at zero: the selector then moves nothing. `to` writes `tvoff = 0.01` at `tempmod = 1`, and
* `co` is the card without `tvoff` whose `voff` carries the factor of (12.1.3).
* A copy of `temperature_model.sp` at -40 C, 67 K below the `tnom` of the cards, where the factor is
* `1 - 67 x1` on the coefficients and the resistances and `1 + 67 at` on the velocity.
.temp -40
.model ta nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0
.model ca nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 prwg=0.5 prwb=0.2 wr=1.2 alpha0=1e-06 beta0=10.0 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=85360.0 at=0.0 rdsw=173.2 rdswmin=86.6 prt=0.0
.model tb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 mobmod=1
.model cb nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 mobmod=1 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=85360.0 at=0.0 rdsw=173.2 rdswmin=86.6 prt=0.0
.model te nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model ce nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 prwg=0.5 prwb=0.2 rdsmod=1 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=85360.0 at=0.0 rdsw=0.0 rdswmin=0.0 rsw=86.6 rdw=259.8 rswmin=86.6 rdwmin=129.9 prt=0.0
.model tp pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model cp pmos vth0=-0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=85360.0 at=0.0 rdsw=173.2 rdswmin=86.6 prt=0.0
.model tv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0.0 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002
.model cv nmos vth0=0.3 level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=0.0 ud1=0.0 vsat=85360.0 at=0.0 rdsw=173.2 rdswmin=86.6 prt=0.0
.model ts nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model cs nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=85360.0 at=0.0 rdsw=173.2 rdswmin=86.6 prt=0.0
.model tr nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model cr nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 ku0=1e-07 kvsat=0.8 kvth0=2e-08 tku0=0.01 saref=1.04e-06 sbref=1.04e-06
.model tn nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.002 tnom=25.0
.model cn nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 tnom=25.0 ua=9.99999999935e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.9999999998699997e-11 uc1=0.0 ud=1.999999999999961e-15 ud1=0.0 vsat=85200.0 at=0.0 rdsw=174.0 rdswmin=87.0 prt=0.0
.model tu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pvag=0.1 pscbe1=200000.0 pscbe2=1e-09 ags=0.3 keta=-0.1 b0=1e-07 b1=2e-07 a0=0.8 lpe0=2e-08 lpeb=1e-08 dvt0=1.5 dvt1=0.5 dvt2=0.5 eta0=0.1 dsub=0.5 k3=1.0 k3b=2.0 w0=1e-06
.model cu nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 kt1=-0.11 kt1l=2e-08 kt2=0.022 ute=-1.5 voff=-0.12 voffl=3e-08 tvoff=0.0 nfactor=1.5 minv=0.3 cit=0.0002 cdsc=0.0005 cdscd=0.0002 cdscb=0.0001 dvtp0=5e-08 dvtp1=0.5 ngate=3e+20 alpha0=1e-06 beta0=10.0 pdits=0.05 pditsd=0.04 pditsl=1e-06 fprout=0.3 pclm=0.5 pdiblc1=1.0 pdiblc2=0.001 pvag=0.1 pscbe1=200000.0 pscbe2=1e-09 ags=0.3 keta=-0.1 b0=1e-07 b1=2e-07 a0=0.8 lpe0=2e-08 lpeb=1e-08 dvt0=1.5 dvt1=0.5 dvt2=0.5 eta0=0.1 dsub=0.5 k3=1.0 k3b=2.0 w0=1e-06
.model to nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.12 tvoff=0.01 nfactor=1.5 minv=0.3
.model co nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0 voff=-0.039599999999999996 tvoff=0.0 nfactor=1.5 minv=0.3
.model tg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=-1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=80000.0 at=-0.001 rdsw=200.0 rdswmin=100.0 prt=-0.002
.model cg nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1.000000000067e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=74640.0 at=0.0 rdsw=226.79999999999998 rdswmin=113.39999999999999 prt=0.0
.model tq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cq nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=9.999999999330001e-11 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tw nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cw nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tx nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cx nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-1.999999999866e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model ty nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=3e-16 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cy nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=1.99999999999996e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.001 rdsw=200.0 rdswmin=100.0 prt=0.0
.model cz nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=85360.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.0
.model tj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=200.0 rdswmin=100.0 prt=0.002
.model cj nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=173.2 rdswmin=86.6 prt=0.0
.model tk nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 prt=0.002 prwg=0.5 prwb=0.2 rdsmod=1 rsw=100.0 rdw=300.0 rswmin=100.0 rdwmin=150.0
.model ck nmos vth0=0.3 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 pscbe1=1e8 pscbe2=0 a1=0 a2=1 delta=0.01 paramchk=0 tempmod=0 prwg=0.5 prwb=0.2 rdsmod=1 ua=1e-10 ua1=0.0 ub=5e-19 ub1=0.0 uc=-2e-11 uc1=0.0 ud=2e-15 ud1=0.0 vsat=80000.0 at=0.0 rdsw=0.0 rdswmin=0.0 rsw=86.6 rdw=259.8 rswmin=86.6 rdwmin=129.9 prt=0.0
m1 d1 g1 0 b1 ta w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 ta w=10u l=1u
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 ta w=10u l=1u
vd3 d3 0 0.5
vg3 g3 0 1.5
vb3 b3 0 -1
m4 d4 g4 0 b4 ta w=10u l=1u
vd4 d4 0 0.5
vg4 g4 0 1.5
vb4 b4 0 0.5
m5 d5 g5 0 b5 ta w=3u l=0.3u
vd5 d5 0 3
vg5 g5 0 2.5
vb5 b5 0 -1.5
m6 d6 g6 0 b6 ta w=10u l=1u
vd6 d6 0 -1
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 ta w=20u l=1u nf=2 m=3
vd7 d7 0 3
vg7 g7 0 1.5
vb7 b7 0 0
m8 d8 g8 0 b8 ca w=10u l=1u
vd8 d8 0 3
vg8 g8 0 1.5
vb8 b8 0 0
m9 d9 g9 0 b9 ca w=10u l=1u
vd9 d9 0 0.5
vg9 g9 0 1.5
vb9 b9 0 -1
m10 d10 g10 0 b10 ca w=10u l=1u
vd10 d10 0 0.5
vg10 g10 0 1.5
vb10 b10 0 0.5
m11 d11 g11 0 b11 tb w=10u l=1u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 0
m12 d12 g12 0 b12 tb w=10u l=1u
vd12 d12 0 0.5
vg12 g12 0 1.5
vb12 b12 0 -1
m13 d13 g13 0 b13 cb w=10u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 cb w=10u l=1u
vd14 d14 0 0.5
vg14 g14 0 1.5
vb14 b14 0 -1
m15 d15 g15 0 b15 te w=10u l=1u
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 te w=10u l=1u
vd16 d16 0 0.5
vg16 g16 0 1.5
vb16 b16 0 0.5
m17 d17 g17 0 b17 ce w=10u l=1u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 ce w=10u l=1u
vd18 d18 0 0.5
vg18 g18 0 1.5
vb18 b18 0 0.5
m19 d19 g19 0 b19 tp w=10u l=1u
vd19 d19 0 -3
vg19 g19 0 -1.5
vb19 b19 0 0
m20 d20 g20 0 b20 tp w=10u l=1u
vd20 d20 0 -0.5
vg20 g20 0 -1.5
vb20 b20 0 1
m21 d21 g21 0 b21 cp w=10u l=1u
vd21 d21 0 -3
vg21 g21 0 -1.5
vb21 b21 0 0
m22 d22 g22 0 b22 cp w=10u l=1u
vd22 d22 0 -0.5
vg22 g22 0 -1.5
vb22 b22 0 1
m23 d23 g23 0 b23 tv w=10u l=1u
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 0
m24 d24 g24 0 b24 cv w=10u l=1u
vd24 d24 0 3
vg24 g24 0 1.5
vb24 b24 0 0
m25 d25 g25 0 b25 tv w=10u l=1u
vd25 d25 0 0.5
vg25 g25 0 1.5
vb25 b25 0 -1
m26 d26 g26 0 b26 cv w=10u l=1u
vd26 d26 0 0.5
vg26 g26 0 1.5
vb26 b26 0 -1
m27 d27 g27 0 b27 ts w=2u l=0.5u sa=0.3u sb=0.9u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 0
m28 d28 g28 0 b28 cs w=2u l=0.5u sa=0.3u sb=0.9u
vd28 d28 0 3
vg28 g28 0 1.5
vb28 b28 0 0
m29 d29 g29 0 b29 ts w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd29 d29 0 0.5
vg29 g29 0 1.5
vb29 b29 0 -1
m30 d30 g30 0 b30 cs w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd30 d30 0 0.5
vg30 g30 0 1.5
vb30 b30 0 -1
m31 d31 g31 0 b31 tr w=2u l=0.5u sa=0.3u sb=0.9u
vd31 d31 0 3
vg31 g31 0 1.5
vb31 b31 0 0
m32 d32 g32 0 b32 cr w=2u l=0.5u sa=0.3u sb=0.9u
vd32 d32 0 3
vg32 g32 0 1.5
vb32 b32 0 0
m33 d33 g33 0 b33 tr w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd33 d33 0 0.5
vg33 g33 0 1.5
vb33 b33 0 -1
m34 d34 g34 0 b34 cr w=1u l=0.15u sa=0.2u sb=0.5u nf=2 sd=0.5u
vd34 d34 0 0.5
vg34 g34 0 1.5
vb34 b34 0 -1
m35 d35 g35 0 b35 tn w=10u l=1u
vd35 d35 0 3
vg35 g35 0 1.5
vb35 b35 0 0
m36 d36 g36 0 b36 cn w=10u l=1u
vd36 d36 0 3
vg36 g36 0 1.5
vb36 b36 0 0
m37 d37 g37 0 b37 tn w=10u l=1u
vd37 d37 0 0.5
vg37 g37 0 1.5
vb37 b37 0 0.5
m38 d38 g38 0 b38 cn w=10u l=1u
vd38 d38 0 0.5
vg38 g38 0 1.5
vb38 b38 0 0.5
m39 d39 g39 0 b39 tu w=3u l=0.3u
vd39 d39 0 0.5
vg39 g39 0 1.5
vb39 b39 0 0
m40 d40 g40 0 b40 cu w=3u l=0.3u
vd40 d40 0 0.5
vg40 g40 0 1.5
vb40 b40 0 0
m41 d41 g41 0 b41 tu w=3u l=0.3u
vd41 d41 0 3
vg41 g41 0 2.5
vb41 b41 0 -1.5
m42 d42 g42 0 b42 cu w=3u l=0.3u
vd42 d42 0 3
vg42 g42 0 2.5
vb42 b42 0 -1.5
m43 d43 g43 0 b43 tu w=3u l=0.3u
vd43 d43 0 0.05
vg43 g43 0 0.4
vb43 b43 0 0
m44 d44 g44 0 b44 cu w=3u l=0.3u
vd44 d44 0 0.05
vg44 g44 0 0.4
vb44 b44 0 0
m45 d45 g45 0 b45 to w=10u l=1u
vd45 d45 0 0.5
vg45 g45 0 0.3
vb45 b45 0 0
m46 d46 g46 0 b46 co w=10u l=1u
vd46 d46 0 0.5
vg46 g46 0 0.3
vb46 b46 0 0
m47 d47 g47 0 b47 to w=10u l=1u
vd47 d47 0 0.5
vg47 g47 0 1.5
vb47 b47 0 0
m48 d48 g48 0 b48 co w=10u l=1u
vd48 d48 0 0.5
vg48 g48 0 1.5
vb48 b48 0 0
m49 d49 g49 0 b49 tg w=10u l=1u
vd49 d49 0 3
vg49 g49 0 1.5
vb49 b49 0 0
m50 d50 g50 0 b50 cg w=10u l=1u
vd50 d50 0 3
vg50 g50 0 1.5
vb50 b50 0 0
m51 d51 g51 0 b51 tg w=10u l=1u
vd51 d51 0 0.5
vg51 g51 0 1.5
vb51 b51 0 -1
m52 d52 g52 0 b52 cg w=10u l=1u
vd52 d52 0 0.5
vg52 g52 0 1.5
vb52 b52 0 -1
m53 d53 g53 0 b53 tq w=10u l=1u
vd53 d53 0 3
vg53 g53 0 1.5
vb53 b53 0 0
m54 d54 g54 0 b54 cq w=10u l=1u
vd54 d54 0 3
vg54 g54 0 1.5
vb54 b54 0 0
m55 d55 g55 0 b55 tq w=10u l=1u
vd55 d55 0 0.5
vg55 g55 0 1.5
vb55 b55 0 -1
m56 d56 g56 0 b56 cq w=10u l=1u
vd56 d56 0 0.5
vg56 g56 0 1.5
vb56 b56 0 -1
m57 d57 g57 0 b57 tw w=10u l=1u
vd57 d57 0 3
vg57 g57 0 1.5
vb57 b57 0 0
m58 d58 g58 0 b58 cw w=10u l=1u
vd58 d58 0 3
vg58 g58 0 1.5
vb58 b58 0 0
m59 d59 g59 0 b59 tx w=10u l=1u
vd59 d59 0 0.5
vg59 g59 0 1.5
vb59 b59 0 -1
m60 d60 g60 0 b60 cx w=10u l=1u
vd60 d60 0 0.5
vg60 g60 0 1.5
vb60 b60 0 -1
m61 d61 g61 0 b61 ty w=10u l=1u
vd61 d61 0 3
vg61 g61 0 1.5
vb61 b61 0 0
m62 d62 g62 0 b62 cy w=10u l=1u
vd62 d62 0 3
vg62 g62 0 1.5
vb62 b62 0 0
m63 d63 g63 0 b63 tz w=10u l=1u
vd63 d63 0 3
vg63 g63 0 1.5
vb63 b63 0 0
m64 d64 g64 0 b64 cz w=10u l=1u
vd64 d64 0 3
vg64 g64 0 1.5
vb64 b64 0 0
m65 d65 g65 0 b65 tz w=3u l=0.3u
vd65 d65 0 3
vg65 g65 0 2.5
vb65 b65 0 -1.5
m66 d66 g66 0 b66 cz w=3u l=0.3u
vd66 d66 0 3
vg66 g66 0 2.5
vb66 b66 0 -1.5
m67 d67 g67 0 b67 tj w=10u l=1u
vd67 d67 0 3
vg67 g67 0 1.5
vb67 b67 0 0
m68 d68 g68 0 b68 cj w=10u l=1u
vd68 d68 0 3
vg68 g68 0 1.5
vb68 b68 0 0
m69 d69 g69 0 b69 tk w=10u l=1u
vd69 d69 0 3
vg69 g69 0 1.5
vb69 b69 0 0
m70 d70 g70 0 b70 ck w=10u l=1u
vd70 d70 0 3
vg70 g70 0 1.5
vb70 b70 0 0
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[isub] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[isub] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[isub] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[isub] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m39[isub] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m40[isub] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m41[isub] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m42[isub] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs]
* reltol: 2e-4
.op
.end
