* BSIM4.6 mobility. The ud term at mobmod 0 to 2, stress and the temperature law of ucs at mobmod 3.
* reltol: 2e-4
.temp -40
.model old nmos vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.5
.model zero nmos vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.5 ud=0
.model lod nmos vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.62
.model written nmos vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.6 ud=100000000000000.0
.model shift nmos vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.65 ud=3e+16 stk2=2e-08 steta0=1e-08 dsub=0.1 tku0=0.5
.model plod pmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.6 ud=3e+16 stk2=2e-08 steta0=1e-08 dsub=0.1 tku0=0.5 vth0=-0.3
.model mob nmos level=54 vth0=0.3 k1=0.275 k2=0 toxe=4e-9 u0=0.04 lpe0=0 dvt0=0 k3=0 eta0=0.08 ud=3e15 rdsw=0 dsub=0.1 pscbe2=0 version=4.6
.model udt nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dsub=0.1 ud1=0 lud1=1e16 wud1=1e17 pud1=2e17
.model control nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=0
.model ud0 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=0
.model low0 nmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=0 vth0=0.005
.model negative0 nmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=0 vth0=-0.3
.model body0 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 etab=0 dvt0=0 dvt0w=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=0 eta0=0.08 dsub=0.1 ua=1e-10 ub=1e-18 uc=-1e-10 ud1=1e16 ud=1e16 lud=3e15 rdsw=150
.model ud1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=1
.model low1 nmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=1 vth0=0.005
.model negative1 nmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=1 vth0=-0.3
.model body1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 etab=0 dvt0=0 dvt0w=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=1 eta0=0.08 dsub=0.1 ua=1e-10 ub=1e-18 uc=-0.05 ud1=1e16 ud=1e16 lud=3e15 rdsw=150
.model ud2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2
.model low2 nmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 vth0=0.005
.model negative2 nmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 vth0=-0.3
.model body2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 etab=0 dvt0=0 dvt0w=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=2 eta0=0.08 dsub=0.1 ua=1e-15 ub=1e-18 uc=-1e-16 ud1=1e16 ud=1e16 lud=3e15 rdsw=150
.model npoly nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 ngate=1e20 rdsmod=1 rdw=100 rsw=150 prwg=0.4
.model univp pmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 ua=1e-10 uc=-1e-10 tempmod=3 ud1=0.7 vth0=-0.3
.model hk nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30
.model hk0 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=0
.model hks nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 cdsc=0.001 dvt1=0.25 voffl=1e-9 voff=-0.05 tvoff=0.001 minv=0.2 cdscd=0.0001
.model hkp pmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 vth0=-0.3
.model hkfixed nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ucste=0
.model tm0 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 tempmod=0 ucste=0.5
.model tm1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 tempmod=1 ucste=0.5
.model tm2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 tempmod=2 ucste=0.5
.model tm3 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 tempmod=3 ucste=0.5
.model hkbin nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ucste=-0.5 lucste=0.5 wucste=2 pucste=3
.model hkpbin pmos level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ucste=-0.15 ucs=1.2 lucs=0.1 ud1=20 vth0=-0.3
.model hklod nmos vth0=0.3 level=54 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 version=4.62 mobmod=3 ud=30 ua=0.2 uc=-0.1
.model ucsneg nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ua=0.2 ucs=-1
.model ucslength nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ua=0.2 lucs=-2 paramchk=1
.model ucszero nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ua=0.2 ucs=0
.model euneg nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ua=0.2 eu=-1
.model eulength nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ua=0.2 leu=-2 paramchk=1
.model euzero nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=30 ua=0.2 eu=0
.model univneg nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 ua=0.2 eu=-1
.model univlength nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 ua=0.2 leu=-2 paramchk=1
.model univzero nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 ua=0.2 eu=0
.model oldunineg nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 version=4.5 ua=0.2 eu=-1
.model oldunilength nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 version=4.5 ua=0.2 leu=-2 paramchk=1
.model oldunizero nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 ud=1e17 mobmod=2 version=4.5 ua=0.2 eu=0
.model off1 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=1000 ucs=0.1 ucste=0 voff=0.75
.model off2 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=1000 ucs=0.1 ucste=0 voff=0.8
.model off3 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=1000 ucs=0.1 ucste=0 voff=1.2
.model off4 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=1000 ucs=0.1 ucste=0 voff=1.5
.model off5 nmos level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 version=4.6 a0=0 at=0 vsat=8e4 ua1=0 ub1=0 uc1=0 mobmod=3 ud=1000 ucs=0.1 ucste=0 voff=1.6
vn1 n1 0 0.02
vn2 n2 0 0.6
vn3 n3 0 0.18
vn4 n4 0 1
vn5 n5 0 1.5
vn6 n6 0 -1
vn7 n7 0 -0.1
vn8 n8 0 1.2
vn9 n9 0 -0.5
vn10 n10 0 -1.5
vn11 n11 0 0.1
vn12 n12 0 -1.2
vn13 n13 0 0.5
vn14 n14 0 0.05
vn15 n15 0 0.3
vn16 n16 0 0.15
vn17 n17 0 -0.3
vn18 n18 0 0.25
vn19 n19 0 0.8
vn20 n20 0 1.7
vn21 n21 0 0.2
* stress_effect.sp m17 and m21. Compare 4.5 with omitted and zero ud, 4.62 with omitted ud, and 4.6 at 1e14.
m1 n1 n2 0 0 old w=10u l=1u sa=1u sb=1u
m2 n1 n2 0 0 zero w=10u l=1u sa=1u sb=1u
m3 n1 n2 0 0 lod w=10u l=1u sa=1u sb=1u
m4 n1 n2 0 0 written w=10u l=1u sa=1u sb=1u
m5 n1 n3 0 0 old w=10u l=1u sa=1u sb=1u
m6 n1 n3 0 0 zero w=10u l=1u sa=1u sb=1u
m7 n1 n3 0 0 lod w=10u l=1u sa=1u sb=1u
m8 n1 n3 0 0 written w=10u l=1u sa=1u sb=1u
m9 n4 n5 0 n6 lod w=10u l=1u nf=2 m=3 sa=0.4u sb=0.8u sd=0.2u
m10 n7 n8 0 n9 lod w=10u l=1u sa=1u sb=1u
m11 n4 n5 0 n6 shift w=10u l=1u nf=2 m=3 sa=0.4u sb=0.8u sd=0.2u
m12 n7 n8 0 n9 shift w=10u l=1u sa=1u sb=1u
m13 n6 n10 0 n4 plod w=10u l=1u nf=2 m=3 sa=0.4u sb=0.8u sd=0.2u
m14 n11 n12 0 n13 plod w=10u l=1u sa=1u sb=1u
* source_velocity.sp m8 and geometry_ud1_46.sp m1 on the 4.6 line.
m15 n11 n5 0 n6 mob w=10u l=0.3u
m16 n11 n5 0 n6 udt w=10u l=1u
* At zero vertical field coefficients, Vdsat isolates the ud contribution for all three mobility models.
m17 n14 n5 0 0 control w=10u l=1u
m18 n14 n5 0 0 ud0 w=10u l=1u
m19 n14 n15 0 0 ud0 w=10u l=1u
m20 n14 n16 0 0 ud0 w=10u l=1u
m21 n14 n16 0 0 low0 w=10u l=1u
m22 n14 n17 0 0 negative0 w=10u l=1u
m23 n14 n11 0 0 negative0 w=10u l=1u
m24 n4 n5 0 n6 body0 w=5u l=0.4u
m25 n11 n5 0 n18 body0 w=10u l=1u
m26 n14 n5 0 0 ud1 w=10u l=1u
m27 n14 n15 0 0 ud1 w=10u l=1u
m28 n14 n16 0 0 ud1 w=10u l=1u
m29 n14 n16 0 0 low1 w=10u l=1u
m30 n14 n17 0 0 negative1 w=10u l=1u
m31 n14 n11 0 0 negative1 w=10u l=1u
m32 n4 n5 0 n6 body1 w=5u l=0.4u
m33 n11 n5 0 n18 body1 w=10u l=1u
m34 n14 n5 0 0 ud2 w=10u l=1u
m35 n14 n15 0 0 ud2 w=10u l=1u
m36 n14 n16 0 0 ud2 w=10u l=1u
m37 n14 n16 0 0 low2 w=10u l=1u
m38 n14 n17 0 0 negative2 w=10u l=1u
m39 n14 n11 0 0 negative2 w=10u l=1u
m40 n4 n5 0 n6 body2 w=5u l=0.4u
m41 n11 n5 0 n18 body2 w=10u l=1u
m42 n19 n20 0 n9 npoly w=10u l=1u
m43 n6 n10 0 n13 univp w=10u l=1u nf=2 m=3 sa=0.4u sb=0.8u sd=0.2u
* High-k pairs. The short-channel factor enters the reference overdrive through cdsc.
m44 n14 n5 0 0 hk0 w=10u l=1u
m45 n14 n5 0 0 hk w=10u l=1u
m46 n14 n15 0 0 hk w=10u l=1u
m47 n14 n13 0 0 hk w=10u l=1u
m48 n14 n5 0 0 hk0 w=10u l=0.15u
m49 n14 n5 0 0 hk w=10u l=0.15u
m50 n14 n15 0 0 hk w=10u l=0.15u
m51 n14 n13 0 0 hk w=10u l=0.15u
m52 n14 n5 0 0 hk0 w=10u l=0.05u
m53 n14 n5 0 0 hk w=10u l=0.05u
m54 n14 n15 0 0 hk w=10u l=0.05u
m55 n14 n13 0 0 hk w=10u l=0.05u
m56 n4 n5 0 n9 hks w=1u l=0.2u
m57 n6 n10 0 n13 hkp w=5u l=0.25u
* The temperature exponent of ucs. Compare all tempmod settings and geometry scaling with the explicit value.
m58 n14 n5 0 0 hkfixed w=10u l=1u
m59 n14 n5 0 0 tm0 w=10u l=1u
m60 n14 n16 0 0 tm0 w=10u l=1u
m61 n14 n5 0 0 tm1 w=10u l=1u
m62 n14 n16 0 0 tm1 w=10u l=1u
m63 n14 n5 0 0 tm2 w=10u l=1u
m64 n14 n16 0 0 tm2 w=10u l=1u
m65 n14 n5 0 0 tm3 w=10u l=1u
m66 n14 n16 0 0 tm3 w=10u l=1u
m67 n14 n5 0 0 hkbin w=10u l=1u
m68 n9 n12 0 n21 hkpbin w=10u l=1u nf=2 m=3 sa=0.4u sb=0.8u sd=0.2u
m69 n13 n5 0 n9 hklod w=10u l=1u nf=2 m=3 sa=0.4u sb=0.8u sd=0.2u
* Negative scaled exponents and their zero controls.
m70 n14 n5 0 0 ucsneg w=10u l=1u
m71 n14 n5 0 0 ucslength w=10u l=1u
m72 n14 n5 0 0 ucszero w=10u l=1u
m73 n14 n5 0 0 euneg w=10u l=1u
m74 n14 n5 0 0 eulength w=10u l=1u
m75 n14 n5 0 0 euzero w=10u l=1u
m76 n14 n5 0 0 univneg w=10u l=1u
m77 n14 n5 0 0 univlength w=10u l=1u
m78 n14 n5 0 0 univzero w=10u l=1u
m79 n14 n5 0 0 oldunineg w=10u l=1u
m80 n14 n5 0 0 oldunilength w=10u l=1u
m81 n14 n5 0 0 oldunizero w=10u l=1u
* The high-k reference overdrive reaches its exponential limit while the applied gate stays in strong inversion.
vn22 n22 0 4.5
m82 n14 n22 0 0 off1 w=2u l=0.15u
m83 n14 n22 0 0 off2 w=2u l=0.15u
m84 n14 n22 0 0 off3 w=2u l=0.15u
m85 n14 n22 0 0 off4 w=2u l=0.15u
m86 n14 n22 0 0 off5 w=2u l=0.15u
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs]
.op
