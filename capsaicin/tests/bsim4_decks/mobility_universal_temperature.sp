* BSIM4 mobMod = 2, the universal mobility model (5.2.6), as the oracle computes it, at 125 C: the
* degradation is (ua + uc Vbseff) Eeff^eu with Eeff = (Vgsteff + C0 (VTH0 - VFB - Phi_s)) / Toxe,
* C0 = 2 for NMOS and 2.5 for PMOS; the flat-band term is floored at zero, VTH0 is the threshold the
* stress shifts and VFB the flat-band voltage, given or following VTH0 (Note 4 of Appendix A). The pocket
* factor f(Leff) (5.2.7) scales u0. Both releases omit ub. BSIM4.5 ignores ud. The BSIM4.6 cards here use
* ud = 0. See mobility_ud_46.sp for nonzero ud. An omitted ua takes 1e-15, uc and uc1 the
* defaults of mobMod = 0, and eu 1.67 on an NMOS card and 1.0 on a PMOS one. m0c is the mobMod = 0 card
* of the same degradation at its bias: it prints the current of m1 and not its gm, which carries the
* slope of the exponent. Cards of both polarity and both lines.
* Away from tnom the cards write ua1 = 0 and uc1 = 0: the manual's defaults, 1e-9 and -5.6e-11,
* bury a ua of 1e-15 at mobMod = 2. `dfl1` keeps the default ua1; `tmp` writes its own ua1 and uc1;
* `tmp1` and `tm1u` select tempmod = 1 beside the tempmod = 0 controls with the coefficients folded in.
.temp 125
.model m0c nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 ua=5.694977850856582e-10 ub=0 ud=0 vth0=0.3 uc=0 ua1=0 uc1=0
.model base nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model dflt nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua1=0 uc1=0
.model wrt nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=-4.65e-11 ub=1e-19 ud=1e14 ua1=0 uc1=0
.model inr nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=1e-18 ud=1e14 ua1=0 uc1=0
.model zro nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=0 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model eu0 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 eu=0 ua1=0 uc1=0
.model eu25 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 eu=2.5 ua1=0 uc1=0
.model eu1 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 eu=1.0 ua1=0 uc1=0
.model ucn nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=-1e-15 ub=0 ud=0 ua1=0 uc1=0
.model ucp nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=1e-15 ub=0 ud=0 ua1=0 uc1=0
.model vfbg nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 vfb=-1.2 ua1=0 uc1=0
.model clm0 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 vfb=0 ua1=0 uc1=0
.model clm3 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 vfb=-0.3 ua1=0 uc1=0
.model strs nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 vfb=-0.5 kvth0=5e-8 saref=3e-6 sbref=3e-6 ua1=0 uc1=0
.model strc nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3714285713928572 ua=1e-15 uc=0 ub=0 ud=0 vfb=-0.5 ua1=0 uc1=0
.model vfbh nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 vfb=-1.0 ua1=0 uc1=0
.model dltc nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.4 ua=1e-15 uc=0 ub=0 ud=0 vfb=-0.9 ua1=0 uc1=0
.model upl nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 up=0.5 lp=1e-7 ua1=0 uc1=0
.model upc nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.035537396797031405 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model f46 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model chk nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 paramchk=1 ua1=0 uc1=0
.model lua nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 lua=-1.5e-16 wua=2.5e-14 ua1=0 uc1=0
.model luac nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=3.35e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model res nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=-1e-15 ub=0 ud=0 rdsw=200 prwg=0.5 ua1=0 uc1=0
.model ext nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 rdsmod=1 ua1=0 uc1=0
.model all nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=-1e-15 ub=1e-19 ud=1e14 a0=0.5 ags=0.2 keta=0.04 ua1=0 uc1=0
.model neg nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=-3e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model lim nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=-4e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model pm_d pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=-0.3 ua1=0 uc1=0
.model pm_b pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=-0.3 ua=1e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model pm_e pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=-0.3 ua=1e-15 uc=0 ub=0 ud=0 eu=1.67 ua1=0 uc1=0
.model pm_v pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=-0.3 ua=1e-15 uc=0 ub=0 ud=0 vfb=-1.2 ua1=0 uc1=0
.model pm_9 pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=-0.3 ua=1e-9 uc=0 ub=0 ud=0 vfb=-1.2 ua1=0 uc1=0
.model nm_c nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1.132721287716015e-9 uc=0 ub=0 ud=0 vfb=-1.2 eu=1.0 ua1=0 uc1=0
.model tmp nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=-1e-15 ub=0 ud=0 ua1=1e-16 uc1=-1e-14
.model dfl1 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 uc=0 ub=0 ud=0 uc1=0
.model tmp1 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 ua1=1e-4 uc=0 ub=0 ud=0 tempmod=1 at=0 uc1=0
.model tmpc nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1.0098000000000002e-15 uc=0 ub=0 ud=0 ua1=0 uc1=0
.model tm1u nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1e-15 ua1=1e-4 uc=-1e-15 uc1=-1e-2 ub=0 ud=0 tempmod=1 at=0
.model tm1c nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=2 vth0=0.3 ua=1.0098000000000002e-15 uc=-2.000000000000002e-17 ub=0 ud=0 ua1=0 uc1=0
m1 d1 g1 0 b1 base w=10u l=1u
m2 d2 g2 0 b2 dflt w=10u l=1u
m3 d3 g3 0 b3 wrt w=10u l=1u
m4 d4 g4 0 b4 inr w=10u l=1u
m5 d5 g5 0 b5 zro w=10u l=1u
m6 d6 g6 0 b6 m0c w=10u l=1u
m7 d7 g7 0 b7 eu0 w=10u l=1u
m8 d8 g8 0 b8 eu25 w=10u l=1u
m9 d9 g9 0 b9 eu1 w=10u l=1u
m10 d10 g10 0 b10 ucn w=10u l=1u
m11 d11 g11 0 b11 ucp w=10u l=1u
m12 d12 g12 0 b12 base w=10u l=1u
m13 d13 g13 0 b13 dflt w=10u l=1u
m14 d14 g14 0 b14 vfbg w=10u l=1u
m15 d15 g15 0 b15 clm0 w=10u l=1u
m16 d16 g16 0 b16 clm3 w=10u l=1u
m17 d17 g17 0 b17 vfbg w=10u l=1u
m18 d18 g18 0 b18 strs w=10u l=1u sa=0.5u sb=0.5u
m19 d19 g19 0 b19 strc w=10u l=1u sa=0.5u sb=0.5u
m20 d20 g20 0 b20 vfbh w=10u l=1u
m21 d21 g21 0 b21 vfbh w=10u l=1u delvto=0.1
m22 d22 g22 0 b22 dltc w=10u l=1u
m23 d23 g23 0 b23 upl w=10u l=0.15u
m24 d24 g24 0 b24 base w=10u l=0.15u
m25 d25 g25 0 b25 upc w=10u l=0.15u
m26 d26 g26 0 b26 f46 w=10u l=1u
m27 d27 g27 0 b27 chk w=10u l=1u
m28 d28 g28 0 b28 lua w=10u l=1u
m29 d29 g29 0 b29 luac w=10u l=1u
m30 d30 g30 0 b30 res w=10u l=1u
m31 d31 g31 0 b31 ext w=10u l=1u
m32 d32 g32 0 b32 all w=10u l=1u
m33 d33 g33 0 b33 all w=10u l=1u
m34 d34 g34 0 b34 base w=10u l=1u nf=4
m35 d35 g35 0 b35 base w=10u l=1u m=3
m36 d36 g36 0 b36 base w=10u l=1u
m37 d37 g37 0 b37 base w=10u l=1u
m38 d38 g38 0 b38 neg w=10u l=1u
m39 d39 g39 0 b39 lim w=10u l=1u
m40 d40 g40 0 b40 pm_d w=10u l=1u
m41 d41 g41 0 b41 pm_b w=10u l=1u
m42 d42 g42 0 b42 pm_e w=10u l=1u
m43 d43 g43 0 b43 pm_v w=10u l=1u
m44 d44 g44 0 b44 pm_9 w=10u l=1u
m45 d45 g45 0 b45 nm_c w=10u l=1u
m46 d46 g46 0 b46 pm_b w=10u l=1u
m47 d47 g47 0 b47 tmp w=10u l=1u
m48 d48 g48 0 b48 tmp w=10u l=1u
m49 d49 g49 0 b49 dfl1 w=10u l=1u
m50 d50 g50 0 b50 tmp1 w=10u l=1u
m51 d51 g51 0 b51 tmpc w=10u l=1u
m52 d52 g52 0 b52 tmp1 w=10u l=1u
m53 d53 g53 0 b53 tmpc w=10u l=1u
m54 d54 g54 0 b54 tm1u w=10u l=1u
m55 d55 g55 0 b55 tm1c w=10u l=1u
vd1 d1 0 0.05
vg1 g1 0 1.5
vb1 b1 0 0.0
vd2 d2 0 0.05
vg2 g2 0 1.5
vb2 b2 0 0.0
vd3 d3 0 0.05
vg3 g3 0 1.5
vb3 b3 0 0.0
vd4 d4 0 0.05
vg4 g4 0 1.5
vb4 b4 0 0.0
vd5 d5 0 0.05
vg5 g5 0 1.5
vb5 b5 0 0.0
vd6 d6 0 0.05
vg6 g6 0 1.5
vb6 b6 0 0.0
vd7 d7 0 0.05
vg7 g7 0 1.5
vb7 b7 0 0.0
vd8 d8 0 0.05
vg8 g8 0 1.5
vb8 b8 0 0.0
vd9 d9 0 0.05
vg9 g9 0 1.5
vb9 b9 0 0.0
vd10 d10 0 0.05
vg10 g10 0 1.5
vb10 b10 0 -1.5
vd11 d11 0 0.05
vg11 g11 0 1.5
vb11 b11 0 -1.5
vd12 d12 0 0.05
vg12 g12 0 1.5
vb12 b12 0 -1.5
vd13 d13 0 0.05
vg13 g13 0 1.5
vb13 b13 0 -1.5
vd14 d14 0 0.05
vg14 g14 0 1.5
vb14 b14 0 0.0
vd15 d15 0 0.05
vg15 g15 0 1.5
vb15 b15 0 0.0
vd16 d16 0 0.05
vg16 g16 0 1.5
vb16 b16 0 0.0
vd17 d17 0 0.05
vg17 g17 0 0.8
vb17 b17 0 0.0
vd18 d18 0 0.05
vg18 g18 0 1.5
vb18 b18 0 0.0
vd19 d19 0 0.05
vg19 g19 0 1.5
vb19 b19 0 0.0
vd20 d20 0 0.05
vg20 g20 0 1.5
vb20 b20 0 0.0
vd21 d21 0 0.05
vg21 g21 0 1.5
vb21 b21 0 0.0
vd22 d22 0 0.05
vg22 g22 0 1.5
vb22 b22 0 0.0
vd23 d23 0 0.05
vg23 g23 0 1.5
vb23 b23 0 0.0
vd24 d24 0 0.05
vg24 g24 0 1.5
vb24 b24 0 0.0
vd25 d25 0 0.05
vg25 g25 0 1.5
vb25 b25 0 0.0
vd26 d26 0 0.05
vg26 g26 0 1.5
vb26 b26 0 0.0
vd27 d27 0 0.05
vg27 g27 0 1.5
vb27 b27 0 0.0
vd28 d28 0 0.05
vg28 g28 0 1.5
vb28 b28 0 0.0
vd29 d29 0 0.05
vg29 g29 0 1.5
vb29 b29 0 0.0
vd30 d30 0 0.5
vg30 g30 0 1.5
vb30 b30 0 0.0
vd31 d31 0 3.0
vg31 g31 0 1.5
vb31 b31 0 0.0
vd32 d32 0 3.0
vg32 g32 0 1.5
vb32 b32 0 -2.5
vd33 d33 0 0.05
vg33 g33 0 2.5
vb33 b33 0 0.0
vd34 d34 0 3.0
vg34 g34 0 1.5
vb34 b34 0 0.0
vd35 d35 0 0.05
vg35 g35 0 1.5
vb35 b35 0 0.0
vd36 d36 0 -0.05
vg36 g36 0 0.8
vb36 b36 0 -1.0
vd37 d37 0 3.0
vg37 g37 0 0.6
vb37 b37 0 0.0
vd38 d38 0 0.05
vg38 g38 0 1.5
vb38 b38 0 0.0
vd39 d39 0 0.05
vg39 g39 0 1.5
vb39 b39 0 0.0
vd40 d40 0 -0.05
vg40 g40 0 -1.5
vb40 b40 0 0.0
vd41 d41 0 -0.05
vg41 g41 0 -1.5
vb41 b41 0 0.0
vd42 d42 0 -0.05
vg42 g42 0 -1.5
vb42 b42 0 0.0
vd43 d43 0 -0.05
vg43 g43 0 -1.5
vb43 b43 0 0.0
vd44 d44 0 -0.05
vg44 g44 0 -1.5
vb44 b44 0 0.0
vd45 d45 0 0.05
vg45 g45 0 1.5
vb45 b45 0 0.0
vd46 d46 0 -3.0
vg46 g46 0 -1.5
vb46 b46 0 1.0
vd47 d47 0 0.05
vg47 g47 0 1.5
vb47 b47 0 0.0
vd48 d48 0 0.05
vg48 g48 0 1.5
vb48 b48 0 -1.5
vd49 d49 0 0.05
vg49 g49 0 1.5
vb49 b49 0 0.0
vd50 d50 0 0.05
vg50 g50 0 1.5
vb50 b50 0 0.0
vd51 d51 0 0.05
vg51 g51 0 1.5
vb51 b51 0 0.0
vd52 d52 0 3.0
vg52 g52 0 1.5
vb52 b52 0 0.0
vd53 d53 0 3.0
vg53 g53 0 1.5
vb53 b53 0 0.0
vd54 d54 0 0.05
vg54 g54 0 1.5
vb54 b54 0 -1.5
vd55 d55 0 0.05
vg55 g55 0 1.5
vb55 b55 0 -1.5
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs]
