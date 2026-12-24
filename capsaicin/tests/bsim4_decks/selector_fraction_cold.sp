* BSIM4 selectors written as fractions (ngspice-47): the oracle reads `mobmod` and `rdsmod` as the nearest integer, a
* half taken upward, before its parameter check resets a selector it has no model for. Each card is beside the control
* that writes the integer, which the oracle prints alike. The mobility cards omit `ua`, `uc` and `uc1`, so that each
* takes the defaults of the model it is read as, and carry `ub = 1e-18` at a reverse body bias, which tells `mobmod` 1
* from 0. `fm0`, `fm1` and `fm2` are the controls of the 4.5 line: `fma` (0.4) and `fmi` (-0.4) are read as 0, `fmb`
* (0.5), `fmc` (1.4) and `fmn` (0.49999999999999994, the double next below a half) as 1, and `fmd` (1.5) and `fme` (2.4)
* as 2. `fmf` (2.6) and `fmg` (3.4) are read as 3, which the 4.5 line resets to 0; `fmh` (3.5) is read as 4 and `fmj`
* (-0.6) as -1, which either line resets. `fmk` writes `mobmod = 2` and then 0.5: the card keeps the last value and
* the defaults are those of 1. `gm0`, `gm1` and `gm2` are the controls of the 4.6 line beside `gma` (0.5), `gmb` (1.5),
* `gmc` (2.4) and `gmd` (3.5, reset). A 4.6 card whose fraction is read as 3 (2.5, 2.6, 3.4) is the high-k model there,
* which the oracle computes and the core refuses, so no card here writes one. `pm1` and `pma` (0.5) are p-channel.
* The resistance cards write `rsw = rdw = 50`: `fr0` and `fr1` are the controls, `fra` (0.4) and `frf` (-0.4) are read
* as 0, `frb` (0.5), `frc` (1.1), `frd` (1.4) and `frh` (0.49999999999999994) as 1, and `fre` (1.6, read as 2) and `frg`
* (-0.6, read as -1) are reset to 0. `gr1` and `gra` (0.5) are of the 4.6 line, `pr1` and `pra` (1.4) p-channel.
* `selector_reset.sp` holds `mobmod = 2.5` and `rdsmod = 1.5` on the 4.5 line, read as 3 and 2 and reset. The
* instances repeat a fraction and its control at zero body bias for `mobmod` 2, at a low drain bias, near threshold
* and at a larger reverse body bias.
* The oracle reads `paramchk` the same way, and a card is a checked one at 1 alone. The `paramchk` cards write
* `a2 = 0.005`, which the parameter check of a checked card sets to 0.01 and an unchecked card uses as written: `fp0`,
* `fp1` and `fp2` are the controls, and the oracle prints 2 as it prints 0. `fpa` (0.4) and `fpf` (-0.6) are read as 0
* and -1, `fpb` (0.5), `fpc` (1.4) and `fpe` (0.49999999999999994) as 1, and `fpd` (1.5) as 2: no check, where the
* fraction dropped would give 1 (`aborted/a2_zero_paramchk_fraction.sp` is that card at `a2 = 0`). `gp0`, `gp1`, `gpa`
* (0.5) and `gpb` (1.5) are of the 4.6 line and `pp0`, `pp1`, `ppa` (0.5) and `ppb` (1.5) p-channel. `fpb` and `fpd`
* are repeated beside `fp1` and `fp2` at the three other biases.
* `selector_fraction_temperature.sp` and `selector_fraction_cold.sp` repeat them at 125 C and -40 C.
* reltol: 2e-4
.model fm0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=0
.model fm1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=1
.model fm2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=2
.model fma nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=0.4
.model fmb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=0.5
.model fmc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=1.4
.model fmd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=1.5
.model fme nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=2.4
.model fmf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=2.6
.model fmg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=3.4
.model fmh nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=3.5
.model fmi nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=-0.4
.model fmj nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=-0.6
.model fmk nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=2 mobmod=0.5
.model fmn nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=0.49999999999999994
.model gm0 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=0
.model gm1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=1
.model gm2 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=2
.model gma nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=0.5
.model gmb nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=1.5
.model gmc nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=2.4
.model gmd nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 ub=1e-18 mobmod=3.5
.model pm1 pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 ub=1e-18 mobmod=1
.model pma pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 ub=1e-18 mobmod=0.5
.model fr0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=0
.model fr1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=1
.model fra nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=0.4
.model frb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=0.5
.model frc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=1.1
.model frd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=1.4
.model fre nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=1.6
.model frf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=-0.4
.model frg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=-0.6
.model frh nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=0.49999999999999994
.model gr1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=1
.model gra nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rsw=50 rdw=50 rdsmod=0.5
.model pr1 pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 rsw=50 rdw=50 rdsmod=1
.model pra pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 rsw=50 rdw=50 rdsmod=1.4
.model fp0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=0
.model fp1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=1
.model fp2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=2
.model fpa nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=0.4
.model fpb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=0.5
.model fpc nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=1.4
.model fpd nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=1.5
.model fpe nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=0.49999999999999994
.model fpf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=-0.6
.model gp0 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=0
.model gp1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=1
.model gpa nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=0.5
.model gpb nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=0.005 paramchk=1.5
.model pp0 pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 a2=0.005 paramchk=0
.model pp1 pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 a2=0.005 paramchk=1
.model ppa pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 a2=0.005 paramchk=0.5
.model ppb pmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 a2=0.005 paramchk=1.5
m1 d1 g1 0 b1 fm0 w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 -0.3
m2 d2 g2 0 b2 fm1 w=10u l=1u
vd2 d2 0 3
vg2 g2 0 1.5
vb2 b2 0 -0.3
m3 d3 g3 0 b3 fm2 w=10u l=1u
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 -0.3
m4 d4 g4 0 b4 fma w=10u l=1u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 -0.3
m5 d5 g5 0 b5 fmb w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 -0.3
m6 d6 g6 0 b6 fmc w=10u l=1u
vd6 d6 0 3
vg6 g6 0 1.5
vb6 b6 0 -0.3
m7 d7 g7 0 b7 fmd w=10u l=1u
vd7 d7 0 3
vg7 g7 0 1.5
vb7 b7 0 -0.3
m8 d8 g8 0 b8 fme w=10u l=1u
vd8 d8 0 3
vg8 g8 0 1.5
vb8 b8 0 -0.3
m9 d9 g9 0 b9 fmf w=10u l=1u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 -0.3
m10 d10 g10 0 b10 fmg w=10u l=1u
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 -0.3
m11 d11 g11 0 b11 fmh w=10u l=1u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 -0.3
m12 d12 g12 0 b12 fmi w=10u l=1u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 -0.3
m13 d13 g13 0 b13 fmj w=10u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 -0.3
m14 d14 g14 0 b14 fmk w=10u l=1u
vd14 d14 0 3
vg14 g14 0 1.5
vb14 b14 0 -0.3
m15 d15 g15 0 b15 fmn w=10u l=1u
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 -0.3
m16 d16 g16 0 b16 gm0 w=10u l=1u
vd16 d16 0 3
vg16 g16 0 1.5
vb16 b16 0 -0.3
m17 d17 g17 0 b17 gm1 w=10u l=1u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 -0.3
m18 d18 g18 0 b18 gm2 w=10u l=1u
vd18 d18 0 3
vg18 g18 0 1.5
vb18 b18 0 -0.3
m19 d19 g19 0 b19 gma w=10u l=1u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 -0.3
m20 d20 g20 0 b20 gmb w=10u l=1u
vd20 d20 0 3
vg20 g20 0 1.5
vb20 b20 0 -0.3
m21 d21 g21 0 b21 gmc w=10u l=1u
vd21 d21 0 3
vg21 g21 0 1.5
vb21 b21 0 -0.3
m22 d22 g22 0 b22 gmd w=10u l=1u
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 -0.3
m23 d23 g23 0 b23 pm1 w=10u l=1u
vd23 d23 0 -3
vg23 g23 0 -1.5
vb23 b23 0 0.3
m24 d24 g24 0 b24 pma w=10u l=1u
vd24 d24 0 -3
vg24 g24 0 -1.5
vb24 b24 0 0.3
m25 d25 g25 0 b25 fr0 w=10u l=1u
vd25 d25 0 3
vg25 g25 0 1.5
vb25 b25 0 -0.3
m26 d26 g26 0 b26 fr1 w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 -0.3
m27 d27 g27 0 b27 fra w=10u l=1u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 -0.3
m28 d28 g28 0 b28 frb w=10u l=1u
vd28 d28 0 3
vg28 g28 0 1.5
vb28 b28 0 -0.3
m29 d29 g29 0 b29 frc w=10u l=1u
vd29 d29 0 3
vg29 g29 0 1.5
vb29 b29 0 -0.3
m30 d30 g30 0 b30 frd w=10u l=1u
vd30 d30 0 3
vg30 g30 0 1.5
vb30 b30 0 -0.3
m31 d31 g31 0 b31 fre w=10u l=1u
vd31 d31 0 3
vg31 g31 0 1.5
vb31 b31 0 -0.3
m32 d32 g32 0 b32 frf w=10u l=1u
vd32 d32 0 3
vg32 g32 0 1.5
vb32 b32 0 -0.3
m33 d33 g33 0 b33 frg w=10u l=1u
vd33 d33 0 3
vg33 g33 0 1.5
vb33 b33 0 -0.3
m34 d34 g34 0 b34 frh w=10u l=1u
vd34 d34 0 3
vg34 g34 0 1.5
vb34 b34 0 -0.3
m35 d35 g35 0 b35 gr1 w=10u l=1u
vd35 d35 0 3
vg35 g35 0 1.5
vb35 b35 0 -0.3
m36 d36 g36 0 b36 gra w=10u l=1u
vd36 d36 0 3
vg36 g36 0 1.5
vb36 b36 0 -0.3
m37 d37 g37 0 b37 pr1 w=10u l=1u
vd37 d37 0 -3
vg37 g37 0 -1.5
vb37 b37 0 0.3
m38 d38 g38 0 b38 pra w=10u l=1u
vd38 d38 0 -3
vg38 g38 0 -1.5
vb38 b38 0 0.3
m39 d39 g39 0 b39 fm2 w=10u l=1u
vd39 d39 0 3
vg39 g39 0 1.5
vb39 b39 0 0
m40 d40 g40 0 b40 fmd w=10u l=1u
vd40 d40 0 3
vg40 g40 0 1.5
vb40 b40 0 0
m41 d41 g41 0 b41 fme w=10u l=1u
vd41 d41 0 3
vg41 g41 0 1.5
vb41 b41 0 0
m42 d42 g42 0 b42 gm2 w=10u l=1u
vd42 d42 0 3
vg42 g42 0 1.5
vb42 b42 0 0
m43 d43 g43 0 b43 gmb w=10u l=1u
vd43 d43 0 3
vg43 g43 0 1.5
vb43 b43 0 0
m44 d44 g44 0 b44 gmc w=10u l=1u
vd44 d44 0 3
vg44 g44 0 1.5
vb44 b44 0 0
m45 d45 g45 0 b45 fm1 w=10u l=1u
vd45 d45 0 0.5
vg45 g45 0 1.5
vb45 b45 0 -0.3
m46 d46 g46 0 b46 fmb w=10u l=1u
vd46 d46 0 0.5
vg46 g46 0 1.5
vb46 b46 0 -0.3
m47 d47 g47 0 b47 fm1 w=10u l=1u
vd47 d47 0 3
vg47 g47 0 0.9
vb47 b47 0 -0.3
m48 d48 g48 0 b48 fmb w=10u l=1u
vd48 d48 0 3
vg48 g48 0 0.9
vb48 b48 0 -0.3
m49 d49 g49 0 b49 fm1 w=10u l=1u
vd49 d49 0 3
vg49 g49 0 1.5
vb49 b49 0 -1.5
m50 d50 g50 0 b50 fmb w=10u l=1u
vd50 d50 0 3
vg50 g50 0 1.5
vb50 b50 0 -1.5
m51 d51 g51 0 b51 fm2 w=10u l=1u
vd51 d51 0 0.5
vg51 g51 0 1.5
vb51 b51 0 -0.3
m52 d52 g52 0 b52 fmd w=10u l=1u
vd52 d52 0 0.5
vg52 g52 0 1.5
vb52 b52 0 -0.3
m53 d53 g53 0 b53 fm2 w=10u l=1u
vd53 d53 0 3
vg53 g53 0 0.9
vb53 b53 0 -0.3
m54 d54 g54 0 b54 fmd w=10u l=1u
vd54 d54 0 3
vg54 g54 0 0.9
vb54 b54 0 -0.3
m55 d55 g55 0 b55 fm2 w=10u l=1u
vd55 d55 0 3
vg55 g55 0 1.5
vb55 b55 0 -1.5
m56 d56 g56 0 b56 fmd w=10u l=1u
vd56 d56 0 3
vg56 g56 0 1.5
vb56 b56 0 -1.5
m57 d57 g57 0 b57 fr1 w=10u l=1u
vd57 d57 0 0.5
vg57 g57 0 1.5
vb57 b57 0 -0.3
m58 d58 g58 0 b58 frb w=10u l=1u
vd58 d58 0 0.5
vg58 g58 0 1.5
vb58 b58 0 -0.3
m59 d59 g59 0 b59 fr1 w=10u l=1u
vd59 d59 0 3
vg59 g59 0 0.9
vb59 b59 0 -0.3
m60 d60 g60 0 b60 frb w=10u l=1u
vd60 d60 0 3
vg60 g60 0 0.9
vb60 b60 0 -0.3
m61 d61 g61 0 b61 fr1 w=10u l=1u
vd61 d61 0 3
vg61 g61 0 1.5
vb61 b61 0 -1.5
m62 d62 g62 0 b62 frb w=10u l=1u
vd62 d62 0 3
vg62 g62 0 1.5
vb62 b62 0 -1.5
m63 d63 g63 0 b63 fp0 w=10u l=1u
vd63 d63 0 3
vg63 g63 0 1.5
vb63 b63 0 -0.3
m64 d64 g64 0 b64 fp1 w=10u l=1u
vd64 d64 0 3
vg64 g64 0 1.5
vb64 b64 0 -0.3
m65 d65 g65 0 b65 fp2 w=10u l=1u
vd65 d65 0 3
vg65 g65 0 1.5
vb65 b65 0 -0.3
m66 d66 g66 0 b66 fpa w=10u l=1u
vd66 d66 0 3
vg66 g66 0 1.5
vb66 b66 0 -0.3
m67 d67 g67 0 b67 fpb w=10u l=1u
vd67 d67 0 3
vg67 g67 0 1.5
vb67 b67 0 -0.3
m68 d68 g68 0 b68 fpc w=10u l=1u
vd68 d68 0 3
vg68 g68 0 1.5
vb68 b68 0 -0.3
m69 d69 g69 0 b69 fpd w=10u l=1u
vd69 d69 0 3
vg69 g69 0 1.5
vb69 b69 0 -0.3
m70 d70 g70 0 b70 fpe w=10u l=1u
vd70 d70 0 3
vg70 g70 0 1.5
vb70 b70 0 -0.3
m71 d71 g71 0 b71 fpf w=10u l=1u
vd71 d71 0 3
vg71 g71 0 1.5
vb71 b71 0 -0.3
m72 d72 g72 0 b72 gp0 w=10u l=1u
vd72 d72 0 3
vg72 g72 0 1.5
vb72 b72 0 -0.3
m73 d73 g73 0 b73 gp1 w=10u l=1u
vd73 d73 0 3
vg73 g73 0 1.5
vb73 b73 0 -0.3
m74 d74 g74 0 b74 gpa w=10u l=1u
vd74 d74 0 3
vg74 g74 0 1.5
vb74 b74 0 -0.3
m75 d75 g75 0 b75 gpb w=10u l=1u
vd75 d75 0 3
vg75 g75 0 1.5
vb75 b75 0 -0.3
m76 d76 g76 0 b76 pp0 w=10u l=1u
vd76 d76 0 -3
vg76 g76 0 -1.5
vb76 b76 0 0.3
m77 d77 g77 0 b77 pp1 w=10u l=1u
vd77 d77 0 -3
vg77 g77 0 -1.5
vb77 b77 0 0.3
m78 d78 g78 0 b78 ppa w=10u l=1u
vd78 d78 0 -3
vg78 g78 0 -1.5
vb78 b78 0 0.3
m79 d79 g79 0 b79 ppb w=10u l=1u
vd79 d79 0 -3
vg79 g79 0 -1.5
vb79 b79 0 0.3
m80 d80 g80 0 b80 fp1 w=10u l=1u
vd80 d80 0 0.5
vg80 g80 0 1.5
vb80 b80 0 -0.3
m81 d81 g81 0 b81 fpb w=10u l=1u
vd81 d81 0 0.5
vg81 g81 0 1.5
vb81 b81 0 -0.3
m82 d82 g82 0 b82 fp2 w=10u l=1u
vd82 d82 0 0.5
vg82 g82 0 1.5
vb82 b82 0 -0.3
m83 d83 g83 0 b83 fpd w=10u l=1u
vd83 d83 0 0.5
vg83 g83 0 1.5
vb83 b83 0 -0.3
m84 d84 g84 0 b84 fp1 w=10u l=1u
vd84 d84 0 3
vg84 g84 0 0.9
vb84 b84 0 -0.3
m85 d85 g85 0 b85 fpb w=10u l=1u
vd85 d85 0 3
vg85 g85 0 0.9
vb85 b85 0 -0.3
m86 d86 g86 0 b86 fp2 w=10u l=1u
vd86 d86 0 3
vg86 g86 0 0.9
vb86 b86 0 -0.3
m87 d87 g87 0 b87 fpd w=10u l=1u
vd87 d87 0 3
vg87 g87 0 0.9
vb87 b87 0 -0.3
m88 d88 g88 0 b88 fp1 w=10u l=1u
vd88 d88 0 3
vg88 g88 0 1.5
vb88 b88 0 -1.5
m89 d89 g89 0 b89 fpb w=10u l=1u
vd89 d89 0 3
vg89 g89 0 1.5
vb89 b89 0 -1.5
m90 d90 g90 0 b90 fp2 w=10u l=1u
vd90 d90 0 3
vg90 g90 0 1.5
vb90 b90 0 -1.5
m91 d91 g91 0 b91 fpd w=10u l=1u
vd91 d91 0 3
vg91 g91 0 1.5
vb91 b91 0 -1.5
* temp: -40 C
.temp -40
.op
* observe: @m1[id] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[gm] @m11[gds] @m11[gmbs] @m12[id] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[gm] @m12[gds] @m12[gmbs] @m13[id] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[gm] @m13[gds] @m13[gmbs] @m14[id] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[gm] @m14[gds] @m14[gmbs] @m15[id] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[gm] @m15[gds] @m15[gmbs] @m16[id] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[gm] @m16[gds] @m16[gmbs] @m17[id] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[gm] @m17[gds] @m17[gmbs] @m18[id] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[gm] @m18[gds] @m18[gmbs] @m19[id] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[gm] @m19[gds] @m19[gmbs] @m20[id] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[gm] @m20[gds] @m20[gmbs] @m21[id] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[gm] @m21[gds] @m21[gmbs] @m22[id] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[gm] @m22[gds] @m22[gmbs] @m23[id] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[gm] @m23[gds] @m23[gmbs] @m24[id] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[gm] @m24[gds] @m24[gmbs] @m25[id] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[gm] @m25[gds] @m25[gmbs] @m26[id] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[gm] @m26[gds] @m26[gmbs] @m27[id] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[gm] @m27[gds] @m27[gmbs] @m28[id] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[gm] @m28[gds] @m28[gmbs] @m29[id] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[gm] @m29[gds] @m29[gmbs] @m30[id] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[gm] @m30[gds] @m30[gmbs] @m31[id] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[gm] @m31[gds] @m31[gmbs] @m32[id] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[gm] @m32[gds] @m32[gmbs] @m33[id] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[gm] @m33[gds] @m33[gmbs] @m34[id] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[gm] @m34[gds] @m34[gmbs] @m35[id] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[gm] @m35[gds] @m35[gmbs] @m36[id] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[gm] @m36[gds] @m36[gmbs] @m37[id] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[gm] @m37[gds] @m37[gmbs] @m38[id] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[gm] @m38[gds] @m38[gmbs] @m39[id] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[gm] @m39[gds] @m39[gmbs] @m40[id] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[gm] @m40[gds] @m40[gmbs] @m41[id] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[gm] @m41[gds] @m41[gmbs] @m42[id] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[gm] @m42[gds] @m42[gmbs] @m43[id] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[gm] @m43[gds] @m43[gmbs] @m44[id] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[gm] @m44[gds] @m44[gmbs] @m45[id] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[gm] @m45[gds] @m45[gmbs] @m46[id] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[gm] @m46[gds] @m46[gmbs] @m47[id] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[gm] @m47[gds] @m47[gmbs] @m48[id] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[gm] @m48[gds] @m48[gmbs] @m49[id] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[gm] @m49[gds] @m49[gmbs] @m50[id] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[gm] @m50[gds] @m50[gmbs] @m51[id] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[gm] @m51[gds] @m51[gmbs] @m52[id] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[gm] @m52[gds] @m52[gmbs] @m53[id] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[gm] @m53[gds] @m53[gmbs] @m54[id] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[gm] @m54[gds] @m54[gmbs] @m55[id] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[gm] @m55[gds] @m55[gmbs] @m56[id] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[gm] @m56[gds] @m56[gmbs] @m57[id] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[gm] @m57[gds] @m57[gmbs] @m58[id] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[gm] @m58[gds] @m58[gmbs] @m59[id] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[gm] @m59[gds] @m59[gmbs] @m60[id] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[gm] @m60[gds] @m60[gmbs] @m61[id] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[gm] @m61[gds] @m61[gmbs] @m62[id] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[gm] @m62[gds] @m62[gmbs] @m63[id] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[gm] @m63[gds] @m63[gmbs] @m64[id] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[gm] @m64[gds] @m64[gmbs] @m65[id] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[gm] @m65[gds] @m65[gmbs] @m66[id] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[gm] @m66[gds] @m66[gmbs] @m67[id] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[gm] @m67[gds] @m67[gmbs] @m68[id] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[gm] @m68[gds] @m68[gmbs] @m69[id] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[gm] @m69[gds] @m69[gmbs] @m70[id] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[gm] @m70[gds] @m70[gmbs] @m71[id] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[gm] @m71[gds] @m71[gmbs] @m72[id] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[gm] @m72[gds] @m72[gmbs] @m73[id] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[gm] @m73[gds] @m73[gmbs] @m74[id] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[gm] @m74[gds] @m74[gmbs] @m75[id] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[gm] @m75[gds] @m75[gmbs] @m76[id] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[gm] @m76[gds] @m76[gmbs] @m77[id] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[gm] @m77[gds] @m77[gmbs] @m78[id] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[gm] @m78[gds] @m78[gmbs] @m79[id] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[gm] @m79[gds] @m79[gmbs] @m80[id] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[gm] @m80[gds] @m80[gmbs] @m81[id] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[gm] @m81[gds] @m81[gmbs] @m82[id] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[gm] @m82[gds] @m82[gmbs] @m83[id] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[gm] @m83[gds] @m83[gmbs] @m84[id] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[gm] @m84[gds] @m84[gmbs] @m85[id] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[gm] @m85[gds] @m85[gmbs] @m86[id] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[gm] @m86[gds] @m86[gmbs] @m87[id] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[gm] @m87[gds] @m87[gmbs] @m88[id] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[gm] @m88[gds] @m88[gmbs] @m89[id] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[gm] @m89[gds] @m89[gmbs] @m90[id] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[gm] @m90[gds] @m90[gmbs] @m91[id] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[gm] @m91[gds] @m91[gmbs]
