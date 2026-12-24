* BSIM4.5.0 stress effect (chapter 13): the shifts of `k2` (`stk2`) and `eta0` (`steta0`),
* at the nominal temperature, as the oracle applies them. Each shift is its coefficient times `Inv - Invref` over the
* root of `Kstress_vth0^2 + 1e-9` raised to `lodk2` or to `lodeta0` (1 when omitted); the shift of
* `vth0` divides by the root itself. The shifted `k2` enters the threshold, its body-bias limit and
* the bulk charge factor; the shifted `eta0` enters the DIBL term, under the smooth floor of its
* coefficient. `etab` is not shifted. Every card that carries a shift (`x*`) is followed by its
* control (`y*`): the same card without the stress coefficients, with `vth0`, `k2` and `eta0`
* moved by what the law predicts for that geometry, which the oracle prints alike. Every card
* writes `vfb`: an omitted one follows the `vth0` of the card before the stress shift, so a
* control with its `vth0` moved would otherwise take another flat-band voltage.
* `a` to `e`: `stk2` with `lodk2` at 1 (omitted), 0, 0.5, 2 and 10; `f` to `i`: `steta0` with
* `lodeta0` at 1, 0 and 2 and with a negative coefficient; `j`: both shifts with `etab`, on
* fingers, in reverse operation, with `delvto`, with `m = 3`, at the long and the narrow geometry
* and at unequal distances; `k`: with `xw`, `wlod` and `wlodvth = 0.5`; `l`: with another `toxm`;
* `m`: `steta0` inside the smooth floor of the DIBL coefficient; `n`: a `k2` the stress makes
* negative, at the body-bias limit; `o` and `p`: the length and the product term of the stress
* factor; `q` to `u`: a stress factor of 1e-4, 0, -1, 1 and -0.1, where the base is even in the
* factor and never below `sqrt(1e-9)`; `v`: a p-channel card at the mirrored biases; `w`: a card
* whose `tnom` is 25 C; `z`: the negative exponents `lodk2 = -1` and `lodeta0 = -2`; `off`: the
* effect off, without `sb` and on fingers without `sd`. The instances take a reverse and a
* forward body bias, where `k2` acts, and the drain biases and lengths where DIBL acts.
.temp 27.0
.model xa nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9
.model ya1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007469654524888257 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model ya2 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007469654524888257 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model ya3 nmos vth0=0.3230941439768993 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.002356545303765236 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xb nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 lodk2=0
.model yb1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007619047619047618 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yb2 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007619047619047618 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yb3 nmos vth0=0.3230941439768993 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.002827854365500177 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xc nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 lodk2=0.5
.model yc1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.000754398127800952 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yc2 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.000754398127800952 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yc3 nmos vth0=0.3230941439768993 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0025814660417583387 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xd nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 lodk2=2
.model yd1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.000732319070715535 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yd2 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.000732319070715535 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yd3 nmos vth0=0.3230941439768993 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0019637877524558258 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xe nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 lodk2=10
.model ye1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0006250272730915726 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model ye2 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0006250272730915726 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model ye3 nmos vth0=0.3230941439768993 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0004567142660418875 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xf nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 steta0=1e-9
.model yf1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yf2 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yf3 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xg nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 steta0=1e-9 lodeta0=0
.model yg1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08121005861221403 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yg2 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08121005861221403 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yg3 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08121005861221403 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xh nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 steta0=1e-9 lodeta0=2
.model yh1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08116307056041037 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yh2 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08116307056041037 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yh3 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.08116307056041037 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xi nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 steta0=-1e-9
.model yi1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.07881366802781128 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yi2 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.07881366802781128 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yi3 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=0.07881366802781128 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xj nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9
.model yj1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0011863319721887196 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj2 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0011863319721887196 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj3 nmos vth0=0.306871913181393 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007012156307543871 lpe0=0 k3=0 eta0=0.08070121563075439 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj4 nmos vth0=0.30452666164278425 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.00046190424926369856 lpe0=0 k3=0 eta0=0.0804619042492637 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj5 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007469654524888257 lpe0=0 k3=0 eta0=0.08074696545248883 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj6 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0011863319721887196 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj7 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007469654524888257 lpe0=0 k3=0 eta0=0.08074696545248883 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj8 nmos vth0=0.30080065359438646 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=8.169934636596536e-05 lpe0=0 k3=0 eta0=0.08008169934636597 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj9 nmos vth0=0.3031999999997061 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0003265306122149105 lpe0=0 k3=0 eta0=0.08032653061221491 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yj10 nmos vth0=0.30503267973614345 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0005135387485860677 lpe0=0 k3=0 eta0=0.08051353874858606 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xk nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=0.5 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9 xw=0.2u wlod=0.5u
.model yk1 nmos vth0=0.30746621016552417 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007618581801555271 lpe0=0 k3=0 eta0=0.08076185818015554 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=0.5 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 xw=0.2u wlod=0.5u
.model xl nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=6e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9
.model yl1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=6e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007469654524888257 lpe0=0 k3=0 eta0=0.08074696545248883 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xm nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 steta0=1e-11
.model ym1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0 lpe0=0 k3=0 eta0=1.1863319721887194e-05 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xn nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.01 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=2.6e-6
.model yn1 nmos vth0=0.29633986928280476 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=-0.9610550882354737 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yn2 nmos vth0=0.29633986928280476 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=-0.9610550882354737 lpe0=0 k3=0 eta0=0.0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xo nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9 lkvth0=1e-7 llodvth=1
.model yo1 nmos vth0=0.3066666666640093 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0006802721085723828 lpe0=0 k3=0 eta0=0.08068027210857238 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 lkvth0=1e-7 llodvth=1
.model yo2 nmos vth0=0.3070307753345533 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007174260545462572 lpe0=0 k3=0 eta0=0.08071742605454627 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 lkvth0=1e-7 llodvth=1
.model xp nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9 lkvth0=1e-7 llodvth=1 pkvth0=1e-12
.model yp1 nmos vth0=0.30612021857717897 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0006245120997121426 lpe0=0 k3=0 eta0=0.08062451209971215 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 lkvth0=1e-7 llodvth=1 pkvth0=1e-12
.model xq nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=1e-12 wkvth0=-0.9999e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-12 steta0=1e-12
.model yq1 nmos vth0=0.30726447687045066 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.007264476870450666 lpe0=0 k3=0 eta0=0.08726447687045066 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-0.9999e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yq2 nmos vth0=0.31153745617541795 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.011537456175417965 lpe0=0 k3=0 eta0=0.09153745617541796 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-0.9999e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xr nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=1e-12 wkvth0=-1e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-12 steta0=1e-12
.model yr1 nmos vth0=0.32409354407747337 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.024093544077473363 lpe0=0 k3=0 eta0=0.10409354407747337 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-1e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yr2 nmos vth0=0.3382654131689877 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.038265413168987766 lpe0=0 k3=0 eta0=0.11826541316898777 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-1e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xs nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=1e-12 wkvth0=-2e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-12 steta0=1e-12
.model ys1 nmos vth0=0.3000007619047615 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=7.619047615238091e-07 lpe0=0 k3=0 eta0=0.08000076190476152 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-2e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model ys2 nmos vth0=0.3000012100586116 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=1.2100586116089993e-06 lpe0=0 k3=0 eta0=0.0800012100586116 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-2e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xt nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=1e-12 wkvth0=0 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-12 steta0=1e-12
.model yt1 nmos vth0=0.3000007619047615 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=7.619047615238094e-07 lpe0=0 k3=0 eta0=0.08000076190476152 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=0 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yt2 nmos vth0=0.3000012100586116 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=1.210058611609e-06 lpe0=0 k3=0 eta0=0.0800012100586116 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=0 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xu nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=1e-12 wkvth0=-1.1e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-12 steta0=1e-12
.model yu1 nmos vth0=0.3000076190472381 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=7.619047238095259e-06 lpe0=0 k3=0 eta0=0.08000761904723809 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-1.1e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yu2 nmos vth0=0.3000121005855171 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=1.210058551711102e-05 lpe0=0 k3=0 eta0=0.08001210058551711 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=-1.1e-5 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xv pmos vth0=-0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9
.model yv1 pmos vth0=-0.28837394667255056 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0011863319721887196 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yv2 pmos vth0=-0.29267973856560947 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007469654524888257 lpe0=0 k3=0 eta0=0.08074696545248883 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xw nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9 tnom=25
.model yw1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0011863319721887196 lpe0=0 k3=0 eta0=0.08118633197218872 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 tnom=25
.model xz nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9 lodk2=-1 lodeta0=-2
.model yz1 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0007771428575163398 lpe0=0 k3=0 eta0=0.08079268571504762 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model yz2 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0.0012342597850514762 lpe0=0 k3=0 eta0=0.08125894498135754 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=0 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
.model xoff nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1 stk2=1e-9 steta0=1e-9
.model yoff nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0.08 etab=0.05 dvt0=0 dvt0w=0 ua=0 ub=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=1e5 saref=3e-6 sbref=3e-6 kvth0=9.8e-9 wkvth0=2e-7 wlodvth=1 ku0=-2.7e-8 kvsat=0.2 wlodku0=1
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m115[vth] @m115[vgsteff] @m115[vdsat] @m115[vdseff] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m116[vth] @m116[vgsteff] @m116[vdsat] @m116[vdseff] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m117[vth] @m117[vgsteff] @m117[vdsat] @m117[vdseff] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m118[vth] @m118[vgsteff] @m118[vdsat] @m118[vdseff] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m119[vth] @m119[vgsteff] @m119[vdsat] @m119[vdseff] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m120[vth] @m120[vgsteff] @m120[vdsat] @m120[vdseff] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m121[vth] @m121[vgsteff] @m121[vdsat] @m121[vdseff] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m122[vth] @m122[vgsteff] @m122[vdsat] @m122[vdseff] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m123[vth] @m123[vgsteff] @m123[vdsat] @m123[vdseff] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m124[vth] @m124[vgsteff] @m124[vdsat] @m124[vdseff] @m124[id] @m124[gm] @m124[gds] @m124[gmbs] @m125[vth] @m125[vgsteff] @m125[vdsat] @m125[vdseff] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m126[vth] @m126[vgsteff] @m126[vdsat] @m126[vdseff] @m126[id] @m126[gm] @m126[gds] @m126[gmbs]
* reltol: 2e-4
m1 d1 g1 0 b1 xa w=10u l=1u sa=1u sb=1u
vd1 d1 0 1.0
vg1 g1 0 1.5
vb1 b1 0 -1.0
m2 d2 g2 0 b2 ya1 w=10u l=1u sa=1u sb=1u
vd2 d2 0 1.0
vg2 g2 0 1.5
vb2 b2 0 -1.0
m3 d3 g3 0 b3 xa w=10u l=1u sa=1u sb=1u
vd3 d3 0 0.05
vg3 g3 0 1.5
vb3 b3 0 0.5
m4 d4 g4 0 b4 ya2 w=10u l=1u sa=1u sb=1u
vd4 d4 0 0.05
vg4 g4 0 1.5
vb4 b4 0 0.5
m5 d5 g5 0 b5 xa w=1u l=0.15u sa=0.5u sb=0.5u
vd5 d5 0 1.0
vg5 g5 0 1.8
vb5 b5 0 -1.0
m6 d6 g6 0 b6 ya3 w=1u l=0.15u sa=0.5u sb=0.5u
vd6 d6 0 1.0
vg6 g6 0 1.8
vb6 b6 0 -1.0
m7 d7 g7 0 b7 xb w=10u l=1u sa=1u sb=1u
vd7 d7 0 1.0
vg7 g7 0 1.5
vb7 b7 0 -1.0
m8 d8 g8 0 b8 yb1 w=10u l=1u sa=1u sb=1u
vd8 d8 0 1.0
vg8 g8 0 1.5
vb8 b8 0 -1.0
m9 d9 g9 0 b9 xb w=10u l=1u sa=1u sb=1u
vd9 d9 0 0.05
vg9 g9 0 1.5
vb9 b9 0 0.5
m10 d10 g10 0 b10 yb2 w=10u l=1u sa=1u sb=1u
vd10 d10 0 0.05
vg10 g10 0 1.5
vb10 b10 0 0.5
m11 d11 g11 0 b11 xb w=1u l=0.15u sa=0.5u sb=0.5u
vd11 d11 0 1.0
vg11 g11 0 1.8
vb11 b11 0 -1.0
m12 d12 g12 0 b12 yb3 w=1u l=0.15u sa=0.5u sb=0.5u
vd12 d12 0 1.0
vg12 g12 0 1.8
vb12 b12 0 -1.0
m13 d13 g13 0 b13 xc w=10u l=1u sa=1u sb=1u
vd13 d13 0 1.0
vg13 g13 0 1.5
vb13 b13 0 -1.0
m14 d14 g14 0 b14 yc1 w=10u l=1u sa=1u sb=1u
vd14 d14 0 1.0
vg14 g14 0 1.5
vb14 b14 0 -1.0
m15 d15 g15 0 b15 xc w=10u l=1u sa=1u sb=1u
vd15 d15 0 0.05
vg15 g15 0 1.5
vb15 b15 0 0.5
m16 d16 g16 0 b16 yc2 w=10u l=1u sa=1u sb=1u
vd16 d16 0 0.05
vg16 g16 0 1.5
vb16 b16 0 0.5
m17 d17 g17 0 b17 xc w=1u l=0.15u sa=0.5u sb=0.5u
vd17 d17 0 1.0
vg17 g17 0 1.8
vb17 b17 0 -1.0
m18 d18 g18 0 b18 yc3 w=1u l=0.15u sa=0.5u sb=0.5u
vd18 d18 0 1.0
vg18 g18 0 1.8
vb18 b18 0 -1.0
m19 d19 g19 0 b19 xd w=10u l=1u sa=1u sb=1u
vd19 d19 0 1.0
vg19 g19 0 1.5
vb19 b19 0 -1.0
m20 d20 g20 0 b20 yd1 w=10u l=1u sa=1u sb=1u
vd20 d20 0 1.0
vg20 g20 0 1.5
vb20 b20 0 -1.0
m21 d21 g21 0 b21 xd w=10u l=1u sa=1u sb=1u
vd21 d21 0 0.05
vg21 g21 0 1.5
vb21 b21 0 0.5
m22 d22 g22 0 b22 yd2 w=10u l=1u sa=1u sb=1u
vd22 d22 0 0.05
vg22 g22 0 1.5
vb22 b22 0 0.5
m23 d23 g23 0 b23 xd w=1u l=0.15u sa=0.5u sb=0.5u
vd23 d23 0 1.0
vg23 g23 0 1.8
vb23 b23 0 -1.0
m24 d24 g24 0 b24 yd3 w=1u l=0.15u sa=0.5u sb=0.5u
vd24 d24 0 1.0
vg24 g24 0 1.8
vb24 b24 0 -1.0
m25 d25 g25 0 b25 xe w=10u l=1u sa=1u sb=1u
vd25 d25 0 1.0
vg25 g25 0 1.5
vb25 b25 0 -1.0
m26 d26 g26 0 b26 ye1 w=10u l=1u sa=1u sb=1u
vd26 d26 0 1.0
vg26 g26 0 1.5
vb26 b26 0 -1.0
m27 d27 g27 0 b27 xe w=10u l=1u sa=1u sb=1u
vd27 d27 0 0.05
vg27 g27 0 1.5
vb27 b27 0 0.5
m28 d28 g28 0 b28 ye2 w=10u l=1u sa=1u sb=1u
vd28 d28 0 0.05
vg28 g28 0 1.5
vb28 b28 0 0.5
m29 d29 g29 0 b29 xe w=1u l=0.15u sa=0.5u sb=0.5u
vd29 d29 0 1.0
vg29 g29 0 1.8
vb29 b29 0 -1.0
m30 d30 g30 0 b30 ye3 w=1u l=0.15u sa=0.5u sb=0.5u
vd30 d30 0 1.0
vg30 g30 0 1.8
vb30 b30 0 -1.0
m31 d31 g31 0 b31 xf w=10u l=0.15u sa=1u sb=1u
vd31 d31 0 1.0
vg31 g31 0 1.5
vb31 b31 0 0.0
m32 d32 g32 0 b32 yf1 w=10u l=0.15u sa=1u sb=1u
vd32 d32 0 1.0
vg32 g32 0 1.5
vb32 b32 0 0.0
m33 d33 g33 0 b33 xf w=10u l=0.15u sa=1u sb=1u
vd33 d33 0 0.05
vg33 g33 0 1.5
vb33 b33 0 0.0
m34 d34 g34 0 b34 yf2 w=10u l=0.15u sa=1u sb=1u
vd34 d34 0 0.05
vg34 g34 0 1.5
vb34 b34 0 0.0
m35 d35 g35 0 b35 xf w=10u l=0.15u sa=1u sb=1u
vd35 d35 0 0.05
vg35 g35 0 1.8
vb35 b35 0 -1.0
m36 d36 g36 0 b36 yf3 w=10u l=0.15u sa=1u sb=1u
vd36 d36 0 0.05
vg36 g36 0 1.8
vb36 b36 0 -1.0
m37 d37 g37 0 b37 xg w=10u l=0.15u sa=1u sb=1u
vd37 d37 0 1.0
vg37 g37 0 1.5
vb37 b37 0 0.0
m38 d38 g38 0 b38 yg1 w=10u l=0.15u sa=1u sb=1u
vd38 d38 0 1.0
vg38 g38 0 1.5
vb38 b38 0 0.0
m39 d39 g39 0 b39 xg w=10u l=0.15u sa=1u sb=1u
vd39 d39 0 0.05
vg39 g39 0 1.5
vb39 b39 0 0.0
m40 d40 g40 0 b40 yg2 w=10u l=0.15u sa=1u sb=1u
vd40 d40 0 0.05
vg40 g40 0 1.5
vb40 b40 0 0.0
m41 d41 g41 0 b41 xg w=10u l=0.15u sa=1u sb=1u
vd41 d41 0 0.05
vg41 g41 0 1.8
vb41 b41 0 -1.0
m42 d42 g42 0 b42 yg3 w=10u l=0.15u sa=1u sb=1u
vd42 d42 0 0.05
vg42 g42 0 1.8
vb42 b42 0 -1.0
m43 d43 g43 0 b43 xh w=10u l=0.15u sa=1u sb=1u
vd43 d43 0 1.0
vg43 g43 0 1.5
vb43 b43 0 0.0
m44 d44 g44 0 b44 yh1 w=10u l=0.15u sa=1u sb=1u
vd44 d44 0 1.0
vg44 g44 0 1.5
vb44 b44 0 0.0
m45 d45 g45 0 b45 xh w=10u l=0.15u sa=1u sb=1u
vd45 d45 0 0.05
vg45 g45 0 1.5
vb45 b45 0 0.0
m46 d46 g46 0 b46 yh2 w=10u l=0.15u sa=1u sb=1u
vd46 d46 0 0.05
vg46 g46 0 1.5
vb46 b46 0 0.0
m47 d47 g47 0 b47 xh w=10u l=0.15u sa=1u sb=1u
vd47 d47 0 0.05
vg47 g47 0 1.8
vb47 b47 0 -1.0
m48 d48 g48 0 b48 yh3 w=10u l=0.15u sa=1u sb=1u
vd48 d48 0 0.05
vg48 g48 0 1.8
vb48 b48 0 -1.0
m49 d49 g49 0 b49 xi w=10u l=0.15u sa=1u sb=1u
vd49 d49 0 1.0
vg49 g49 0 1.5
vb49 b49 0 0.0
m50 d50 g50 0 b50 yi1 w=10u l=0.15u sa=1u sb=1u
vd50 d50 0 1.0
vg50 g50 0 1.5
vb50 b50 0 0.0
m51 d51 g51 0 b51 xi w=10u l=0.15u sa=1u sb=1u
vd51 d51 0 0.05
vg51 g51 0 1.5
vb51 b51 0 0.0
m52 d52 g52 0 b52 yi2 w=10u l=0.15u sa=1u sb=1u
vd52 d52 0 0.05
vg52 g52 0 1.5
vb52 b52 0 0.0
m53 d53 g53 0 b53 xi w=10u l=0.15u sa=1u sb=1u
vd53 d53 0 0.05
vg53 g53 0 1.8
vb53 b53 0 -1.0
m54 d54 g54 0 b54 yi3 w=10u l=0.15u sa=1u sb=1u
vd54 d54 0 0.05
vg54 g54 0 1.8
vb54 b54 0 -1.0
m55 d55 g55 0 b55 xj w=10u l=0.15u sa=1u sb=1u
vd55 d55 0 1.0
vg55 g55 0 1.5
vb55 b55 0 0.0
m56 d56 g56 0 b56 yj1 w=10u l=0.15u sa=1u sb=1u
vd56 d56 0 1.0
vg56 g56 0 1.5
vb56 b56 0 0.0
m57 d57 g57 0 b57 xj w=10u l=0.15u sa=1u sb=1u
vd57 d57 0 0.05
vg57 g57 0 1.5
vb57 b57 0 -1.0
m58 d58 g58 0 b58 yj2 w=10u l=0.15u sa=1u sb=1u
vd58 d58 0 0.05
vg58 g58 0 1.5
vb58 b58 0 -1.0
m59 d59 g59 0 b59 xj w=10u l=0.15u sa=1u sb=1u nf=2 sd=1u
vd59 d59 0 1.0
vg59 g59 0 1.5
vb59 b59 0 0.0
m60 d60 g60 0 b60 yj3 w=10u l=0.15u sa=1u sb=1u nf=2 sd=1u
vd60 d60 0 1.0
vg60 g60 0 1.5
vb60 b60 0 0.0
m61 d61 g61 0 b61 xj w=20u l=0.15u sa=1u sb=1u nf=4 sd=0.5u
vd61 d61 0 1.0
vg61 g61 0 1.5
vb61 b61 0 0.0
m62 d62 g62 0 b62 yj4 w=20u l=0.15u sa=1u sb=1u nf=4 sd=0.5u
vd62 d62 0 1.0
vg62 g62 0 1.5
vb62 b62 0 0.0
m63 d63 g63 0 b63 xj w=10u l=1u sa=1u sb=1u
vd63 d63 0 -1.0
vg63 g63 0 0.5
vb63 b63 0 0.0
m64 d64 g64 0 b64 yj5 w=10u l=1u sa=1u sb=1u
vd64 d64 0 -1.0
vg64 g64 0 0.5
vb64 b64 0 0.0
m65 d65 g65 0 b65 xj w=10u l=0.15u sa=1u sb=1u delvto=0.05
vd65 d65 0 0.05
vg65 g65 0 1.5
vb65 b65 0 0.0
m66 d66 g66 0 b66 yj6 w=10u l=0.15u sa=1u sb=1u delvto=0.05
vd66 d66 0 0.05
vg66 g66 0 1.5
vb66 b66 0 0.0
m67 d67 g67 0 b67 xj w=10u l=1u sa=1u sb=1u m=3
vd67 d67 0 1.0
vg67 g67 0 1.5
vb67 b67 0 -1.0
m68 d68 g68 0 b68 yj7 w=10u l=1u sa=1u sb=1u m=3
vd68 d68 0 1.0
vg68 g68 0 1.5
vb68 b68 0 -1.0
m69 d69 g69 0 b69 xj w=10u l=10u sa=1u sb=1u
vd69 d69 0 1.0
vg69 g69 0 1.5
vb69 b69 0 -1.0
m70 d70 g70 0 b70 yj8 w=10u l=10u sa=1u sb=1u
vd70 d70 0 1.0
vg70 g70 0 1.5
vb70 b70 0 -1.0
m71 d71 g71 0 b71 xj w=0.15u l=1u sa=1u sb=1u
vd71 d71 0 1.0
vg71 g71 0 1.5
vb71 b71 0 -1.0
m72 d72 g72 0 b72 yj9 w=0.15u l=1u sa=1u sb=1u
vd72 d72 0 1.0
vg72 g72 0 1.5
vb72 b72 0 -1.0
m73 d73 g73 0 b73 xj w=10u l=1u sa=0.5u sb=10u
vd73 d73 0 1.0
vg73 g73 0 1.5
vb73 b73 0 -1.0
m74 d74 g74 0 b74 yj10 w=10u l=1u sa=0.5u sb=10u
vd74 d74 0 1.0
vg74 g74 0 1.5
vb74 b74 0 -1.0
m75 d75 g75 0 b75 xk w=10u l=1u sa=1u sb=1u
vd75 d75 0 1.0
vg75 g75 0 1.5
vb75 b75 0 -1.0
m76 d76 g76 0 b76 yk1 w=10u l=1u sa=1u sb=1u
vd76 d76 0 1.0
vg76 g76 0 1.5
vb76 b76 0 -1.0
m77 d77 g77 0 b77 xl w=10u l=1u sa=1u sb=1u
vd77 d77 0 1.0
vg77 g77 0 1.5
vb77 b77 0 -1.0
m78 d78 g78 0 b78 yl1 w=10u l=1u sa=1u sb=1u
vd78 d78 0 1.0
vg78 g78 0 1.5
vb78 b78 0 -1.0
m79 d79 g79 0 b79 xm w=10u l=0.15u sa=1u sb=1u
vd79 d79 0 0.05
vg79 g79 0 1.5
vb79 b79 0 0.0
m80 d80 g80 0 b80 ym1 w=10u l=0.15u sa=1u sb=1u
vd80 d80 0 0.05
vg80 g80 0 1.5
vb80 b80 0 0.0
m81 d81 g81 0 b81 xn w=10u l=1u sa=10u sb=10u
vd81 d81 0 1.0
vg81 g81 0 1.5
vb81 b81 0 -1.0
m82 d82 g82 0 b82 yn1 w=10u l=1u sa=10u sb=10u
vd82 d82 0 1.0
vg82 g82 0 1.5
vb82 b82 0 -1.0
m83 d83 g83 0 b83 xn w=10u l=1u sa=10u sb=10u
vd83 d83 0 1.0
vg83 g83 0 1.5
vb83 b83 0 -5.0
m84 d84 g84 0 b84 yn2 w=10u l=1u sa=10u sb=10u
vd84 d84 0 1.0
vg84 g84 0 1.5
vb84 b84 0 -5.0
m85 d85 g85 0 b85 xo w=10u l=1u sa=1u sb=1u
vd85 d85 0 1.0
vg85 g85 0 1.5
vb85 b85 0 -1.0
m86 d86 g86 0 b86 yo1 w=10u l=1u sa=1u sb=1u
vd86 d86 0 1.0
vg86 g86 0 1.5
vb86 b86 0 -1.0
m87 d87 g87 0 b87 xo w=10u l=0.15u sa=1u sb=1u
vd87 d87 0 1.0
vg87 g87 0 1.5
vb87 b87 0 0.0
m88 d88 g88 0 b88 yo2 w=10u l=0.15u sa=1u sb=1u
vd88 d88 0 1.0
vg88 g88 0 1.5
vb88 b88 0 0.0
m89 d89 g89 0 b89 xp w=10u l=1u sa=1u sb=1u
vd89 d89 0 1.0
vg89 g89 0 1.5
vb89 b89 0 -1.0
m90 d90 g90 0 b90 yp1 w=10u l=1u sa=1u sb=1u
vd90 d90 0 1.0
vg90 g90 0 1.5
vb90 b90 0 -1.0
m91 d91 g91 0 b91 xq w=10u l=1u sa=1u sb=1u
vd91 d91 0 1.0
vg91 g91 0 1.5
vb91 b91 0 -1.0
m92 d92 g92 0 b92 yq1 w=10u l=1u sa=1u sb=1u
vd92 d92 0 1.0
vg92 g92 0 1.5
vb92 b92 0 -1.0
m93 d93 g93 0 b93 xq w=10u l=0.15u sa=1u sb=1u
vd93 d93 0 1.0
vg93 g93 0 1.5
vb93 b93 0 0.0
m94 d94 g94 0 b94 yq2 w=10u l=0.15u sa=1u sb=1u
vd94 d94 0 1.0
vg94 g94 0 1.5
vb94 b94 0 0.0
m95 d95 g95 0 b95 xr w=10u l=1u sa=1u sb=1u
vd95 d95 0 1.0
vg95 g95 0 1.5
vb95 b95 0 -1.0
m96 d96 g96 0 b96 yr1 w=10u l=1u sa=1u sb=1u
vd96 d96 0 1.0
vg96 g96 0 1.5
vb96 b96 0 -1.0
m97 d97 g97 0 b97 xr w=10u l=0.15u sa=1u sb=1u
vd97 d97 0 1.0
vg97 g97 0 1.5
vb97 b97 0 0.0
m98 d98 g98 0 b98 yr2 w=10u l=0.15u sa=1u sb=1u
vd98 d98 0 1.0
vg98 g98 0 1.5
vb98 b98 0 0.0
m99 d99 g99 0 b99 xs w=10u l=1u sa=1u sb=1u
vd99 d99 0 1.0
vg99 g99 0 1.5
vb99 b99 0 -1.0
m100 d100 g100 0 b100 ys1 w=10u l=1u sa=1u sb=1u
vd100 d100 0 1.0
vg100 g100 0 1.5
vb100 b100 0 -1.0
m101 d101 g101 0 b101 xs w=10u l=0.15u sa=1u sb=1u
vd101 d101 0 1.0
vg101 g101 0 1.5
vb101 b101 0 0.0
m102 d102 g102 0 b102 ys2 w=10u l=0.15u sa=1u sb=1u
vd102 d102 0 1.0
vg102 g102 0 1.5
vb102 b102 0 0.0
m103 d103 g103 0 b103 xt w=10u l=1u sa=1u sb=1u
vd103 d103 0 1.0
vg103 g103 0 1.5
vb103 b103 0 -1.0
m104 d104 g104 0 b104 yt1 w=10u l=1u sa=1u sb=1u
vd104 d104 0 1.0
vg104 g104 0 1.5
vb104 b104 0 -1.0
m105 d105 g105 0 b105 xt w=10u l=0.15u sa=1u sb=1u
vd105 d105 0 1.0
vg105 g105 0 1.5
vb105 b105 0 0.0
m106 d106 g106 0 b106 yt2 w=10u l=0.15u sa=1u sb=1u
vd106 d106 0 1.0
vg106 g106 0 1.5
vb106 b106 0 0.0
m107 d107 g107 0 b107 xu w=10u l=1u sa=1u sb=1u
vd107 d107 0 1.0
vg107 g107 0 1.5
vb107 b107 0 -1.0
m108 d108 g108 0 b108 yu1 w=10u l=1u sa=1u sb=1u
vd108 d108 0 1.0
vg108 g108 0 1.5
vb108 b108 0 -1.0
m109 d109 g109 0 b109 xu w=10u l=0.15u sa=1u sb=1u
vd109 d109 0 1.0
vg109 g109 0 1.5
vb109 b109 0 0.0
m110 d110 g110 0 b110 yu2 w=10u l=0.15u sa=1u sb=1u
vd110 d110 0 1.0
vg110 g110 0 1.5
vb110 b110 0 0.0
m111 d111 g111 0 b111 xv w=10u l=0.15u sa=1u sb=1u
vd111 d111 0 -0.05
vg111 g111 0 -1.5
vb111 b111 0 0.0
m112 d112 g112 0 b112 yv1 w=10u l=0.15u sa=1u sb=1u
vd112 d112 0 -0.05
vg112 g112 0 -1.5
vb112 b112 0 0.0
m113 d113 g113 0 b113 xv w=10u l=1u sa=1u sb=1u
vd113 d113 0 -1.0
vg113 g113 0 -1.5
vb113 b113 0 1.0
m114 d114 g114 0 b114 yv2 w=10u l=1u sa=1u sb=1u
vd114 d114 0 -1.0
vg114 g114 0 -1.5
vb114 b114 0 1.0
m115 d115 g115 0 b115 xw w=10u l=0.15u sa=1u sb=1u
vd115 d115 0 0.05
vg115 g115 0 1.5
vb115 b115 0 -1.0
m116 d116 g116 0 b116 yw1 w=10u l=0.15u sa=1u sb=1u
vd116 d116 0 0.05
vg116 g116 0 1.5
vb116 b116 0 -1.0
m117 d117 g117 0 b117 xz w=10u l=1u sa=1u sb=1u
vd117 d117 0 1.0
vg117 g117 0 1.5
vb117 b117 0 -1.0
m118 d118 g118 0 b118 yz1 w=10u l=1u sa=1u sb=1u
vd118 d118 0 1.0
vg118 g118 0 1.5
vb118 b118 0 -1.0
m119 d119 g119 0 b119 xz w=10u l=0.15u sa=1u sb=1u
vd119 d119 0 1.0
vg119 g119 0 1.5
vb119 b119 0 0.0
m120 d120 g120 0 b120 yz2 w=10u l=0.15u sa=1u sb=1u
vd120 d120 0 1.0
vg120 g120 0 1.5
vb120 b120 0 0.0
m121 d121 g121 0 b121 xoff w=10u l=0.15u
vd121 d121 0 1.0
vg121 g121 0 1.5
vb121 b121 0 0.0
m122 d122 g122 0 b122 yoff w=10u l=0.15u
vd122 d122 0 1.0
vg122 g122 0 1.5
vb122 b122 0 0.0
m123 d123 g123 0 b123 xoff w=10u l=0.15u sa=1u
vd123 d123 0 1.0
vg123 g123 0 1.5
vb123 b123 0 0.0
m124 d124 g124 0 b124 yoff w=10u l=0.15u sa=1u
vd124 d124 0 1.0
vg124 g124 0 1.5
vb124 b124 0 0.0
m125 d125 g125 0 b125 xoff w=10u l=0.15u sa=1u sb=1u nf=2
vd125 d125 0 1.0
vg125 g125 0 1.5
vb125 b125 0 0.0
m126 d126 g126 0 b126 yoff w=10u l=0.15u sa=1u sb=1u nf=2
vd126 d126 0 1.0
vg126 g126 0 1.5
vb126 b126 0 0.0
