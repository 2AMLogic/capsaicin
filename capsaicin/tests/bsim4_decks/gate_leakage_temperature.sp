* Gate-induced drain and source leakage (chapter 6) at 125 C.
* Gate, drain and body sweeps and reverse operation on both polarities and releases; nf, m, dwj,
* the l/w/p terms, poly depletion, tempmod, terminal resistances (rsh, rdsmod) and rbodymod 0/1/2.
.model n45 nmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6
.model n46 nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6
.model p45 pmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6
.model p46 pmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6
.model omit nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 egisl=0.5
.model fingers nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6
.model pfingers pmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8
.model dwj nmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 dwj=5e-7
.model geom nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 lagidl=1e-8 wagidl=2e-8 pagidl=1e-14 lbgidl=50 wbgidl=80 pbgidl=1e-5 lcgidl=0.02 wcgidl=0.03 pcgidl=1e-8 legidl=0.02 wegidl=0.03 pegidl=1e-8 lagisl=2e-8 wagisl=1e-8 pagisl=2e-14 lbgisl=30 wbgisl=60 pbgisl=2e-5 lcgisl=0.01 wcgisl=0.02 pcgisl=2e-8 legisl=0.03 wegisl=0.02 pegisl=2e-8
.model geom45 pmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 lagidl=1e-8 wagidl=2e-8 pagidl=1e-14 lbgidl=50 wbgidl=80 lcgidl=0.02 wegidl=0.03 pegidl=1e-8
.model poly nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 ngate=5e18 vfb=-1.2
.model ppoly pmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 ngate=5e18 vfb=-1.2
.model tmod0 nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 tempmod=0 kt1=-0.3 ute=-1.2
.model tmod1 nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 tempmod=1 at=0 kt1=-0.3 ute=-1.2
.model tmod1p pmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 tempmod=1 at=0 kt1=-0.3
.model rsh nmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 rsh=1e4
.model rsh46 pmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 rsh=1e4
.model rds0 nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 rdsmod=0 rdsw=200 rsh=100
.model rds1 nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 rdsmod=1 rsw=2e4 rdw=3e4 prt=0
.model prds1 pmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 rdsmod=1 rsw=2e4 rdw=2e4 tempmod=1 at=0
.model rb0 nmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 rbodymod=0 rbpb=1e6
.model rb1 nmos version=4.5 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 rbodymod=1 rbpb=3e6 rbps=3e6 rbpd=3e6 rbdb=3e6 rbsb=3e6
.model rb1p pmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 rbodymod=1 rbpb=3e6 rbps=3e6 rbpd=3e6 rbdb=3e6 rbsb=3e6
.model rb2 nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 rbodymod=2 rbps0=3e6 rbpd0=3e6 rbpbx0=3e6 rbpby0=3e6 rbsbx0=3e6 rbsby0=3e6 rbdbx0=3e6 rbdby0=3e6
.model rbrds nmos version=4.62 level=54 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 jss=0 jsd=0 jsws=0 jswd=0 agidl=1e-7 bgidl=1.5e9 cgidl=0.5 egidl=0.8 agisl=2e-7 bgisl=1.8e9 cgisl=0.3 egisl=0.6 rbodymod=1 rbpb=3e6 rbps=3e6 rbpd=3e6 rbdb=3e6 rbsb=3e6 rdsmod=1 rsw=2e4 rdw=2e4
m1 d1 g1 0 b1 n45 w=10u l=1u as=10p ad=10p
vd1 d1 0 2
vg1 g1 0 -2
vb1 b1 0 -0.5
m2 d2 g2 0 b2 n45 w=10u l=1u as=10p ad=10p
vd2 d2 0 2
vg2 g2 0 -1
vb2 b2 0 -0.5
m3 d3 g3 0 b3 n45 w=10u l=1u as=10p ad=10p
vd3 d3 0 2
vg3 g3 0 0
vb3 b3 0 -0.5
m4 d4 g4 0 b4 n45 w=10u l=1u as=10p ad=10p
vd4 d4 0 2
vg4 g4 0 0.6
vb4 b4 0 -0.5
m5 d5 g5 0 b5 n45 w=10u l=1u as=10p ad=10p
vd5 d5 0 1
vg5 g5 0 -1
vb5 b5 0 -0.5
m6 d6 g6 0 b6 n45 w=10u l=1u as=10p ad=10p
vd6 d6 0 1.5
vg6 g6 0 -1
vb6 b6 0 -0.5
m7 d7 g7 0 b7 n45 w=10u l=1u as=10p ad=10p
vd7 d7 0 2.5
vg7 g7 0 -1
vb7 b7 0 -0.5
m8 d8 g8 0 b8 n45 w=10u l=1u as=10p ad=10p
vd8 d8 0 2
vg8 g8 0 -1
vb8 b8 0 0
m9 d9 g9 0 b9 n45 w=10u l=1u as=10p ad=10p
vd9 d9 0 2
vg9 g9 0 -1
vb9 b9 0 -0.1
m10 d10 g10 0 b10 n45 w=10u l=1u as=10p ad=10p
vd10 d10 0 2
vg10 g10 0 -1
vb10 b10 0 -2
m11 d11 g11 0 b11 n45 w=10u l=1u as=10p ad=10p
vd11 d11 0 2
vg11 g11 0 -1
vb11 b11 0 0.3
m12 d12 g12 0 b12 n45 w=10u l=1u as=10p ad=10p
vd12 d12 0 -1.5
vg12 g12 0 -2
vb12 b12 0 -2
m13 d13 g13 0 b13 n45 w=10u l=1u as=10p ad=10p
vd13 d13 0 -2
vg13 g13 0 -1.2
vb13 b13 0 -2.5
m14 d14 g14 0 b14 n45 w=10u l=1u as=10p ad=10p
vd14 d14 0 0
vg14 g14 0 -2
vb14 b14 0 -1
m15 d15 g15 0 b15 n46 w=10u l=1u as=10p ad=10p
vd15 d15 0 2
vg15 g15 0 -2
vb15 b15 0 -0.5
m16 d16 g16 0 b16 n46 w=10u l=1u as=10p ad=10p
vd16 d16 0 2
vg16 g16 0 -1
vb16 b16 0 -0.5
m17 d17 g17 0 b17 n46 w=10u l=1u as=10p ad=10p
vd17 d17 0 2
vg17 g17 0 0
vb17 b17 0 -0.5
m18 d18 g18 0 b18 n46 w=10u l=1u as=10p ad=10p
vd18 d18 0 2
vg18 g18 0 0.6
vb18 b18 0 -0.5
m19 d19 g19 0 b19 n46 w=10u l=1u as=10p ad=10p
vd19 d19 0 1
vg19 g19 0 -1
vb19 b19 0 -0.5
m20 d20 g20 0 b20 n46 w=10u l=1u as=10p ad=10p
vd20 d20 0 1.5
vg20 g20 0 -1
vb20 b20 0 -0.5
m21 d21 g21 0 b21 n46 w=10u l=1u as=10p ad=10p
vd21 d21 0 2.5
vg21 g21 0 -1
vb21 b21 0 -0.5
m22 d22 g22 0 b22 n46 w=10u l=1u as=10p ad=10p
vd22 d22 0 2
vg22 g22 0 -1
vb22 b22 0 0
m23 d23 g23 0 b23 n46 w=10u l=1u as=10p ad=10p
vd23 d23 0 2
vg23 g23 0 -1
vb23 b23 0 -0.1
m24 d24 g24 0 b24 n46 w=10u l=1u as=10p ad=10p
vd24 d24 0 2
vg24 g24 0 -1
vb24 b24 0 -2
m25 d25 g25 0 b25 n46 w=10u l=1u as=10p ad=10p
vd25 d25 0 2
vg25 g25 0 -1
vb25 b25 0 0.3
m26 d26 g26 0 b26 n46 w=10u l=1u as=10p ad=10p
vd26 d26 0 -1.5
vg26 g26 0 -2
vb26 b26 0 -2
m27 d27 g27 0 b27 n46 w=10u l=1u as=10p ad=10p
vd27 d27 0 -2
vg27 g27 0 -1.2
vb27 b27 0 -2.5
m28 d28 g28 0 b28 n46 w=10u l=1u as=10p ad=10p
vd28 d28 0 0
vg28 g28 0 -2
vb28 b28 0 -1
m29 d29 g29 0 b29 p45 w=10u l=1u as=10p ad=10p
vd29 d29 0 -2
vg29 g29 0 2
vb29 b29 0 0.5
m30 d30 g30 0 b30 p45 w=10u l=1u as=10p ad=10p
vd30 d30 0 -2
vg30 g30 0 1
vb30 b30 0 0.5
m31 d31 g31 0 b31 p45 w=10u l=1u as=10p ad=10p
vd31 d31 0 -2
vg31 g31 0 0
vb31 b31 0 0.5
m32 d32 g32 0 b32 p45 w=10u l=1u as=10p ad=10p
vd32 d32 0 -2
vg32 g32 0 -0.6
vb32 b32 0 0.5
m33 d33 g33 0 b33 p45 w=10u l=1u as=10p ad=10p
vd33 d33 0 -1
vg33 g33 0 1
vb33 b33 0 0.5
m34 d34 g34 0 b34 p45 w=10u l=1u as=10p ad=10p
vd34 d34 0 -1.5
vg34 g34 0 1
vb34 b34 0 0.5
m35 d35 g35 0 b35 p45 w=10u l=1u as=10p ad=10p
vd35 d35 0 -2.5
vg35 g35 0 1
vb35 b35 0 0.5
m36 d36 g36 0 b36 p45 w=10u l=1u as=10p ad=10p
vd36 d36 0 -2
vg36 g36 0 1
vb36 b36 0 0
m37 d37 g37 0 b37 p45 w=10u l=1u as=10p ad=10p
vd37 d37 0 -2
vg37 g37 0 1
vb37 b37 0 0.1
m38 d38 g38 0 b38 p45 w=10u l=1u as=10p ad=10p
vd38 d38 0 -2
vg38 g38 0 1
vb38 b38 0 2
m39 d39 g39 0 b39 p45 w=10u l=1u as=10p ad=10p
vd39 d39 0 -2
vg39 g39 0 1
vb39 b39 0 -0.3
m40 d40 g40 0 b40 p45 w=10u l=1u as=10p ad=10p
vd40 d40 0 1.5
vg40 g40 0 2
vb40 b40 0 2
m41 d41 g41 0 b41 p45 w=10u l=1u as=10p ad=10p
vd41 d41 0 2
vg41 g41 0 1.2
vb41 b41 0 2.5
m42 d42 g42 0 b42 p45 w=10u l=1u as=10p ad=10p
vd42 d42 0 0
vg42 g42 0 2
vb42 b42 0 1
m43 d43 g43 0 b43 p46 w=10u l=1u as=10p ad=10p
vd43 d43 0 -2
vg43 g43 0 2
vb43 b43 0 0.5
m44 d44 g44 0 b44 p46 w=10u l=1u as=10p ad=10p
vd44 d44 0 -2
vg44 g44 0 1
vb44 b44 0 0.5
m45 d45 g45 0 b45 p46 w=10u l=1u as=10p ad=10p
vd45 d45 0 -2
vg45 g45 0 0
vb45 b45 0 0.5
m46 d46 g46 0 b46 p46 w=10u l=1u as=10p ad=10p
vd46 d46 0 -2
vg46 g46 0 -0.6
vb46 b46 0 0.5
m47 d47 g47 0 b47 p46 w=10u l=1u as=10p ad=10p
vd47 d47 0 -1
vg47 g47 0 1
vb47 b47 0 0.5
m48 d48 g48 0 b48 p46 w=10u l=1u as=10p ad=10p
vd48 d48 0 -1.5
vg48 g48 0 1
vb48 b48 0 0.5
m49 d49 g49 0 b49 p46 w=10u l=1u as=10p ad=10p
vd49 d49 0 -2.5
vg49 g49 0 1
vb49 b49 0 0.5
m50 d50 g50 0 b50 p46 w=10u l=1u as=10p ad=10p
vd50 d50 0 -2
vg50 g50 0 1
vb50 b50 0 0
m51 d51 g51 0 b51 p46 w=10u l=1u as=10p ad=10p
vd51 d51 0 -2
vg51 g51 0 1
vb51 b51 0 0.1
m52 d52 g52 0 b52 p46 w=10u l=1u as=10p ad=10p
vd52 d52 0 -2
vg52 g52 0 1
vb52 b52 0 2
m53 d53 g53 0 b53 p46 w=10u l=1u as=10p ad=10p
vd53 d53 0 -2
vg53 g53 0 1
vb53 b53 0 -0.3
m54 d54 g54 0 b54 p46 w=10u l=1u as=10p ad=10p
vd54 d54 0 1.5
vg54 g54 0 2
vb54 b54 0 2
m55 d55 g55 0 b55 p46 w=10u l=1u as=10p ad=10p
vd55 d55 0 2
vg55 g55 0 1.2
vb55 b55 0 2.5
m56 d56 g56 0 b56 p46 w=10u l=1u as=10p ad=10p
vd56 d56 0 0
vg56 g56 0 2
vb56 b56 0 1
m57 d57 g57 0 b57 omit w=10u l=1u as=10p ad=10p
vd57 d57 0 2
vg57 g57 0 -1
vb57 b57 0 -0.5
m58 d58 g58 0 b58 omit w=10u l=1u as=10p ad=10p
vd58 d58 0 2
vg58 g58 0 0.6
vb58 b58 0 -0.5
m59 d59 g59 0 b59 omit w=10u l=1u as=10p ad=10p
vd59 d59 0 -1.5
vg59 g59 0 -2
vb59 b59 0 -2
m60 d60 g60 0 b60 omit w=10u l=1u as=10p ad=10p
vd60 d60 0 0
vg60 g60 0 -2
vb60 b60 0 -1
m61 d61 g61 0 b61 fingers w=10u l=1u as=10p ad=10p nf=4 m=3
vd61 d61 0 2
vg61 g61 0 -1
vb61 b61 0 -0.5
m62 d62 g62 0 b62 fingers w=10u l=1u as=10p ad=10p nf=4 m=3
vd62 d62 0 2
vg62 g62 0 0.6
vb62 b62 0 -0.5
m63 d63 g63 0 b63 fingers w=10u l=1u as=10p ad=10p nf=4 m=3
vd63 d63 0 -1.5
vg63 g63 0 -2
vb63 b63 0 -2
m64 d64 g64 0 b64 fingers w=10u l=1u as=10p ad=10p nf=4 m=3
vd64 d64 0 0
vg64 g64 0 -2
vb64 b64 0 -1
m65 d65 g65 0 b65 pfingers w=10u l=1u as=10p ad=10p nf=2 m=2
vd65 d65 0 -2
vg65 g65 0 1
vb65 b65 0 0.5
m66 d66 g66 0 b66 pfingers w=10u l=1u as=10p ad=10p nf=2 m=2
vd66 d66 0 -2
vg66 g66 0 -0.6
vb66 b66 0 0.5
m67 d67 g67 0 b67 pfingers w=10u l=1u as=10p ad=10p nf=2 m=2
vd67 d67 0 1.5
vg67 g67 0 2
vb67 b67 0 2
m68 d68 g68 0 b68 pfingers w=10u l=1u as=10p ad=10p nf=2 m=2
vd68 d68 0 0
vg68 g68 0 2
vb68 b68 0 1
m69 d69 g69 0 b69 dwj w=10u l=1u as=10p ad=10p
vd69 d69 0 2
vg69 g69 0 -1
vb69 b69 0 -0.5
m70 d70 g70 0 b70 dwj w=10u l=1u as=10p ad=10p
vd70 d70 0 2
vg70 g70 0 0.6
vb70 b70 0 -0.5
m71 d71 g71 0 b71 dwj w=10u l=1u as=10p ad=10p
vd71 d71 0 -1.5
vg71 g71 0 -2
vb71 b71 0 -2
m72 d72 g72 0 b72 dwj w=10u l=1u as=10p ad=10p
vd72 d72 0 0
vg72 g72 0 -2
vb72 b72 0 -1
m73 d73 g73 0 b73 geom w=10u l=1u as=10p ad=10p
vd73 d73 0 2
vg73 g73 0 -1
vb73 b73 0 -0.5
m74 d74 g74 0 b74 geom w=10u l=1u as=10p ad=10p
vd74 d74 0 2
vg74 g74 0 0.6
vb74 b74 0 -0.5
m75 d75 g75 0 b75 geom w=10u l=1u as=10p ad=10p
vd75 d75 0 -1.5
vg75 g75 0 -2
vb75 b75 0 -2
m76 d76 g76 0 b76 geom w=10u l=1u as=10p ad=10p
vd76 d76 0 0
vg76 g76 0 -2
vb76 b76 0 -1
m77 d77 g77 0 b77 geom45 w=10u l=1u as=10p ad=10p
vd77 d77 0 -2
vg77 g77 0 1
vb77 b77 0 0.5
m78 d78 g78 0 b78 geom45 w=10u l=1u as=10p ad=10p
vd78 d78 0 -2
vg78 g78 0 -0.6
vb78 b78 0 0.5
m79 d79 g79 0 b79 geom45 w=10u l=1u as=10p ad=10p
vd79 d79 0 1.5
vg79 g79 0 2
vb79 b79 0 2
m80 d80 g80 0 b80 geom45 w=10u l=1u as=10p ad=10p
vd80 d80 0 0
vg80 g80 0 2
vb80 b80 0 1
m81 d81 g81 0 b81 poly w=10u l=1u as=10p ad=10p
vd81 d81 0 2
vg81 g81 0 -2
vb81 b81 0 -0.5
m82 d82 g82 0 b82 poly w=10u l=1u as=10p ad=10p
vd82 d82 0 2
vg82 g82 0 -1
vb82 b82 0 -0.5
m83 d83 g83 0 b83 poly w=10u l=1u as=10p ad=10p
vd83 d83 0 2
vg83 g83 0 0
vb83 b83 0 -0.5
m84 d84 g84 0 b84 poly w=10u l=1u as=10p ad=10p
vd84 d84 0 2
vg84 g84 0 0.6
vb84 b84 0 -0.5
m85 d85 g85 0 b85 poly w=10u l=1u as=10p ad=10p
vd85 d85 0 1
vg85 g85 0 -1
vb85 b85 0 -0.5
m86 d86 g86 0 b86 poly w=10u l=1u as=10p ad=10p
vd86 d86 0 1.5
vg86 g86 0 -1
vb86 b86 0 -0.5
m87 d87 g87 0 b87 poly w=10u l=1u as=10p ad=10p
vd87 d87 0 2.5
vg87 g87 0 -1
vb87 b87 0 -0.5
m88 d88 g88 0 b88 poly w=10u l=1u as=10p ad=10p
vd88 d88 0 2
vg88 g88 0 -1
vb88 b88 0 0
m89 d89 g89 0 b89 poly w=10u l=1u as=10p ad=10p
vd89 d89 0 2
vg89 g89 0 -1
vb89 b89 0 -0.1
m90 d90 g90 0 b90 poly w=10u l=1u as=10p ad=10p
vd90 d90 0 2
vg90 g90 0 -1
vb90 b90 0 -2
m91 d91 g91 0 b91 poly w=10u l=1u as=10p ad=10p
vd91 d91 0 2
vg91 g91 0 -1
vb91 b91 0 0.3
m92 d92 g92 0 b92 poly w=10u l=1u as=10p ad=10p
vd92 d92 0 -1.5
vg92 g92 0 -2
vb92 b92 0 -2
m93 d93 g93 0 b93 poly w=10u l=1u as=10p ad=10p
vd93 d93 0 -2
vg93 g93 0 -1.2
vb93 b93 0 -2.5
m94 d94 g94 0 b94 poly w=10u l=1u as=10p ad=10p
vd94 d94 0 0
vg94 g94 0 -2
vb94 b94 0 -1
m95 d95 g95 0 b95 ppoly w=10u l=1u as=10p ad=10p
vd95 d95 0 -2
vg95 g95 0 1
vb95 b95 0 0.5
m96 d96 g96 0 b96 ppoly w=10u l=1u as=10p ad=10p
vd96 d96 0 -2
vg96 g96 0 -0.6
vb96 b96 0 0.5
m97 d97 g97 0 b97 ppoly w=10u l=1u as=10p ad=10p
vd97 d97 0 1.5
vg97 g97 0 2
vb97 b97 0 2
m98 d98 g98 0 b98 ppoly w=10u l=1u as=10p ad=10p
vd98 d98 0 0
vg98 g98 0 2
vb98 b98 0 1
m99 d99 g99 0 b99 tmod0 w=10u l=1u as=10p ad=10p
vd99 d99 0 2
vg99 g99 0 -1
vb99 b99 0 -0.5
m100 d100 g100 0 b100 tmod0 w=10u l=1u as=10p ad=10p
vd100 d100 0 2
vg100 g100 0 0.6
vb100 b100 0 -0.5
m101 d101 g101 0 b101 tmod0 w=10u l=1u as=10p ad=10p
vd101 d101 0 -1.5
vg101 g101 0 -2
vb101 b101 0 -2
m102 d102 g102 0 b102 tmod0 w=10u l=1u as=10p ad=10p
vd102 d102 0 0
vg102 g102 0 -2
vb102 b102 0 -1
m103 d103 g103 0 b103 tmod1 w=10u l=1u as=10p ad=10p
vd103 d103 0 2
vg103 g103 0 -1
vb103 b103 0 -0.5
m104 d104 g104 0 b104 tmod1 w=10u l=1u as=10p ad=10p
vd104 d104 0 2
vg104 g104 0 0.6
vb104 b104 0 -0.5
m105 d105 g105 0 b105 tmod1 w=10u l=1u as=10p ad=10p
vd105 d105 0 -1.5
vg105 g105 0 -2
vb105 b105 0 -2
m106 d106 g106 0 b106 tmod1 w=10u l=1u as=10p ad=10p
vd106 d106 0 0
vg106 g106 0 -2
vb106 b106 0 -1
m107 d107 g107 0 b107 tmod1p w=10u l=1u as=10p ad=10p
vd107 d107 0 -2
vg107 g107 0 1
vb107 b107 0 0.5
m108 d108 g108 0 b108 tmod1p w=10u l=1u as=10p ad=10p
vd108 d108 0 -2
vg108 g108 0 -0.6
vb108 b108 0 0.5
m109 d109 g109 0 b109 tmod1p w=10u l=1u as=10p ad=10p
vd109 d109 0 1.5
vg109 g109 0 2
vb109 b109 0 2
m110 d110 g110 0 b110 tmod1p w=10u l=1u as=10p ad=10p
vd110 d110 0 0
vg110 g110 0 2
vb110 b110 0 1
m111 d111 g111 0 b111 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd111 d111 0 2
vg111 g111 0 -2
vb111 b111 0 -0.5
m112 d112 g112 0 b112 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd112 d112 0 2
vg112 g112 0 -1
vb112 b112 0 -0.5
m113 d113 g113 0 b113 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd113 d113 0 2
vg113 g113 0 0
vb113 b113 0 -0.5
m114 d114 g114 0 b114 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd114 d114 0 2
vg114 g114 0 0.6
vb114 b114 0 -0.5
m115 d115 g115 0 b115 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd115 d115 0 1
vg115 g115 0 -1
vb115 b115 0 -0.5
m116 d116 g116 0 b116 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd116 d116 0 1.5
vg116 g116 0 -1
vb116 b116 0 -0.5
m117 d117 g117 0 b117 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd117 d117 0 2.5
vg117 g117 0 -1
vb117 b117 0 -0.5
m118 d118 g118 0 b118 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd118 d118 0 2
vg118 g118 0 -1
vb118 b118 0 0
m119 d119 g119 0 b119 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd119 d119 0 2
vg119 g119 0 -1
vb119 b119 0 -0.1
m120 d120 g120 0 b120 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd120 d120 0 2
vg120 g120 0 -1
vb120 b120 0 -2
m121 d121 g121 0 b121 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd121 d121 0 2
vg121 g121 0 -1
vb121 b121 0 0.3
m122 d122 g122 0 b122 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd122 d122 0 -1.5
vg122 g122 0 -2
vb122 b122 0 -2
m123 d123 g123 0 b123 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd123 d123 0 -2
vg123 g123 0 -1.2
vb123 b123 0 -2.5
m124 d124 g124 0 b124 rsh w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd124 d124 0 0
vg124 g124 0 -2
vb124 b124 0 -1
m125 d125 g125 0 b125 rsh46 w=10u l=1u as=10p ad=10p nrd=1 nrs=2
vd125 d125 0 -2
vg125 g125 0 1
vb125 b125 0 0.5
m126 d126 g126 0 b126 rsh46 w=10u l=1u as=10p ad=10p nrd=1 nrs=2
vd126 d126 0 -2
vg126 g126 0 -0.6
vb126 b126 0 0.5
m127 d127 g127 0 b127 rsh46 w=10u l=1u as=10p ad=10p nrd=1 nrs=2
vd127 d127 0 1.5
vg127 g127 0 2
vb127 b127 0 2
m128 d128 g128 0 b128 rsh46 w=10u l=1u as=10p ad=10p nrd=1 nrs=2
vd128 d128 0 -0.05
vg128 g128 0 2
vb128 b128 0 1
m129 d129 g129 0 b129 rds0 w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd129 d129 0 2
vg129 g129 0 -1
vb129 b129 0 -0.5
m130 d130 g130 0 b130 rds0 w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd130 d130 0 2
vg130 g130 0 0.6
vb130 b130 0 -0.5
m131 d131 g131 0 b131 rds0 w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd131 d131 0 -1.5
vg131 g131 0 -2
vb131 b131 0 -2
m132 d132 g132 0 b132 rds0 w=10u l=1u as=10p ad=10p nrd=1 nrs=1
vd132 d132 0 0
vg132 g132 0 -2
vb132 b132 0 -1
m133 d133 g133 0 b133 rds1 w=10u l=1u as=10p ad=10p
vd133 d133 0 2
vg133 g133 0 -2
vb133 b133 0 -0.5
m134 d134 g134 0 b134 rds1 w=10u l=1u as=10p ad=10p
vd134 d134 0 2
vg134 g134 0 -1
vb134 b134 0 -0.5
m135 d135 g135 0 b135 rds1 w=10u l=1u as=10p ad=10p
vd135 d135 0 2
vg135 g135 0 0
vb135 b135 0 -0.5
m136 d136 g136 0 b136 rds1 w=10u l=1u as=10p ad=10p
vd136 d136 0 2
vg136 g136 0 0.6
vb136 b136 0 -0.5
m137 d137 g137 0 b137 rds1 w=10u l=1u as=10p ad=10p
vd137 d137 0 1
vg137 g137 0 -1
vb137 b137 0 -0.5
m138 d138 g138 0 b138 rds1 w=10u l=1u as=10p ad=10p
vd138 d138 0 1.5
vg138 g138 0 -1
vb138 b138 0 -0.5
m139 d139 g139 0 b139 rds1 w=10u l=1u as=10p ad=10p
vd139 d139 0 2.5
vg139 g139 0 -1
vb139 b139 0 -0.5
m140 d140 g140 0 b140 rds1 w=10u l=1u as=10p ad=10p
vd140 d140 0 2
vg140 g140 0 -1
vb140 b140 0 0
m141 d141 g141 0 b141 rds1 w=10u l=1u as=10p ad=10p
vd141 d141 0 2
vg141 g141 0 -1
vb141 b141 0 -0.1
m142 d142 g142 0 b142 rds1 w=10u l=1u as=10p ad=10p
vd142 d142 0 2
vg142 g142 0 -1
vb142 b142 0 -2
m143 d143 g143 0 b143 rds1 w=10u l=1u as=10p ad=10p
vd143 d143 0 2
vg143 g143 0 -1
vb143 b143 0 0.3
m144 d144 g144 0 b144 rds1 w=10u l=1u as=10p ad=10p
vd144 d144 0 -1.5
vg144 g144 0 -2
vb144 b144 0 -2
m145 d145 g145 0 b145 rds1 w=10u l=1u as=10p ad=10p
vd145 d145 0 -2
vg145 g145 0 -1.2
vb145 b145 0 -2.5
m146 d146 g146 0 b146 rds1 w=10u l=1u as=10p ad=10p
vd146 d146 0 0.05
vg146 g146 0 -2
vb146 b146 0 -1
m147 d147 g147 0 b147 prds1 w=10u l=1u as=10p ad=10p
vd147 d147 0 -2
vg147 g147 0 1
vb147 b147 0 0.5
m148 d148 g148 0 b148 prds1 w=10u l=1u as=10p ad=10p
vd148 d148 0 -2
vg148 g148 0 -0.6
vb148 b148 0 0.5
m149 d149 g149 0 b149 prds1 w=10u l=1u as=10p ad=10p
vd149 d149 0 1.5
vg149 g149 0 2
vb149 b149 0 2
m150 d150 g150 0 b150 prds1 w=10u l=1u as=10p ad=10p
vd150 d150 0 -0.05
vg150 g150 0 2
vb150 b150 0 1
m151 d151 g151 0 b151 rb0 w=10u l=1u as=10p ad=10p
vd151 d151 0 2
vg151 g151 0 -1
vb151 b151 0 -0.5
m152 d152 g152 0 b152 rb0 w=10u l=1u as=10p ad=10p
vd152 d152 0 2
vg152 g152 0 0.6
vb152 b152 0 -0.5
m153 d153 g153 0 b153 rb0 w=10u l=1u as=10p ad=10p
vd153 d153 0 -1.5
vg153 g153 0 -2
vb153 b153 0 -2
m154 d154 g154 0 b154 rb0 w=10u l=1u as=10p ad=10p
vd154 d154 0 0
vg154 g154 0 -2
vb154 b154 0 -1
m155 d155 g155 0 b155 rb1 w=10u l=1u as=10p ad=10p
vd155 d155 0 2
vg155 g155 0 -2
vb155 b155 0 -0.5
m156 d156 g156 0 b156 rb1 w=10u l=1u as=10p ad=10p
vd156 d156 0 2
vg156 g156 0 -1
vb156 b156 0 -0.5
m157 d157 g157 0 b157 rb1 w=10u l=1u as=10p ad=10p
vd157 d157 0 2
vg157 g157 0 0
vb157 b157 0 -0.5
m158 d158 g158 0 b158 rb1 w=10u l=1u as=10p ad=10p
vd158 d158 0 2
vg158 g158 0 0.6
vb158 b158 0 -0.5
m159 d159 g159 0 b159 rb1 w=10u l=1u as=10p ad=10p
vd159 d159 0 1
vg159 g159 0 -1
vb159 b159 0 -0.5
m160 d160 g160 0 b160 rb1 w=10u l=1u as=10p ad=10p
vd160 d160 0 1.5
vg160 g160 0 -1
vb160 b160 0 -0.5
m161 d161 g161 0 b161 rb1 w=10u l=1u as=10p ad=10p
vd161 d161 0 2.5
vg161 g161 0 -1
vb161 b161 0 -0.5
m162 d162 g162 0 b162 rb1 w=10u l=1u as=10p ad=10p
vd162 d162 0 2
vg162 g162 0 -1
vb162 b162 0 0
m163 d163 g163 0 b163 rb1 w=10u l=1u as=10p ad=10p
vd163 d163 0 2
vg163 g163 0 -1
vb163 b163 0 -0.1
m164 d164 g164 0 b164 rb1 w=10u l=1u as=10p ad=10p
vd164 d164 0 2
vg164 g164 0 -1
vb164 b164 0 -2
m165 d165 g165 0 b165 rb1 w=10u l=1u as=10p ad=10p
vd165 d165 0 2
vg165 g165 0 -1
vb165 b165 0 0.3
m166 d166 g166 0 b166 rb1 w=10u l=1u as=10p ad=10p
vd166 d166 0 -1.5
vg166 g166 0 -2
vb166 b166 0 -2
m167 d167 g167 0 b167 rb1 w=10u l=1u as=10p ad=10p
vd167 d167 0 -2
vg167 g167 0 -1.2
vb167 b167 0 -2.5
m168 d168 g168 0 b168 rb1 w=10u l=1u as=10p ad=10p
vd168 d168 0 0
vg168 g168 0 -2
vb168 b168 0 -1
m169 d169 g169 0 b169 rb1p w=10u l=1u as=10p ad=10p
vd169 d169 0 -2
vg169 g169 0 1
vb169 b169 0 0.5
m170 d170 g170 0 b170 rb1p w=10u l=1u as=10p ad=10p
vd170 d170 0 -2
vg170 g170 0 -0.6
vb170 b170 0 0.5
m171 d171 g171 0 b171 rb1p w=10u l=1u as=10p ad=10p
vd171 d171 0 1.5
vg171 g171 0 2
vb171 b171 0 2
m172 d172 g172 0 b172 rb1p w=10u l=1u as=10p ad=10p
vd172 d172 0 0
vg172 g172 0 2
vb172 b172 0 1
m173 d173 g173 0 b173 rb2 w=10u l=1u as=10p ad=10p
vd173 d173 0 2
vg173 g173 0 -1
vb173 b173 0 -0.5
m174 d174 g174 0 b174 rb2 w=10u l=1u as=10p ad=10p
vd174 d174 0 2
vg174 g174 0 0.6
vb174 b174 0 -0.5
m175 d175 g175 0 b175 rb2 w=10u l=1u as=10p ad=10p
vd175 d175 0 -1.5
vg175 g175 0 -2
vb175 b175 0 -2
m176 d176 g176 0 b176 rb2 w=10u l=1u as=10p ad=10p
vd176 d176 0 0
vg176 g176 0 -2
vb176 b176 0 -1
m177 d177 g177 0 b177 rbrds w=10u l=1u as=10p ad=10p
vd177 d177 0 2
vg177 g177 0 -1
vb177 b177 0 -0.5
m178 d178 g178 0 b178 rbrds w=10u l=1u as=10p ad=10p
vd178 d178 0 2
vg178 g178 0 0.6
vb178 b178 0 -0.5
m179 d179 g179 0 b179 rbrds w=10u l=1u as=10p ad=10p
vd179 d179 0 -1.5
vg179 g179 0 -2
vb179 b179 0 -2
m180 d180 g180 0 b180 rbrds w=10u l=1u as=10p ad=10p
vd180 d180 0 0.05
vg180 g180 0 -2
vb180 b180 0 -1
.temp 125
.op
* observe: @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[igidl] @m1[igisl] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[igidl] @m2[igisl] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[igidl] @m3[igisl] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[igidl] @m4[igisl] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[igidl] @m5[igisl] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[igidl] @m6[igisl] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[igidl] @m7[igisl] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[igidl] @m8[igisl] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[igidl] @m9[igisl] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[igidl] @m10[igisl] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m11[igidl] @m11[igisl] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m12[igidl] @m12[igisl] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m13[igidl] @m13[igisl] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m14[igidl] @m14[igisl] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m15[igidl] @m15[igisl] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m16[igidl] @m16[igisl] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m17[igidl] @m17[igisl] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m18[igidl] @m18[igisl] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m19[igidl] @m19[igisl] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m20[igidl] @m20[igisl] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m21[igidl] @m21[igisl] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m22[igidl] @m22[igisl] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m23[igidl] @m23[igisl] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m24[igidl] @m24[igisl] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m25[igidl] @m25[igisl] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m26[igidl] @m26[igisl] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m27[igidl] @m27[igisl] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m28[igidl] @m28[igisl] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m29[igidl] @m29[igisl] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m30[igidl] @m30[igisl] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m31[igidl] @m31[igisl] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m32[igidl] @m32[igisl] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m33[igidl] @m33[igisl] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m34[igidl] @m34[igisl] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m35[igidl] @m35[igisl] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m36[igidl] @m36[igisl] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m37[igidl] @m37[igisl] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m38[igidl] @m38[igisl] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m39[igidl] @m39[igisl] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m40[igidl] @m40[igisl] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m41[igidl] @m41[igisl] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m42[igidl] @m42[igisl] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m43[igidl] @m43[igisl] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m44[igidl] @m44[igisl] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m45[igidl] @m45[igisl] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m46[igidl] @m46[igisl] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m47[igidl] @m47[igisl] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m48[igidl] @m48[igisl] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m49[igidl] @m49[igisl] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m50[igidl] @m50[igisl] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m51[igidl] @m51[igisl] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m52[igidl] @m52[igisl] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m53[igidl] @m53[igisl] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m54[igidl] @m54[igisl] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m55[igidl] @m55[igisl] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m56[igidl] @m56[igisl] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m57[igidl] @m57[igisl] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m58[igidl] @m58[igisl] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m59[igidl] @m59[igisl] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m60[igidl] @m60[igisl] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m61[igidl] @m61[igisl] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m62[igidl] @m62[igisl] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m63[igidl] @m63[igisl] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m64[igidl] @m64[igisl] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m65[igidl] @m65[igisl] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m66[igidl] @m66[igisl] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m67[igidl] @m67[igisl] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m68[igidl] @m68[igisl] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m69[igidl] @m69[igisl] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m70[igidl] @m70[igisl] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m71[igidl] @m71[igisl] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m72[igidl] @m72[igisl] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m73[igidl] @m73[igisl] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m74[igidl] @m74[igisl] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m75[igidl] @m75[igisl] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m76[igidl] @m76[igisl] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m77[igidl] @m77[igisl] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m78[igidl] @m78[igisl] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m79[igidl] @m79[igisl] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m80[igidl] @m80[igisl] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m81[igidl] @m81[igisl] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m82[igidl] @m82[igisl] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m83[igidl] @m83[igisl] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m84[igidl] @m84[igisl] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m85[igidl] @m85[igisl] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m86[igidl] @m86[igisl] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m87[igidl] @m87[igisl] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m88[igidl] @m88[igisl] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m89[igidl] @m89[igisl] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m90[igidl] @m90[igisl] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m91[igidl] @m91[igisl] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m92[igidl] @m92[igisl] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m93[igidl] @m93[igisl] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m94[igidl] @m94[igisl] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m95[igidl] @m95[igisl] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m96[igidl] @m96[igisl] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m97[igidl] @m97[igisl] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m98[igidl] @m98[igisl] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m99[igidl] @m99[igisl] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m100[igidl] @m100[igisl] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m101[igidl] @m101[igisl] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m102[igidl] @m102[igisl] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m103[igidl] @m103[igisl] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m104[igidl] @m104[igisl] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m105[igidl] @m105[igisl] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m106[igidl] @m106[igisl] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m107[igidl] @m107[igisl] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m108[igidl] @m108[igisl] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m109[igidl] @m109[igisl] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m110[igidl] @m110[igisl] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m111[igidl] @m111[igisl] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m112[igidl] @m112[igisl] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m113[igidl] @m113[igisl] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m114[igidl] @m114[igisl] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m115[igidl] @m115[igisl] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m116[igidl] @m116[igisl] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m117[igidl] @m117[igisl] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m118[igidl] @m118[igisl] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m119[igidl] @m119[igisl] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m120[igidl] @m120[igisl] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m121[igidl] @m121[igisl] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m122[igidl] @m122[igisl] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m123[igidl] @m123[igisl] @m124[id] @m124[gm] @m124[gds] @m124[gmbs] @m124[igidl] @m124[igisl] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m125[igidl] @m125[igisl] @m126[id] @m126[gm] @m126[gds] @m126[gmbs] @m126[igidl] @m126[igisl] @m127[id] @m127[gm] @m127[gds] @m127[gmbs] @m127[igidl] @m127[igisl] @m128[id] @m128[gm] @m128[gds] @m128[gmbs] @m128[igidl] @m128[igisl] @m129[id] @m129[gm] @m129[gds] @m129[gmbs] @m129[igidl] @m129[igisl] @m130[id] @m130[gm] @m130[gds] @m130[gmbs] @m130[igidl] @m130[igisl] @m131[id] @m131[gm] @m131[gds] @m131[gmbs] @m131[igidl] @m131[igisl] @m132[id] @m132[gm] @m132[gds] @m132[gmbs] @m132[igidl] @m132[igisl] @m133[id] @m133[gm] @m133[gds] @m133[gmbs] @m133[igidl] @m133[igisl] @m134[id] @m134[gm] @m134[gds] @m134[gmbs] @m134[igidl] @m134[igisl] @m135[id] @m135[gm] @m135[gds] @m135[gmbs] @m135[igidl] @m135[igisl] @m136[id] @m136[gm] @m136[gds] @m136[gmbs] @m136[igidl] @m136[igisl] @m137[id] @m137[gm] @m137[gds] @m137[gmbs] @m137[igidl] @m137[igisl] @m138[id] @m138[gm] @m138[gds] @m138[gmbs] @m138[igidl] @m138[igisl] @m139[id] @m139[gm] @m139[gds] @m139[gmbs] @m139[igidl] @m139[igisl] @m140[id] @m140[gm] @m140[gds] @m140[gmbs] @m140[igidl] @m140[igisl] @m141[id] @m141[gm] @m141[gds] @m141[gmbs] @m141[igidl] @m141[igisl] @m142[id] @m142[gm] @m142[gds] @m142[gmbs] @m142[igidl] @m142[igisl] @m143[id] @m143[gm] @m143[gds] @m143[gmbs] @m143[igidl] @m143[igisl] @m144[id] @m144[gm] @m144[gds] @m144[gmbs] @m144[igidl] @m144[igisl] @m145[id] @m145[gm] @m145[gds] @m145[gmbs] @m145[igidl] @m145[igisl] @m146[id] @m146[gm] @m146[gds] @m146[gmbs] @m146[igidl] @m146[igisl] @m147[id] @m147[gm] @m147[gds] @m147[gmbs] @m147[igidl] @m147[igisl] @m148[id] @m148[gm] @m148[gds] @m148[gmbs] @m148[igidl] @m148[igisl] @m149[id] @m149[gm] @m149[gds] @m149[gmbs] @m149[igidl] @m149[igisl] @m150[id] @m150[gm] @m150[gds] @m150[gmbs] @m150[igidl] @m150[igisl] @m151[id] @m151[gm] @m151[gds] @m151[gmbs] @m151[igidl] @m151[igisl] @m152[id] @m152[gm] @m152[gds] @m152[gmbs] @m152[igidl] @m152[igisl] @m153[id] @m153[gm] @m153[gds] @m153[gmbs] @m153[igidl] @m153[igisl] @m154[id] @m154[gm] @m154[gds] @m154[gmbs] @m154[igidl] @m154[igisl] @m155[id] @m155[gm] @m155[gds] @m155[gmbs] @m155[igidl] @m155[igisl] @m156[id] @m156[gm] @m156[gds] @m156[gmbs] @m156[igidl] @m156[igisl] @m157[id] @m157[gm] @m157[gds] @m157[gmbs] @m157[igidl] @m157[igisl] @m158[id] @m158[gm] @m158[gds] @m158[gmbs] @m158[igidl] @m158[igisl] @m159[id] @m159[gm] @m159[gds] @m159[gmbs] @m159[igidl] @m159[igisl] @m160[id] @m160[gm] @m160[gds] @m160[gmbs] @m160[igidl] @m160[igisl] @m161[id] @m161[gm] @m161[gds] @m161[gmbs] @m161[igidl] @m161[igisl] @m162[id] @m162[gm] @m162[gds] @m162[gmbs] @m162[igidl] @m162[igisl] @m163[id] @m163[gm] @m163[gds] @m163[gmbs] @m163[igidl] @m163[igisl] @m164[id] @m164[gm] @m164[gds] @m164[gmbs] @m164[igidl] @m164[igisl] @m165[id] @m165[gm] @m165[gds] @m165[gmbs] @m165[igidl] @m165[igisl] @m166[id] @m166[gm] @m166[gds] @m166[gmbs] @m166[igidl] @m166[igisl] @m167[id] @m167[gm] @m167[gds] @m167[gmbs] @m167[igidl] @m167[igisl] @m168[id] @m168[gm] @m168[gds] @m168[gmbs] @m168[igidl] @m168[igisl] @m169[id] @m169[gm] @m169[gds] @m169[gmbs] @m169[igidl] @m169[igisl] @m170[id] @m170[gm] @m170[gds] @m170[gmbs] @m170[igidl] @m170[igisl] @m171[id] @m171[gm] @m171[gds] @m171[gmbs] @m171[igidl] @m171[igisl] @m172[id] @m172[gm] @m172[gds] @m172[gmbs] @m172[igidl] @m172[igisl] @m173[id] @m173[gm] @m173[gds] @m173[gmbs] @m173[igidl] @m173[igisl] @m174[id] @m174[gm] @m174[gds] @m174[gmbs] @m174[igidl] @m174[igisl] @m175[id] @m175[gm] @m175[gds] @m175[gmbs] @m175[igidl] @m175[igisl] @m176[id] @m176[gm] @m176[gds] @m176[gmbs] @m176[igidl] @m176[igisl] @m177[id] @m177[gm] @m177[gds] @m177[gmbs] @m177[igidl] @m177[igisl] @m178[id] @m178[gm] @m178[gds] @m178[gmbs] @m178[igidl] @m178[igisl] @m179[id] @m179[gm] @m179[gds] @m179[gmbs] @m179[igidl] @m179[igisl] @m180[id] @m180[gm] @m180[gds] @m180[gmbs] @m180[igidl] @m180[igisl]
