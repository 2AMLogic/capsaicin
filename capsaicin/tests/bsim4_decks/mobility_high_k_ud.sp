* BSIM4 mobMod = 3, the high-k mobility model of the 4.6 line, with a nonzero ud, at the nominal temperature: the
* degradation is (ua + uc Vbseff) Eeff^eu + ud [2 / (1 + Vgsteff / Vgsteff,Vth)]^ucs, where Vgsteff,Vth is the
* overdrive of (3.1.6) at the threshold with the body bias at zero: n Vt ln 2 over m* + n Cox / Cdep0 exp(Voff / n
* Vt), the swing factor of (3.2.3) at zero body and drain bias after its limit below 0.5. The manual's (5.13)
* prints the prefactor 0.5; the oracle's is 2, so the factor is 1 at Vgs = Vth and 2 in deep subthreshold.
* Vth0, k1, k2, vfb, toxp, toxm, the poly-gate depletion, the body bias and the drain bias do not move
* Vgsteff,Vth; nfactor, voff, voffl, minv, cit and toxe do. The term is held at tnom alone and on channels of
* 1 um and above: away from tnom and below 1 um the oracle departs from this form on terms that are not located
* (../refused/mobility_high_k_ud.sp, docs/bsim4.md "The high-k mobility model"). Each card writes ua = ub = uc =
* ua1 = ub1 = uc1 = 0 beside ud. `base`, `strong` and `weak` take ud 30, 300 and 3; `ua` adds the ua term with
* a reverse body bias; `half`, `square` and `unit` write ucs 0.5, 2 and 1, and the rest omit it (1.67 on an NMOS
* card); `vth06` and `vth0` the threshold; `nf0` and `nf2` nfactor; `voffm`, `voffp` and `voffl` the offset and
* its length term; `minv`, `cit` and `cdscd` the rest of the swing factor; `thin`, `thick`, `toxp` and `toxm` the
* oxide thicknesses; `ngate` the poly-gate depletion; `body` a reverse body bias; `sat` the saturated region;
* `edge` the threshold and `sub` below it; `reverse` reverse operation; `short` a 1 um channel; `fingers` two
* fingers at m = 3; `dlt` delvto = 0.1 V; `neg` and `limit` a negative ud, where the denominator is limited;
* `res` and `ext` the internal and the external resistance; `lucs` the length term of the exponent. The `c_`
* instances are the controls at ud = 0. The `p` cards are p-channel ones at the mirrored biases, where an
* omitted ucs is 1.0. The _temperature and _cold copies write tnom = 125 C and -40 C on every card and run there.
.model ud_base nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model c_base nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=0 ua=0 ub=0 uc=0 ud=0 ua1=0 ub1=0 uc1=0 
.model ud_strong nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=300 
.model ud_weak nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=3 
.model ud_ua nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 ua=1e-9 ub=1e-18 uc=-1e-10
.model ud_half nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=6 ucs=0.5 
.model ud_square nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=1000 ucs=2 
.model ud_unit nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=100 ucs=1 
.model ud_vth06 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 vth0=0.6
.model c_vth06 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=0 ua=0 ub=0 uc=0 ud=0 ua1=0 ub1=0 uc1=0 vth0=0.6
.model ud_vth0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 vth0=0.0
.model ud_nf0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 nfactor=0
.model ud_nf2 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 nfactor=2
.model c_nf2 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=0 ua=0 ub=0 uc=0 ud=0 ua1=0 ub1=0 uc1=0 nfactor=2
.model ud_voffm nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 voff=-0.15
.model ud_voffp nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=100000 voff=0.05
.model ud_voffl nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 voffl=1e-8
.model ud_minv nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 minv=0.1
.model ud_cit nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 cit=1e-4
.model ud_thin nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=100 toxe=2e-9 toxm=2e-9 toxp=2e-9
.model c_thin nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=0 ua=0 ub=0 uc=0 ud=0 ua1=0 ub1=0 uc1=0 toxe=2e-9 toxm=2e-9 toxp=2e-9
.model ud_thick nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=100 toxe=8e-9 toxm=8e-9 toxp=8e-9
.model ud_toxp nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 toxp=2e-9
.model ud_toxm nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 toxm=2e-9
.model ud_ngate nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 ngate=5e18
.model ud_body nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model ud_sat nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model ud_edge nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=1 
.model ud_sub nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=0.3 
.model ud_reverse nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model ud_short nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model ud_fingers nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model ud_dlt nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 
.model ud_cdscd nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 cdscd=1e-5
.model ud_neg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=-100 
.model ud_limit nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=-10000 
.model ud_res nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 rdsw=100 rdswmin=10 prwg=0.5
.model ud_ext nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 rdsmod=1 rsw=100 rdw=100
.model ud_lucs nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=10000 lucs=10
.model ud_p pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 vth0=-0.3
.model c_p pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=0 ua=0 ub=0 uc=0 ud=0 ua1=0 ub1=0 uc1=0 vth0=-0.3
.model ud_phalf pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=6 ucs=0.5 vth0=-0.3
.model ud_pbody pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=0 ub=0 uc=0 ua1=0 ub1=0 uc1=0 ud=30 vth0=-0.3
m1 d1 g1 0 b1 ud_base w=10u l=10u
m2 d2 g2 0 b2 c_base w=10u l=10u
m3 d3 g3 0 b3 ud_strong w=10u l=10u
m4 d4 g4 0 b4 ud_weak w=10u l=10u
m5 d5 g5 0 b5 ud_ua w=10u l=10u
m6 d6 g6 0 b6 ud_half w=10u l=10u
m7 d7 g7 0 b7 ud_square w=10u l=10u
m8 d8 g8 0 b8 ud_unit w=10u l=10u
m9 d9 g9 0 b9 ud_vth06 w=10u l=10u
m10 d10 g10 0 b10 c_vth06 w=10u l=10u
m11 d11 g11 0 b11 ud_vth0 w=10u l=10u
m12 d12 g12 0 b12 ud_nf0 w=10u l=10u
m13 d13 g13 0 b13 ud_nf2 w=10u l=10u
m14 d14 g14 0 b14 c_nf2 w=10u l=10u
m15 d15 g15 0 b15 ud_voffm w=10u l=10u
m16 d16 g16 0 b16 ud_voffp w=10u l=10u
m17 d17 g17 0 b17 ud_voffl w=10u l=10u
m18 d18 g18 0 b18 ud_minv w=10u l=10u
m19 d19 g19 0 b19 ud_cit w=10u l=10u
m20 d20 g20 0 b20 ud_thin w=10u l=10u
m21 d21 g21 0 b21 c_thin w=10u l=10u
m22 d22 g22 0 b22 ud_thick w=10u l=10u
m23 d23 g23 0 b23 ud_toxp w=10u l=10u
m24 d24 g24 0 b24 ud_toxm w=10u l=10u
m25 d25 g25 0 b25 ud_ngate w=10u l=10u
m26 d26 g26 0 b26 ud_body w=10u l=10u
m27 d27 g27 0 b27 ud_sat w=10u l=10u
m28 d28 g28 0 b28 ud_edge w=10u l=10u
m29 d29 g29 0 b29 ud_sub w=10u l=10u
m30 d30 g30 0 b30 ud_reverse w=10u l=10u
m31 d31 g31 0 b31 ud_short w=10u l=1u
m32 d32 g32 0 b32 ud_fingers w=10u l=10u nf=2 m=3
m33 d33 g33 0 b33 ud_dlt w=10u l=10u delvto=0.1
m34 d34 g34 0 b34 ud_cdscd w=10u l=10u
m35 d35 g35 0 b35 ud_neg w=10u l=10u
m36 d36 g36 0 b36 ud_limit w=10u l=10u
m37 d37 g37 0 b37 ud_res w=10u l=10u
m38 d38 g38 0 b38 ud_ext w=10u l=10u
m39 d39 g39 0 b39 ud_lucs w=10u l=10u
m40 d40 g40 0 b40 ud_p w=10u l=10u
m41 d41 g41 0 b41 c_p w=10u l=10u
m42 d42 g42 0 b42 ud_phalf w=10u l=10u
m43 d43 g43 0 b43 ud_pbody w=10u l=10u
vd1 d1 0 0.05
vg1 g1 0 1.5
vb1 b1 0 0
vd2 d2 0 0.05
vg2 g2 0 1.5
vb2 b2 0 0
vd3 d3 0 0.05
vg3 g3 0 1.5
vb3 b3 0 0
vd4 d4 0 0.05
vg4 g4 0 1.5
vb4 b4 0 0
vd5 d5 0 0.05
vg5 g5 0 1.5
vb5 b5 0 -1.5
vd6 d6 0 0.05
vg6 g6 0 1.5
vb6 b6 0 0
vd7 d7 0 0.05
vg7 g7 0 1.5
vb7 b7 0 0
vd8 d8 0 0.05
vg8 g8 0 1.5
vb8 b8 0 0
vd9 d9 0 0.05
vg9 g9 0 1.5
vb9 b9 0 0
vd10 d10 0 0.05
vg10 g10 0 1.5
vb10 b10 0 0
vd11 d11 0 0.05
vg11 g11 0 1.5
vb11 b11 0 0
vd12 d12 0 0.05
vg12 g12 0 1.5
vb12 b12 0 0
vd13 d13 0 0.05
vg13 g13 0 1.5
vb13 b13 0 0
vd14 d14 0 0.05
vg14 g14 0 1.5
vb14 b14 0 0
vd15 d15 0 0.05
vg15 g15 0 1.5
vb15 b15 0 0
vd16 d16 0 0.05
vg16 g16 0 1.5
vb16 b16 0 0
vd17 d17 0 0.05
vg17 g17 0 1.5
vb17 b17 0 0
vd18 d18 0 0.05
vg18 g18 0 1.5
vb18 b18 0 0
vd19 d19 0 0.05
vg19 g19 0 1.5
vb19 b19 0 0
vd20 d20 0 0.05
vg20 g20 0 1.5
vb20 b20 0 0
vd21 d21 0 0.05
vg21 g21 0 1.5
vb21 b21 0 0
vd22 d22 0 0.05
vg22 g22 0 1.5
vb22 b22 0 0
vd23 d23 0 0.05
vg23 g23 0 1.5
vb23 b23 0 0
vd24 d24 0 0.05
vg24 g24 0 1.5
vb24 b24 0 0
vd25 d25 0 0.05
vg25 g25 0 1.5
vb25 b25 0 0
vd26 d26 0 0.05
vg26 g26 0 1.5
vb26 b26 0 -1.5
vd27 d27 0 1.5
vg27 g27 0 1.5
vb27 b27 0 0
vd28 d28 0 0.05
vg28 g28 0 0.35
vb28 b28 0 0
vd29 d29 0 0.05
vg29 g29 0 0.2
vb29 b29 0 0
vd30 d30 0 -0.05
vg30 g30 0 1.5
vb30 b30 0 0
vd31 d31 0 0.05
vg31 g31 0 1.5
vb31 b31 0 0
vd32 d32 0 0.05
vg32 g32 0 1.5
vb32 b32 0 0
vd33 d33 0 0.05
vg33 g33 0 1.5
vb33 b33 0 0
vd34 d34 0 1.5
vg34 g34 0 1.5
vb34 b34 0 0
vd35 d35 0 0.05
vg35 g35 0 1.5
vb35 b35 0 0
vd36 d36 0 0.05
vg36 g36 0 1.5
vb36 b36 0 0
vd37 d37 0 0.05
vg37 g37 0 1.5
vb37 b37 0 0
vd38 d38 0 0.05
vg38 g38 0 1.5
vb38 b38 0 0
vd39 d39 0 0.05
vg39 g39 0 1.5
vb39 b39 0 0
vd40 d40 0 -0.05
vg40 g40 0 -1.5
vb40 b40 0 0
vd41 d41 0 -0.05
vg41 g41 0 -1.5
vb41 b41 0 0
vd42 d42 0 -0.05
vg42 g42 0 -1.5
vb42 b42 0 0
vd43 d43 0 -0.05
vg43 g43 0 -1.5
vb43 b43 0 1.5
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs]
* reltol: 2e-4
.end
