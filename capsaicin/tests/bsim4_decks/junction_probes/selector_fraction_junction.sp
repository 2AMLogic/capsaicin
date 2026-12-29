* BSIM4 `diomod`, `permod` and `geomod`, and the `tempmod` of 2 and 3, written as a fraction (ngspice-47), at 125 C: the
* oracle reads each as the nearest integer, a half taken upward, as it reads `mobmod` and `rdsmod` (`selector_fraction.sp`),
* and its parameter check resets an integer it has no model for to the default with a warning: `diomod` and `permod` to 1,
* `tempmod` to 0 on the 4.5 line at 3 and above. The three junction selectors move the bulk current alone: `@m[vth]` is the same on every
* card here and `@m[id]` moves only through the drop of that current across the terminal resistances, so the oracle's `ibs` and
* `ibd` tell the readings apart. The external resistances of `rdsmod = 1`, `rsw = rdw = 50`, carry each junction current
* through its terminal, which the DC core does not model: it refuses a card whose junction current would move a terminal, so a
* refusal stands in for the comparison. The temperature cards are evaluated: the `tempmod` of 2 and 3 is the model the later
* manuals give (`temperature_model_later.sp`). The diode cards write `as = ad = 5p` and
* `ps = pd = 20u`: `fd0`, `fd1` and `fd2` are the controls, `fda` (0.4) is read as 0, `fdb` (0.5) and `fdc` (1.4) as 1,
* `fdd` (1.5) as 2, and `fde` (3) and `fdf` (-0.6) are reset to 1. The perimeter cards write `as = ad = 5p`, `ps = pd = 10u`,
* the gate width, `jss = 0` and `jsws = 1e-4`, so the isolation perimeter is zero at `permod = 1` and the full 10 um at 0:
* `fp0` and `fp1` are the controls, `fpa` (0.4) is read as 0, `fpb` (0.5) and `fpc` (1.4) as 1, and `fpd` (1.5, read as 2),
* `fpe` (3) and `fpf` (-0.6) are reset to 1. The geometry cards omit the area and the perimeter and write `dmcg = dmci = 2e-7`,
* so the oracle takes the junction from the layout: `fg0`, `fg1` and `fg2` are the controls, `fga` (0.4) is read as 0, `fgb`
* (0.5) and `fgc` (1.4) as 1, `fgd` (1.5) as 2, `fgi` (2.5) as 3 and `fgn` (-0.6) as -1, which the oracle keeps (`fg3`, `fgm`)
* with a warning for the -1. The temperature cards carry the coefficients of `temperature_model.sp`: `ft1` is the control the
* oracle prints for `ft2` (`tempmod = 2`), for `fth` (1.5, read as 2) and, on the 4.6 line, for `gt2`, `gtd` (`tempmod = 3`)
* and `gtg` (2.5, read as 3).
* reltol: 2e-4
.model fd0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=0
.model fd1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=1
.model fd2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=2
.model fda nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=0.4
.model fdb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=0.5
.model fdc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=1.4
.model fdd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=1.5
.model fde nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=3
.model fdf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=0 bvs=3 xjbvs=1 ijthsfwd=0.01 diomod=-0.6
.model fp0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=0
.model fp1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=1
.model fpa nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=0.4
.model fpb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=0.5
.model fpc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=1.4
.model fpd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=1.5
.model fpe nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=3
.model fpf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=0 jsws=1e-4 jswgs=0 permod=-0.6
.model fg0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=0
.model fg1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=1
.model fg2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=2
.model fg3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=3
.model fgm nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=-1
.model fga nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=0.4
.model fgb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=0.5
.model fgc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=1.4
.model fgd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=1.5
.model fgi nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=2.5
.model fgn nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 jss=1e-2 jsws=1e-9 jswgs=1e-9 dmcg=2e-7 dmci=2e-7 geomod=-0.6
.model ft1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1
.model ft2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=2
.model fth nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=2e-15 ud1=3e-16 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1.5
.model gt1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=1
.model gt2 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=2
.model gtd nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=3
.model gtg nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=0 rdsmod=1 rsw=50 rdw=50 ua=1e-10 ua1=1e-12 ub=5e-19 ub1=1e-20 uc=-2e-11 uc1=1e-12 ud=0 ud1=0 vsat=8e4 at=1e-3 rdsw=200 rdswmin=100 prt=2e-3 tempmod=2.5
m1 d1 g1 0 b1 fd0 w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 -0.3
m2 d2 g2 0 b2 fd1 w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 -0.3
m3 d3 g3 0 b3 fd2 w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 -0.3
m4 d4 g4 0 b4 fda w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 -0.3
m5 d5 g5 0 b5 fdb w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 -0.3
m6 d6 g6 0 b6 fdc w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 -0.3
m7 d7 g7 0 b7 fdd w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd7 d7 0 3
vg7 g7 0 1.5
vb7 b7 0 -0.3
m8 d8 g8 0 b8 fde w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd8 d8 0 3
vg8 g8 0 1.5
vb8 b8 0 -0.3
m9 d9 g9 0 b9 fdf w=10u l=1u as=5p ad=5p ps=20u pd=20u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 -0.3
m10 d10 g10 0 b10 fp0 w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 -0.3
m11 d11 g11 0 b11 fp1 w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 -0.3
m12 d12 g12 0 b12 fpa w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 -0.3
m13 d13 g13 0 b13 fpb w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 -0.3
m14 d14 g14 0 b14 fpc w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd14 d14 0 3
vg14 g14 0 1.5
vb14 b14 0 -0.3
m15 d15 g15 0 b15 fpd w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 -0.3
m16 d16 g16 0 b16 fpe w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd16 d16 0 3
vg16 g16 0 1.5
vb16 b16 0 -0.3
m17 d17 g17 0 b17 fpf w=10u l=1u as=5p ad=5p ps=10u pd=10u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 -0.3
m18 d18 g18 0 b18 fg0 w=10u l=1u
vd18 d18 0 3
vg18 g18 0 1.5
vb18 b18 0 -0.3
m19 d19 g19 0 b19 fg1 w=10u l=1u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 -0.3
m20 d20 g20 0 b20 fg2 w=10u l=1u
vd20 d20 0 3
vg20 g20 0 1.5
vb20 b20 0 -0.3
m21 d21 g21 0 b21 fg3 w=10u l=1u
vd21 d21 0 3
vg21 g21 0 1.5
vb21 b21 0 -0.3
m22 d22 g22 0 b22 fgm w=10u l=1u
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 -0.3
m23 d23 g23 0 b23 fga w=10u l=1u
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 -0.3
m24 d24 g24 0 b24 fgb w=10u l=1u
vd24 d24 0 3
vg24 g24 0 1.5
vb24 b24 0 -0.3
m25 d25 g25 0 b25 fgc w=10u l=1u
vd25 d25 0 3
vg25 g25 0 1.5
vb25 b25 0 -0.3
m26 d26 g26 0 b26 fgd w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 -0.3
m27 d27 g27 0 b27 fgi w=10u l=1u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 -0.3
m28 d28 g28 0 b28 fgn w=10u l=1u
vd28 d28 0 3
vg28 g28 0 1.5
vb28 b28 0 -0.3
m29 d29 g29 0 b29 ft1 w=10u l=1u
vd29 d29 0 3
vg29 g29 0 1.5
vb29 b29 0 -0.3
m30 d30 g30 0 b30 ft2 w=10u l=1u
vd30 d30 0 3
vg30 g30 0 1.5
vb30 b30 0 -0.3
m31 d31 g31 0 b31 fth w=10u l=1u
vd31 d31 0 3
vg31 g31 0 1.5
vb31 b31 0 -0.3
m32 d32 g32 0 b32 gt1 w=10u l=1u
vd32 d32 0 3
vg32 g32 0 1.5
vb32 b32 0 -0.3
m33 d33 g33 0 b33 gt2 w=10u l=1u
vd33 d33 0 3
vg33 g33 0 1.5
vb33 b33 0 -0.3
m34 d34 g34 0 b34 gtd w=10u l=1u
vd34 d34 0 3
vg34 g34 0 1.5
vb34 b34 0 -0.3
m35 d35 g35 0 b35 gtg w=10u l=1u
vd35 d35 0 3
vg35 g35 0 1.5
vb35 b35 0 -0.3
.temp 125
.op
* observe: @m1[id] @m1[ibs] @m1[ibd] @m2[id] @m2[ibs] @m2[ibd] @m3[id] @m3[ibs] @m3[ibd] @m4[id] @m4[ibs] @m4[ibd] @m5[id] @m5[ibs] @m5[ibd] @m6[id] @m6[ibs] @m6[ibd] @m7[id] @m7[ibs] @m7[ibd] @m8[id] @m8[ibs] @m8[ibd] @m9[id] @m9[ibs] @m9[ibd] @m10[id] @m10[ibs] @m10[ibd] @m11[id] @m11[ibs] @m11[ibd] @m12[id] @m12[ibs] @m12[ibd] @m13[id] @m13[ibs] @m13[ibd] @m14[id] @m14[ibs] @m14[ibd] @m15[id] @m15[ibs] @m15[ibd] @m16[id] @m16[ibs] @m16[ibd] @m17[id] @m17[ibs] @m17[ibd] @m18[id] @m18[ibs] @m18[ibd] @m19[id] @m19[ibs] @m19[ibd] @m20[id] @m20[ibs] @m20[ibd] @m21[id] @m21[ibs] @m21[ibd] @m22[id] @m22[ibs] @m22[ibd] @m23[id] @m23[ibs] @m23[ibd] @m24[id] @m24[ibs] @m24[ibd] @m25[id] @m25[ibs] @m25[ibd] @m26[id] @m26[ibs] @m26[ibd] @m27[id] @m27[ibs] @m27[ibd] @m28[id] @m28[ibs] @m28[ibd] @m29[id] @m29[ibs] @m29[ibd] @m30[id] @m30[ibs] @m30[ibd] @m31[id] @m31[ibs] @m31[ibd] @m32[id] @m32[ibs] @m32[ibd] @m33[id] @m33[ibs] @m33[ibd] @m34[id] @m34[ibs] @m34[ibd] @m35[id] @m35[ibs] @m35[ibd]
