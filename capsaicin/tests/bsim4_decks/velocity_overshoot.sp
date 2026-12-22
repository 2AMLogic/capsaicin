* BSIM4 velocity overshoot (5.9.1), lambda, as the oracle computes it, at the nominal temperature: after Vdsat (5.6.2)
* and Vdseff (5.6.3) are formed with the plain Esat, the product Esat Leff is scaled by
* 1 + lambda / (Leff ueff) (T^2 - 1) / (T^2 + 1), T = (Vds - Vdseff) / (Esat litl) + 1, the bracket of
* (5.9.3). The channel conductance (5.4.4), the pvag factor and the Early voltage at saturation (5.8.4)
* take the scaled product. The CLM length Leff + Vdsat / Esat (5.7.5) takes it on the 4.6 line; on the
* 4.5 line it keeps the plain field, and the oracle's small-signal slopes of it are those of the scaled
* one. The card's own lambda switches the term: omitted or at or below zero it is off whatever the
* geometry scaling makes of it, and above zero the scaled value acts with either sign. Each group of
* instances varies one thing about the card "ovs" (lambda = 1e-9) at W/L = 10u/0.1u, Vds = 1.5 V,
* Vgs = 1.2 V, Vbs = 0; "ctl" is the card without the coefficient.
.model ctl nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0
.model ovs nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9
.model l11 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-11
.model l10 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-10
.model l410 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=4e-10
.model l39 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=3e-9
.model l8 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-8
.model l7 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-7
.model neg nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=-1e-9
.model zero nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=0
.model xj5 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 xj=5e-8
.model xj30 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 xj=3e-7
.model u2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 u0=0.02
.model u8 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 u0=0.08
.model vs4 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 vsat=4e4
.model vs16 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 vsat=1.6e5
.model tox2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 toxe=2e-9
.model up nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 up=0.3 lp=1e-7
.model eps nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 epsrox=7
.model toxp nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 toxp=5e-9
.model lint nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 lint=1e-8 wint=2e-8
.model dwg nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 dwg=2e-8 dwb=1e-8
.model mob0 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 lambda=1e-9
.model mob0c nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0
.model mobud nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ud=1e14 lambda=1e-9
.model mob1 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 lambda=1e-9 mobmod=1
.model mob2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 lambda=1e-9 mobmod=2 ua=1e-15 uc=0 ua1=0 uc1=0 pscbe2=0
.model clm05 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pclm=0.5
.model clm3 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pclm=3
.model clm6 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pclm=1e-6
.model pvagp nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pvag=0.2
.model pvagn nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pvag=-0.2
.model pvagl nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pvag=-1.5
.model fpr nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 fprout=50
.model dits nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pdits=1 pditsd=0.5 pditsl=1e6
.model dibl nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pdiblc1=0.6 pdiblc2=0.02 pdiblcb=-0.3 drout=0.4
.model dibl0 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pdiblc1=0 pdiblc2=0
.model scbe nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pscbe1=4.24e8 pscbe2=1e-5
.model scbe3 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pscbe1=3e8 pscbe2=1e-3
.model eta nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 eta0=0.08 etab=-0.07 dsub=0.56
.model a1p nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 a1=0.1 a2=0.8
.model a1n nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 a1=-0.1 a2=0.8
.model a2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 a2=0.6
.model abk nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 a0=2 ags=0.3 keta=-0.1 b0=1e-7 b1=1e-7
.model dlt nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 delta=0.03
.model nfac nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 nfactor=2 voff=-0.1 minv=0.3 cdsc=1e-3
.model ii nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 alpha0=1e-6 beta0=15
.model rds nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200
.model rdsg nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200 prwg=0.3 prwb=-0.2
.model rmin nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=100 rdswmin=50
.model rwr nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200 wr=0.8
.model rall nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200 pvag=0.2 pclm=0.5 a1=0.1 a2=0.8
.model rdsm nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 lambda=1e-9 rdsw=200
.model vtl nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 vtl=2e5
.model vtl4 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 vtl=4e4
.model vtlb nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 vtl=2e5 xn=4 lc=4e-7
.model ext nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsmod=1 rsw=100 rdw=150
.model rsh nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rsh=10
.model rbody nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rbodymod=1 alpha0=1e-6 beta0=15
.model strs nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 saref=1e-6 sbref=1e-6 ku0=4e-8 kvsat=0.5 kvth0=2e-8
.model chk1 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-8 paramchk=1
.model chk0 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-8 paramchk=0
.model geol nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=5e-10 llambda=5e-11
.model geow nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=5e-10 wlambda=2e-9
.model geop nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=5e-10 plambda=4e-10
.model geoa nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=2e-10 llambda=3e-11 wlambda=1e-9 plambda=2e-10
.model geob nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=5e-10 llambda=5e-17 wlambda=2e-15 binunit=2
.model geon nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-2e-10
.model geo3 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-3e-10
.model geo5 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-6e-10
.model geom nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 wlambda=-2e-8
.model sgnn nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=-1e-9 llambda=4e-10
.model sgno nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 llambda=1e-10
.model sgnz nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=0 llambda=1e-10
.model f46 nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9
.model f46c nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0
.model f46r nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200 pvag=0.2
.model f465 nmos level=54 version=4.65 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9
.model f462 nmos level=54 version=4.62 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9
.model f46a nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-10
.model f46b nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-8
.model f46p5 nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pclm=0.5
.model f46p3 nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pclm=3
.model f46v nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 pvag=-0.2
.model f46x nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsmod=1 rsw=100 rdw=150
.model f46g nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 llambda=-2e-10
.model f46m nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 lambda=1e-9
.model f46q pmos level=54 version=4.6 vth0=-0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9
.model pon pmos level=54 version=4.5 vth0=-0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9
.model poff pmos level=54 version=4.5 vth0=-0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0
.model prr pmos level=54 version=4.5 vth0=-0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200 pvag=0.2
.model rall2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 ua=0 ub=0 uc=0 pscbe2=0 lambda=1e-9 rdsw=200 pvag=0.2
m1 d1 g1 0 b1 ctl w=10u l=0.1u
vd1 d1 0 1.5
vg1 g1 0 1.2
vb1 b1 0 0
m2 d2 g2 0 b2 l11 w=10u l=0.1u
vd2 d2 0 1.5
vg2 g2 0 1.2
vb2 b2 0 0
m3 d3 g3 0 b3 l10 w=10u l=0.1u
vd3 d3 0 1.5
vg3 g3 0 1.2
vb3 b3 0 0
m4 d4 g4 0 b4 l410 w=10u l=0.1u
vd4 d4 0 1.5
vg4 g4 0 1.2
vb4 b4 0 0
m5 d5 g5 0 b5 ovs w=10u l=0.1u
vd5 d5 0 1.5
vg5 g5 0 1.2
vb5 b5 0 0
m6 d6 g6 0 b6 l39 w=10u l=0.1u
vd6 d6 0 1.5
vg6 g6 0 1.2
vb6 b6 0 0
m7 d7 g7 0 b7 l8 w=10u l=0.1u
vd7 d7 0 1.5
vg7 g7 0 1.2
vb7 b7 0 0
m8 d8 g8 0 b8 l7 w=10u l=0.1u
vd8 d8 0 1.5
vg8 g8 0 1.2
vb8 b8 0 0
m9 d9 g9 0 b9 neg w=10u l=0.1u
vd9 d9 0 1.5
vg9 g9 0 1.2
vb9 b9 0 0
m10 d10 g10 0 b10 zero w=10u l=0.1u
vd10 d10 0 1.5
vg10 g10 0 1.2
vb10 b10 0 0
m11 d11 g11 0 b11 ovs w=10u l=0.1u
vd11 d11 0 0.01
vg11 g11 0 1.2
vb11 b11 0 0
m12 d12 g12 0 b12 ovs w=10u l=0.1u
vd12 d12 0 0.05
vg12 g12 0 1.2
vb12 b12 0 0
m13 d13 g13 0 b13 ovs w=10u l=0.1u
vd13 d13 0 0.1
vg13 g13 0 1.2
vb13 b13 0 0
m14 d14 g14 0 b14 ovs w=10u l=0.1u
vd14 d14 0 0.2
vg14 g14 0 1.2
vb14 b14 0 0
m15 d15 g15 0 b15 ovs w=10u l=0.1u
vd15 d15 0 0.3
vg15 g15 0 1.2
vb15 b15 0 0
m16 d16 g16 0 b16 ovs w=10u l=0.1u
vd16 d16 0 0.4
vg16 g16 0 1.2
vb16 b16 0 0
m17 d17 g17 0 b17 ovs w=10u l=0.1u
vd17 d17 0 0.6
vg17 g17 0 1.2
vb17 b17 0 0
m18 d18 g18 0 b18 ovs w=10u l=0.1u
vd18 d18 0 1
vg18 g18 0 1.2
vb18 b18 0 0
m19 d19 g19 0 b19 ovs w=10u l=0.1u
vd19 d19 0 2
vg19 g19 0 1.2
vb19 b19 0 0
m20 d20 g20 0 b20 ovs w=10u l=0.1u
vd20 d20 0 3
vg20 g20 0 1.2
vb20 b20 0 0
m21 d21 g21 0 b21 ovs w=10u l=0.1u
vd21 d21 0 5
vg21 g21 0 1.2
vb21 b21 0 0
m22 d22 g22 0 b22 ovs w=10u l=0.1u
vd22 d22 0 1.5
vg22 g22 0 0
vb22 b22 0 0
m23 d23 g23 0 b23 ovs w=10u l=0.1u
vd23 d23 0 1.5
vg23 g23 0 0.2
vb23 b23 0 0
m24 d24 g24 0 b24 ovs w=10u l=0.1u
vd24 d24 0 1.5
vg24 g24 0 0.3
vb24 b24 0 0
m25 d25 g25 0 b25 ovs w=10u l=0.1u
vd25 d25 0 1.5
vg25 g25 0 0.4
vb25 b25 0 0
m26 d26 g26 0 b26 ovs w=10u l=0.1u
vd26 d26 0 1.5
vg26 g26 0 0.5
vb26 b26 0 0
m27 d27 g27 0 b27 ovs w=10u l=0.1u
vd27 d27 0 1.5
vg27 g27 0 0.7
vb27 b27 0 0
m28 d28 g28 0 b28 ovs w=10u l=0.1u
vd28 d28 0 1.5
vg28 g28 0 1
vb28 b28 0 0
m29 d29 g29 0 b29 ovs w=10u l=0.1u
vd29 d29 0 1.5
vg29 g29 0 1.8
vb29 b29 0 0
m30 d30 g30 0 b30 ovs w=10u l=0.1u
vd30 d30 0 1.5
vg30 g30 0 2.5
vb30 b30 0 0
m31 d31 g31 0 b31 ovs w=10u l=0.1u
vd31 d31 0 1.5
vg31 g31 0 1.2
vb31 b31 0 -1
m32 d32 g32 0 b32 ovs w=10u l=0.1u
vd32 d32 0 1.5
vg32 g32 0 1.2
vb32 b32 0 -2
m33 d33 g33 0 b33 ovs w=10u l=0.1u
vd33 d33 0 1.5
vg33 g33 0 1.2
vb33 b33 0 0.3
m34 d34 g34 0 b34 ovs w=10u l=0.1u
vd34 d34 0 0.1
vg34 g34 0 1.8
vb34 b34 0 -1
m35 d35 g35 0 b35 ovs w=10u l=0.05u
vd35 d35 0 1.5
vg35 g35 0 1.2
vb35 b35 0 0
m36 d36 g36 0 b36 ovs w=10u l=0.2u
vd36 d36 0 1.5
vg36 g36 0 1.2
vb36 b36 0 0
m37 d37 g37 0 b37 ovs w=10u l=0.5u
vd37 d37 0 1.5
vg37 g37 0 1.2
vb37 b37 0 0
m38 d38 g38 0 b38 ovs w=10u l=2u
vd38 d38 0 1.5
vg38 g38 0 1.2
vb38 b38 0 0
m39 d39 g39 0 b39 ovs w=10u l=10u
vd39 d39 0 1.5
vg39 g39 0 1.2
vb39 b39 0 0
m40 d40 g40 0 b40 ovs w=0.5u l=0.1u
vd40 d40 0 1.5
vg40 g40 0 1.2
vb40 b40 0 0
m41 d41 g41 0 b41 ovs w=1u l=0.1u
vd41 d41 0 1.5
vg41 g41 0 1.2
vb41 b41 0 0
m42 d42 g42 0 b42 ovs w=100u l=0.1u
vd42 d42 0 1.5
vg42 g42 0 1.2
vb42 b42 0 0
m43 d43 g43 0 b43 xj5 w=10u l=0.1u
vd43 d43 0 1.5
vg43 g43 0 1.2
vb43 b43 0 0
m44 d44 g44 0 b44 xj30 w=10u l=0.1u
vd44 d44 0 1.5
vg44 g44 0 1.2
vb44 b44 0 0
m45 d45 g45 0 b45 u2 w=10u l=0.1u
vd45 d45 0 1.5
vg45 g45 0 1.2
vb45 b45 0 0
m46 d46 g46 0 b46 u8 w=10u l=0.1u
vd46 d46 0 1.5
vg46 g46 0 1.2
vb46 b46 0 0
m47 d47 g47 0 b47 vs4 w=10u l=0.1u
vd47 d47 0 1.5
vg47 g47 0 1.2
vb47 b47 0 0
m48 d48 g48 0 b48 vs16 w=10u l=0.1u
vd48 d48 0 1.5
vg48 g48 0 1.2
vb48 b48 0 0
m49 d49 g49 0 b49 tox2 w=10u l=0.1u
vd49 d49 0 1.5
vg49 g49 0 1.2
vb49 b49 0 0
m50 d50 g50 0 b50 up w=10u l=0.1u
vd50 d50 0 1.5
vg50 g50 0 1.2
vb50 b50 0 0
m51 d51 g51 0 b51 eps w=10u l=0.1u
vd51 d51 0 1.5
vg51 g51 0 1.2
vb51 b51 0 0
m52 d52 g52 0 b52 toxp w=10u l=0.1u
vd52 d52 0 1.5
vg52 g52 0 1.2
vb52 b52 0 0
m53 d53 g53 0 b53 lint w=10u l=0.1u
vd53 d53 0 1.5
vg53 g53 0 1.2
vb53 b53 0 0
m54 d54 g54 0 b54 dwg w=10u l=0.1u
vd54 d54 0 1.5
vg54 g54 0 1.2
vb54 b54 0 0
m55 d55 g55 0 b55 mob0 w=10u l=0.1u
vd55 d55 0 1.5
vg55 g55 0 1.2
vb55 b55 0 0
m56 d56 g56 0 b56 mob0c w=10u l=0.1u
vd56 d56 0 1.5
vg56 g56 0 1.2
vb56 b56 0 0
m57 d57 g57 0 b57 mob0 w=10u l=0.1u
vd57 d57 0 1.5
vg57 g57 0 1.2
vb57 b57 0 -1
m58 d58 g58 0 b58 mob0 w=10u l=0.1u
vd58 d58 0 0.1
vg58 g58 0 1.2
vb58 b58 0 0
m59 d59 g59 0 b59 mob0 w=10u l=0.1u
vd59 d59 0 1.5
vg59 g59 0 0.35
vb59 b59 0 0
m60 d60 g60 0 b60 mobud w=10u l=0.1u
vd60 d60 0 1.5
vg60 g60 0 1.2
vb60 b60 0 0
m61 d61 g61 0 b61 mob1 w=10u l=0.1u
vd61 d61 0 1.5
vg61 g61 0 1.2
vb61 b61 0 0
m62 d62 g62 0 b62 mob1 w=10u l=0.1u
vd62 d62 0 1.5
vg62 g62 0 1.2
vb62 b62 0 -1
m63 d63 g63 0 b63 mob2 w=10u l=0.1u
vd63 d63 0 1.5
vg63 g63 0 1.2
vb63 b63 0 0
m64 d64 g64 0 b64 mob2 w=10u l=0.1u
vd64 d64 0 1.5
vg64 g64 0 1.2
vb64 b64 0 -1
m65 d65 g65 0 b65 clm05 w=10u l=0.1u
vd65 d65 0 1.5
vg65 g65 0 1.2
vb65 b65 0 0
m66 d66 g66 0 b66 clm3 w=10u l=0.1u
vd66 d66 0 1.5
vg66 g66 0 1.2
vb66 b66 0 0
m67 d67 g67 0 b67 clm6 w=10u l=0.1u
vd67 d67 0 1.5
vg67 g67 0 1.2
vb67 b67 0 0
m68 d68 g68 0 b68 pvagp w=10u l=0.1u
vd68 d68 0 1.5
vg68 g68 0 1.2
vb68 b68 0 0
m69 d69 g69 0 b69 pvagp w=10u l=0.1u
vd69 d69 0 1.5
vg69 g69 0 1.2
vb69 b69 0 -1
m70 d70 g70 0 b70 pvagp w=10u l=0.1u
vd70 d70 0 0.3
vg70 g70 0 1.2
vb70 b70 0 0
m71 d71 g71 0 b71 pvagp w=10u l=0.1u
vd71 d71 0 1.5
vg71 g71 0 2.5
vb71 b71 0 0
m72 d72 g72 0 b72 pvagn w=10u l=0.1u
vd72 d72 0 1.5
vg72 g72 0 1.2
vb72 b72 0 0
m73 d73 g73 0 b73 pvagn w=10u l=0.1u
vd73 d73 0 1.5
vg73 g73 0 1.2
vb73 b73 0 -1
m74 d74 g74 0 b74 pvagn w=10u l=0.1u
vd74 d74 0 0.3
vg74 g74 0 1.2
vb74 b74 0 0
m75 d75 g75 0 b75 pvagn w=10u l=0.1u
vd75 d75 0 1.5
vg75 g75 0 2.5
vb75 b75 0 0
m76 d76 g76 0 b76 pvagl w=10u l=0.1u
vd76 d76 0 1.5
vg76 g76 0 1.2
vb76 b76 0 0
m77 d77 g77 0 b77 pvagl w=10u l=0.1u
vd77 d77 0 0.3
vg77 g77 0 1.2
vb77 b77 0 0
m78 d78 g78 0 b78 pvagl w=10u l=0.1u
vd78 d78 0 1.5
vg78 g78 0 2.5
vb78 b78 0 0
m79 d79 g79 0 b79 fpr w=10u l=0.1u
vd79 d79 0 1.5
vg79 g79 0 1.2
vb79 b79 0 0
m80 d80 g80 0 b80 fpr w=10u l=0.1u
vd80 d80 0 1.5
vg80 g80 0 1.2
vb80 b80 0 -1
m81 d81 g81 0 b81 dits w=10u l=0.1u
vd81 d81 0 1.5
vg81 g81 0 1.2
vb81 b81 0 0
m82 d82 g82 0 b82 dits w=10u l=0.1u
vd82 d82 0 1.5
vg82 g82 0 1.2
vb82 b82 0 -1
m83 d83 g83 0 b83 dits w=10u l=0.1u
vd83 d83 0 0.3
vg83 g83 0 1.2
vb83 b83 0 0
m84 d84 g84 0 b84 dibl w=10u l=0.1u
vd84 d84 0 1.5
vg84 g84 0 1.2
vb84 b84 0 0
m85 d85 g85 0 b85 dibl0 w=10u l=0.1u
vd85 d85 0 1.5
vg85 g85 0 1.2
vb85 b85 0 0
m86 d86 g86 0 b86 scbe w=10u l=0.1u
vd86 d86 0 1.5
vg86 g86 0 1.2
vb86 b86 0 0
m87 d87 g87 0 b87 scbe3 w=10u l=0.1u
vd87 d87 0 1.5
vg87 g87 0 1.2
vb87 b87 0 0
m88 d88 g88 0 b88 scbe3 w=10u l=0.1u
vd88 d88 0 1.5
vg88 g88 0 1.2
vb88 b88 0 -1
m89 d89 g89 0 b89 scbe3 w=10u l=0.1u
vd89 d89 0 0.3
vg89 g89 0 1.2
vb89 b89 0 0
m90 d90 g90 0 b90 eta w=10u l=0.1u
vd90 d90 0 1.5
vg90 g90 0 1.2
vb90 b90 0 0
m91 d91 g91 0 b91 eta w=10u l=0.1u
vd91 d91 0 0.3
vg91 g91 0 1.2
vb91 b91 0 0
m92 d92 g92 0 b92 a1p w=10u l=0.1u
vd92 d92 0 1.5
vg92 g92 0 1.2
vb92 b92 0 0
m93 d93 g93 0 b93 a1p w=10u l=0.1u
vd93 d93 0 1.5
vg93 g93 0 1.2
vb93 b93 0 -1
m94 d94 g94 0 b94 a1n w=10u l=0.1u
vd94 d94 0 1.5
vg94 g94 0 1.2
vb94 b94 0 0
m95 d95 g95 0 b95 a2 w=10u l=0.1u
vd95 d95 0 1.5
vg95 g95 0 1.2
vb95 b95 0 0
m96 d96 g96 0 b96 abk w=10u l=0.1u
vd96 d96 0 1.5
vg96 g96 0 1.2
vb96 b96 0 0
m97 d97 g97 0 b97 abk w=10u l=0.1u
vd97 d97 0 1.5
vg97 g97 0 1.2
vb97 b97 0 -1
m98 d98 g98 0 b98 dlt w=10u l=0.1u
vd98 d98 0 1.5
vg98 g98 0 1.2
vb98 b98 0 0
m99 d99 g99 0 b99 nfac w=10u l=0.1u
vd99 d99 0 1.5
vg99 g99 0 1.2
vb99 b99 0 0
m100 d100 g100 0 b100 ii w=10u l=0.1u
vd100 d100 0 3
vg100 g100 0 1.2
vb100 b100 0 0
m101 d101 g101 0 b101 ii w=10u l=0.1u
vd101 d101 0 3
vg101 g101 0 1.2
vb101 b101 0 -1
m102 d102 g102 0 b102 rds w=10u l=0.1u
vd102 d102 0 1.5
vg102 g102 0 1.2
vb102 b102 0 0
m103 d103 g103 0 b103 rds w=10u l=0.1u
vd103 d103 0 0.1
vg103 g103 0 1.2
vb103 b103 0 0
m104 d104 g104 0 b104 rds w=10u l=0.1u
vd104 d104 0 1.5
vg104 g104 0 1.2
vb104 b104 0 -1
m105 d105 g105 0 b105 rdsg w=10u l=0.1u
vd105 d105 0 1.5
vg105 g105 0 1.2
vb105 b105 0 0
m106 d106 g106 0 b106 rdsg w=10u l=0.1u
vd106 d106 0 0.1
vg106 g106 0 1.2
vb106 b106 0 0
m107 d107 g107 0 b107 rdsg w=10u l=0.1u
vd107 d107 0 1.5
vg107 g107 0 1.2
vb107 b107 0 -1
m108 d108 g108 0 b108 rmin w=10u l=0.1u
vd108 d108 0 1.5
vg108 g108 0 1.2
vb108 b108 0 0
m109 d109 g109 0 b109 rmin w=10u l=0.1u
vd109 d109 0 0.1
vg109 g109 0 1.2
vb109 b109 0 0
m110 d110 g110 0 b110 rmin w=10u l=0.1u
vd110 d110 0 1.5
vg110 g110 0 1.2
vb110 b110 0 -1
m111 d111 g111 0 b111 rwr w=10u l=0.1u
vd111 d111 0 1.5
vg111 g111 0 1.2
vb111 b111 0 0
m112 d112 g112 0 b112 rwr w=10u l=0.1u
vd112 d112 0 0.1
vg112 g112 0 1.2
vb112 b112 0 0
m113 d113 g113 0 b113 rwr w=10u l=0.1u
vd113 d113 0 1.5
vg113 g113 0 1.2
vb113 b113 0 -1
m114 d114 g114 0 b114 rall w=10u l=0.1u
vd114 d114 0 1.5
vg114 g114 0 1.2
vb114 b114 0 0
m115 d115 g115 0 b115 rall w=10u l=0.1u
vd115 d115 0 0.1
vg115 g115 0 1.2
vb115 b115 0 0
m116 d116 g116 0 b116 rall w=10u l=0.1u
vd116 d116 0 1.5
vg116 g116 0 1.2
vb116 b116 0 -1
m117 d117 g117 0 b117 rdsm w=10u l=0.1u
vd117 d117 0 1.5
vg117 g117 0 1.2
vb117 b117 0 0
m118 d118 g118 0 b118 vtl w=10u l=0.1u
vd118 d118 0 1.5
vg118 g118 0 1.2
vb118 b118 0 0
m119 d119 g119 0 b119 vtl w=10u l=0.1u
vd119 d119 0 1.5
vg119 g119 0 1.2
vb119 b119 0 -1
m120 d120 g120 0 b120 vtl4 w=10u l=0.1u
vd120 d120 0 1.5
vg120 g120 0 1.2
vb120 b120 0 0
m121 d121 g121 0 b121 vtl4 w=10u l=0.1u
vd121 d121 0 1.5
vg121 g121 0 1.2
vb121 b121 0 -1
m122 d122 g122 0 b122 vtlb w=10u l=0.1u
vd122 d122 0 1.5
vg122 g122 0 1.2
vb122 b122 0 0
m123 d123 g123 0 b123 vtlb w=10u l=0.1u
vd123 d123 0 1.5
vg123 g123 0 1.2
vb123 b123 0 -1
m124 d124 g124 0 b124 vtl4 w=10u l=0.1u
vd124 d124 0 0.3
vg124 g124 0 1.2
vb124 b124 0 0
m125 d125 g125 0 b125 ext w=10u l=0.1u
vd125 d125 0 1.5
vg125 g125 0 1.2
vb125 b125 0 0
m126 d126 g126 0 b126 ext w=10u l=0.1u
vd126 d126 0 0.1
vg126 g126 0 1.2
vb126 b126 0 0
m127 d127 g127 0 b127 ext w=10u l=0.1u
vd127 d127 0 1.5
vg127 g127 0 1.2
vb127 b127 0 -1
m128 d128 g128 0 b128 rsh w=10u l=0.1u nrs=2 nrd=3
vd128 d128 0 1.5
vg128 g128 0 1.2
vb128 b128 0 0
m129 d129 g129 0 b129 rbody w=10u l=0.1u
vd129 d129 0 3
vg129 g129 0 1.2
vb129 b129 0 0
m130 d130 g130 0 b130 ovs w=10u l=0.1u nf=4
vd130 d130 0 1.5
vg130 g130 0 1.2
vb130 b130 0 0
m131 d131 g131 0 b131 ovs w=10u l=0.1u m=3
vd131 d131 0 1.5
vg131 g131 0 1.2
vb131 b131 0 0
m132 d132 g132 0 b132 ovs w=20u l=0.1u nf=2 m=3
vd132 d132 0 1.5
vg132 g132 0 1.2
vb132 b132 0 0
m133 d133 g133 0 b133 ovs w=10u l=0.1u delvto=0.05
vd133 d133 0 1.5
vg133 g133 0 1.2
vb133 b133 0 0
m134 d134 g134 0 b134 ovs w=10u l=0.1u mulu0=0.8
vd134 d134 0 1.5
vg134 g134 0 1.2
vb134 b134 0 0
m135 d135 g135 0 b135 strs w=10u l=0.15u sa=0.3u sb=0.3u
vd135 d135 0 1.5
vg135 g135 0 1.2
vb135 b135 0 0
m136 d136 g136 0 b136 chk1 w=10u l=0.1u
vd136 d136 0 1.5
vg136 g136 0 1.2
vb136 b136 0 0
m137 d137 g137 0 b137 chk0 w=10u l=0.1u
vd137 d137 0 1.5
vg137 g137 0 1.2
vb137 b137 0 0
m138 d138 g138 0 b138 geol w=10u l=0.1u
vd138 d138 0 1.5
vg138 g138 0 1.2
vb138 b138 0 0
m139 d139 g139 0 b139 geol w=2u l=0.2u
vd139 d139 0 1.5
vg139 g139 0 1.2
vb139 b139 0 0
m140 d140 g140 0 b140 geow w=10u l=0.1u
vd140 d140 0 1.5
vg140 g140 0 1.2
vb140 b140 0 0
m141 d141 g141 0 b141 geow w=2u l=0.2u
vd141 d141 0 1.5
vg141 g141 0 1.2
vb141 b141 0 0
m142 d142 g142 0 b142 geop w=10u l=0.1u
vd142 d142 0 1.5
vg142 g142 0 1.2
vb142 b142 0 0
m143 d143 g143 0 b143 geop w=2u l=0.2u
vd143 d143 0 1.5
vg143 g143 0 1.2
vb143 b143 0 0
m144 d144 g144 0 b144 geoa w=10u l=0.1u
vd144 d144 0 1.5
vg144 g144 0 1.2
vb144 b144 0 0
m145 d145 g145 0 b145 geoa w=2u l=0.2u
vd145 d145 0 1.5
vg145 g145 0 1.2
vb145 b145 0 0
m146 d146 g146 0 b146 geob w=10u l=0.1u
vd146 d146 0 1.5
vg146 g146 0 1.2
vb146 b146 0 0
m147 d147 g147 0 b147 geob w=2u l=0.2u
vd147 d147 0 1.5
vg147 g147 0 1.2
vb147 b147 0 0
m148 d148 g148 0 b148 geon w=10u l=0.1u
vd148 d148 0 1.5
vg148 g148 0 1.2
vb148 b148 0 0
m149 d149 g149 0 b149 geon w=10u l=0.1u
vd149 d149 0 0.3
vg149 g149 0 1.2
vb149 b149 0 0
m150 d150 g150 0 b150 geon w=10u l=0.2u
vd150 d150 0 1.5
vg150 g150 0 1.2
vb150 b150 0 0
m151 d151 g151 0 b151 geon w=10u l=0.5u
vd151 d151 0 1.5
vg151 g151 0 1.2
vb151 b151 0 0
m152 d152 g152 0 b152 geo3 w=10u l=0.1u
vd152 d152 0 1.5
vg152 g152 0 1.2
vb152 b152 0 0
m153 d153 g153 0 b153 geo3 w=10u l=0.1u
vd153 d153 0 0.3
vg153 g153 0 1.2
vb153 b153 0 0
m154 d154 g154 0 b154 geo3 w=10u l=0.1u
vd154 d154 0 1.5
vg154 g154 0 1.2
vb154 b154 0 -1
m155 d155 g155 0 b155 geo5 w=10u l=0.1u
vd155 d155 0 0.05
vg155 g155 0 1.2
vb155 b155 0 0
m156 d156 g156 0 b156 geom w=10u l=0.1u
vd156 d156 0 1.5
vg156 g156 0 1.2
vb156 b156 0 0
m157 d157 g157 0 b157 sgnn w=10u l=0.1u
vd157 d157 0 1.5
vg157 g157 0 1.2
vb157 b157 0 0
m158 d158 g158 0 b158 sgno w=10u l=0.1u
vd158 d158 0 1.5
vg158 g158 0 1.2
vb158 b158 0 0
m159 d159 g159 0 b159 sgnz w=10u l=0.1u
vd159 d159 0 1.5
vg159 g159 0 1.2
vb159 b159 0 0
m160 d160 g160 0 b160 f46 w=10u l=0.1u
vd160 d160 0 1.5
vg160 g160 0 1.2
vb160 b160 0 0
m161 d161 g161 0 b161 f46c w=10u l=0.1u
vd161 d161 0 1.5
vg161 g161 0 1.2
vb161 b161 0 0
m162 d162 g162 0 b162 f46 w=10u l=0.1u
vd162 d162 0 1.5
vg162 g162 0 1.2
vb162 b162 0 -1
m163 d163 g163 0 b163 f46 w=10u l=0.1u
vd163 d163 0 0.1
vg163 g163 0 1.2
vb163 b163 0 0
m164 d164 g164 0 b164 f46r w=10u l=0.1u
vd164 d164 0 1.5
vg164 g164 0 1.2
vb164 b164 0 0
m165 d165 g165 0 b165 f465 w=10u l=0.1u
vd165 d165 0 1.5
vg165 g165 0 1.2
vb165 b165 0 0
m166 d166 g166 0 b166 f462 w=10u l=0.1u
vd166 d166 0 1.5
vg166 g166 0 1.2
vb166 b166 0 0
m167 d167 g167 0 b167 f46a w=10u l=0.1u
vd167 d167 0 1.5
vg167 g167 0 1.2
vb167 b167 0 0
m168 d168 g168 0 b168 f46b w=10u l=0.1u
vd168 d168 0 1.5
vg168 g168 0 1.2
vb168 b168 0 0
m169 d169 g169 0 b169 f46 w=10u l=0.1u
vd169 d169 0 0.05
vg169 g169 0 1.2
vb169 b169 0 0
m170 d170 g170 0 b170 f46 w=10u l=0.1u
vd170 d170 0 0.3
vg170 g170 0 1.2
vb170 b170 0 0
m171 d171 g171 0 b171 f46 w=10u l=0.1u
vd171 d171 0 0.6
vg171 g171 0 1.2
vb171 b171 0 0
m172 d172 g172 0 b172 f46 w=10u l=0.1u
vd172 d172 0 3
vg172 g172 0 1.2
vb172 b172 0 0
m173 d173 g173 0 b173 f46 w=10u l=0.1u
vd173 d173 0 1.5
vg173 g173 0 0.2
vb173 b173 0 0
m174 d174 g174 0 b174 f46 w=10u l=0.1u
vd174 d174 0 1.5
vg174 g174 0 0.5
vb174 b174 0 0
m175 d175 g175 0 b175 f46 w=10u l=0.1u
vd175 d175 0 1.5
vg175 g175 0 2.5
vb175 b175 0 0
m176 d176 g176 0 b176 f46 w=10u l=0.05u
vd176 d176 0 1.5
vg176 g176 0 1.2
vb176 b176 0 0
m177 d177 g177 0 b177 f46 w=10u l=0.5u
vd177 d177 0 1.5
vg177 g177 0 1.2
vb177 b177 0 0
m178 d178 g178 0 b178 f46p5 w=10u l=0.1u
vd178 d178 0 1.5
vg178 g178 0 1.2
vb178 b178 0 0
m179 d179 g179 0 b179 f46p3 w=10u l=0.1u
vd179 d179 0 1.5
vg179 g179 0 1.2
vb179 b179 0 0
m180 d180 g180 0 b180 f46v w=10u l=0.1u
vd180 d180 0 1.5
vg180 g180 0 1.2
vb180 b180 0 0
m181 d181 g181 0 b181 f46x w=10u l=0.1u
vd181 d181 0 1.5
vg181 g181 0 1.2
vb181 b181 0 0
m182 d182 g182 0 b182 f46g w=10u l=0.1u
vd182 d182 0 1.5
vg182 g182 0 1.2
vb182 b182 0 0
m183 d183 g183 0 b183 f46m w=10u l=0.1u
vd183 d183 0 1.5
vg183 g183 0 1.2
vb183 b183 0 0
m184 d184 g184 0 b184 f46m w=10u l=0.1u
vd184 d184 0 1.5
vg184 g184 0 1.2
vb184 b184 0 -1
m185 d185 g185 0 b185 f46q w=10u l=0.1u
vd185 d185 0 -1.5
vg185 g185 0 -1.2
vb185 b185 0 0
m186 d186 g186 0 b186 f46 w=10u l=0.1u
vd186 d186 0 -1.5
vg186 g186 0 -0.3
vb186 b186 0 -1.5
m187 d187 g187 0 b187 pon w=10u l=0.1u
vd187 d187 0 -1.5
vg187 g187 0 -1.2
vb187 b187 0 0
m188 d188 g188 0 b188 poff w=10u l=0.1u
vd188 d188 0 -1.5
vg188 g188 0 -1.2
vb188 b188 0 0
m189 d189 g189 0 b189 pon w=10u l=0.1u
vd189 d189 0 -1.5
vg189 g189 0 -1.2
vb189 b189 0 1
m190 d190 g190 0 b190 pon w=10u l=0.1u
vd190 d190 0 -0.1
vg190 g190 0 -1.8
vb190 b190 0 0
m191 d191 g191 0 b191 prr w=10u l=0.1u
vd191 d191 0 -1.5
vg191 g191 0 -1.2
vb191 b191 0 0
m192 d192 g192 0 b192 ovs w=10u l=0.1u
vd192 d192 0 -1.5
vg192 g192 0 -0.3
vb192 b192 0 -1.5
m193 d193 g193 0 b193 rall2 w=10u l=0.1u
vd193 d193 0 -1.5
vg193 g193 0 -0.3
vb193 b193 0 -1.5
m194 d194 g194 0 b194 pon w=10u l=0.1u
vd194 d194 0 1.5
vg194 g194 0 0.3
vb194 b194 0 1.5
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m100[isub] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m101[isub] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m115[vth] @m115[vgsteff] @m115[vdsat] @m115[vdseff] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m116[vth] @m116[vgsteff] @m116[vdsat] @m116[vdseff] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m117[vth] @m117[vgsteff] @m117[vdsat] @m117[vdseff] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m118[vth] @m118[vgsteff] @m118[vdsat] @m118[vdseff] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m119[vth] @m119[vgsteff] @m119[vdsat] @m119[vdseff] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m120[vth] @m120[vgsteff] @m120[vdsat] @m120[vdseff] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m121[vth] @m121[vgsteff] @m121[vdsat] @m121[vdseff] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m122[vth] @m122[vgsteff] @m122[vdsat] @m122[vdseff] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m123[vth] @m123[vgsteff] @m123[vdsat] @m123[vdseff] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m124[vth] @m124[vgsteff] @m124[vdsat] @m124[vdseff] @m124[id] @m124[gm] @m124[gds] @m124[gmbs] @m125[vth] @m125[vgsteff] @m125[vdsat] @m125[vdseff] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m126[vth] @m126[vgsteff] @m126[vdsat] @m126[vdseff] @m126[id] @m126[gm] @m126[gds] @m126[gmbs] @m127[vth] @m127[vgsteff] @m127[vdsat] @m127[vdseff] @m127[id] @m127[gm] @m127[gds] @m127[gmbs] @m128[vth] @m128[vgsteff] @m128[vdsat] @m128[vdseff] @m128[id] @m128[gm] @m128[gds] @m128[gmbs] @m129[vth] @m129[vgsteff] @m129[vdsat] @m129[vdseff] @m129[id] @m129[gm] @m129[gds] @m129[gmbs] @m129[isub] @m130[vth] @m130[vgsteff] @m130[vdsat] @m130[vdseff] @m130[id] @m130[gm] @m130[gds] @m130[gmbs] @m131[vth] @m131[vgsteff] @m131[vdsat] @m131[vdseff] @m131[id] @m131[gm] @m131[gds] @m131[gmbs] @m132[vth] @m132[vgsteff] @m132[vdsat] @m132[vdseff] @m132[id] @m132[gm] @m132[gds] @m132[gmbs] @m133[vth] @m133[vgsteff] @m133[vdsat] @m133[vdseff] @m133[id] @m133[gm] @m133[gds] @m133[gmbs] @m134[vth] @m134[vgsteff] @m134[vdsat] @m134[vdseff] @m134[id] @m134[gm] @m134[gds] @m134[gmbs] @m135[vth] @m135[vgsteff] @m135[vdsat] @m135[vdseff] @m135[id] @m135[gm] @m135[gds] @m135[gmbs] @m136[vth] @m136[vgsteff] @m136[vdsat] @m136[vdseff] @m136[id] @m136[gm] @m136[gds] @m136[gmbs] @m137[vth] @m137[vgsteff] @m137[vdsat] @m137[vdseff] @m137[id] @m137[gm] @m137[gds] @m137[gmbs] @m138[vth] @m138[vgsteff] @m138[vdsat] @m138[vdseff] @m138[id] @m138[gm] @m138[gds] @m138[gmbs] @m139[vth] @m139[vgsteff] @m139[vdsat] @m139[vdseff] @m139[id] @m139[gm] @m139[gds] @m139[gmbs] @m140[vth] @m140[vgsteff] @m140[vdsat] @m140[vdseff] @m140[id] @m140[gm] @m140[gds] @m140[gmbs] @m141[vth] @m141[vgsteff] @m141[vdsat] @m141[vdseff] @m141[id] @m141[gm] @m141[gds] @m141[gmbs] @m142[vth] @m142[vgsteff] @m142[vdsat] @m142[vdseff] @m142[id] @m142[gm] @m142[gds] @m142[gmbs] @m143[vth] @m143[vgsteff] @m143[vdsat] @m143[vdseff] @m143[id] @m143[gm] @m143[gds] @m143[gmbs] @m144[vth] @m144[vgsteff] @m144[vdsat] @m144[vdseff] @m144[id] @m144[gm] @m144[gds] @m144[gmbs] @m145[vth] @m145[vgsteff] @m145[vdsat] @m145[vdseff] @m145[id] @m145[gm] @m145[gds] @m145[gmbs] @m146[vth] @m146[vgsteff] @m146[vdsat] @m146[vdseff] @m146[id] @m146[gm] @m146[gds] @m146[gmbs] @m147[vth] @m147[vgsteff] @m147[vdsat] @m147[vdseff] @m147[id] @m147[gm] @m147[gds] @m147[gmbs] @m148[vth] @m148[vgsteff] @m148[vdsat] @m148[vdseff] @m148[id] @m148[gm] @m148[gds] @m148[gmbs] @m149[vth] @m149[vgsteff] @m149[vdsat] @m149[vdseff] @m149[id] @m149[gm] @m149[gds] @m149[gmbs] @m150[vth] @m150[vgsteff] @m150[vdsat] @m150[vdseff] @m150[id] @m150[gm] @m150[gds] @m150[gmbs] @m151[vth] @m151[vgsteff] @m151[vdsat] @m151[vdseff] @m151[id] @m151[gm] @m151[gds] @m151[gmbs] @m152[vth] @m152[vgsteff] @m152[vdsat] @m152[vdseff] @m152[id] @m152[gm] @m152[gds] @m152[gmbs] @m153[vth] @m153[vgsteff] @m153[vdsat] @m153[vdseff] @m153[id] @m153[gm] @m153[gds] @m153[gmbs] @m154[vth] @m154[vgsteff] @m154[vdsat] @m154[vdseff] @m154[id] @m154[gm] @m154[gds] @m154[gmbs] @m155[vth] @m155[vgsteff] @m155[vdsat] @m155[vdseff] @m155[id] @m155[gm] @m155[gds] @m155[gmbs] @m156[vth] @m156[vgsteff] @m156[vdsat] @m156[vdseff] @m156[id] @m156[gm] @m156[gds] @m156[gmbs] @m157[vth] @m157[vgsteff] @m157[vdsat] @m157[vdseff] @m157[id] @m157[gm] @m157[gds] @m157[gmbs] @m158[vth] @m158[vgsteff] @m158[vdsat] @m158[vdseff] @m158[id] @m158[gm] @m158[gds] @m158[gmbs] @m159[vth] @m159[vgsteff] @m159[vdsat] @m159[vdseff] @m159[id] @m159[gm] @m159[gds] @m159[gmbs] @m160[vth] @m160[vgsteff] @m160[vdsat] @m160[vdseff] @m160[id] @m160[gm] @m160[gds] @m160[gmbs] @m161[vth] @m161[vgsteff] @m161[vdsat] @m161[vdseff] @m161[id] @m161[gm] @m161[gds] @m161[gmbs] @m162[vth] @m162[vgsteff] @m162[vdsat] @m162[vdseff] @m162[id] @m162[gm] @m162[gds] @m162[gmbs] @m163[vth] @m163[vgsteff] @m163[vdsat] @m163[vdseff] @m163[id] @m163[gm] @m163[gds] @m163[gmbs] @m164[vth] @m164[vgsteff] @m164[vdsat] @m164[vdseff] @m164[id] @m164[gm] @m164[gds] @m164[gmbs] @m165[vth] @m165[vgsteff] @m165[vdsat] @m165[vdseff] @m165[id] @m165[gm] @m165[gds] @m165[gmbs] @m166[vth] @m166[vgsteff] @m166[vdsat] @m166[vdseff] @m166[id] @m166[gm] @m166[gds] @m166[gmbs] @m167[vth] @m167[vgsteff] @m167[vdsat] @m167[vdseff] @m167[id] @m167[gm] @m167[gds] @m167[gmbs] @m168[vth] @m168[vgsteff] @m168[vdsat] @m168[vdseff] @m168[id] @m168[gm] @m168[gds] @m168[gmbs] @m169[vth] @m169[vgsteff] @m169[vdsat] @m169[vdseff] @m169[id] @m169[gm] @m169[gds] @m169[gmbs] @m170[vth] @m170[vgsteff] @m170[vdsat] @m170[vdseff] @m170[id] @m170[gm] @m170[gds] @m170[gmbs] @m171[vth] @m171[vgsteff] @m171[vdsat] @m171[vdseff] @m171[id] @m171[gm] @m171[gds] @m171[gmbs] @m172[vth] @m172[vgsteff] @m172[vdsat] @m172[vdseff] @m172[id] @m172[gm] @m172[gds] @m172[gmbs] @m173[vth] @m173[vgsteff] @m173[vdsat] @m173[vdseff] @m173[id] @m173[gm] @m173[gds] @m173[gmbs] @m174[vth] @m174[vgsteff] @m174[vdsat] @m174[vdseff] @m174[id] @m174[gm] @m174[gds] @m174[gmbs] @m175[vth] @m175[vgsteff] @m175[vdsat] @m175[vdseff] @m175[id] @m175[gm] @m175[gds] @m175[gmbs] @m176[vth] @m176[vgsteff] @m176[vdsat] @m176[vdseff] @m176[id] @m176[gm] @m176[gds] @m176[gmbs] @m177[vth] @m177[vgsteff] @m177[vdsat] @m177[vdseff] @m177[id] @m177[gm] @m177[gds] @m177[gmbs] @m178[vth] @m178[vgsteff] @m178[vdsat] @m178[vdseff] @m178[id] @m178[gm] @m178[gds] @m178[gmbs] @m179[vth] @m179[vgsteff] @m179[vdsat] @m179[vdseff] @m179[id] @m179[gm] @m179[gds] @m179[gmbs] @m180[vth] @m180[vgsteff] @m180[vdsat] @m180[vdseff] @m180[id] @m180[gm] @m180[gds] @m180[gmbs] @m181[vth] @m181[vgsteff] @m181[vdsat] @m181[vdseff] @m181[id] @m181[gm] @m181[gds] @m181[gmbs] @m182[vth] @m182[vgsteff] @m182[vdsat] @m182[vdseff] @m182[id] @m182[gm] @m182[gds] @m182[gmbs] @m183[vth] @m183[vgsteff] @m183[vdsat] @m183[vdseff] @m183[id] @m183[gm] @m183[gds] @m183[gmbs] @m184[vth] @m184[vgsteff] @m184[vdsat] @m184[vdseff] @m184[id] @m184[gm] @m184[gds] @m184[gmbs] @m185[vth] @m185[vgsteff] @m185[vdsat] @m185[vdseff] @m185[id] @m185[gm] @m185[gds] @m185[gmbs] @m186[vth] @m186[vgsteff] @m186[vdsat] @m186[vdseff] @m186[id] @m186[gm] @m186[gds] @m186[gmbs] @m187[vth] @m187[vgsteff] @m187[vdsat] @m187[vdseff] @m187[id] @m187[gm] @m187[gds] @m187[gmbs] @m188[vth] @m188[vgsteff] @m188[vdsat] @m188[vdseff] @m188[id] @m188[gm] @m188[gds] @m188[gmbs] @m189[vth] @m189[vgsteff] @m189[vdsat] @m189[vdseff] @m189[id] @m189[gm] @m189[gds] @m189[gmbs] @m190[vth] @m190[vgsteff] @m190[vdsat] @m190[vdseff] @m190[id] @m190[gm] @m190[gds] @m190[gmbs] @m191[vth] @m191[vgsteff] @m191[vdsat] @m191[vdseff] @m191[id] @m191[gm] @m191[gds] @m191[gmbs] @m192[vth] @m192[vgsteff] @m192[vdsat] @m192[vdseff] @m192[id] @m192[gm] @m192[gds] @m192[gmbs] @m193[vth] @m193[vgsteff] @m193[vdsat] @m193[vdseff] @m193[id] @m193[gm] @m193[gds] @m193[gmbs] @m194[vth] @m194[vgsteff] @m194[vdsat] @m194[vdseff] @m194[id] @m194[gm] @m194[gds] @m194[gmbs]
.op
