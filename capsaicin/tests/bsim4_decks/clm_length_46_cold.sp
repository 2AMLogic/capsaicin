* BSIM4 CLM and SCBE length (litl) on the 4.6 line: the fix of 4.6.3.
* On the 4.5 line litl = sqrt(3 TOXE XJ), the fixed Si/SiO2 permittivity ratio 11.7 / 3.9 under
* the radical. The fix of 4.6.3 adds the missing term 3.9 / epsrox, so a 4.6 card carries
* litl = sqrt(3 (3.9 / epsrox) TOXE XJ), and the two lines print alike at epsrox = 3.9. The
* length enters the CLM coefficient (5.7.5), the SCBE exponent (5.7.14) and the velocity
* overshoot (5.9.3). With a0 = b0 = 0 the junction depth enters the current through it alone.
* The cards are the highk and lowk cards of output_conductance.sp beside a control at 3.9.
* m1 to m6 hold the control at 3.9 and epsrox of 2.5 and 5.2 on both lines at 3 V; m7 to m10
* repeat 2.5 and 5.2 at 5 V. m11 to m14 take epsrox of 1 and 20 on both lines.
* m15 and m16 sit in the linear region at 0.5 V, m17 near threshold, m18 at a reverse body
* bias of -1.5 V, m19 on a 0.15 um channel and m20 on a 10 um one. m21 has four fingers and
* m22 m = 3. m23 is in reverse operation.
* m24 to m28 add an active SCBE term (pscbe1 = 6.6469e8, pscbe2 = 1e-3) at epsrox of 2.5 and
* 5.2, at 3 V and 5 V. m29 to m32 add velocity overshoot (lambda = 1e-9) at the same two
* dielectrics, on a 0.15 um channel and on a 1 um one at 5 V.
* m33 and m34 put the internal resistance behind the length (rdsw = 200, prwg = 0.5) and m35
* and m36 the external one (rdsmod = 1, rsw = 100, rdw = 300), on both lines.
* m37 is a checked card. m38 writes another physical oxide, toxp = 7e-9, and m39 another
* junction depth, xj = 3e-7. m40 is a p-channel card at the mirrored biases.
* m41 and m42 name the releases 4.62 and 4.65.
* m43 and m44 are m5 of source_velocity.sp, the wide card with the source-end velocity limit,
* on both lines.
* m45 and m46 are the law itself: the 4.5 cards whose junction depth is m4's and m6's times
* 3.9 / epsrox (xj = 2.34e-7 at 2.5 and 1.125e-7 at 5.2), which the oracle prints as the 4.6
* cards to all digits, since with pdiblc1 = pdiblc2 = 0 and a0 = b0 = 0 the depth enters the
* current through this length alone.
* m47 and m48 carry the bulk charge factor (a0 = 1) at epsrox = 2.5 on both lines.
* Each instance has eight observables at 2e-4 relative.
* clm_length_46_temperature.sp and clm_length_46_cold.sp repeat the instances at 125 C and -40 C.
* reltol: 2e-4
.model p45_39 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=3.9
.model p46_39 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=3.9
.model p45_25 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model p46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model p45_52 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=5.2
.model p46_52 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=5.2
.model p45_1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=1
.model p46_1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=1
.model p45_20 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=20
.model p46_20 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=20
.model s45_25 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 pscbe2=1e-3 paramchk=0 xj=1.5e-7 epsrox=2.5
.model s46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 pscbe2=1e-3 paramchk=0 xj=1.5e-7 epsrox=2.5
.model s46_52 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 pscbe2=1e-3 paramchk=0 xj=1.5e-7 epsrox=5.2
.model o45_25 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 lambda=1e-9 epsrox=2.5
.model o46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 lambda=1e-9 epsrox=2.5
.model o46_52 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 lambda=1e-9 epsrox=5.2
.model r45_25 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0.5 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model r46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0.5 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model e45_52 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=5.2 rdsmod=1 rsw=100 rdw=300
.model e46_52 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=5.2 rdsmod=1 rsw=100 rdw=300
.model c46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=1 xj=1.5e-7 epsrox=2.5
.model x46_52 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=7e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=5.2
.model j46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=3e-7 epsrox=2.5
.model n46_25 pmos level=54 version=4.6 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model v462_25 nmos level=54 version=4.62 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model v465_52 nmos level=54 version=4.65 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=5.2
.model d45_25 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=2.34e-7 epsrox=2.5
.model d45_52 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=0 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.125e-7 epsrox=5.2
.model b46_25 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model b45_25 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 xj=1.5e-7 epsrox=2.5
.model wide45 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 lc=4e-7 xn=4 dwg=8e-8 dwb=2e-8 toxp=7e-9 epsrox=2.5 pscbe2=0
.model wide46 nmos level=54 version=4.6 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0 ud=0 rdsw=0 vtl=2e4 lc=4e-7 xn=4 dwg=8e-8 dwb=2e-8 toxp=7e-9 epsrox=2.5 pscbe2=0
.temp -40
m1 d1 g1 0 0 p45_39 w=10u l=1u
vd1 d1 0 3.0
vg1 g1 0 1.5
m2 d2 g2 0 0 p46_39 w=10u l=1u
vd2 d2 0 3.0
vg2 g2 0 1.5
m3 d3 g3 0 0 p45_25 w=10u l=1u
vd3 d3 0 3.0
vg3 g3 0 1.5
m4 d4 g4 0 0 p46_25 w=10u l=1u
vd4 d4 0 3.0
vg4 g4 0 1.5
m5 d5 g5 0 0 p45_52 w=10u l=1u
vd5 d5 0 3.0
vg5 g5 0 1.5
m6 d6 g6 0 0 p46_52 w=10u l=1u
vd6 d6 0 3.0
vg6 g6 0 1.5
m7 d7 g7 0 0 p45_25 w=10u l=1u
vd7 d7 0 5.0
vg7 g7 0 1.5
m8 d8 g8 0 0 p46_25 w=10u l=1u
vd8 d8 0 5.0
vg8 g8 0 1.5
m9 d9 g9 0 0 p45_52 w=10u l=1u
vd9 d9 0 5.0
vg9 g9 0 1.5
m10 d10 g10 0 0 p46_52 w=10u l=1u
vd10 d10 0 5.0
vg10 g10 0 1.5
m11 d11 g11 0 0 p45_1 w=10u l=1u
vd11 d11 0 3.0
vg11 g11 0 1.5
m12 d12 g12 0 0 p46_1 w=10u l=1u
vd12 d12 0 3.0
vg12 g12 0 1.5
m13 d13 g13 0 0 p45_20 w=10u l=1u
vd13 d13 0 3.0
vg13 g13 0 1.5
m14 d14 g14 0 0 p46_20 w=10u l=1u
vd14 d14 0 3.0
vg14 g14 0 1.5
m15 d15 g15 0 0 p46_25 w=10u l=1u
vd15 d15 0 0.5
vg15 g15 0 1.5
m16 d16 g16 0 0 p46_52 w=10u l=1u
vd16 d16 0 0.5
vg16 g16 0 1.5
m17 d17 g17 0 0 p46_25 w=10u l=1u
vd17 d17 0 3.0
vg17 g17 0 0.35
m18 d18 g18 0 b18 p46_52 w=10u l=1u
vd18 d18 0 3.0
vg18 g18 0 1.5
vb18 b18 0 -1.5
m19 d19 g19 0 0 p46_25 w=10u l=0.15u
vd19 d19 0 3.0
vg19 g19 0 1.5
m20 d20 g20 0 0 p46_52 w=10u l=10u
vd20 d20 0 3.0
vg20 g20 0 1.5
m21 d21 g21 0 0 p46_25 w=40u l=1u nf=4
vd21 d21 0 3.0
vg21 g21 0 1.5
m22 d22 g22 0 0 p46_52 w=10u l=1u m=3
vd22 d22 0 3.0
vg22 g22 0 1.5
m23 0 g23 d23 0 p46_25 w=10u l=1u
vd23 d23 0 3.0
vg23 g23 0 1.5
m24 d24 g24 0 0 s45_25 w=10u l=1u
vd24 d24 0 3.0
vg24 g24 0 1.5
m25 d25 g25 0 0 s46_25 w=10u l=1u
vd25 d25 0 3.0
vg25 g25 0 1.5
m26 d26 g26 0 0 s46_52 w=10u l=1u
vd26 d26 0 3.0
vg26 g26 0 1.5
m27 d27 g27 0 0 s46_25 w=10u l=1u
vd27 d27 0 5.0
vg27 g27 0 1.5
m28 d28 g28 0 0 s46_52 w=10u l=1u
vd28 d28 0 5.0
vg28 g28 0 1.5
m29 d29 g29 0 0 o45_25 w=10u l=0.15u
vd29 d29 0 3.0
vg29 g29 0 1.5
m30 d30 g30 0 0 o46_25 w=10u l=0.15u
vd30 d30 0 3.0
vg30 g30 0 1.5
m31 d31 g31 0 0 o46_52 w=10u l=0.15u
vd31 d31 0 3.0
vg31 g31 0 1.5
m32 d32 g32 0 0 o46_25 w=10u l=1u
vd32 d32 0 5.0
vg32 g32 0 1.5
m33 d33 g33 0 0 r45_25 w=10u l=1u
vd33 d33 0 3.0
vg33 g33 0 1.5
m34 d34 g34 0 0 r46_25 w=10u l=1u
vd34 d34 0 3.0
vg34 g34 0 1.5
m35 d35 g35 0 0 e45_52 w=10u l=1u
vd35 d35 0 3.0
vg35 g35 0 1.5
m36 d36 g36 0 0 e46_52 w=10u l=1u
vd36 d36 0 3.0
vg36 g36 0 1.5
m37 d37 g37 0 0 c46_25 w=10u l=1u
vd37 d37 0 3.0
vg37 g37 0 1.5
m38 d38 g38 0 0 x46_52 w=10u l=1u
vd38 d38 0 3.0
vg38 g38 0 1.5
m39 d39 g39 0 0 j46_25 w=10u l=1u
vd39 d39 0 3.0
vg39 g39 0 1.5
m40 d40 g40 0 0 n46_25 w=10u l=1u
vd40 d40 0 -3.0
vg40 g40 0 -1.5
m41 d41 g41 0 0 v462_25 w=10u l=1u
vd41 d41 0 3.0
vg41 g41 0 1.5
m42 d42 g42 0 0 v465_52 w=10u l=1u
vd42 d42 0 3.0
vg42 g42 0 1.5
m43 d43 g43 0 b43 wide45 w=10u l=0.5u nf=2 m=3
vd43 d43 0 2.0
vg43 g43 0 1.5
vb43 b43 0 -1.0
m44 d44 g44 0 b44 wide46 w=10u l=0.5u nf=2 m=3
vd44 d44 0 2.0
vg44 g44 0 1.5
vb44 b44 0 -1.0
m45 d45 g45 0 0 d45_25 w=10u l=1u
vd45 d45 0 3.0
vg45 g45 0 1.5
m46 d46 g46 0 0 d45_52 w=10u l=1u
vd46 d46 0 3.0
vg46 g46 0 1.5
m47 d47 g47 0 0 b46_25 w=10u l=1u
vd47 d47 0 3.0
vg47 g47 0 1.5
m48 d48 g48 0 0 b45_25 w=10u l=1u
vd48 d48 0 3.0
vg48 g48 0 1.5
.op
* observe: @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs]
