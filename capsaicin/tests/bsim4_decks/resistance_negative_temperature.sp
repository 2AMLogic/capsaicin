* BSIM4 internal source/drain resistance (5.3.1, rdsmod 0) with a negative minimum `rdswmin` under a positive `rdsw`, on an
* unchecked card (`paramchk = 0`): the oracle keeps a negative internal resistance as written on an unchecked card and
* solves the point with it, and the DC core computes the same operating point with no new equation (`docs/bsim4.md`).
* `vsat = 8e4 m/s` makes `Vdsat` sensitive to the resistance; `Vdsat`, `Vdseff`, the current and the three conductances are held.
* Where the minimum takes more than about half of the gated term, or the gated term is negative itself, the oracle's printed
* conductances are no longer the slopes of its own current, and the core refuses the card (`../refused/resistance_negative.sp`).
* The unchecked cards: `nmin` (`rdsw = 200`, `rdswmin = -50`) at saturation, in the linear region, at a low drain bias, at a
* reverse and a forward body bias, in subthreshold, at a high overdrive, in moderate inversion, in reverse operation, on
* four fingers with `m = 3`, on a short and narrow device and on a 1 um device; `nheavy` (`1000`, `-400`); `nalone` (`rdsw = 0`)
* and `nalone_big` (`rdswmin = -200`); `ngated` with `prwg = 0.5`; `nbody` with `prwb = 0.3`; `nwr_half` and `nwr_two`;
* `nprt`, a positive minimum of 50 that the `prt` shift takes below zero at 125 C, beside `cprt`, the card that writes
* the shifted `rdsw` and the minimum at zero; `nion` with impact ionisation; `nv46` on the 4.6 line; `nmob1` and `nmob2`; and the p-channel
* `pmin` and `pprt` at the mirrored biases.
* The checked cards (`paramchk = 1`), each set up at one geometry, which is what the comparison needs to confirm the check:
* the oracle's parameter check sets a negative `rdsw` or `rdswmin` to zero there, written so or made so by `prt`, and prints
* the control: `ckmin`, `cksw`, `ckboth`, `ckprt`, `ckfingers` on four fingers with `m = 3`, `ckion` with impact ionisation.
* `resistance_negative_temperature.sp` and `resistance_negative_cold.sp` repeat the instances at 125 C and -40 C, where the
* `prt` cards write a `tnom` above the temperature.
.model nmin nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 paramchk=0
.model nheavy nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=1000 rdswmin=-400 paramchk=0
.model nalone nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=-50 paramchk=0
.model nalone_big nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=-200 paramchk=0
.model ngated nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-40 prwg=0.5 paramchk=0
.model nbody nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 prwb=0.3 paramchk=0
.model nwr_half nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 wr=0.5 paramchk=0
.model nwr_two nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 wr=2 paramchk=0
.model nprt nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=300 rdswmin=50 prt=454 tnom=200 paramchk=0
.model cprt nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=228.0355067103 rdswmin=0 prt=0 tnom=200 paramchk=0
.model nion nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 alpha0=1e-6 beta0=10 paramchk=0
.model nv46 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.6 vsat=8e4 version=4.6 rdsw=200 rdswmin=-50 paramchk=0
.model nmob1 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 mobmod=1 ua=1e-10 ub=0 uc=0 ud=0 rdsw=200 rdswmin=-50 paramchk=0
.model nmob2 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 mobmod=2 ua=1e-10 uc=0 ub=0 ud=0 rdsw=200 rdswmin=-50 paramchk=0
.model pmin pmos vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 paramchk=0
.model pprt pmos vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=300 rdswmin=50 prt=454 tnom=200 paramchk=0
.model cpprt nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=228.0355067103 rdswmin=0 prt=0 tnom=200 paramchk=0
.model ckmin nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 paramchk=1
.model ctmin nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=0 paramchk=1
.model cksw nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-50 rdswmin=0 paramchk=1
.model ctsw nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=0 paramchk=1
.model ckboth nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-50 rdswmin=-50 paramchk=1
.model ctboth nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=0 paramchk=1
.model ckprt nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=300 rdswmin=50 prt=454 tnom=200 paramchk=1
.model ctprt nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=228.0355067103 rdswmin=0 prt=0 tnom=200 paramchk=1
.model ckfingers nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 paramchk=1
.model ctfingers nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=0 paramchk=1
.model ckion nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=-50 alpha0=1e-6 beta0=10 paramchk=1
.model ction nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=200 rdswmin=0 alpha0=1e-6 beta0=10 paramchk=1
.temp 125
m1 d1 g1 0 b1 nmin w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 nmin w=10u l=1u
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 nmin w=10u l=1u
vd3 d3 0 0.05
vg3 g3 0 1.5
vb3 b3 0 0
m4 d4 g4 0 b4 nmin w=10u l=1u
vd4 d4 0 3
vg4 g4 0 1.5
vb4 b4 0 -1
m5 d5 g5 0 b5 nmin w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 0.3
m6 d6 g6 0 b6 nmin w=10u l=1u
vd6 d6 0 3
vg6 g6 0 0.2
vb6 b6 0 0
m7 d7 g7 0 b7 nmin w=10u l=1u
vd7 d7 0 3
vg7 g7 0 2.5
vb7 b7 0 0
m8 d8 g8 0 b8 nmin w=10u l=1u
vd8 d8 0 3
vg8 g8 0 0.5
vb8 b8 0 0
m9 0 g9 d9 b9 nmin w=10u l=1u
vd9 d9 0 0.5
vg9 g9 0 1.5
vb9 b9 0 0
m10 d10 g10 0 b10 nmin w=2u l=0.15u nf=4 m=3
vd10 d10 0 3
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 nmin w=1u l=0.15u
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 0
m12 d12 g12 0 b12 nmin w=1u l=1u
vd12 d12 0 3
vg12 g12 0 1.5
vb12 b12 0 0
m13 d13 g13 0 b13 nheavy w=10u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 0
m14 d14 g14 0 b14 nheavy w=10u l=1u
vd14 d14 0 0.5
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 nalone w=10u l=1u
vd15 d15 0 3
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 nalone w=10u l=1u
vd16 d16 0 0.5
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 nalone w=10u l=1u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 -1
m18 d18 g18 0 b18 nalone_big w=10u l=1u
vd18 d18 0 3
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 ngated w=10u l=1u
vd19 d19 0 3
vg19 g19 0 1.5
vb19 b19 0 0
m20 d20 g20 0 b20 ngated w=10u l=1u
vd20 d20 0 0.5
vg20 g20 0 1.5
vb20 b20 0 0
m21 d21 g21 0 b21 ngated w=10u l=1u
vd21 d21 0 3
vg21 g21 0 2.5
vb21 b21 0 0
m22 d22 g22 0 b22 nbody w=10u l=1u
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 0
m23 d23 g23 0 b23 nbody w=10u l=1u
vd23 d23 0 0.5
vg23 g23 0 1.5
vb23 b23 0 -1
m24 d24 g24 0 b24 nbody w=10u l=1u
vd24 d24 0 3
vg24 g24 0 1.5
vb24 b24 0 0.3
m25 d25 g25 0 b25 nwr_half w=10u l=1u
vd25 d25 0 3
vg25 g25 0 1.5
vb25 b25 0 0
m26 d26 g26 0 b26 nwr_two w=10u l=1u
vd26 d26 0 3
vg26 g26 0 1.5
vb26 b26 0 0
m27 d27 g27 0 b27 nprt w=10u l=1u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 0
m28 d28 g28 0 b28 cprt w=10u l=1u
vd28 d28 0 3
vg28 g28 0 1.5
vb28 b28 0 0
m29 d29 g29 0 b29 nprt w=10u l=1u
vd29 d29 0 0.5
vg29 g29 0 1.5
vb29 b29 0 0
m30 d30 g30 0 b30 cprt w=10u l=1u
vd30 d30 0 0.5
vg30 g30 0 1.5
vb30 b30 0 0
m31 d31 g31 0 b31 nion w=10u l=1u
vd31 d31 0 5
vg31 g31 0 1.5
vb31 b31 0 0
m32 d32 g32 0 b32 nion w=10u l=1u
vd32 d32 0 5
vg32 g32 0 1.5
vb32 b32 0 -1
m33 d33 g33 0 b33 nv46 w=10u l=1u
vd33 d33 0 3
vg33 g33 0 1.5
vb33 b33 0 0
m34 d34 g34 0 b34 nv46 w=10u l=1u
vd34 d34 0 0.5
vg34 g34 0 1.5
vb34 b34 0 0
m35 d35 g35 0 b35 nmob1 w=10u l=1u
vd35 d35 0 3
vg35 g35 0 1.5
vb35 b35 0 0
m36 d36 g36 0 b36 nmob1 w=10u l=1u
vd36 d36 0 3
vg36 g36 0 1.5
vb36 b36 0 -1
m37 d37 g37 0 b37 nmob2 w=10u l=1u
vd37 d37 0 3
vg37 g37 0 1.5
vb37 b37 0 0
m38 d38 g38 0 b38 ckmin w=10u l=1u
vd38 d38 0 3
vg38 g38 0 1.5
vb38 b38 0 0
m39 d39 g39 0 b39 ctmin w=10u l=1u
vd39 d39 0 3
vg39 g39 0 1.5
vb39 b39 0 0
m40 d40 g40 0 b40 ckmin w=10u l=1u
vd40 d40 0 0.5
vg40 g40 0 1.5
vb40 b40 0 0
m41 d41 g41 0 b41 ctmin w=10u l=1u
vd41 d41 0 0.5
vg41 g41 0 1.5
vb41 b41 0 0
m42 d42 g42 0 b42 ckmin w=10u l=1u
vd42 d42 0 3
vg42 g42 0 1.5
vb42 b42 0 -1
m43 d43 g43 0 b43 ctmin w=10u l=1u
vd43 d43 0 3
vg43 g43 0 1.5
vb43 b43 0 -1
m44 0 g44 d44 b44 ckmin w=10u l=1u
vd44 d44 0 0.5
vg44 g44 0 1.5
vb44 b44 0 0
m45 d45 g45 0 b45 ctmin w=10u l=1u
vd45 d45 0 -0.5
vg45 g45 0 1.5
vb45 b45 0 0
m46 d46 g46 0 b46 cksw w=10u l=1u
vd46 d46 0 3
vg46 g46 0 1.5
vb46 b46 0 0
m47 d47 g47 0 b47 ctsw w=10u l=1u
vd47 d47 0 3
vg47 g47 0 1.5
vb47 b47 0 0
m48 d48 g48 0 b48 cksw w=10u l=1u
vd48 d48 0 0.5
vg48 g48 0 1.5
vb48 b48 0 0
m49 d49 g49 0 b49 ctsw w=10u l=1u
vd49 d49 0 0.5
vg49 g49 0 1.5
vb49 b49 0 0
m50 d50 g50 0 b50 ckboth w=10u l=1u
vd50 d50 0 3
vg50 g50 0 1.5
vb50 b50 0 0
m51 d51 g51 0 b51 ctboth w=10u l=1u
vd51 d51 0 3
vg51 g51 0 1.5
vb51 b51 0 0
m52 d52 g52 0 b52 ckboth w=10u l=1u
vd52 d52 0 3
vg52 g52 0 2.5
vb52 b52 0 0
m53 d53 g53 0 b53 ctboth w=10u l=1u
vd53 d53 0 3
vg53 g53 0 2.5
vb53 b53 0 0
m54 d54 g54 0 b54 ckprt w=10u l=1u
vd54 d54 0 3
vg54 g54 0 1.5
vb54 b54 0 0
m55 d55 g55 0 b55 ctprt w=10u l=1u
vd55 d55 0 3
vg55 g55 0 1.5
vb55 b55 0 0
m56 d56 g56 0 b56 ckprt w=10u l=1u
vd56 d56 0 0.5
vg56 g56 0 1.5
vb56 b56 0 0
m57 d57 g57 0 b57 ctprt w=10u l=1u
vd57 d57 0 0.5
vg57 g57 0 1.5
vb57 b57 0 0
m58 d58 g58 0 b58 ckfingers w=2u l=0.15u nf=4 m=3
vd58 d58 0 3
vg58 g58 0 1.5
vb58 b58 0 0
m59 d59 g59 0 b59 ctfingers w=2u l=0.15u nf=4 m=3
vd59 d59 0 3
vg59 g59 0 1.5
vb59 b59 0 0
m60 d60 g60 0 b60 ckion w=10u l=1u
vd60 d60 0 5
vg60 g60 0 1.5
vb60 b60 0 0
m61 d61 g61 0 b61 ction w=10u l=1u
vd61 d61 0 5
vg61 g61 0 1.5
vb61 b61 0 0
m62 d62 g62 0 b62 pmin w=10u l=1u
vd62 d62 0 -3
vg62 g62 0 -1.5
vb62 b62 0 0
m63 d63 g63 0 b63 pprt w=10u l=1u
vd63 d63 0 -3
vg63 g63 0 -1.5
vb63 b63 0 0
m64 d64 g64 0 b64 cpprt w=10u l=1u
vd64 d64 0 -3
vg64 g64 0 -1.5
vb64 b64 0 0
m65 d65 g65 0 b65 pmin w=10u l=1u
vd65 d65 0 -0.5
vg65 g65 0 -1.5
vb65 b65 0 0
m66 d66 g66 0 b66 pprt w=10u l=1u
vd66 d66 0 -0.5
vg66 g66 0 -1.5
vb66 b66 0 0
m67 d67 g67 0 b67 cpprt w=10u l=1u
vd67 d67 0 -0.5
vg67 g67 0 -1.5
vb67 b67 0 0
m68 d68 g68 0 b68 pmin w=10u l=1u
vd68 d68 0 -3
vg68 g68 0 -1.5
vb68 b68 0 1
m69 d69 g69 0 b69 pmin w=10u l=1u
vd69 d69 0 -3
vg69 g69 0 -0.2
vb69 b69 0 0
* observe: @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m31[isub] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m32[isub] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m60[isub] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m61[isub] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs]
* reltol: 2e-4
.op
.end
